// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of a DNG's raw data: the strips or tiles that hold it, and where
//! in the image each one's samples go (`docs/formats/dng/raw-data.md`, sections 1
//! and 2).
//!
//! [`decode`] gives the image, of the kind that its [`DngLayout`] names. [`jpeg`]
//! gives the samples of pieces that are lossless JPEG, and [`uncompressed`] those
//! of pieces that are not compressed. [`curve`] is the table that turns the
//! stored numbers into samples. [`places`] puts each sample in its place.
//!
//! In every measured file, the three samples of a pixel of linear raw lie
//! together, so a row of pixels is a row of three times as many samples.
//! Everything here counts samples and not pixels, and a mosaic, which has one a
//! place, is read in the same way. So is a plane of linear raw that holds one
//! color.
//!
//! A piece is one strip or one tile. Tiles are of any size, all the same. Those at
//! the right and at the bottom reach past the image, and what they hold there is no
//! part of it. Strips are as wide as the image, and the last holds the rows that
//! are left.

pub(in crate::formats) mod curve;
pub(super) mod jpeg;
pub(in crate::formats) mod places;
pub(super) mod uncompressed;

use std::io::{Read, Seek};

use self::curve::Curve;
use self::places::{Arrangement, Fields, Order, Part, Places};
use super::lossless_jpeg::HighestCategory;
use super::strips::{Strip, Strips};
use super::{Layout, RawDirectory, contradiction, pattern, rules, unsupported};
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
    pub(in crate::formats) order: Order,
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
///   [`Pieces::read`], [`jpeg::decode`] and [`uncompressed::decode`];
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
    let pieces = Pieces::read(src, raw, per_pixel, layout.order)?;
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

/// The strips or tiles of raw data, in rows from the top, those of one plane after
/// those of another. There are as many as its width and height take.
#[derive(Debug)]
struct Pieces {
    strips: Strips,
    /// The size of a whole one, in samples.
    piece: Size,
    /// Whether they are tiles, each of which is whole.
    tiled: bool,
    /// How their samples lie in the image.
    arrangement: Arrangement,
}

/// One strip or one tile.
#[derive(Clone, Copy, Debug)]
struct Piece {
    /// Where its bytes are.
    bytes: Strip,
    /// Where it lies, and how many samples it stores.
    part: Part,
}

impl Pieces {
    /// The pieces of the raw data `raw` describes, which has `per_pixel` samples
    /// at each of its pixels, stored in `order`. They are tiles when the directory
    /// has TileOffsets, and strips else.
    ///
    /// # Errors
    ///
    /// - `Unsupported` as for [`block`];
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
        order: Order,
    ) -> Result<Self> {
        let malformed = |message| Error::malformed(message, raw.ifd.offset());
        let in_samples = |pixels: Size, each: u32| -> Result<Size> {
            let width = pixels.width.checked_mul(each).ok_or_else(|| {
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
        let planes = if order.in_planes { per_pixel } else { 1 };
        // Compared as `u128`, since three planes of the largest grid overflow a
        // `u64`.
        if strips.iter().count() as u128 != u128::from(grid.area()) * u128::from(planes) {
            return Err(malformed(
                "the raw data has not as many strips or tiles as its width and height take",
            ));
        }
        strips.check_overlap(src, raw)?;
        // So a `u32` counts the samples of a row, and a `u64` those of the image.
        in_samples(image, per_pixel)?;
        let together = per_pixel / planes;
        let block = in_samples(block(piece, tiled, order.block)?, together)?;
        let fields = |factor, side| Fields { factor, side };
        Ok(Self {
            strips,
            piece: in_samples(piece, together)?,
            tiled,
            arrangement: Arrangement {
                rows: fields(order.row_fields, image.height),
                columns: fields(order.column_fields, image.width),
                per_pixel,
                together,
                block,
            },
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

    /// The pieces, in rows from the top, plane after plane.
    fn iter(&self) -> impl Iterator<Item = Piece> {
        let plane = self.arrangement.plane();
        let across = plane.width.div_ceil(self.piece.width);
        // No more than there are pieces, whose count was checked.
        let of_a_plane = across * plane.height.div_ceil(self.piece.height);
        (0_u32..).zip(self.strips.iter()).map(move |(at, bytes)| {
            let (number, at) = (at / of_a_plane, at % of_a_plane);
            // Both lie inside the plane, for the same reason.
            let top = at / across * self.piece.height;
            let height = if self.tiled {
                self.piece.height
            } else {
                self.piece.height.min(plane.height - top)
            };
            Piece {
                bytes,
                part: Part {
                    plane: number,
                    left: at % across * self.piece.width,
                    top,
                    size: Size {
                        width: self.piece.width,
                        height,
                    },
                },
            }
        })
    }

    /// The places of the samples of `piece` in `image`, the samples of the whole
    /// image in rows.
    fn places<'a>(&self, piece: &Piece, image: &'a mut [u16]) -> Places<'a> {
        Places::new(image, self.arrangement, piece.part)
    }

    /// Where the first piece is.
    fn first(&self) -> Strip {
        self.strips.first()
    }
}

/// The size in pixels of the blocks that each strip or tile stores one after the
/// other, for raw data whose pieces have `piece` pixels. They are tiles if `tiled`,
/// and SubTileBlockSize gives `recorded`, if it asks for blocks. Without them, a row
/// of a piece is a block.
///
/// The specification speaks of the pixels of a tile, and names strips where it means
/// them too. It has blocks of one size, and does not say what becomes of one that
/// reaches past its tile. Any answer would be a guess, which could give a wrong image
/// without a word.
///
/// # Errors
///
/// `Unsupported` when the pieces are strips, and when the sides of a block do not
/// divide those of a tile.
fn block(piece: Size, tiled: bool, recorded: Option<Size>) -> Result<Size> {
    let Some(block) = recorded else {
        return Ok(Size { height: 1, ..piece });
    };
    let divides =
        piece.width.is_multiple_of(block.width) && piece.height.is_multiple_of(block.height);
    if !tiled || !divides {
        return Err(unsupported(Layout::DngBlocks.name()));
    }
    Ok(block)
}
