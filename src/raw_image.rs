// SPDX-License-Identifier: GPL-3.0-or-later

//! The raw image: the samples a file stores as its raw data, decoded and
//! not developed, with what the file says about them (ADR026).
//!
//! Each file of this folder holds one value of it, checked when it is
//! built, so that a program can build one without a file.

use crate::{Mosaic, RawDamage, Rectangle, Size, ValueError, YCbCr};

pub(crate) mod balanced_mosaic;
pub(crate) mod black_levels;
pub(crate) mod cfa_layout;
pub(crate) mod cfa_pattern;
pub(crate) mod mosaic;
pub(crate) mod plane;
pub(crate) mod raw_damage;
pub(crate) mod samples;
mod tile;
pub(crate) mod white_balance_gains;
pub(crate) mod ycbcr;

/// The raw data of a file, decoded and not developed: the samples as the
/// file stores them, with what it says about them.
///
/// It is of one of two kinds, each a type of its own:
///
/// - a [`Mosaic`], what most cameras record: one sample a place, behind a
///   color filter array. A program demosaics and develops it;
/// - a [`YCbCr`] image, a medium or small raw that the camera already
///   demosaiced.
///
/// `RawImage` is `#[non_exhaustive]`, so match on it with a wildcard arm.
/// What a caller needs before it reads a sample is also a method here: the
/// size, the place of the picture and the damage. What says how to read the
/// samples, such as the bit depth, is on each kind. Each kind converts into a
/// `RawImage` with `From`.
///
/// There is no `Default`, since an image of no size is none, and no `Eq` or
/// `Hash`, since a mosaic's levels are floating-point numbers. There is no
/// `Display` and no order: an image has neither one text nor a rank.
/// [`Debug`](std::fmt::Debug) prints no sample.
///
/// # Examples
///
/// A program that handles a mosaic, and says so of any other kind:
///
/// ```
/// use raw_files::{CfaColor, CfaPattern, Mosaic, RawImage, Samples, Size};
///
/// fn describe(image: &RawImage) -> String {
///     match image {
///         RawImage::Mosaic(mosaic) => format!(
///             "{} samples behind {}, {} bits",
///             mosaic.size(),
///             mosaic.pattern(),
///             mosaic.bit_depth(),
///         ),
///         _ => format!("{}, no mosaic", image.size()),
///     }
/// }
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// use CfaColor::{Blue, Green, Red};
///
/// let size = Size { width: 2, height: 2 };
/// let pattern = CfaPattern::new(size, &[Red, Green, Green, Blue])?;
/// let mosaic = Mosaic::new(size, Samples::U16(vec![512; 4]), 14, pattern)?;
/// assert_eq!(
///     describe(&mosaic.into()),
///     "2x2 samples behind RGGB, 14 bits"
/// );
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum RawImage {
    /// One sample a place, behind a color filter array.
    Mosaic(Mosaic),
    /// A plane of luma and two smaller planes of chroma.
    YCbCr(YCbCr),
}

impl RawImage {
    /// The number of columns and rows of the image as stored, its border
    /// included, as [`Metadata::raw_size`](crate::Metadata::raw_size) gives
    /// it. Of a [`YCbCr`] image, it is the size of the luma plane.
    ///
    /// The camera's own word for the size, such as "Large", is
    /// [`CameraSettings::raw_image_size`](crate::CameraSettings::raw_image_size).
    #[must_use]
    pub fn size(&self) -> Size {
        match self {
            Self::Mosaic(mosaic) => mosaic.size(),
            Self::YCbCr(image) => image.size(),
        }
    }

    /// Where the picture lies in the image, without the border, before any
    /// [`Orientation`](crate::Orientation) is applied. `None` when the file
    /// records no such rectangle.
    #[must_use]
    pub fn default_crop(&self) -> Option<Rectangle> {
        match self {
            Self::Mosaic(mosaic) => mosaic.default_crop(),
            Self::YCbCr(image) => image.default_crop(),
        }
    }

    /// The damage that decoding met, or `None` when it met none.
    /// [`RawDamage`] says what damage cannot be told.
    #[must_use]
    pub fn damage(&self) -> Option<&RawDamage> {
        match self {
            Self::Mosaic(mosaic) => mosaic.damage(),
            Self::YCbCr(image) => image.damage(),
        }
    }
}

impl From<Mosaic> for RawImage {
    /// The mosaic as a raw image, its [`Mosaic`](RawImage::Mosaic) variant.
    fn from(mosaic: Mosaic) -> Self {
        Self::Mosaic(mosaic)
    }
}

impl From<YCbCr> for RawImage {
    /// The image as a raw image, its [`YCbCr`](RawImage::YCbCr) variant.
    fn from(image: YCbCr) -> Self {
        Self::YCbCr(image)
    }
}

/// Checks that `rectangle` can be a part of a grid of `grid`: where the
/// picture lies, or where light reached.
///
/// # Errors
///
/// [`ZeroRectangleSide`](ValueError::ZeroRectangleSide), then
/// [`RectangleOffGrid`](ValueError::RectangleOffGrid).
fn check_rectangle(rectangle: Rectangle, grid: Size) -> Result<(), ValueError> {
    if rectangle.size.width == 0 || rectangle.size.height == 0 {
        return Err(ValueError::ZeroRectangleSide);
    }
    if !rectangle.fits_inside(grid) {
        return Err(ValueError::RectangleOffGrid);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
