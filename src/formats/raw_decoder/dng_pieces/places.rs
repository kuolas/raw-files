// SPDX-License-Identifier: GPL-3.0-or-later

//! The place in the image of each sample of a DNG's strips and tiles
//! (`docs/formats/dng/raw-data.md`, sections 2 and 13).
//!
//! In every measured file the samples of a piece are rows of the image, from left
//! to right. The specification lets a file store them in another order, in four
//! ways that can go together ([`Order`]). [`Places`] takes the samples of a piece
//! in the order it stores them, and puts each where it belongs.
//!
//! No measured file uses any of the four. They are read by the text of the
//! specification alone, and checked on built files alone.

use crate::geometry::Size;

/// The order in which a DNG stores the samples of its image, by the tags that
/// say so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) struct Order {
    /// In how many fields the rows of the image are stored, never zero. One is the
    /// plain order. See [`Fields`].
    pub(in crate::formats) row_fields: u32,
    /// The same of the columns.
    pub(in crate::formats) column_fields: u32,
    /// The size in pixels of the blocks that the pixels of a tile are grouped in,
    /// with neither side zero. `None` when they are stored in rows.
    pub(in crate::formats) block: Option<Size>,
    /// Whether each color has strips or tiles of its own. They come one color after
    /// the other.
    pub(in crate::formats) in_planes: bool,
}

/// The rows of an image, or its columns, which a file stores in interleaved
/// fields.
///
/// With a factor of 3, the first field holds the rows 0, 3, 6 and so on, the second
/// 1, 4, 7, and the third 2, 5, 8. The file stores the whole first field, then the
/// second, then the third. Where the factor does not divide the number of rows, the
/// first fields hold one more than the others.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fields {
    /// How many fields there are, never zero.
    pub(super) factor: u32,
    /// How many rows or columns the image has.
    pub(super) side: u32,
}

impl Fields {
    /// Which row of the image the file stores at `stored`, which is below the
    /// number of rows. The same for columns.
    fn place(self, stored: u32) -> u32 {
        let short = self.side / self.factor;
        // How many fields hold one more than `short`, and what they hold together.
        let longer = self.side % self.factor;
        let in_longer = longer * short + longer;
        let (field, at) = if stored < in_longer {
            (stored / (short + 1), stored % (short + 1))
        } else {
            // Not divided by zero: with fewer rows than fields, every row is in a
            // longer one.
            let rest = stored - in_longer;
            (longer + rest / short, rest % short)
        };
        at * self.factor + field
    }
}

/// How the samples that a file stores lie in its image. It is the same for every
/// strip or tile.
#[derive(Clone, Copy, Debug)]
pub(super) struct Arrangement {
    /// The rows of the image, and its columns in pixels.
    pub(super) rows: Fields,
    pub(super) columns: Fields,
    /// How many samples the image has at each pixel.
    pub(super) per_pixel: u32,
    /// How many of them a strip or tile holds side by side: all of them, or one
    /// where each color has a plane of its own.
    pub(super) together: u32,
    /// The size in samples of the blocks that a strip or tile stores one after the
    /// other. One stored in rows has blocks of one row, as wide as itself.
    pub(super) block: Size,
}

impl Arrangement {
    /// The size of the image, in samples: a row has those of all its pixels.
    pub(super) fn image(&self) -> Size {
        Size {
            width: self.columns.side * self.per_pixel,
            height: self.rows.side,
        }
    }

    /// The size, in samples, of what the strips or tiles of one plane cover.
    pub(super) fn plane(&self) -> Size {
        Size {
            width: self.columns.side * self.together,
            height: self.rows.side,
        }
    }

    /// Which sample of its row in the image is the one stored at `column` of a row
    /// of the plane `plane`.
    fn column(&self, column: u32, plane: u32) -> usize {
        let pixel = self.columns.place(column / self.together);
        // Below the samples in a row of the image, which a `u32` counts.
        (pixel * self.per_pixel + column % self.together + plane) as usize
    }

    /// Whether the samples that lie side by side in a file do so in the image.
    fn keeps_rows_whole(&self) -> bool {
        self.columns.factor == 1 && self.together == self.per_pixel
    }
}

/// A strip or tile as it lies in its plane, in samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Part {
    /// The number of its plane, 0 where all colors share one.
    pub(super) plane: u32,
    /// Its first column and its first row.
    pub(super) left: u32,
    pub(super) top: u32,
    /// How many samples it stores across and down, those past the image included.
    pub(super) size: Size,
}

impl Part {
    /// What the strip or tile of number `at` covers, of those that cover planes of
    /// `plane` samples in rows from the top, plane after plane. Each has `piece`
    /// samples, but for the last strips of a plane, which hold the rows left. There
    /// must be a piece of that number, and `piece` must not be empty.
    ///
    /// The numbers are `u64`, since the 64-bit form of TIFF can list more tiles than
    /// a `u32` counts.
    pub(super) fn of_piece(plane: Size, piece: Size, tiled: bool, at: u64) -> Self {
        let across = u64::from(plane.width.div_ceil(piece.width));
        let of_a_plane = across * u64::from(plane.height.div_ceil(piece.height));
        let (number, at) = (at / of_a_plane, at % of_a_plane);
        // Each is a place inside the plane, or the number of a plane, of which there
        // are at most as many as a pixel has samples.
        let top = (at / across) as u32 * piece.height;
        let height = if tiled {
            piece.height
        } else {
            piece.height.min(plane.height - top)
        };
        Self {
            plane: number as u32,
            left: (at % across) as u32 * piece.width,
            top,
            size: Size { height, ..piece },
        }
    }
}

/// The part of the image that a strip or tile fills, which takes its samples in the
/// order the file stores them.
#[derive(Debug)]
pub(super) struct Places<'a> {
    /// The samples of the whole image, in rows.
    image: &'a mut [u16],
    arrangement: Arrangement,
    part: Part,
    /// The columns and rows of the part that the image has.
    seen: Size,
    /// The first column and the first row, in the part, of the block of the next
    /// sample.
    block_left: u32,
    block_top: u32,
    /// The column and the row of the next sample in its block.
    column: u32,
    row: u32,
    /// How many samples of the image are not in their places yet.
    missing: u64,
}

impl<'a> Places<'a> {
    /// The places in `image` of the samples of `part`, which starts inside its
    /// plane. The sides of the blocks of `arrangement` divide those of the part.
    pub(super) fn new(image: &'a mut [u16], arrangement: Arrangement, part: Part) -> Self {
        let plane = arrangement.plane();
        let seen = Size {
            width: part.size.width.min(plane.width - part.left),
            height: part.size.height.min(plane.height - part.top),
        };
        Self {
            image,
            arrangement,
            part,
            seen,
            block_left: 0,
            block_top: 0,
            column: 0,
            row: 0,
            missing: seen.area(),
        }
    }

    /// Whether every sample of the image was put in its place, so that only
    /// ones past the image are left.
    pub(super) fn are_filled(&self) -> bool {
        self.missing == 0
    }

    /// How many samples of the image are not in their places yet.
    pub(super) fn missing(&self) -> u64 {
        self.missing
    }

    /// Puts `samples`, the part's next ones, in their places, as `value` gives
    /// each from its number in `samples` and its value there. It is not called
    /// for a sample past the image.
    pub(super) fn put(&mut self, samples: &[u16], mut value: impl FnMut(usize, u16) -> u16) {
        let block = self.arrangement.block;
        let mut taken = 0;
        while taken < samples.len() && !self.are_filled() {
            // What is left of a row of the block, or of the samples.
            let run = ((block.width - self.column) as usize).min(samples.len() - taken);
            self.put_run(taken, &samples[taken..taken + run], &mut value);
            taken += run;
            // No longer than the row of the block.
            self.column += run as u32;
            if self.column == block.width {
                self.column = 0;
                self.row += 1;
            }
            if self.row == block.height {
                self.row = 0;
                self.block_left += block.width;
            }
            if self.block_left == self.part.size.width {
                self.block_left = 0;
                self.block_top += block.height;
            }
        }
    }

    /// [`put`](Self::put) of `run`, samples of one row of a block, whose first has
    /// the number `first`.
    fn put_run(&mut self, first: usize, run: &[u16], value: &mut impl FnMut(usize, u16) -> u16) {
        let column = self.block_left + self.column;
        let row = self.block_top + self.row;
        if column >= self.seen.width || row >= self.seen.height {
            return;
        }
        let run = &run[..run.len().min((self.seen.width - column) as usize)];
        let arrangement = self.arrangement;
        // Both are inside the plane, so the sums fit.
        let column = self.part.left + column;
        let row = arrangement.rows.place(self.part.top + row) as usize;
        let width = arrangement.image().width as usize;
        let places = &mut self.image[row * width..][..width];
        let samples = (first..).zip(run);
        if arrangement.keeps_rows_whole() {
            for ((at, &sample), place) in samples.zip(&mut places[column as usize..]) {
                *place = value(at, sample);
            }
        } else {
            for ((at, &sample), column) in samples.zip(column..) {
                places[arrangement.column(column, self.part.plane)] = value(at, sample);
            }
        }
        self.missing -= run.len() as u64;
    }
}

#[cfg(test)]
mod tests;
