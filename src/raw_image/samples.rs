// SPDX-License-Identifier: GPL-3.0-or-later

//! The samples of a raw image, and the one check that they fill a grid.

use std::fmt;

use super::check_sides;
use crate::{Size, ValueError};

/// The samples of a raw image, one number each, in a vector of their kind.
///
/// Samples lie in rows from the top, each row from the left, with no
/// padding between rows. The sample of column `x` and row `y` is at index
/// `y * width + x`. A [`LinearRaw`](crate::LinearRaw) alone has several samples
/// at each place, and says where each lies. They are as decoded, not scaled to
/// 16 bits.
///
/// There is one kind now, unsigned 16-bit numbers. `Samples` is
/// `#[non_exhaustive]`, so that a format that stores floating-point
/// samples can add its own. Match on it with a wildcard arm, or ask for the
/// kind you handle, as [`as_u16`](Self::as_u16) does.
///
/// [`Debug`](fmt::Debug) prints the kind and the number of samples, never
/// the samples: an image holds millions. For the same reason there is no
/// `Display`, and no order between two of them. There is no `Eq` and no
/// `Hash`, since a floating-point kind could have neither. There is no
/// `Default`: an empty one fills no grid, and [`Plane::new`](crate::Plane::new)
/// and [`Mosaic::new`](crate::Mosaic::new) refuse it.
///
/// # Examples
///
/// ```
/// use raw_files::Samples;
///
/// let samples = Samples::U16(vec![512, 1023, 498, 16383]);
/// assert_eq!(samples.len(), 4);
/// assert_eq!(samples.as_u16(), Some(&[512, 1023, 498, 16383][..]));
/// assert_eq!(format!("{samples:?}"), "U16 { len: 4, .. }");
/// ```
///
/// Taking the vector out copies nothing:
///
/// ```
/// use raw_files::Samples;
///
/// let samples = Samples::U16(vec![512, 1023]);
/// if let Samples::U16(numbers) = samples {
///     assert_eq!(numbers, [512, 1023]);
/// }
/// ```
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub enum Samples {
    /// Unsigned 16-bit numbers, whatever the depth they were stored at.
    U16(Vec<u16>),
}

impl Samples {
    /// How many samples there are.
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::U16(samples) => samples.len(),
        }
    }

    /// Whether there is no sample.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The samples as unsigned 16-bit numbers, or `None` when they are of
    /// another kind. No kind is converted into another.
    #[must_use]
    pub fn as_u16(&self) -> Option<&[u16]> {
        match self {
            Self::U16(samples) => Some(samples),
        }
    }

    /// Checks that the samples fill a grid of `size`, by the two rules
    /// every grid is held to, in this order: neither side is zero, and
    /// there is one sample a place.
    ///
    /// # Errors
    ///
    /// [`ZeroGridSide`](ValueError::ZeroGridSide), then
    /// [`SampleCountMismatch`](ValueError::SampleCountMismatch).
    pub(super) fn check_grid(&self, size: Size) -> Result<(), ValueError> {
        check_sides(size)?;
        self.check_count(size, 1)
    }

    /// Checks that there are `per_pixel` samples for each place of a grid of
    /// `size`.
    ///
    /// # Errors
    ///
    /// [`SampleCountMismatch`](ValueError::SampleCountMismatch).
    pub(super) fn check_count(&self, size: Size, per_pixel: usize) -> Result<(), ValueError> {
        // The area is a `u64`, so that no size can overflow it. Several samples
        // a pixel can, and no image holds so many.
        let needed = size.area().checked_mul(per_pixel as u64);
        if needed != Some(self.len() as u64) {
            return Err(ValueError::SampleCountMismatch);
        }
        Ok(())
    }

    /// Checks that every sample is below 2 to the power of `bit_depth`.
    ///
    /// # Errors
    ///
    /// [`BitDepthOutOfRange`](ValueError::BitDepthOutOfRange), then
    /// [`SampleAboveBitDepth`](ValueError::SampleAboveBitDepth).
    pub(super) fn check_bit_depth(&self, bit_depth: u32) -> Result<(), ValueError> {
        if !(1..=u16::BITS).contains(&bit_depth) {
            return Err(ValueError::BitDepthOutOfRange);
        }
        match self {
            Self::U16(samples) => {
                // A bit set in any sample is set in them all joined by OR,
                // so one test at the end is enough. It is several times
                // faster than one a sample, on millions of samples.
                let bits = samples.iter().fold(0, |bits, sample| bits | sample);
                if u32::from(bits) >> bit_depth != 0 {
                    return Err(ValueError::SampleAboveBitDepth);
                }
            }
        }
        Ok(())
    }
}

impl fmt::Debug for Samples {
    /// Writes the kind and how many samples there are: `U16 { len: 4, .. }`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Self::U16(_) => "U16",
        };
        f.debug_struct(kind)
            .field("len", &self.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
