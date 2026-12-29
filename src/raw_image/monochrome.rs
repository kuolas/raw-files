// SPDX-License-Identifier: GPL-3.0-or-later

//! A raw image of a sensor with no color filter: one sample a pixel, of light
//! of every color.

use super::opcode_list::OpcodeLists;
use super::{check_rectangle, check_white_level};
use crate::{
    BlackLevels, OpcodeList, OpcodeStage, RawDamage, Rectangle, Samples, Size, ValueError,
};

/// A raw image with one sample a pixel and no color filter, with what a
/// program needs to develop it.
///
/// A monochrome camera records one: its sensor has no color filter array, so
/// each sample measured light of every color. A film scan in shades of gray can
/// be one too. It needs no demosaic algorithm, and there is no color to balance. So, unlike a [`Mosaic`](crate::Mosaic), it has
/// neither a pattern nor gains.
///
/// The rest is as a mosaic's:
///
/// - **The samples** lie in rows from the top, with no padding.
/// - **The grid** holds every sample the file stores, those of the border too.
///   [`default_crop`](Self::default_crop) says where the picture lies, and
///   [`active_area`](Self::active_area) which samples light reached. Every
///   column and row counts from the grid's top-left sample.
/// - **The levels** come in pairs: the ones to develop with, on the samples'
///   own scale, and the ones the file records. Setting one of a pair does not
///   set the other.
/// - **What is left to do** is in [`opcode_list`](Self::opcode_list), the steps
///   of processing that a DNG can ask a reader for. raw-files does none of them.
///
/// Its size, samples and depth are given to [`new`](Self::new), which checks
/// them against each other. The rest is optional, and set by a `set_…` method
/// each, which changes the image in place. A refused value leaves it as it
/// was.
///
/// There is no `Default`: an image of no size is none. There is no `Eq` and
/// no `Hash`, since the levels are floating-point numbers.
/// [`Debug`](std::fmt::Debug) prints no sample.
///
/// # Examples
///
/// The samples between black, 0.0, and white, 1.0. The image has one scale, from
/// its largest black level to the white level:
///
/// ```
/// use raw_files::{BlackLevels, Monochrome, Rectangle, Samples, Size};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let size = Size { width: 3, height: 1 };
/// let mut image = Monochrome::new(size, Samples::U16(vec![512, 8448, 16384]), 15)?;
/// image.set_black_levels(BlackLevels::new(Size { width: 1, height: 1 }, &[512.0])?);
/// image.set_white_level(16384.0)?;
///
/// if let (Some(samples), Some(black), Some(white)) =
///     (image.samples().as_u16(), image.black_levels(), image.white_level())
/// {
///     let largest = black.largest_level_in(Rectangle::from_size(size));
///     let range = largest.map(|largest| white - largest);
///     if let Some(range) = range {
///         let row: Vec<f32> = (0..)
///             .zip(samples)
///             .map(|(x, &sample)| (f32::from(sample) - black.level_at(x, 0)) / range)
///             .collect();
///         assert_eq!(row, [0.0, 0.5, 1.0]);
///     }
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Monochrome {
    size: Size,
    bit_depth: u32,
    samples: Samples,
    active_area: Option<Rectangle>,
    default_crop: Option<Rectangle>,
    // Boxed, since each holds room for the largest tile.
    black_levels: Option<Box<BlackLevels>>,
    recorded_black_levels: Option<Box<BlackLevels>>,
    white_level: Option<f32>,
    recorded_white_level: Option<f32>,
    opcode_lists: OpcodeLists,
    damage: Option<RawDamage>,
}

impl Monochrome {
    /// The image of `samples` in a grid of `size`, each sample below 2 to the
    /// power of `bit_depth`.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ZeroGridSide`]: a side of `size` is zero.
    /// - [`ValueError::SampleCountMismatch`]: the number of samples is not
    ///   the width of `size` times its height.
    /// - [`ValueError::BitDepthOutOfRange`]: `bit_depth` is not 1 to 16.
    /// - [`ValueError::SampleAboveBitDepth`]: a sample does not fit in
    ///   `bit_depth` bits.
    pub fn new(size: Size, samples: Samples, bit_depth: u32) -> Result<Self, ValueError> {
        samples.check_grid(size)?;
        samples.check_bit_depth(bit_depth)?;
        Ok(Self {
            size,
            bit_depth,
            samples,
            active_area: None,
            default_crop: None,
            black_levels: None,
            recorded_black_levels: None,
            white_level: None,
            recorded_white_level: None,
            opcode_lists: OpcodeLists::default(),
            damage: None,
        })
    }

    /// The number of columns and rows of the grid, its border included.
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

    /// The samples, in rows from the top, with no padding.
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
    /// rows. The samples outside it were masked, and are no picture. `None`
    /// when the file records no such rectangle.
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

    /// The black level to develop with, on the samples' scale. `None` when it
    /// is not known.
    #[must_use]
    pub fn black_levels(&self) -> Option<&BlackLevels> {
        self.black_levels.as_deref()
    }

    /// The black level as the file records it, in the file's own units.
    /// `None` when it records none.
    #[must_use]
    pub fn recorded_black_levels(&self) -> Option<&BlackLevels> {
        self.recorded_black_levels.as_deref()
    }

    /// The white level to develop with, on the samples' scale: the value from
    /// which a sample may be clipped, too bright to measure. `None` when it is
    /// not known.
    #[must_use]
    pub fn white_level(&self) -> Option<f32> {
        self.white_level
    }

    /// The white level as the file records it, in the file's own units.
    /// `None` when it records none.
    #[must_use]
    pub fn recorded_white_level(&self) -> Option<f32> {
        self.recorded_white_level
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
    /// [`RawDamage`] says what damage cannot be told.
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
    ///   the width of the grid times its height.
    /// - [`ValueError::BitDepthOutOfRange`]: `bit_depth` is not 1 to 16.
    /// - [`ValueError::SampleAboveBitDepth`]: a sample does not fit in
    ///   `bit_depth` bits.
    pub fn set_samples(&mut self, samples: Samples, bit_depth: u32) -> Result<(), ValueError> {
        samples.check_grid(self.size)?;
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

    /// Sets the black level to develop with, on the samples' scale.
    pub fn set_black_levels(&mut self, levels: BlackLevels) {
        self.black_levels = Some(Box::new(levels));
    }

    /// Sets the black level the file records, in its units.
    pub fn set_recorded_black_levels(&mut self, levels: BlackLevels) {
        self.recorded_black_levels = Some(Box::new(levels));
    }

    /// Sets the white level to develop with, on the samples' scale.
    ///
    /// # Errors
    ///
    /// [`ValueError::WhiteLevelOutOfRange`]: `level` is zero, below zero,
    /// infinite or not a number.
    pub fn set_white_level(&mut self, level: f32) -> Result<(), ValueError> {
        check_white_level(level)?;
        self.white_level = Some(level);
        Ok(())
    }

    /// Sets the white level the file records, in its units.
    ///
    /// # Errors
    ///
    /// [`ValueError::WhiteLevelOutOfRange`]: `level` is zero, below zero,
    /// infinite or not a number.
    pub fn set_recorded_white_level(&mut self, level: f32) -> Result<(), ValueError> {
        check_white_level(level)?;
        self.recorded_white_level = Some(level);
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
        damage.check_samples(self.size.area())?;
        self.damage = Some(damage);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
