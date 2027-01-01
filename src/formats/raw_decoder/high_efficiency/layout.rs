// SPDX-License-Identifier: GPL-3.0-or-later

//! What the size of the image decides about a High Efficiency stream
//! (`docs/formats/nef/high-efficiency.md`, section 5).

use crate::error::Result;
use crate::formats::raw_decoder::unsupported;
use crate::geometry::Size;

/// How many bands a precinct has: eight of each of three components, and the one
/// of component 2, which has no wavelet.
pub(super) const BANDS: usize = 25;

/// How many precincts a slice has. The last slice can have fewer.
pub(super) const PRECINCTS_A_SLICE: u32 = 16;

/// How many rows of the image a precinct is.
pub(super) const ROWS_A_PRECINCT: u32 = 4;

/// What each side of every measured size is a multiple of.
const SIDE_STEP: u32 = 8;

/// The smallest width where every band holds a coefficient.
const SMALLEST_WIDTH: u32 = 40;

/// The sizes of the parts of a stream.
#[derive(Debug)]
pub(super) struct StreamLayout {
    /// How many coefficients a line of a component has, in all the bands of its
    /// packet together. It is half the width of the image.
    pub(super) line: usize,
    /// How many coefficients a line of each band has.
    pub(super) widths: [u32; BANDS],
    /// How many precincts the stream has.
    pub(super) precincts: u32,
}

impl StreamLayout {
    /// The layout of the stream of an image of `size`.
    ///
    /// # Errors
    ///
    /// `Unsupported` when a side is no multiple of 8, or the width is under 40.
    /// Every measured size is another, so no file says how such an image is
    /// stored.
    pub(super) fn new(size: Size) -> Result<Self> {
        if !size.width.is_multiple_of(SIDE_STEP) || !size.height.is_multiple_of(SIDE_STEP) {
            return Err(unsupported(
                "compressed as High Efficiency, of a width or a height that is no multiple of 8",
            ));
        }
        if size.width < SMALLEST_WIDTH {
            return Err(unsupported(
                "compressed as High Efficiency, of a width under 40",
            ));
        }
        // A component is half as wide as the image.
        let line = size.width / 2;
        let low = |level: u32| line.div_ceil(1 << level);
        let high = |level: u32| line.div_ceil(1 << (level - 1)) / 2;
        // In the order of the bands' numbers: first the line 0 of every component,
        // then the line 1 of those with a wavelet.
        let mut widths = [line; BANDS];
        let first_line = [low(5), high(5), high(4), high(3), high(2), high(1)];
        for start in [0, 6, 13] {
            widths[start..start + 6].copy_from_slice(&first_line);
        }
        for start in [19, 21, 23] {
            widths[start..start + 2].copy_from_slice(&[low(1), high(1)]);
        }
        Ok(Self {
            line: line as usize,
            widths,
            precincts: size.height / ROWS_A_PRECINCT,
        })
    }

    /// How many precincts each slice has, in the order of the slices.
    pub(super) fn slices(&self) -> impl Iterator<Item = u32> {
        let precincts = self.precincts;
        (0..precincts)
            .step_by(PRECINCTS_A_SLICE as usize)
            .map(move |first| (precincts - first).min(PRECINCTS_A_SLICE))
    }
}

#[cfg(test)]
mod tests;
