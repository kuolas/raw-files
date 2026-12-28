// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of a DNG's raw data: the strips or tiles that hold it, and where
//! in the image each one's samples go (`docs/formats/dng/raw-data.md`, sections 1
//! and 2).
//!
//! [`decode`] gives the image, of the kind that its [`DngLayout`] names. [`jpeg`]
//! gives the samples of pieces that are lossless JPEG, and [`uncompressed`] those
//! of pieces that are not compressed. [`curve`] is the table that turns the
//! stored numbers into samples.
//!
//! The three samples of a pixel of linear raw lie together, so a row of pixels
//! is a row of three times as many samples. Everything here counts samples and
//! not pixels, and a mosaic, which has one a place, is read in the same way.
//!
//! A piece is one strip or one tile. Its samples are in rows from the top.
//! Tiles are of any size, all the same. Those at the right and at the bottom
//! reach past the image, and what they hold there is no part of it. Strips are
//! as wide as the image, and the last holds the rows that are left.

pub(in crate::formats) mod curve;
pub(super) mod jpeg;
pub(super) mod uncompressed;

use std::io::{Read, Seek};

use self::curve::Curve;
use super::lossless_jpeg::HighestCategory;
use super::strips::{Strip, Strips};
use super::{RawDirectory, contradiction, pattern, rules};
use crate::containers::tiff::tags::{ROWS_PER_STRIP, TILE_OFFSETS};
use crate::error::{Error, Result};
use crate::geometry::Size;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::RawImage;
use crate::raw_image::cfa_pattern::{CfaColor, CfaPattern};
use crate::raw_image::linear_raw::LinearRaw;
use crate::raw_image::monochrome::Monochrome;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::raw_damage::RawDamage;
use crate::raw_image::samples::Samples;

/// How a DNG lays out raw data that the crate decodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) struct DngLayout {
    pub(in crate::formats) kind: Kind,
    pub(in crate::formats) coding: Coding,
    /// BitsPerSample, 8 to 16.
    pub(in crate::formats) bits: u32,
}

/// What the samples of a DNG are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) enum Kind {
    /// One sample a place, behind a color filter array.
    Mosaic,
    /// Three colors at each pixel.
    LinearRaw,
    /// One sample a pixel, with no color filter.
    Monochrome,
}

/// How a DNG's strips or tiles store their samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) enum Coding {
    Uncompressed,
    /// A JPEG each, which should be a lossless one.
    LosslessJpeg,
}

/// What each sample of the image to build measured.
enum Filters {
    Pattern(CfaPattern),
    Colors([CfaColor; 3]),
    None,
}

/// The samples of all the pieces, each in its place, with the table applied.
struct Decoded {
    samples: Vec<u16>,
    /// The bits of a stored number.
    bits: u32,
    damage: Option<RawDamage>,
}

/// The image of the raw data `raw` describes, laid out as `layout`, read from
/// `src`, a file whose JPEG codes of the highest category are followed by
/// `highest`. With it is the table that gave its samples, when the file has one,
/// whose entries are those that a stored number reaches.
///
/// The depth is that of the stored numbers, as the coding gives it. Where the
/// file has a table, it is that of the table's samples ([`Curve::bit_depth`]).
///
/// # Errors
///
/// - `Unsupported` as for [`pattern::read_dng`], [`pattern::colors_of_planes`],
///   [`jpeg::decode`] and [`uncompressed::decode`];
/// - `Malformed` as for those, [`Curve::read`] and [`Pieces::read`];
/// - `LimitExceeded`, before their memory is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`], and as for
///   [`Pieces::read`] and [`Curve::read`];
/// - `Io` when the reader fails.
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    layout: DngLayout,
    highest: HighestCategory,
    limits: &Limits,
) -> Result<(RawImage, Option<Curve>)> {
    let filters = match layout.kind {
        Kind::Mosaic => Filters::Pattern(pattern::read_dng(src, raw)?),
        Kind::LinearRaw => Filters::Colors(pattern::colors_of_planes(src, raw)?),
        Kind::Monochrome => Filters::None,
    };
    let per_pixel = match &filters {
        Filters::Colors(colors) => colors.len() as u32,
        Filters::Pattern(_) | Filters::None => 1,
    };
    let curve = Curve::read(src, &raw.ifd)?;
    let pieces = Pieces::read(src, raw, per_pixel)?;
    let Decoded {
        samples,
        bits,
        damage,
    } = match layout.coding {
        Coding::Uncompressed => {
            uncompressed::decode(src, raw, &pieces, layout.bits, curve.as_ref(), limits)?
        }
        Coding::LosslessJpeg => jpeg::decode(
            src,
            raw,
            &pieces,
            layout.bits,
            curve.as_ref(),
            highest,
            limits,
        )?,
    };
    let curve = curve.map(|curve| curve.within(bits));
    let bit_depth = curve.as_ref().map_or(bits, Curve::bit_depth);
    let (size, samples) = (raw.size, Samples::U16(samples));
    let mut image: RawImage = match filters {
        Filters::Pattern(pattern) => Mosaic::new(size, samples, bit_depth, pattern).map(Into::into),
        Filters::Colors(colors) => {
            LinearRaw::new(size, samples, bit_depth, &colors).map(Into::into)
        }
        Filters::None => Monochrome::new(size, samples, bit_depth).map(Into::into),
    }
    .map_err(contradiction(raw))?;
    if let Some(damage) = damage {
        match &mut image {
            RawImage::Mosaic(image) => image.set_damage(damage),
            RawImage::LinearRaw(image) => image.set_damage(damage),
            RawImage::Monochrome(image) => image.set_damage(damage),
            RawImage::YCbCr(image) => image.set_damage(damage),
        }
        .map_err(contradiction(raw))?;
    }
    Ok((image, curve))
}

/// The strips or tiles of raw data, in rows from the top. There are as many as
/// its width and height take.
#[derive(Debug)]
struct Pieces {
    strips: Strips,
    /// The size of a whole one, in samples.
    piece: Size,
    /// Whether they are tiles, each of which is whole.
    tiled: bool,
    /// The size of the image, in samples: a row has those of all its pixels.
    image: Size,
}

/// One strip or one tile, and its place in the image.
#[derive(Clone, Copy, Debug)]
struct Piece {
    /// Where its bytes are.
    bytes: Strip,
    /// Its first column and its first row in the image.
    left: u32,
    top: u32,
    /// How many samples it stores across and down, those past the image
    /// included.
    size: Size,
}

impl Pieces {
    /// The pieces of the raw data `raw` describes, which has `per_pixel` samples
    /// at each of its pixels. They are tiles when the directory has TileOffsets,
    /// and strips else.
    ///
    /// # Errors
    ///
    /// - `Malformed` when the directory does not give the size of a tile, or
    ///   gives an empty tile or strip; when there are not as many pieces as the
    ///   width and height take; and as for [`Strips::read`] and [`Strips::check_overlap`];
    /// - `LimitExceeded` as for [`Strips::read`], and when a row of the image or
    ///   of a tile has more samples than a `u32` counts;
    /// - `Io` when the reader fails.
    fn read<R: Read + Seek>(
        src: &mut Source<R>,
        raw: &RawDirectory,
        per_pixel: u32,
    ) -> Result<Self> {
        let malformed = |message| Error::malformed(message, raw.ifd.offset());
        let in_samples = |pixels: Size| -> Result<Size> {
            let width = pixels.width.checked_mul(per_pixel).ok_or_else(|| {
                Error::limit(
                    "a row of the raw data has more samples than raw-files counts",
                    raw.ifd.offset(),
                )
            })?;
            Ok(Size { width, ..pixels })
        };
        let image = raw.size;
        let tiled = raw.ifd.entry(TILE_OFFSETS).is_some();
        let (piece, strips) = if tiled {
            let sides = raw
                .number(rules::TILE_WIDTH)
                .zip(raw.number(rules::TILE_LENGTH));
            let tile = sides.map(|(width, height)| Size { width, height });
            (tile, Strips::read_tiles(src, raw)?)
        } else {
            let rows = match raw.ifd.entry(ROWS_PER_STRIP) {
                // One strip holds every row (TIFF 6.0, p. 39).
                None => Some(image.height),
                Some(_) => raw.number(rules::ROWS_PER_STRIP),
            };
            let strip = rows.map(|rows| Size {
                width: image.width,
                height: rows.min(image.height),
            });
            (strip, Strips::read(src, raw)?)
        };
        let piece = piece
            .filter(|piece| piece.area() > 0)
            .ok_or_else(|| malformed("the raw data has strips or tiles of no size"))?;
        let grid = Size {
            width: image.width.div_ceil(piece.width),
            height: image.height.div_ceil(piece.height),
        };
        if strips.iter().count() as u64 != grid.area() {
            return Err(malformed(
                "the raw data has not as many strips or tiles as its width and height take",
            ));
        }
        strips.check_overlap(src, raw)?;
        Ok(Self {
            strips,
            piece: in_samples(piece)?,
            tiled,
            image: in_samples(image)?,
        })
    }

    /// Checks that the pieces of `raw` together have `least` bytes, the fewest
    /// that can hold its samples.
    ///
    /// # Errors
    ///
    /// `Malformed`, at the directory's offset, when they have fewer.
    fn check_bytes(&self, raw: &RawDirectory, least: u64) -> Result<()> {
        if self.strips.byte_len() < least {
            return Err(Error::malformed(
                "the raw data is too short for its width and height",
                raw.ifd.offset(),
            ));
        }
        Ok(())
    }

    /// The pieces, in rows from the top.
    fn iter(&self) -> impl Iterator<Item = Piece> {
        let across = self.image.width.div_ceil(self.piece.width);
        (0_u32..).zip(self.strips.iter()).map(move |(at, bytes)| {
            // Both lie inside the image, since the count of pieces was
            // checked.
            let top = at / across * self.piece.height;
            let height = if self.tiled {
                self.piece.height
            } else {
                self.piece.height.min(self.image.height - top)
            };
            Piece {
                bytes,
                left: at % across * self.piece.width,
                top,
                size: Size {
                    width: self.piece.width,
                    height,
                },
            }
        })
    }

    /// Where the first piece is.
    fn first(&self) -> Strip {
        self.strips.first()
    }
}

impl Piece {
    /// How many samples it stores, those past the image included.
    fn stored(&self) -> u64 {
        self.size.area()
    }

    /// The places of its samples in `image`, the samples of the whole image in
    /// rows of `width` samples.
    fn places<'a>(&self, image: &'a mut [u16], width: usize) -> Places<'a> {
        let [left, top, columns, rows] =
            [self.left, self.top, self.size.width, self.size.height].map(|side| side as usize);
        // The piece starts inside the image.
        let below = &mut image[top * width..];
        let rows = rows.min(below.len() / width);
        Places {
            rows: &mut below[..rows * width],
            width,
            left,
            columns,
            seen: columns.min(width - left),
            row: 0,
            column: 0,
        }
    }
}

/// The part of the image that a piece fills, which takes its samples in the
/// order the piece stores them.
#[derive(Debug)]
struct Places<'a> {
    /// The image's rows that the piece reaches, all of their width.
    rows: &'a mut [u16],
    width: usize,
    /// The piece's first column in the image.
    left: usize,
    /// How many columns the piece stores, and how many of them the image has.
    columns: usize,
    seen: usize,
    /// The row and the column in the piece of the next sample. The row is never
    /// past the first that the image does not have. A count of the samples could
    /// pass a `usize` of 32 bits, since a tile can be far wider than the image.
    row: usize,
    column: usize,
}

impl Places<'_> {
    /// How many of the image's samples the piece holds.
    fn in_image(&self) -> u64 {
        (self.rows.len() / self.width * self.seen) as u64
    }

    /// Whether every sample of the image was put in its place, so that only
    /// ones past the image are left.
    fn are_filled(&self) -> bool {
        self.missing() == 0
    }

    /// How many samples of the image are not in their places yet.
    fn missing(&self) -> u64 {
        let put = self.row * self.seen + self.column.min(self.seen);
        self.in_image().saturating_sub(put as u64)
    }

    /// Puts `samples`, the piece's next ones, in their places, as `value` gives
    /// each from its number in `samples` and its value there. It is not called
    /// for a sample past the image.
    fn put(&mut self, samples: &[u16], mut value: impl FnMut(usize, u16) -> u16) {
        let mut taken = 0;
        while taken < samples.len() {
            let run = (self.columns - self.column).min(samples.len() - taken);
            let start = self.row * self.width + self.left;
            let Some(places) = self.rows.get_mut(start..start + self.seen) else {
                return;
            };
            let places = places.get_mut(self.column..).unwrap_or_default();
            let part = &samples[taken..taken + run];
            for ((at, &sample), place) in (taken..).zip(part).zip(places) {
                *place = value(at, sample);
            }
            taken += run;
            self.column += run;
            if self.column == self.columns {
                self.row += 1;
                self.column = 0;
            }
        }
    }
}
