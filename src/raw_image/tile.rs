// SPDX-License-Identifier: GPL-3.0-or-later

//! A tile: a few values that repeat over a whole grid, as the colors of a
//! color filter array and the black levels of its places do.

use crate::{Size, ValueError};

/// The most columns and the most rows a tile has. Every tile measured is
/// 2 × 2, and the widest color filter array in common use is 6 × 6.
pub(super) const MAX_SIDE: u32 = 6;

/// How many places the largest tile has.
const MAX_PLACES: usize = (MAX_SIDE * MAX_SIDE) as usize;

/// The values of a tile, in rows from the top, and its size.
///
/// The places past the tile's own all hold one same value. So two tiles are
/// equal exactly when their sizes and their values are, and the derived
/// order and hash agree with that. The size comes first in the order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct Tile<T> {
    size: Size,
    places: [T; MAX_PLACES],
}

impl<T: Copy> Tile<T> {
    /// The tile of `size` that holds `values`, with `unused` in the places
    /// past its own. `mismatch` is the error when the number of values is
    /// not the tile's.
    ///
    /// # Errors
    ///
    /// [`TileSideOutOfRange`](ValueError::TileSideOutOfRange), then
    /// `mismatch`.
    pub(super) fn new(
        size: Size,
        values: &[T],
        unused: T,
        mismatch: ValueError,
    ) -> Result<Self, ValueError> {
        let sides = 1..=MAX_SIDE;
        if !sides.contains(&size.width) || !sides.contains(&size.height) {
            return Err(ValueError::TileSideOutOfRange);
        }
        if u64::try_from(values.len()) != Ok(size.area()) {
            return Err(mismatch);
        }
        let mut places = [unused; MAX_PLACES];
        for (place, &value) in places.iter_mut().zip(values) {
            *place = value;
        }
        Ok(Self { size, places })
    }

    /// The number of columns and rows, each 1 to [`MAX_SIDE`].
    pub(super) fn size(&self) -> Size {
        self.size
    }

    /// The values, in rows from the top.
    pub(super) fn values(&self) -> &[T] {
        // At most 6 times 6, so it neither overflows nor passes the array.
        &self.places[..(self.size.width * self.size.height) as usize]
    }

    /// The value at column `x` and row `y` of a grid the tile repeats over
    /// from its top-left corner.
    pub(super) fn at(&self, x: u32, y: u32) -> T {
        // Neither side is zero, and both remainders lie inside the tile.
        let Size { width, height } = self.size;
        self.places[(y % height * width + x % width) as usize]
    }
}

#[cfg(test)]
mod tests;
