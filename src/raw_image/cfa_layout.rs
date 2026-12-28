// SPDX-License-Identifier: GPL-3.0-or-later

//! How the places of a mosaic lie on the sensor.

use std::fmt;

/// How the places of a [`Mosaic`](crate::Mosaic) lie on the sensor: in a
/// rectangular grid, or in a staggered one, where every second row or column
/// is shifted by half a place.
///
/// A mosaic's samples are stored in rows and columns either way. A demosaic
/// algorithm for a rectangular grid gives a distorted picture of a staggered
/// one, so a program asks [`Mosaic::layout`](crate::Mosaic::layout) first.
///
/// The layouts are those of the DNG specification's CFALayout, by its names.
/// Columns and rows count from the grid's top-left sample, as every coordinate
/// of a mosaic does. The specification numbers them from one, so its even
/// columns are the second, the fourth and so on: those whose `x` is odd.
///
/// `CfaLayout` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which [`Display`](fmt::Display) writes too, are
/// "Rectangular" and "Staggered A" to "Staggered H".
///
/// The `Default` is [`Rectangular`](Self::Rectangular), as in the
/// specification.
///
/// # Examples
///
/// ```
/// use raw_files::CfaLayout;
///
/// assert_eq!(CfaLayout::default(), CfaLayout::Rectangular);
/// assert_eq!(CfaLayout::StaggeredA.name(), "Staggered A");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CfaLayout {
    /// A rectangular grid, or a square one.
    #[default]
    Rectangular,
    /// Even columns are shifted down by half a row.
    StaggeredA,
    /// Even columns are shifted up by half a row.
    StaggeredB,
    /// Even rows are shifted right by half a column.
    StaggeredC,
    /// Even rows are shifted left by half a column.
    StaggeredD,
    /// Even rows are shifted up by half a row, and even columns left by half
    /// a column.
    StaggeredE,
    /// Even rows are shifted up by half a row, and even columns right by half
    /// a column.
    StaggeredF,
    /// Even rows are shifted down by half a row, and even columns left by
    /// half a column.
    StaggeredG,
    /// Even rows are shifted down by half a row, and even columns right by
    /// half a column.
    StaggeredH,
}

impl CfaLayout {
    /// The layout's name in English, such as "Rectangular".
    /// [`Display`](fmt::Display) writes the same.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Rectangular => "Rectangular",
            Self::StaggeredA => "Staggered A",
            Self::StaggeredB => "Staggered B",
            Self::StaggeredC => "Staggered C",
            Self::StaggeredD => "Staggered D",
            Self::StaggeredE => "Staggered E",
            Self::StaggeredF => "Staggered F",
            Self::StaggeredG => "Staggered G",
            Self::StaggeredH => "Staggered H",
        }
    }
}

impl fmt::Display for CfaLayout {
    /// Writes [`name`](CfaLayout::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
