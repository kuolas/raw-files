// SPDX-License-Identifier: GPL-3.0-or-later

//! One grid of samples with its size.

use crate::{Samples, Size, ValueError};

/// One grid of samples with its size, such as the luma of an image that
/// stores luma and chroma apart.
///
/// A `Plane` always holds one sample for each place of its size:
/// [`new`](Self::new) refuses any other count. [`Samples`] says how they
/// lie.
///
/// There is no `Default`, since a grid of no size holds nothing, and no
/// `Eq` or `Hash`, since [`Samples`] has neither.
///
/// # Examples
///
/// A plane of three columns and two rows, and the sample of its last
/// column in its second row:
///
/// ```
/// use raw_files::{Plane, Samples, Size};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let size = Size { width: 3, height: 2 };
/// let plane = Plane::new(size, Samples::U16(vec![10, 11, 12, 20, 21, 22]))?;
///
/// let (x, y) = (2, 1);
/// let index = usize::try_from(y * plane.size().width + x)?;
/// assert_eq!(plane.samples().as_u16().map(|samples| samples[index]), Some(22));
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Plane {
    size: Size,
    samples: Samples,
}

impl Plane {
    /// The plane of `samples` in a grid of `size`.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ZeroGridSide`]: a side of `size` is zero.
    /// - [`ValueError::SampleCountMismatch`]: the number of samples is not
    ///   the width of `size` times its height.
    pub fn new(size: Size, samples: Samples) -> Result<Self, ValueError> {
        samples.check_grid(size)?;
        Ok(Self { size, samples })
    }

    /// The number of columns and rows.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// The samples, in rows from the top, with no padding.
    #[must_use]
    pub fn samples(&self) -> &Samples {
        &self.samples
    }

    /// The samples, taken out without a copy.
    #[must_use]
    pub fn into_samples(self) -> Samples {
        self.samples
    }
}

#[cfg(test)]
mod tests;
