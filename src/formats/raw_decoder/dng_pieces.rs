// SPDX-License-Identifier: GPL-3.0-or-later

//! The strips or tiles of a DNG's raw data, and where in the image each one's
//! samples go (`docs/formats/dng/raw-data.md`, section 2).
//!
//! [`jpeg`] decodes those that are lossless JPEG, and [`uncompressed`] those that
//! are not compressed. [`curve`] is the table that turns the stored numbers into
//! samples.
//!
//! A piece is one strip or one tile. Its samples are in rows from the top.
//! Tiles are of any size, all the same. Those at the right and at the bottom
//! reach past the image, and what they hold there is no part of it. Strips are
//! as wide as the image, and the last holds the rows that are left.

pub(in crate::formats) mod curve;
pub(super) mod jpeg;
pub(super) mod uncompressed;

use std::io::{Read, Seek};

use super::strips::{Strip, Strips};
use super::{RawDirectory, rules};
use crate::containers::tiff::tags::{ROWS_PER_STRIP, TILE_OFFSETS};
use crate::error::{Error, Result};
use crate::geometry::Size;
use crate::io::Source;

/// The strips or tiles of raw data, in rows from the top. There are as many as
/// its width and height take.
#[derive(Debug)]
struct Pieces {
    strips: Strips,
    /// The size of a whole one, in samples.
    piece: Size,
    /// Whether they are tiles, each of which is whole.
    tiled: bool,
    /// The size of the image, in samples.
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
    /// The pieces of the raw data `raw` describes, whose size is in samples of
    /// one a pixel. They are tiles when the directory has TileOffsets, and
    /// strips else.
    ///
    /// # Errors
    ///
    /// - `Malformed` when the directory does not give the size of a tile, or
    ///   gives an empty tile or strip; when there are not as many pieces as the
    ///   width and height take; and as for [`Strips::read`] and [`Strips::check_overlap`];
    /// - `LimitExceeded` as for [`Strips::read`];
    /// - `Io` when the reader fails.
    fn read<R: Read + Seek>(src: &mut Source<R>, raw: &RawDirectory) -> Result<Self> {
        let malformed = |message| Error::malformed(message, raw.ifd.offset());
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
            piece,
            tiled,
            image,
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
    /// rows of `width`.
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
