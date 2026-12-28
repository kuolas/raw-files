// SPDX-License-Identifier: GPL-3.0-or-later

//! A raw image the camera already demosaiced: luma and reduced chroma.

use std::fmt;

use super::check_rectangle;
use crate::{Plane, RawDamage, Rectangle, Size, ValueError};

/// How much smaller the chroma planes of a [`YCbCr`] image are than its
/// luma plane.
///
/// The eye sees detail in brightness better than in color, so a camera may
/// store fewer color samples than brightness ones.
///
/// `ChromaSubsampling` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant is
/// added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which [`Display`](fmt::Display) writes too, are the
/// usual notation, "4:2:2" and "4:2:0".
///
/// There is no `Default`: neither is the usual one.
///
/// # Examples
///
/// ```
/// use raw_files::ChromaSubsampling;
///
/// assert_eq!(ChromaSubsampling::HalfWidth.name(), "4:2:2");
/// assert_eq!(ChromaSubsampling::HalfWidthAndHeight.to_string(), "4:2:0");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ChromaSubsampling {
    /// Each chroma plane has half the luma's columns and all its rows, one
    /// chroma sample for two places side by side: 4:2:2.
    #[doc(alias = "4:2:2")]
    HalfWidth,
    /// Each chroma plane has half the luma's columns and half its rows, one
    /// chroma sample for a square of four places: 4:2:0.
    #[doc(alias = "4:2:0")]
    HalfWidthAndHeight,
}

impl ChromaSubsampling {
    /// The usual notation, "4:2:2" or "4:2:0". [`Display`](fmt::Display)
    /// writes the same.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::HalfWidth => "4:2:2",
            Self::HalfWidthAndHeight => "4:2:0",
        }
    }

    /// Whether a chroma plane of `chroma` goes with a luma plane of `luma`:
    /// each side that is reduced is exactly half. A luma side that is odd
    /// has no half.
    fn fits(self, luma: Size, chroma: Size) -> bool {
        // Compared in `u64`, where twice a `u32` always fits.
        let is_half = |chroma: u32, luma: u32| u64::from(chroma) * 2 == u64::from(luma);
        is_half(chroma.width, luma.width)
            && match self {
                Self::HalfWidth => chroma.height == luma.height,
                Self::HalfWidthAndHeight => is_half(chroma.height, luma.height),
            }
    }
}

impl fmt::Display for ChromaSubsampling {
    /// Writes [`name`](ChromaSubsampling::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A raw image that the camera already demosaiced: a plane of luma, the
/// brightness of each place, and two smaller planes of chroma, its color.
///
/// Some cameras write one for a raw smaller than the sensor. It is not a
/// mosaic: every place has its color, the white balance is applied, and the
/// numbers are not linear. So, unlike a [`Mosaic`](crate::Mosaic), it has no
/// pattern, no levels and no gains. The planes hold what the file stores.
/// No chroma sample is filled in, and nothing is converted to RGB.
///
/// Chroma goes both ways from none, so a place without color has a number near
/// the middle of the range, and not zero. [`chroma_zero`](Self::chroma_zero)
/// gives it, where the file records it. No level of the luma is given: the
/// one tag of Sony's files that records any contradicts their samples.
///
/// The three planes, their subsampling and their depth are given to
/// [`new`](Self::new), which checks them against each other. The crop, the
/// chroma's zero and the damage are optional, and set by a `set_…` method
/// each, which changes the image in place. A refused value leaves it as it
/// was.
///
/// There is no `Default`: an image of no size is none. There is no `Eq` and
/// no `Hash`, since the chroma's zero is a floating-point number.
/// [`Debug`](fmt::Debug) prints no sample.
///
/// # Examples
///
/// Two rows of four places, whose chroma is half as wide, and the three
/// numbers of one place:
///
/// ```
/// use raw_files::{ChromaSubsampling, Plane, Samples, Size, YCbCr};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let luma = Plane::new(
///     Size { width: 4, height: 2 },
///     Samples::U16(vec![100, 110, 120, 130, 200, 210, 220, 230]),
/// )?;
/// let half = Size { width: 2, height: 2 };
/// let blue = Plane::new(half, Samples::U16(vec![2048, 2050, 2052, 2054]))?;
/// let red = Plane::new(half, Samples::U16(vec![2047, 2045, 2043, 2041]))?;
/// let image = YCbCr::new(luma, blue, red, ChromaSubsampling::HalfWidth, 12)?;
///
/// // The place at column 3 of row 1 takes the chroma of column 1.
/// let at = |plane: &Plane, x: usize, y: usize| {
///     let width = usize::try_from(plane.size().width).ok()?;
///     plane.samples().as_u16()?.get(y * width + x).copied()
/// };
/// assert_eq!(at(image.luma(), 3, 1), Some(230));
/// assert_eq!(at(image.chroma_blue(), 3 / 2, 1), Some(2054));
/// assert_eq!(at(image.chroma_red(), 3 / 2, 1), Some(2041));
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct YCbCr {
    luma: Plane,
    chroma_blue: Plane,
    chroma_red: Plane,
    subsampling: ChromaSubsampling,
    bit_depth: u32,
    default_crop: Option<Rectangle>,
    chroma_zero: Option<f32>,
    damage: Option<RawDamage>,
}

impl YCbCr {
    /// The image of the plane `luma`, with the chroma planes `chroma_blue`
    /// and `chroma_red`, reduced by `subsampling`. Every sample of the three
    /// is below 2 to the power of `bit_depth`.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ChromaSizeMismatch`]: a chroma plane does not have
    ///   the size that `subsampling` gives it from the luma's. A luma side
    ///   that is halved must be even.
    /// - [`ValueError::BitDepthOutOfRange`]: `bit_depth` is not 1 to 16.
    /// - [`ValueError::SampleAboveBitDepth`]: a sample of a plane does not
    ///   fit in `bit_depth` bits.
    pub fn new(
        luma: Plane,
        chroma_blue: Plane,
        chroma_red: Plane,
        subsampling: ChromaSubsampling,
        bit_depth: u32,
    ) -> Result<Self, ValueError> {
        for chroma in [&chroma_blue, &chroma_red] {
            if !subsampling.fits(luma.size(), chroma.size()) {
                return Err(ValueError::ChromaSizeMismatch);
            }
        }
        for plane in [&luma, &chroma_blue, &chroma_red] {
            plane.samples().check_bit_depth(bit_depth)?;
        }
        Ok(Self {
            luma,
            chroma_blue,
            chroma_red,
            subsampling,
            bit_depth,
            default_crop: None,
            chroma_zero: None,
            damage: None,
        })
    }

    /// The number of columns and rows of the image, its border included:
    /// the size of the [`luma`](Self::luma) plane, as
    /// [`Metadata::raw_size`](crate::Metadata::raw_size) gives it.
    #[must_use]
    pub fn size(&self) -> Size {
        self.luma.size()
    }

    /// How many bits hold any sample of the three planes: every one is below
    /// 2 to this power. It is 1 to 16.
    ///
    /// Of an image read from a file, it is the smallest depth that holds
    /// every value the file's layout can give. Sony's medium and small raws are
    /// the exception. Their layout has room for 16 bits, and the cameras' samples
    /// take 15. A sample above that is damage. [`new`](Self::new) accepts any
    /// depth that holds the samples.
    #[must_use]
    pub fn bit_depth(&self) -> u32 {
        self.bit_depth
    }

    /// How much smaller the chroma planes are than the luma plane.
    #[must_use]
    pub fn subsampling(&self) -> ChromaSubsampling {
        self.subsampling
    }

    /// The luma, the brightness of each place, known as Y.
    #[must_use]
    pub fn luma(&self) -> &Plane {
        &self.luma
    }

    /// The first chroma plane, how blue each place is for its brightness,
    /// known as Cb. A place without color has [`chroma_zero`](Self::chroma_zero),
    /// not 0.
    #[doc(alias = "Cb")]
    #[must_use]
    pub fn chroma_blue(&self) -> &Plane {
        &self.chroma_blue
    }

    /// The second chroma plane, how red each place is for its brightness,
    /// known as Cr. A place without color has [`chroma_zero`](Self::chroma_zero),
    /// not 0.
    #[doc(alias = "Cr")]
    #[must_use]
    pub fn chroma_red(&self) -> &Plane {
        &self.chroma_red
    }

    /// The three planes, taken out without a copy: the luma, then the blue
    /// chroma, then the red. What else the image holds is dropped, so read
    /// it first.
    #[must_use]
    pub fn into_planes(self) -> [Plane; 3] {
        [self.luma, self.chroma_blue, self.chroma_red]
    }

    /// Where the picture lies in the luma's grid, without the border, before
    /// any [`Orientation`](crate::Orientation) is applied. `None` when the
    /// file records no such rectangle.
    #[must_use]
    pub fn default_crop(&self) -> Option<Rectangle> {
        self.default_crop
    }

    /// The number that a sample of either chroma plane has at a place without
    /// color. A sample above it adds blue or red, and one below takes it
    /// away.
    ///
    /// Sony's files record it as 16384, in ReferenceBlackWhite. `None` when the
    /// file records none, as Nikon's small raws do not. A gray place of the one
    /// such file measured has a number near 2048, the middle of its 12 bits.
    ///
    /// # Examples
    ///
    /// How far a sample is from no color, once the zero is known:
    ///
    /// ```
    /// # use raw_files::{ChromaSubsampling, Plane, Samples, Size, ValueError, YCbCr};
    /// # fn main() -> Result<(), ValueError> {
    /// # let plane = |width, samples| {
    /// #     Plane::new(Size { width, height: 1 }, Samples::U16(samples))
    /// # };
    /// # let (luma, blue, red) = (
    /// #     plane(2, vec![3000, 3010])?,
    /// #     plane(1, vec![16400])?,
    /// #     plane(1, vec![16380])?,
    /// # );
    /// let mut image = YCbCr::new(luma, blue, red, ChromaSubsampling::HalfWidth, 15)?;
    /// image.set_chroma_zero(16384.0)?;
    ///
    /// let blue = image.chroma_blue().samples().as_u16();
    /// let first = blue.and_then(|samples| samples.first());
    /// let blue = first.zip(image.chroma_zero()).map(|(&sample, zero)| f32::from(sample) - zero);
    /// assert_eq!(blue, Some(16.0));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn chroma_zero(&self) -> Option<f32> {
        self.chroma_zero
    }

    /// The damage that decoding the three planes met, or `None` when it met
    /// none. [`RawDamage`] says what damage cannot be told.
    #[must_use]
    pub fn damage(&self) -> Option<&RawDamage> {
        self.damage.as_ref()
    }

    /// Sets where the picture lies in the luma's grid.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ZeroRectangleSide`]: a side of `crop` is zero.
    /// - [`ValueError::RectangleOffGrid`]: `crop` does not lie inside the luma's
    ///   grid.
    pub fn set_default_crop(&mut self, crop: Rectangle) -> Result<(), ValueError> {
        check_rectangle(crop, self.size())?;
        self.default_crop = Some(crop);
        Ok(())
    }

    /// Sets the number that a chroma sample has at a place without color.
    ///
    /// # Errors
    ///
    /// [`ValueError::ChromaZeroOutOfRange`]: `zero` is below zero, infinite or
    /// not a number.
    pub fn set_chroma_zero(&mut self, zero: f32) -> Result<(), ValueError> {
        if !zero.is_finite() || zero < 0.0 {
            return Err(ValueError::ChromaZeroOutOfRange);
        }
        self.chroma_zero = Some(zero);
        Ok(())
    }

    /// Sets the damage that decoding met.
    ///
    /// # Errors
    ///
    /// [`ValueError::DamagedSamplesOutOfRange`]: `damage` counts more
    /// samples, of both kinds together, than the three planes hold.
    pub fn set_damage(&mut self, damage: RawDamage) -> Result<(), ValueError> {
        // The planes are in memory, so their counts cannot overflow a sum.
        let planes = [&self.luma, &self.chroma_blue, &self.chroma_red];
        damage.check_samples(planes.iter().map(|plane| plane.size().area()).sum())?;
        self.damage = Some(damage);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
