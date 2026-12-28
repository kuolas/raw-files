// SPDX-License-Identifier: GPL-3.0-or-later

//! The raw image: the samples a file stores as its raw data, decoded and
//! not developed, with what the file says about them (ADR026).
//!
//! Each file of this folder holds one value of it, checked when it is
//! built, so that a program can build one without a file.

use crate::{
    CfaColor, LinearRaw, Monochrome, Mosaic, RawDamage, Rectangle, Size, ValueError,
    WhiteBalanceGains, YCbCr,
};

pub(crate) mod balanced_mosaic;
pub(crate) mod black_levels;
pub(crate) mod cfa_layout;
pub(crate) mod cfa_pattern;
pub(crate) mod gain_map;
pub(crate) mod linear_raw;
pub(crate) mod monochrome;
pub(crate) mod mosaic;
pub(crate) mod opcode_list;
pub(crate) mod opcode_parameters;
pub(crate) mod plane;
pub(crate) mod raw_damage;
pub(crate) mod samples;
mod tile;
pub(crate) mod white_balance_gains;
pub(crate) mod ycbcr;

/// The raw data of a file, decoded and not developed: the samples as the
/// file stores them, with what it says about them.
///
/// It is of one of four kinds, each a type of its own:
///
/// - a [`Mosaic`], what most cameras record: one sample a place, behind a
///   color filter array. A program demosaics and develops it;
/// - a [`LinearRaw`] image, with every color at each pixel. A program develops
///   it, and need not demosaic it;
/// - a [`Monochrome`] image, one sample a pixel from a sensor with no color
///   filter;
/// - a [`YCbCr`] image, a medium or small raw that the camera already
///   demosaiced, with its white balanced.
///
/// Only a DNG file gives a `LinearRaw` or a `Monochrome`: they are what its
/// specification calls linear raw. A DNG can also ask a reader for further steps
/// of processing, such as evening out shading. raw-files does none of them, and
/// the `opcode_list` of each kind but `YCbCr` gives them
/// ([`Mosaic::opcode_list`]).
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
    /// Every color at each pixel, linear.
    LinearRaw(LinearRaw),
    /// One sample a pixel, with no color filter.
    Monochrome(Monochrome),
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
            Self::LinearRaw(image) => image.size(),
            Self::Monochrome(image) => image.size(),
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
            Self::LinearRaw(image) => image.default_crop(),
            Self::Monochrome(image) => image.default_crop(),
        }
    }

    /// The damage that decoding met, or `None` when it met none.
    /// [`RawDamage`] says what damage cannot be told.
    #[must_use]
    pub fn damage(&self) -> Option<&RawDamage> {
        match self {
            Self::Mosaic(mosaic) => mosaic.damage(),
            Self::YCbCr(image) => image.damage(),
            Self::LinearRaw(image) => image.damage(),
            Self::Monochrome(image) => image.damage(),
        }
    }
}

impl From<Mosaic> for RawImage {
    /// The mosaic as a raw image, its [`Mosaic`](RawImage::Mosaic) variant.
    fn from(mosaic: Mosaic) -> Self {
        Self::Mosaic(mosaic)
    }
}

impl From<LinearRaw> for RawImage {
    /// The image as a raw image, its [`LinearRaw`](RawImage::LinearRaw)
    /// variant.
    fn from(image: LinearRaw) -> Self {
        Self::LinearRaw(image)
    }
}

impl From<Monochrome> for RawImage {
    /// The image as a raw image, its [`Monochrome`](RawImage::Monochrome)
    /// variant.
    fn from(image: Monochrome) -> Self {
        Self::Monochrome(image)
    }
}

impl From<YCbCr> for RawImage {
    /// The image as a raw image, its [`YCbCr`](RawImage::YCbCr) variant.
    fn from(image: YCbCr) -> Self {
        Self::YCbCr(image)
    }
}

/// Checks that a grid of `size` has a place.
///
/// # Errors
///
/// [`ZeroGridSide`](ValueError::ZeroGridSide).
fn check_sides(size: Size) -> Result<(), ValueError> {
    if size.width == 0 || size.height == 0 {
        return Err(ValueError::ZeroGridSide);
    }
    Ok(())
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

/// Checks that `level` can be a white level: a finite number above zero.
///
/// # Errors
///
/// [`WhiteLevelOutOfRange`](ValueError::WhiteLevelOutOfRange).
fn check_white_level(level: f32) -> Result<(), ValueError> {
    // A NaN is not above zero, so the test refuses it too.
    if level > 0.0 && level.is_finite() {
        Ok(())
    } else {
        Err(ValueError::WhiteLevelOutOfRange)
    }
}

/// Checks that `gains` has one for each of `colors`.
///
/// # Errors
///
/// [`NoGainForColor`](ValueError::NoGainForColor).
fn check_gains(gains: &WhiteBalanceGains, colors: &[CfaColor]) -> Result<(), ValueError> {
    if colors.iter().any(|&color| gains.gain(color).is_none()) {
        return Err(ValueError::NoGainForColor);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
