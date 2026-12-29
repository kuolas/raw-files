// SPDX-License-Identifier: GPL-3.0-or-later

//! A raw image with every color at each pixel, linear and not developed.

use super::opcode_list::OpcodeLists;
use super::{check_gains, check_rectangle, check_sides, check_white_level};
use crate::{
    BlackLevels, CfaColor, OpcodeList, OpcodeStage, RawDamage, Rectangle, Samples, Size,
    ValueError, WhiteBalanceGains,
};

/// The most colors a pixel has: a file that merges four shots of a mosaic has
/// one from each.
const MAX_COLORS: usize = 4;

/// A raw image with every color at each pixel: linear samples, in the
/// camera's own colors, with what a program needs to develop them.
///
/// A DNG file can hold one in place of a [`Mosaic`](crate::Mosaic), as those of
/// some phones do. It needs no demosaic algorithm. The levels and the gains are
/// still to be applied, unlike in a [`YCbCr`](crate::YCbCr) image, whose white
/// is balanced.
///
/// **The samples** of a pixel lie together, in the order of
/// [`colors`](Self::colors), and the pixels in rows from the top with no
/// padding. The sample of color number `n` of the pixel at column `x` and row
/// `y` is at index `(y * width + x) * colors().len() + n`.
///
/// **The grid** is as a mosaic's: it holds every pixel the file stores, those
/// of the border too. [`default_crop`](Self::default_crop) says where the
/// picture lies, and [`active_area`](Self::active_area) which pixels light
/// reached. Every column and row counts from the grid's top-left pixel.
///
/// **The levels** come in pairs, as a mosaic's do: the ones to develop with,
/// on the samples' own scale, and the ones the file records. Each has one
/// value for each sample of a pixel, in the order of `colors`. Two samples of
/// one color can have levels that differ.
///
/// **What is left to do.** A DNG can ask a reader for further steps of
/// processing, which [`opcode_list`](Self::opcode_list) gives. raw-files does
/// none of them.
///
/// Its size, samples, depth and colors are given to [`new`](Self::new), which
/// checks them against each other. The rest is optional, and set by a
/// `set_…` method each, which changes the image in place. A refused value
/// leaves it as it was.
///
/// There is no `Default`: an image of no size is none. There is no `Eq` and
/// no `Hash`, since the levels are floating-point numbers.
/// [`Debug`](std::fmt::Debug) prints no sample.
///
/// # Examples
///
/// Two pixels of red, green and blue, and how bright each color of the second
/// is between black and white. Each color has one scale, from its largest black
/// level to its white level:
///
/// ```
/// use raw_files::{BlackLevels, CfaColor, LinearRaw, Rectangle, Samples, Size};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// use CfaColor::{Blue, Green, Red};
///
/// let size = Size { width: 2, height: 1 };
/// let samples = Samples::U16(vec![64, 64, 64, 2080, 4096, 1072]);
/// let mut image = LinearRaw::new(size, samples, 13, &[Red, Green, Blue])?;
/// let black = BlackLevels::new(Size { width: 1, height: 1 }, &[64.0])?;
/// image.set_black_levels(vec![black; 3])?;
/// image.set_white_levels(&[4096.0; 3])?;
///
/// let (x, y) = (1, 0);
/// let index = (y * size.width + x) as usize;
/// let pixels = image.samples().as_u16().map(|samples| samples.chunks_exact(3));
/// let pixel = pixels.and_then(|mut pixels| pixels.nth(index));
/// if let (Some(pixel), Some(black), Some(white)) =
///     (pixel, image.black_levels(), image.white_levels())
/// {
///     let grid = Rectangle::from_size(size);
///     let brightness = |n: usize| {
///         let largest = black[n].largest_level_in(grid)?;
///         let above_black = f32::from(pixel[n]) - black[n].level_at(x, y);
///         Some(above_black / (white[n] - largest))
///     };
///     assert_eq!([0, 1, 2].map(brightness), [Some(0.5), Some(1.0), Some(0.25)]);
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct LinearRaw {
    size: Size,
    bit_depth: u32,
    samples: Samples,
    colors: Vec<CfaColor>,
    active_area: Option<Rectangle>,
    default_crop: Option<Rectangle>,
    // Each has one value for each of the colors.
    black_levels: Option<Vec<BlackLevels>>,
    recorded_black_levels: Option<Vec<BlackLevels>>,
    white_levels: Option<Vec<f32>>,
    recorded_white_levels: Option<Vec<f32>>,
    white_balance_gains: Option<WhiteBalanceGains>,
    opcode_lists: OpcodeLists,
    damage: Option<RawDamage>,
}

impl LinearRaw {
    /// The image of `samples` in a grid of `size`, with a sample for each of
    /// `colors` at every pixel, each below 2 to the power of `bit_depth`.
    ///
    /// A pixel has 1 to 4 colors, and one can be there twice, as green is where
    /// four shots of a mosaic were merged.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ZeroGridSide`]: a side of `size` is zero.
    /// - [`ValueError::ColorsPerPixelOutOfRange`]: the number of `colors` is not
    ///   1 to 4.
    /// - [`ValueError::SampleCountMismatch`]: the number of samples is not
    ///   the width of `size` times its height times the number of colors.
    /// - [`ValueError::BitDepthOutOfRange`]: `bit_depth` is not 1 to 16.
    /// - [`ValueError::SampleAboveBitDepth`]: a sample does not fit in
    ///   `bit_depth` bits.
    pub fn new(
        size: Size,
        samples: Samples,
        bit_depth: u32,
        colors: &[CfaColor],
    ) -> Result<Self, ValueError> {
        check_sides(size)?;
        if !(1..=MAX_COLORS).contains(&colors.len()) {
            return Err(ValueError::ColorsPerPixelOutOfRange);
        }
        samples.check_count(size, colors.len())?;
        samples.check_bit_depth(bit_depth)?;
        Ok(Self {
            size,
            bit_depth,
            samples,
            colors: colors.to_vec(),
            active_area: None,
            default_crop: None,
            black_levels: None,
            recorded_black_levels: None,
            white_levels: None,
            recorded_white_levels: None,
            white_balance_gains: None,
            opcode_lists: OpcodeLists::default(),
            damage: None,
        })
    }

    /// The number of columns and rows of pixels, the border included.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// How many bits hold any sample: every one is below 2 to this power.
    /// It is 1 to 16.
    #[must_use]
    pub fn bit_depth(&self) -> u32 {
        self.bit_depth
    }

    /// The color of each sample of a pixel, in the order they are stored. Their
    /// number is how many samples a pixel has.
    #[doc(alias = "SamplesPerPixel")]
    #[must_use]
    pub fn colors(&self) -> &[CfaColor] {
        &self.colors
    }

    /// The samples, in rows from the top, with those of a pixel together.
    /// [The type](Self) says where the sample of a color lies.
    #[must_use]
    pub fn samples(&self) -> &Samples {
        &self.samples
    }

    /// The samples, taken out without a copy. What else the image holds is
    /// dropped, so read it first.
    #[must_use]
    pub fn into_samples(self) -> Samples {
        self.samples
    }

    /// The part of the grid that light reached, in the grid's own columns and
    /// rows. The pixels outside it were masked, and are no picture. `None` when
    /// the file records no such rectangle.
    #[must_use]
    pub fn active_area(&self) -> Option<Rectangle> {
        self.active_area
    }

    /// Where the picture lies in the grid, without the border, before any
    /// [`Orientation`](crate::Orientation) is applied. `None` when the file
    /// records no such rectangle.
    ///
    /// It and the [`active_area`](Self::active_area) are set apart, and neither
    /// is checked against the other.
    #[must_use]
    pub fn default_crop(&self) -> Option<Rectangle> {
        self.default_crop
    }

    /// The black level to develop with, on the samples' scale: one
    /// [`BlackLevels`] for each sample of a pixel, in the order of
    /// [`colors`](Self::colors). `None` when it is not known.
    #[must_use]
    pub fn black_levels(&self) -> Option<&[BlackLevels]> {
        self.black_levels.as_deref()
    }

    /// The black level as the file records it, in the file's own units: one
    /// [`BlackLevels`] for each sample of a pixel. `None` when it records none.
    #[must_use]
    pub fn recorded_black_levels(&self) -> Option<&[BlackLevels]> {
        self.recorded_black_levels.as_deref()
    }

    /// The white level to develop with, on the samples' scale: the value from
    /// which a sample may be clipped, too bright to measure. There is one for
    /// each sample of a pixel, in the order of [`colors`](Self::colors). `None`
    /// when it is not known.
    #[must_use]
    pub fn white_levels(&self) -> Option<&[f32]> {
        self.white_levels.as_deref()
    }

    /// The white level as the file records it, in the file's own units: one for
    /// each sample of a pixel. `None` when it records none.
    #[must_use]
    pub fn recorded_white_levels(&self) -> Option<&[f32]> {
        self.recorded_white_levels.as_deref()
    }

    /// The gains that balance the colors as the camera would have, for the
    /// picture as shot. `None` when the file records none.
    ///
    /// They have a gain for every one of the [`colors`](Self::colors).
    #[must_use]
    pub fn white_balance_gains(&self) -> Option<WhiteBalanceGains> {
        self.white_balance_gains
    }

    /// The steps of processing that the file asks a reader to do at `stage`, none
    /// of which raw-files does. Only a DNG records them.
    ///
    /// `None` when the file records no list for it. It is also `None` for a list
    /// that cannot be read:
    ///
    /// - One in a type that is not bytes, or too short to say how many steps it
    ///   has. The file's [`Entries`](crate::Entries) still have its entry.
    /// - One that runs past the end of the file. It has no entry, and nothing names
    ///   it. [`Entries::skipped_entries`](crate::Entries::skipped_entries) says how
    ///   many entries of a directory were lost, this one among them.
    ///
    /// Places and areas in the parameters of an opcode are as the file records
    /// them.
    #[must_use]
    pub fn opcode_list(&self, stage: OpcodeStage) -> Option<&OpcodeList> {
        self.opcode_lists.get(stage)
    }

    /// The damage that decoding met, or `None` when it met none.
    /// [`RawDamage`] says what damage cannot be told. It counts samples, of
    /// which a pixel has several.
    #[must_use]
    pub fn damage(&self) -> Option<&RawDamage> {
        self.damage.as_ref()
    }

    /// Sets the samples and their depth, in place of those the image had. The size
    /// stays, and so does everything else it holds. None of it is checked against
    /// the new samples:
    ///
    /// - the levels, which are to be on the new samples' scale;
    /// - the damage, which stays what decoding met;
    /// - the opcode lists. A program that has done the steps of a stage sets an
    ///   empty list there, since none is left to do.
    ///
    /// So a program can fill in the bad pixels of a file, or do the steps of
    /// [`OpcodeStage::Stored`], and keep what the file says of the image.
    ///
    /// # Errors
    ///
    /// Checked in this order. A refused value leaves the image as it was, and
    /// drops `samples`:
    ///
    /// - [`ValueError::SampleCountMismatch`]: the number of samples is not
    ///   the width of the grid times its height times the number of colors.
    /// - [`ValueError::BitDepthOutOfRange`]: `bit_depth` is not 1 to 16.
    /// - [`ValueError::SampleAboveBitDepth`]: a sample does not fit in
    ///   `bit_depth` bits.
    pub fn set_samples(&mut self, samples: Samples, bit_depth: u32) -> Result<(), ValueError> {
        samples.check_count(self.size, self.colors.len())?;
        samples.check_bit_depth(bit_depth)?;
        self.samples = samples;
        self.bit_depth = bit_depth;
        Ok(())
    }

    /// Sets which part of the grid light reached.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ZeroRectangleSide`]: a side of `area` is zero.
    /// - [`ValueError::RectangleOffGrid`]: `area` does not lie inside the
    ///   grid.
    pub fn set_active_area(&mut self, area: Rectangle) -> Result<(), ValueError> {
        check_rectangle(area, self.size)?;
        self.active_area = Some(area);
        Ok(())
    }

    /// Sets where the picture lies in the grid.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ZeroRectangleSide`]: a side of `crop` is zero.
    /// - [`ValueError::RectangleOffGrid`]: `crop` does not lie inside the
    ///   grid.
    pub fn set_default_crop(&mut self, crop: Rectangle) -> Result<(), ValueError> {
        check_rectangle(crop, self.size)?;
        self.default_crop = Some(crop);
        Ok(())
    }

    /// Sets the black level to develop with, on the samples' scale: one for
    /// each sample of a pixel, in the order of [`colors`](Self::colors).
    ///
    /// # Errors
    ///
    /// [`ValueError::LevelsPerPixelMismatch`]: `levels` does not hold one for
    /// each sample of a pixel.
    pub fn set_black_levels(&mut self, levels: Vec<BlackLevels>) -> Result<(), ValueError> {
        self.check_level_count(levels.len())?;
        self.black_levels = Some(levels);
        Ok(())
    }

    /// Sets the black level the file records, in its units: one for each sample
    /// of a pixel, in the order of [`colors`](Self::colors).
    ///
    /// # Errors
    ///
    /// [`ValueError::LevelsPerPixelMismatch`]: `levels` does not hold one for
    /// each sample of a pixel.
    pub fn set_recorded_black_levels(
        &mut self,
        levels: Vec<BlackLevels>,
    ) -> Result<(), ValueError> {
        self.check_level_count(levels.len())?;
        self.recorded_black_levels = Some(levels);
        Ok(())
    }

    /// Sets the white level to develop with, on the samples' scale: one for
    /// each sample of a pixel, in the order of [`colors`](Self::colors).
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::LevelsPerPixelMismatch`]: `levels` does not hold one
    ///   for each sample of a pixel.
    /// - [`ValueError::WhiteLevelOutOfRange`]: a level is zero, below zero,
    ///   infinite or not a number.
    pub fn set_white_levels(&mut self, levels: &[f32]) -> Result<(), ValueError> {
        self.white_levels = Some(self.checked_white_levels(levels)?);
        Ok(())
    }

    /// Sets the white level the file records, in its units: one for each sample
    /// of a pixel, in the order of [`colors`](Self::colors).
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::LevelsPerPixelMismatch`]: `levels` does not hold one
    ///   for each sample of a pixel.
    /// - [`ValueError::WhiteLevelOutOfRange`]: a level is zero, below zero,
    ///   infinite or not a number.
    pub fn set_recorded_white_levels(&mut self, levels: &[f32]) -> Result<(), ValueError> {
        self.recorded_white_levels = Some(self.checked_white_levels(levels)?);
        Ok(())
    }

    /// Sets the gains of the picture as shot, kept as given.
    ///
    /// # Errors
    ///
    /// [`ValueError::NoGainForColor`]: `gains` has none for one of the
    /// [`colors`](Self::colors). A gain for a color the image does not have is
    /// kept.
    pub fn set_white_balance_gains(&mut self, gains: WhiteBalanceGains) -> Result<(), ValueError> {
        check_gains(&gains, &self.colors)?;
        self.white_balance_gains = Some(gains);
        Ok(())
    }

    /// Sets the steps of processing that a reader is to do at `stage`, in place of
    /// those set before.
    pub fn set_opcode_list(&mut self, stage: OpcodeStage, list: OpcodeList) {
        self.opcode_lists.set(stage, list);
    }

    /// Sets the damage that decoding met.
    ///
    /// # Errors
    ///
    /// [`ValueError::DamagedSamplesOutOfRange`]: `damage` counts more
    /// samples, of both kinds together, than the image holds.
    pub fn set_damage(&mut self, damage: RawDamage) -> Result<(), ValueError> {
        damage.check_samples(self.samples.len() as u64)?;
        self.damage = Some(damage);
        Ok(())
    }

    /// Checks that `count` levels are one for each sample of a pixel.
    fn check_level_count(&self, count: usize) -> Result<(), ValueError> {
        if count == self.colors.len() {
            Ok(())
        } else {
            Err(ValueError::LevelsPerPixelMismatch)
        }
    }

    /// `levels`, when they can be the white levels of this image.
    fn checked_white_levels(&self, levels: &[f32]) -> Result<Vec<f32>, ValueError> {
        self.check_level_count(levels.len())?;
        for &level in levels {
            check_white_level(level)?;
        }
        Ok(levels.to_vec())
    }
}

#[cfg(test)]
mod tests;
