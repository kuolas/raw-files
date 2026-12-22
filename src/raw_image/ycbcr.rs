// SPDX-License-Identifier: GPL-3.0-or-later

//! A raw image the camera already demosaiced: luma and reduced chroma.

use std::fmt;

use super::check_crop;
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
/// Chroma is stored with an offset, so that it can be below none: a place
/// without color has a number near the middle of the range, and not zero.
/// This type does not give the offset.
///
/// The three planes, their subsampling and their depth are given to
/// [`new`](Self::new), which checks them against each other. The crop and
/// the damage are optional, and set by a `with_…` method each. Those methods
/// take the image by value, so a refused value costs the whole image. A
/// caller that goes on without the value checks it first. There is no
/// `Default`: an image of no size is none. There is no `Eq` and no `Hash`,
/// since [`Samples`](crate::Samples) has neither. [`Debug`](fmt::Debug)
/// prints no sample.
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
    /// every value the file's layout can give. [`new`](Self::new) accepts
    /// any depth that holds the samples.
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
    /// known as Cb. It is stored with an offset, as the type's docs say.
    #[doc(alias = "Cb")]
    #[must_use]
    pub fn chroma_blue(&self) -> &Plane {
        &self.chroma_blue
    }

    /// The second chroma plane, how red each place is for its brightness,
    /// known as Cr. It is stored with an offset, as the type's docs say.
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

    /// What did not decode soundly in the three planes, or `None` when every
    /// sample did.
    #[must_use]
    pub fn damage(&self) -> Option<&RawDamage> {
        self.damage.as_ref()
    }

    /// The image with the picture at `crop`, in the luma's grid.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ZeroCropSide`]: a side of `crop` is zero.
    /// - [`ValueError::CropOffGrid`]: `crop` does not lie inside the luma's
    ///   grid.
    pub fn with_default_crop(mut self, crop: Rectangle) -> Result<Self, ValueError> {
        check_crop(crop, self.size())?;
        self.default_crop = Some(crop);
        Ok(self)
    }

    /// The image with `damage` as what did not decode soundly.
    ///
    /// # Errors
    ///
    /// [`ValueError::DamagedSamplesOutOfRange`]: `damage` counts more
    /// samples, of both kinds together, than the three planes hold.
    pub fn with_damage(mut self, damage: RawDamage) -> Result<Self, ValueError> {
        // The planes are in memory, so their counts cannot overflow a sum.
        let planes = [&self.luma, &self.chroma_blue, &self.chroma_red];
        damage.check_samples(planes.iter().map(|plane| plane.size().area()).sum())?;
        self.damage = Some(damage);
        Ok(self)
    }
}

#[cfg(test)]
mod tests;
