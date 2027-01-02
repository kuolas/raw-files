// SPDX-License-Identifier: GPL-3.0-or-later

//! The vertical slices that the samples of a CR2 fill, one after the other
//! (`docs/formats/cr2/raw-data.md`, section 2), and the decoder of the raw data that is
//! stored so.
//!
//! A slice is as high as the image and a part of its width. The samples of the stream
//! fill the first slice row by row, from the top to the bottom, and then the next one
//! to its right. The rows of the JPEG say nothing of this: on many files one ends
//! inside a slice, and on six it holds two rows of the image.
//!
//! [`Slices::read`] reads the widths, and checks that they add up to the image's. Then
//! [`Places`] says where the next samples of the stream go. [`mosaic`] decodes a mosaic.

pub(super) mod mosaic;

use std::io::{Read, Seek};

use super::{RawDirectory, unsupported};
use crate::containers::tiff::{FieldType, Rule};
use crate::error::{Error, Result};
use crate::io::Source;

/// Canon's tag of the slices: how many there are before the last, the width of each of
/// those, and the width of the last. No specification names it.
const SLICES: Rule<[u32; 3]> = Rule::new(0xC640, &[FieldType::Short]);

/// The widths of the slices of an image, from left to right, in samples. They add up to
/// its width, and none is zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slices {
    /// How many slices there are before the last, each `width` wide.
    before: u32,
    width: u32,
    /// The width of the last.
    last: u32,
}

impl Slices {
    /// The slices of the raw data `raw` describes, whose rows have `row` samples, read
    /// from `src`.
    ///
    /// One slice has the whole width where the file has no list of them, and where the
    /// list counts none before the last. The width that such a list gives is not used:
    /// on two public files, 1114 and 1694, it is not the image's.
    ///
    /// # Errors
    ///
    /// - `Unsupported` when the list is not of three SHORTs, as it is on every file that
    ///   has one, or cannot be read;
    /// - `Malformed`, at the directory's offset, when a slice has no width, and when the
    ///   widths do not add up to `row`;
    /// - `Io` when the reader fails.
    fn read<R: Read + Seek>(src: &mut Source<R>, raw: &RawDirectory, row: u32) -> Result<Self> {
        let whole = Self {
            before: 0,
            width: 0,
            last: row,
        };
        if !raw.ifd.records(SLICES.tag()) {
            return Ok(whole);
        }
        let Some([before, width, last]) = raw.ifd.get(src, SLICES)? else {
            return Err(unsupported(
                "a CR2's, in slices that it lists in an unknown form",
            ));
        };
        if before == 0 {
            return Ok(whole);
        }
        // Each is a SHORT, so a `u64` holds the sum.
        let sum = u64::from(before) * u64::from(width) + u64::from(last);
        if width == 0 || last == 0 || sum != u64::from(row) {
            return Err(Error::malformed(
                "the slices of the raw data do not add up to its width",
                raw.ifd.offset(),
            ));
        }
        Ok(Self {
            before,
            width,
            last,
        })
    }

    /// The places that the samples of a stream fill, in `rows` rows of these slices.
    fn places(self, rows: u32) -> Places {
        Places {
            slices: self,
            rows: rows as usize,
            number: 0,
            left: 0,
            row: 0,
            column: 0,
        }
    }

    /// The width of the slice at `number`, from the left. `None` after the last.
    fn width(self, number: u32) -> Option<usize> {
        let width = match number {
            _ if number < self.before => self.width,
            _ if number == self.before => self.last,
            _ => return None,
        };
        Some(width as usize)
    }
}

/// Where the next samples of a stream go in the image.
#[derive(Clone, Copy, Debug)]
struct Places {
    slices: Slices,
    /// How many rows each slice has.
    rows: usize,
    /// The slice that is being filled, and its first column in the image.
    number: u32,
    left: usize,
    /// The next place, by its row and by its column in the slice.
    row: usize,
    column: usize,
}

/// Samples that lie side by side in one row of the image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    row: usize,
    /// The column of the first.
    column: usize,
    /// How many there are, at least one.
    len: usize,
}

impl Places {
    /// The places of the next samples, of which there are `most`, at least one. They end
    /// with the row of the slice, so there can be fewer. `None` once every slice is full.
    fn next(&mut self, most: usize) -> Option<Run> {
        let width = self.slices.width(self.number)?;
        if self.row == self.rows {
            return None;
        }
        let run = Run {
            row: self.row,
            column: self.left + self.column,
            len: most.min(width - self.column),
        };
        self.column += run.len;
        if self.column == width {
            self.column = 0;
            self.row += 1;
            if self.row == self.rows {
                self.row = 0;
                self.left += width;
                self.number += 1;
            }
        }
        Some(run)
    }
}

#[cfg(test)]
mod tests;
