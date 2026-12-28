// SPDX-License-Identifier: GPL-3.0-or-later

//! The color filter array: which color each sample of a mosaic measured.

use std::fmt;

use super::tile::Tile;
use crate::{Size, ValueError};

/// The color one filter of a color filter array lets through, and so the color
/// a sample measured. It also names the colors of a
/// [`LinearRaw`](crate::LinearRaw)'s pixels.
///
/// `CfaColor` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which [`Display`](fmt::Display) writes too, are
/// "Red", "Green", "Blue", "Cyan", "Magenta" and "Yellow".
///
/// There is no `Default`: no color is the usual one.
///
/// # Examples
///
/// ```
/// use raw_files::CfaColor;
///
/// assert_eq!(CfaColor::Green.name(), "Green");
/// assert_eq!(CfaColor::Cyan.to_string(), "Cyan");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CfaColor {
    /// Red.
    Red,
    /// Green.
    Green,
    /// Blue.
    Blue,
    /// Cyan, on a sensor of complementary colors.
    Cyan,
    /// Magenta, on a sensor of complementary colors.
    Magenta,
    /// Yellow, on a sensor of complementary colors.
    Yellow,
}

impl CfaColor {
    /// Every color, in the order they are declared.
    pub(super) const ALL: [Self; 6] = [
        Self::Red,
        Self::Green,
        Self::Blue,
        Self::Cyan,
        Self::Magenta,
        Self::Yellow,
    ];

    /// The color's name in English, such as "Red".
    /// [`Display`](fmt::Display) writes the same.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Magenta => "Magenta",
            Self::Yellow => "Yellow",
        }
    }

    /// The letter a pattern's text writes for the color: the first of its
    /// name, which no two colors share.
    fn letter(self) -> char {
        match self {
            Self::Red => 'R',
            Self::Green => 'G',
            Self::Blue => 'B',
            Self::Cyan => 'C',
            Self::Magenta => 'M',
            Self::Yellow => 'Y',
        }
    }
}

impl fmt::Display for CfaColor {
    /// Writes [`name`](CfaColor::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The pattern of a color filter array: which color each sample of a mosaic
/// measured.
///
/// Most sensors measure one color at each place, through a filter over it.
/// A demosaic algorithm needs to know which, to work out the others. The
/// colors repeat over the whole grid as a tile, whose top-left color is the
/// grid's top-left one. [`color_at`](Self::color_at) gives the color of any
/// place, so a caller need not repeat the tile itself.
///
/// A tile has 1 to 6 columns and 1 to 6 rows. Two patterns are equal when
/// their tiles are: a tile of 2 × 2 and one of 4 × 4 that repeats it are
/// not, though they give the same colors.
///
/// Patterns order by their tile's size, then by its colors, so that they
/// can key a map; that order is only a convention. There is no `Default`:
/// a wrong guess would give wrong colors. It is `Clone` and not `Copy`,
/// since the largest tile may grow.
///
/// As text ([`Display`](fmt::Display)), a pattern is the first letter of
/// each color of its tile, in rows from the top: `RGGB`. The text does not
/// give the tile's size.
///
/// # Examples
///
/// The commonest pattern, which has red at the top left:
///
/// ```
/// use raw_files::{CfaColor, CfaPattern, Size};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// use CfaColor::{Blue, Green, Red};
///
/// let tile = Size { width: 2, height: 2 };
/// let pattern = CfaPattern::new(tile, &[Red, Green, Green, Blue])?;
/// assert_eq!(pattern.color_at(0, 0), Red);
/// assert_eq!(pattern.color_at(1, 0), Green);
/// // Every second column and every second row, the tile starts again.
/// assert_eq!(pattern.color_at(4101, 2047), Blue);
/// assert_eq!(pattern.to_string(), "RGGB");
/// # Ok(())
/// # }
/// ```
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CfaPattern {
    tile: Tile<CfaColor>,
}

impl CfaPattern {
    /// The pattern that repeats a tile of `size`, whose colors are `colors`
    /// in rows from the top, each row from the left.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::TileSideOutOfRange`]: a side of `size` is not 1 to 6.
    /// - [`ValueError::ColorCountMismatch`]: the number of colors is not
    ///   the width of `size` times its height.
    pub fn new(size: Size, colors: &[CfaColor]) -> Result<Self, ValueError> {
        let mismatch = ValueError::ColorCountMismatch;
        Ok(Self {
            tile: Tile::new(size, colors, CfaColor::Red, mismatch)?,
        })
    }

    /// The number of columns and rows of the tile, such as 2 × 2.
    #[must_use]
    pub fn size(&self) -> Size {
        self.tile.size()
    }

    /// The colors of the tile, in rows from the top.
    #[must_use]
    pub fn colors(&self) -> &[CfaColor] {
        self.tile.values()
    }

    /// The color of the sample at column `x` and row `y`, counted from the
    /// grid's top-left sample. Every place has one, however far.
    #[must_use]
    pub fn color_at(&self, x: u32, y: u32) -> CfaColor {
        self.tile.at(x, y)
    }
}

impl fmt::Display for CfaPattern {
    /// Writes the first letter of each color of the tile, in rows from the
    /// top: `RGGB`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let letters: String = self.colors().iter().map(|color| color.letter()).collect();
        f.write_str(&letters)
    }
}

impl fmt::Debug for CfaPattern {
    /// Writes the tile's size and its own colors.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CfaPattern")
            .field("size", &self.size())
            .field("colors", &self.colors())
            .finish()
    }
}

#[cfg(test)]
mod tests;
