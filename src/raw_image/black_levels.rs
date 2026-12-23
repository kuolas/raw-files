// SPDX-License-Identifier: GPL-3.0-or-later

//! The black level at each place of a mosaic.

use std::fmt;

use super::tile::Tile;
use crate::{Size, ValueError};

/// The black level of a mosaic: the value a sample has where no light fell
/// on the sensor.
///
/// Development subtracts it from every sample, or shadows come out gray and
/// their colors shift. A sensor may read out each color with a level of its
/// own. So the levels are a tile that repeats over the whole grid, as a
/// [`CfaPattern`](crate::CfaPattern)'s colors do. Its top-left level is that
/// of the grid's top-left sample.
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
/// their tiles are: one level for the whole grid and the same level four
/// times in a tile of 2 × 2 are not, though they give the same levels.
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
            Ok(Self { tile })
        } else {
            Err(ValueError::BlackLevelOutOfRange)
        }
    }

    /// The number of columns and rows of the tile, such as 2 × 2.
    #[must_use]
    pub fn size(&self) -> Size {
        self.tile.size()
    }

    /// The levels of the tile, in rows from the top.
    #[must_use]
    pub fn levels(&self) -> &[f32] {
        self.tile.values()
    }

    /// The level of the sample at column `x` and row `y`, counted from the
    /// grid's top-left sample. Every place has one, however far.
    #[must_use]
    pub fn level_at(&self, x: u32, y: u32) -> f32 {
        self.tile.at(x, y)
    }
}

impl fmt::Debug for BlackLevels {
    /// Writes the tile's size and its own levels.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlackLevels")
            .field("size", &self.size())
            .field("levels", &self.levels())
            .finish()
    }
}

#[cfg(test)]
mod tests;
