// SPDX-License-Identifier: GPL-3.0-or-later

//! The black level at each place of a raw image.

use std::fmt;

use super::tile::{MAX_SIDE, Tile};
use crate::{Rectangle, Size, ValueError};

/// The black level of a raw image: the value a sample has where no light fell
/// on the sensor.
///
/// Development subtracts it from every sample, or shadows come out gray and
/// their colors shift. A sensor may read out each color with a level of its
/// own. So the levels are a tile that repeats over the whole grid, as a
/// [`CfaPattern`](crate::CfaPattern)'s colors do. Its top-left level is that
/// of the grid's top-left sample.
///
/// The level can also differ by column and by row. A DNG file records the
/// differences as BlackLevelDeltaH and BlackLevelDeltaV. A program sets them
/// with [`with_column_deltas`](Self::with_column_deltas) and
/// [`with_row_deltas`](Self::with_row_deltas).
/// [`level_at`](Self::level_at) gives the whole level of a place, the
/// differences added. [`levels`](Self::levels) is the tile alone.
///
/// The levels are floating-point numbers. One measured on many samples is a
/// mean, and one recorded for samples of 14 bits falls between whole numbers
/// on samples of 12. So there is no `Eq` and no `Hash`. There is no
/// `Default`: a black level of zero is a real one. It is `Clone` and not
/// `Copy`, as a [`CfaPattern`](crate::CfaPattern) is. Unlike a pattern, it has
/// no `Display` and no order: no letters stand for its numbers, and nothing
/// ranks one tile of levels above another.
///
/// A tile has 1 to 6 columns and 1 to 6 rows. Two values are equal when
/// their tiles and their differences are, as given. One level for the whole
/// grid and the same level four times in a tile of 2 × 2 are not equal,
/// though they give the same levels. Nor is a list of zeros equal to none.
///
/// # Examples
///
/// The levels a file records for the four places of its color filter
/// array:
///
/// ```
/// use raw_files::{BlackLevels, Size};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let tile = Size { width: 2, height: 2 };
/// let black = BlackLevels::new(tile, &[514.0, 511.0, 512.0, 513.0])?;
/// assert_eq!(black.level_at(0, 0), 514.0);
/// assert_eq!(black.level_at(3, 0), 511.0);
///
/// let sample = 700.0;
/// assert_eq!(sample - black.level_at(2, 1), 188.0);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, PartialEq)]
pub struct BlackLevels {
    tile: Tile<f32>,
    /// By column, from the grid's left. Zero past the end.
    column_deltas: Vec<f32>,
    /// By row, from the grid's top. Zero past the end.
    row_deltas: Vec<f32>,
}

impl BlackLevels {
    /// The levels that repeat a tile of `size`, which holds `levels` in rows
    /// from the top, each row from the left. One level for the whole grid
    /// is a tile of 1 × 1.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::TileSideOutOfRange`]: a side of `size` is not 1 to 6.
    /// - [`ValueError::LevelCountMismatch`]: the number of levels is not
    ///   the width of `size` times its height.
    /// - [`ValueError::BlackLevelOutOfRange`]: a level is below zero, or
    ///   infinite or not a number.
    pub fn new(size: Size, levels: &[f32]) -> Result<Self, ValueError> {
        let tile = Tile::new(size, levels, 0.0, ValueError::LevelCountMismatch)?;
        // A NaN is not at or above zero, so the test refuses it too.
        if levels
            .iter()
            .all(|&level| level >= 0.0 && level.is_finite())
        {
            Ok(Self {
                tile,
                column_deltas: Vec::new(),
                row_deltas: Vec::new(),
            })
        } else {
            Err(ValueError::BlackLevelOutOfRange)
        }
    }

    /// The levels with a difference for each column, counted from the grid's
    /// left. It is added to the tile's level at every place of the column, and
    /// can be below zero.
    ///
    /// A column past the end of the list has a difference of zero, so the list
    /// may be shorter than the grid is wide. An empty list is none. The
    /// differences replace those the levels had.
    ///
    /// # Errors
    ///
    /// [`ValueError::BlackLevelDeltaOutOfRange`]: a difference is infinite or
    /// not a number, or the level of some place could be. The largest numbers of
    /// the tile and of both lists are added up for it, and so are the smallest,
    /// whether or not one place has all three.
    ///
    /// # Examples
    ///
    /// A sensor whose second column reads out a little darker:
    ///
    /// ```
    /// use raw_files::{BlackLevels, Size};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// let one = Size { width: 1, height: 1 };
    /// let black = BlackLevels::new(one, &[512.0])?.with_column_deltas(&[0.0, -1.5])?;
    /// assert_eq!(black.level_at(0, 9), 512.0);
    /// assert_eq!(black.level_at(1, 9), 510.5);
    /// assert_eq!(black.level_at(2, 9), 512.0);
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_column_deltas(mut self, deltas: &[f32]) -> Result<Self, ValueError> {
        self.column_deltas = deltas.to_vec();
        self.check_deltas()
    }

    /// The levels with a difference for each row, counted from the grid's top,
    /// by the rules of [`with_column_deltas`](Self::with_column_deltas).
    ///
    /// # Errors
    ///
    /// [`ValueError::BlackLevelDeltaOutOfRange`]: a difference is infinite or
    /// not a number, or the level of some place could be.
    pub fn with_row_deltas(mut self, deltas: &[f32]) -> Result<Self, ValueError> {
        self.row_deltas = deltas.to_vec();
        self.check_deltas()
    }

    /// The levels, when each difference is a finite number and so is the level
    /// of every place.
    fn check_deltas(self) -> Result<Self, ValueError> {
        let (columns, rows) = (&self.column_deltas, &self.row_deltas);
        let finite = columns.iter().chain(rows).all(|delta| delta.is_finite());
        // A sum of `f32`s never falls when one of them rises. So every level
        // lies between these two. The zero is that of a place past a list.
        let furthest = |pick: fn(f32, f32) -> f32| {
            level(
                self.levels().iter().copied().reduce(pick).unwrap_or(0.0),
                columns.iter().copied().fold(0.0, pick),
                rows.iter().copied().fold(0.0, pick),
            )
        };
        if finite && furthest(f32::max).is_finite() && furthest(f32::min).is_finite() {
            Ok(self)
        } else {
            Err(ValueError::BlackLevelDeltaOutOfRange)
        }
    }

    /// The number of columns and rows of the tile, such as 2 × 2.
    #[must_use]
    pub fn size(&self) -> Size {
        self.tile.size()
    }

    /// The levels of the tile, in rows from the top, without the differences
    /// by column and row.
    #[must_use]
    pub fn levels(&self) -> &[f32] {
        self.tile.values()
    }

    /// The difference of each column, counted from the grid's left. Empty
    /// when none was set. A column past the end has a difference of zero.
    #[doc(alias = "BlackLevelDeltaH")]
    #[must_use]
    pub fn column_deltas(&self) -> &[f32] {
        &self.column_deltas
    }

    /// The difference of each row, counted from the grid's top. Empty when
    /// none was set. A row past the end has a difference of zero.
    #[doc(alias = "BlackLevelDeltaV")]
    #[must_use]
    pub fn row_deltas(&self) -> &[f32] {
        &self.row_deltas
    }

    /// The level of the sample at column `x` and row `y`, counted from the
    /// grid's top-left sample: the tile's level there, plus the difference of
    /// its column and that of its row. Every place has one, however far.
    ///
    /// It is a finite number. It can be below zero where a difference is.
    #[must_use]
    pub fn level_at(&self, x: u32, y: u32) -> f32 {
        let delta = |deltas: &[f32], at: u32| deltas.get(at as usize).copied().unwrap_or(0.0);
        level(
            self.tile.at(x, y),
            delta(&self.column_deltas, x),
            delta(&self.row_deltas, y),
        )
    }

    /// The tile's level at column `x` and row `y`, without the differences.
    pub(super) fn tile_level_at(&self, x: u32, y: u32) -> f32 {
        self.tile.at(x, y)
    }

    /// The largest level that a place of `area` has, as
    /// [`level_at`](Self::level_at) gives it. `None` when `area` has no place:
    /// a side of it is zero.
    ///
    /// The scale of development starts from it. The DNG specification scales
    /// the samples by the white level less the largest black one.
    /// [`Mosaic::balanced`](crate::Mosaic::balanced) does so over the whole
    /// grid.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{BlackLevels, Rectangle, Size};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// let tile = Size { width: 2, height: 1 };
    /// let black = BlackLevels::new(tile, &[512.0, 514.0])?.with_row_deltas(&[-1.0, -3.0])?;
    /// let grid = Rectangle::from_size(Size { width: 6, height: 2 });
    /// assert_eq!(black.largest_level_in(grid), Some(513.0));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn largest_level_in(&self, area: Rectangle) -> Option<f32> {
        let Rectangle { top_left, size } = area;
        // Two columns whose numbers leave the same remainder have the same
        // levels of the tile, so only the largest difference of them counts.
        // The same goes for rows. An area of any size then takes a few steps
        // for each place of the lists and of the tile.
        let tile = self.size();
        let columns = largest_deltas(&self.column_deltas, top_left.x, size.width, tile.width);
        let rows = largest_deltas(&self.row_deltas, top_left.y, size.height, tile.height);
        let mut largest = None;
        for (y, &row) in (0..).zip(&rows) {
            for (x, &column) in (0..).zip(&columns) {
                if let (Some(column), Some(row)) = (column, row) {
                    let level = level(self.tile.at(x, y), column, row);
                    largest = Some(largest.map_or(level, |largest: f32| largest.max(level)));
                }
            }
        }
        largest
    }
}

/// The level of a place, from its three parts. Every level is worked out here,
/// since another order of adding could differ by a last bit.
pub(super) fn level(tile: f32, column_delta: f32, row_delta: f32) -> f32 {
    tile + column_delta + row_delta
}

/// The largest difference of the `count` columns or rows from `start` on, for
/// each remainder that their number divided by `side`, the tile's, can leave.
/// `None` for one that no such column or row leaves. `deltas` is counted from
/// the grid's corner, with zeros past its end.
fn largest_deltas(
    deltas: &[f32],
    start: u32,
    count: u32,
    side: u32,
) -> [Option<f32>; MAX_SIDE as usize] {
    let mut largest = [None; MAX_SIDE as usize];
    // In `u64`, since an area may reach past the largest `u32`.
    let (start, side) = (u64::from(start), u64::from(side));
    let end = start + u64::from(count);
    let mut add = |place: u64, delta: f32| {
        let of_remainder = &mut largest[(place % side) as usize];
        *of_remainder = Some(of_remainder.map_or(delta, |largest: f32| largest.max(delta)));
    };
    for (place, &delta) in (0..end).zip(deltas).skip(start as usize) {
        add(place, delta);
    }
    // Past the list, as many places as the tile has say all.
    let past = end.min(start.max(deltas.len() as u64));
    for place in past..end.min(past + side) {
        add(place, 0.0);
    }
    largest
}

impl fmt::Debug for BlackLevels {
    /// Writes the tile's size and its own levels, and how many differences
    /// there are: a list may have one for each of thousands of columns.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlackLevels")
            .field("size", &self.size())
            .field("levels", &self.levels())
            .field("column_deltas", &self.column_deltas.len())
            .field("row_deltas", &self.row_deltas.len())
            .finish()
    }
}

#[cfg(test)]
mod tests;
