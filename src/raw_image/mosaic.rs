// SPDX-License-Identifier: GPL-3.0-or-later

//! The samples behind a color filter array, with what develops them.

use super::check_crop;
use crate::{
    BlackLevels, CfaPattern, RawDamage, Rectangle, Samples, Size, ValueError, WhiteBalanceGains,
};

/// A raw image behind a color filter array: one sample a place, each of one
/// color, with what a program needs to develop them.
///
/// It is what most cameras record: the numbers the sensor gave, before any
/// color, tone or white balance is worked out. The samples are decoded and
/// not developed. A demosaic algorithm reads the [`samples`](Self::samples)
/// and the [`pattern`](Self::pattern); the levels and the gains scale them.
///
/// **The grid.** The image holds every sample the file stores, those of the
/// border around the picture too. [`default_crop`](Self::default_crop) says
/// where the picture lies. Every column and row counts from the grid's
/// top-left sample, also inside the crop, so that a crop never shifts the
/// pattern.
///
/// **The levels** come in pairs. [`black_levels`](Self::black_levels) and
/// [`white_level`](Self::white_level) are the ones to develop with, on the
/// samples' own scale. [`recorded_black_levels`](Self::recorded_black_levels)
/// and [`recorded_white_level`](Self::recorded_white_level) are the
/// numbers the file records, which can be on another scale. Setting one of a
/// pair does not set the other.
///
/// Its size, samples, depth and pattern are given to [`new`](Self::new),
/// which checks them against each other. The rest is optional, and set by a
/// `with_…` method each. Those methods take the mosaic by value, so a
/// refused value costs the whole image: the error is the whole answer. A
/// caller that goes on without the value checks it first.
///
/// There is no `Default`: an image of no size is none.
/// There is no `Eq` and no `Hash`, since the levels are floating-point
/// numbers. [`Debug`](std::fmt::Debug) prints no sample.
///
/// # Examples
///
/// A small mosaic, with the levels and the crop of a real one, and the
/// brightness of one of its samples between black and white:
///
/// ```
/// use raw_files::{
///     BlackLevels, CfaColor, CfaPattern, Mosaic, Point, Rectangle, Samples, Size,
/// };
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use CfaColor::{Blue, Green, Red};
///
/// let tile = Size { width: 2, height: 2 };
/// let pattern = CfaPattern::new(tile, &[Red, Green, Green, Blue])?;
/// let size = Size { width: 4, height: 2 };
/// let samples = Samples::U16(vec![512, 600, 8448, 700, 513, 512, 900, 512]);
///
/// let mosaic = Mosaic::new(size, samples, 14, pattern)?
///     .with_black_levels(BlackLevels::new(Size { width: 1, height: 1 }, &[512.0])?)
///     .with_white_level(16384.0)?
///     .with_default_crop(Rectangle { top_left: Point { x: 2, y: 0 }, size: tile })?;
///
/// let (x, y) = (2, 0);
/// assert_eq!(mosaic.pattern().color_at(x, y), Red);
/// let index = usize::try_from(y * mosaic.size().width + x)?;
/// if let (Some(samples), Some(black), Some(white)) =
///     (mosaic.samples().as_u16(), mosaic.black_levels(), mosaic.white_level())
/// {
///     let black = black.level_at(x, y);
///     let brightness = (f32::from(samples[index]) - black) / (white - black);
///     assert_eq!(brightness, 0.5);
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Mosaic {
    size: Size,
    bit_depth: u32,
    samples: Samples,
    pattern: CfaPattern,
    default_crop: Option<Rectangle>,
    // Boxed, since each holds room for the largest tile.
    black_levels: Option<Box<BlackLevels>>,
    recorded_black_levels: Option<Box<BlackLevels>>,
    white_level: Option<f32>,
    recorded_white_level: Option<f32>,
    white_balance_gains: Option<WhiteBalanceGains>,
    damage: Option<RawDamage>,
}

impl Mosaic {
    /// The mosaic of `samples` in a grid of `size`, each sample below 2 to
    /// the power of `bit_depth`, behind the color filter array `pattern`.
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
    pub fn new(
        size: Size,
        samples: Samples,
        bit_depth: u32,
        pattern: CfaPattern,
    ) -> Result<Self, ValueError> {
        samples.check_grid(size)?;
        samples.check_bit_depth(bit_depth)?;
        Ok(Self {
            size,
            bit_depth,
            samples,
            pattern,
            default_crop: None,
            black_levels: None,
            recorded_black_levels: None,
            white_level: None,
            recorded_white_level: None,
            white_balance_gains: None,
            damage: None,
        })
    }

    /// The number of columns and rows of the grid, its border included, as
    /// [`Metadata::raw_size`](crate::Metadata::raw_size) gives it.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// How many bits hold any sample: every one is below 2 to this power.
    /// It is 1 to 16.
    ///
    /// Of an image read from a file, it is the smallest depth that holds
    /// every value the file's layout can give. [`new`](Self::new) accepts
    /// any depth that holds the samples.
    ///
    /// It is the depth of the samples as decoded. The depth the file
    /// records,
    /// [`CameraSettings::raw_bit_depth`](crate::CameraSettings::raw_bit_depth),
    /// can differ: a curve in the file can turn stored numbers of few bits
    /// into samples of more.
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

    /// Which color each sample measured.
    #[must_use]
    pub fn pattern(&self) -> CfaPattern {
        self.pattern
    }

    /// Where the picture lies in the grid, without the border, before any
    /// [`Orientation`](crate::Orientation) is applied. `None` when the file
    /// records no such rectangle.
    #[must_use]
    pub fn default_crop(&self) -> Option<Rectangle> {
        self.default_crop
    }

    /// The black level to develop with, on the samples' scale. `None` when
    /// it is not known, as when the recorded one is above every sample.
    #[must_use]
    pub fn black_levels(&self) -> Option<BlackLevels> {
        self.black_levels.as_deref().copied()
    }

    /// The black level as the file records it, in the file's own units,
    /// which are not always the samples'. `None` when it records none.
    #[must_use]
    pub fn recorded_black_levels(&self) -> Option<BlackLevels> {
        self.recorded_black_levels.as_deref().copied()
    }

    /// The white level to develop with, on the samples' scale: the value
    /// from which a sample is clipped, too bright to measure. `None` when it
    /// is not known.
    #[must_use]
    pub fn white_level(&self) -> Option<f32> {
        self.white_level
    }

    /// The white level as the file records it, in the file's own units,
    /// which are not always the samples'. `None` when it records none.
    #[must_use]
    pub fn recorded_white_level(&self) -> Option<f32> {
        self.recorded_white_level
    }

    /// The gains that balance the colors as the camera would have, for the
    /// picture as shot. `None` when the file records none, or records numbers
    /// that are not its raw data's gains.
    ///
    /// They have a gain for every color of the [`pattern`](Self::pattern).
    /// Those read from a file have green's at 1.0.
    #[must_use]
    pub fn white_balance_gains(&self) -> Option<WhiteBalanceGains> {
        self.white_balance_gains
    }

    /// What did not decode soundly, or `None` when every sample did.
    #[must_use]
    pub fn damage(&self) -> Option<&RawDamage> {
        self.damage.as_ref()
    }

    /// The mosaic with the picture at `crop`.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::ZeroCropSide`]: a side of `crop` is zero.
    /// - [`ValueError::CropOffGrid`]: `crop` does not lie inside the grid.
    pub fn with_default_crop(mut self, crop: Rectangle) -> Result<Self, ValueError> {
        check_crop(crop, self.size)?;
        self.default_crop = Some(crop);
        Ok(self)
    }

    /// The mosaic with `levels` to develop with, on the samples' scale.
    #[must_use]
    pub fn with_black_levels(mut self, levels: BlackLevels) -> Self {
        self.black_levels = Some(Box::new(levels));
        self
    }

    /// The mosaic with `levels` as those the file records, in its units.
    #[must_use]
    pub fn with_recorded_black_levels(mut self, levels: BlackLevels) -> Self {
        self.recorded_black_levels = Some(Box::new(levels));
        self
    }

    /// The mosaic with `level` to develop with, on the samples' scale.
    ///
    /// # Errors
    ///
    /// [`ValueError::WhiteLevelOutOfRange`]: `level` is zero, below zero,
    /// infinite or not a number.
    pub fn with_white_level(mut self, level: f32) -> Result<Self, ValueError> {
        self.white_level = Some(checked_white_level(level)?);
        Ok(self)
    }

    /// The mosaic with `level` as the one the file records, in its units.
    ///
    /// # Errors
    ///
    /// [`ValueError::WhiteLevelOutOfRange`]: `level` is zero, below zero,
    /// infinite or not a number.
    pub fn with_recorded_white_level(mut self, level: f32) -> Result<Self, ValueError> {
        self.recorded_white_level = Some(checked_white_level(level)?);
        Ok(self)
    }

    /// The mosaic with `gains` as those of the picture as shot, kept as
    /// given.
    ///
    /// # Errors
    ///
    /// [`ValueError::NoGainForColor`]: `gains` has none for a color of the
    /// pattern. A gain for a color the pattern does not have is kept.
    pub fn with_white_balance_gains(
        mut self,
        gains: WhiteBalanceGains,
    ) -> Result<Self, ValueError> {
        let colors = self.pattern.colors();
        if colors.iter().any(|&color| gains.gain(color).is_none()) {
            return Err(ValueError::NoGainForColor);
        }
        self.white_balance_gains = Some(gains);
        Ok(self)
    }

    /// The mosaic with `damage` as what did not decode soundly.
    ///
    /// # Errors
    ///
    /// [`ValueError::DamagedSamplesOutOfRange`]: `damage` counts more
    /// samples, of both kinds together, than the image holds.
    pub fn with_damage(mut self, damage: RawDamage) -> Result<Self, ValueError> {
        damage.check_samples(self.size.area())?;
        self.damage = Some(damage);
        Ok(self)
    }
}

/// `level`, when it can be a white level: a finite number above zero.
fn checked_white_level(level: f32) -> Result<f32, ValueError> {
    // A NaN is not above zero, so the test refuses it too.
    if level > 0.0 && level.is_finite() {
        Ok(level)
    } else {
        Err(ValueError::WhiteLevelOutOfRange)
    }
}

#[cfg(test)]
mod tests;
