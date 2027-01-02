// SPDX-License-Identifier: GPL-3.0-or-later

//! The samples behind a color filter array, with what develops them.

use super::opcode_list::OpcodeLists;
use super::{check_gains, check_rectangle, check_white_level};
use crate::{
    BalancedMosaic, BlackLevels, CfaLayout, CfaPattern, Limits, OpcodeList, OpcodeStage, RawDamage,
    Rectangle, Samples, Size, ValueError, WhiteBalanceGains,
};

/// A raw image behind a color filter array: one sample a place, each of one
/// color, with what a program needs to develop them.
///
/// It is what most cameras record: the numbers the sensor gave, before any
/// color, tone or white balance is worked out. The samples are decoded and
/// not developed. A demosaic algorithm reads the [`samples`](Self::samples)
/// and the [`pattern`](Self::pattern); the levels and the gains scale them,
/// as [`balanced`](Self::balanced) does in one call.
///
/// **The grid.** The image holds every sample the file stores, those of the
/// border around the picture too. [`default_crop`](Self::default_crop) says
/// where the picture lies, and [`active_area`](Self::active_area) which
/// samples light reached. Every column and row counts from the grid's
/// top-left sample, also inside those two, so that neither shifts the
/// pattern.
///
/// **The levels** come in pairs. [`black_levels`](Self::black_levels) and
/// [`white_level`](Self::white_level) are the ones to develop with, on the
/// samples' own scale. [`recorded_black_levels`](Self::recorded_black_levels)
/// and [`recorded_white_level`](Self::recorded_white_level) are the
/// numbers the file records, which can be on another scale. Setting one of a
/// pair does not set the other.
///
/// Where a file records no level, the one to develop with can be a level that
/// raw-files measured on files of the same body. The
/// [notes on measured levels](https://github.com/kuolas/raw-files/blob/master/docs/formats/measured-levels.md)
/// list them. That of a DNG is the default that its specification gives. The
/// recorded one is then `None`.
///
/// Most Canon CR2 files record a white level, and the samples of few clip at it. So a CR2
/// has the recorded one, and none to develop with.
/// [`recorded_white_level`](Self::recorded_white_level) shows how a program can
/// start from it.
///
/// **What is left to do.** A DNG can ask a reader for further steps of
/// processing, which [`opcode_list`](Self::opcode_list) gives. raw-files does
/// none of them.
///
/// Its size, samples, depth and pattern are given to [`new`](Self::new),
/// which checks them against each other. The rest is optional, and set by a
/// `set_…` method each, which changes the mosaic in place. A refused value
/// leaves it as it was, so a wrong level never costs the samples.
///
/// There is no `Default`: an image of no size is none.
/// There is no `Eq` and no `Hash`, since the levels are floating-point
/// numbers. [`Debug`](std::fmt::Debug) prints no sample.
///
/// # Examples
///
/// A small mosaic, with the levels and the crop of a real one, and the
/// brightness of one of its samples between black and white. Each place has its
/// own black level, and the scale is one for the grid, from its largest black
/// level to the white level, as in [`balanced`](Self::balanced):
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
/// let mut mosaic = Mosaic::new(size, samples, 14, pattern)?;
/// mosaic.set_black_levels(BlackLevels::new(tile, &[512.0, 508.0, 508.0, 512.0])?);
/// mosaic.set_white_level(16384.0)?;
/// mosaic.set_default_crop(Rectangle { top_left: Point { x: 2, y: 0 }, size: tile })?;
///
/// let (x, y) = (2, 0);
/// assert_eq!(mosaic.pattern().color_at(x, y), Red);
/// let index = usize::try_from(y * mosaic.size().width + x)?;
/// if let (Some(samples), Some(black), Some(white)) =
///     (mosaic.samples().as_u16(), mosaic.black_levels(), mosaic.white_level())
/// {
///     let grid = Rectangle::from_size(size);
///     let largest = black.largest_level_in(grid).ok_or("an empty grid")?;
///     let above_black = f32::from(samples[index]) - black.level_at(x, y);
///     assert_eq!(above_black / (white - largest), 0.5);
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
    layout: CfaLayout,
    active_area: Option<Rectangle>,
    default_crop: Option<Rectangle>,
    // Boxed, since each holds room for the largest tile.
    black_levels: Option<Box<BlackLevels>>,
    recorded_black_levels: Option<Box<BlackLevels>>,
    white_level: Option<f32>,
    recorded_white_level: Option<f32>,
    white_balance_gains: Option<WhiteBalanceGains>,
    opcode_lists: OpcodeLists,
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
            layout: CfaLayout::default(),
            active_area: None,
            default_crop: None,
            black_levels: None,
            recorded_black_levels: None,
            white_level: None,
            recorded_white_level: None,
            white_balance_gains: None,
            opcode_lists: OpcodeLists::default(),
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
    /// can differ. A curve in the file can turn stored numbers of few bits
    /// into samples of more. A Coolpix P7800 records 12 bits and stores them in
    /// the upper ones of 16, and where it filled in a sample, a half below them.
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
    ///
    /// Of an image read from a file, it is the pattern the samples have. On two
    /// bodies, the Coolpix P6000 and E5700, that is not what the file's
    /// CFAPattern tag says. The tag is one row off, as the samples and the file's
    /// own picture show.
    #[must_use]
    pub fn pattern(&self) -> &CfaPattern {
        &self.pattern
    }

    /// Sets the pattern, in place of the one given to `new`.
    ///
    /// Set it before the gains, which must have one for each of its colors.
    pub(crate) fn set_pattern(&mut self, pattern: CfaPattern) {
        self.pattern = pattern;
    }

    /// How the places lie on the sensor: in a rectangular grid, or in a
    /// staggered one. It is [`CfaLayout::Rectangular`] until
    /// [`set_layout`](Self::set_layout) says otherwise, and for every file
    /// measured. A DNG that records a staggered one gives it.
    #[must_use]
    pub fn layout(&self) -> CfaLayout {
        self.layout
    }

    /// The part of the grid that light reached, in the grid's own columns and
    /// rows. The samples outside it were masked, and are no picture. A demosaic
    /// algorithm leaves them out. `None` when the file records no such
    /// rectangle.
    ///
    /// It can be larger than the [`default_crop`](Self::default_crop), since a
    /// demosaic algorithm reads a few samples around the picture.
    #[must_use]
    pub fn active_area(&self) -> Option<Rectangle> {
        self.active_area
    }

    /// Where the picture lies in the grid, without the border, before any
    /// [`Orientation`](crate::Orientation) is applied. `None` when the file
    /// records no such rectangle.
    ///
    /// Of an image read from a file, it lies inside the
    /// [`active_area`](Self::active_area), where there is one. The two are set
    /// apart, and neither is checked against the other.
    #[must_use]
    pub fn default_crop(&self) -> Option<Rectangle> {
        self.default_crop
    }

    /// The black level to develop with, on the samples' scale: the one the
    /// file records, or else a default or one measured on files of its body, as
    /// [the type](Self) says. `None` when it is not known, as when the
    /// recorded one of a NEF, an ARW or a CR2 is above every sample.
    #[must_use]
    pub fn black_levels(&self) -> Option<&BlackLevels> {
        self.black_levels.as_deref()
    }

    /// The black level as the file records it, in the file's own units,
    /// which are not always the samples'. `None` when it records none.
    ///
    /// A Canon CR2 can record one for each color, which differ by a few units. Its
    /// samples no longer have the differences. So
    /// [`black_levels`](Self::black_levels) has one number for all of them.
    #[must_use]
    pub fn recorded_black_levels(&self) -> Option<&BlackLevels> {
        self.recorded_black_levels.as_deref()
    }

    /// The white level to develop with, on the samples' scale: the value
    /// from which a sample may be clipped, too bright to measure. The colors
    /// of an image do not all clip at one value, so a sample above it can
    /// still have measured light.
    ///
    /// It is the one the file records, brought to the samples' scale, or else a
    /// default or one measured on files of its body, as [the type](Self) says. A
    /// lossy compressed Sony file that records 16383 gives 16372, the sample its
    /// curve has for that number. A DNG with a linearization table likewise gives
    /// a sample of the table.
    ///
    /// `None` when it is not known, as for a Canon CR2. An example of
    /// [`recorded_white_level`](Self::recorded_white_level) then sets one.
    #[must_use]
    pub fn white_level(&self) -> Option<f32> {
        self.white_level
    }

    /// The white level as the file records it, in the file's own units,
    /// which are not always the samples'. `None` when it records none.
    ///
    /// That of a Canon CR2 is rarely where its samples clip, so
    /// [`white_level`](Self::white_level) is `None`. On most files the samples
    /// clip above it. On an EOS 50D they clip below it. On PowerShots of 12 bits and on
    /// the EOS 1000D it is above every sample, on another scale.
    ///
    /// # Examples
    ///
    /// Where a file gives no white level to develop with, take the recorded one if a
    /// sample can reach it:
    ///
    /// ```
    /// use raw_files::{Mosaic, ValueError};
    ///
    /// fn set_white_level_if_none(mosaic: &mut Mosaic) -> Result<(), ValueError> {
    ///     let largest = f32::from(u16::MAX >> (16 - mosaic.bit_depth()));
    ///     if mosaic.white_level().is_none()
    ///         && let Some(level) = mosaic.recorded_white_level()
    ///         && level <= largest
    ///     {
    ///         mosaic.set_white_level(level)?;
    ///     }
    ///     Ok(())
    /// }
    /// # use raw_files::{CfaColor, CfaPattern, Samples, Size};
    /// # fn main() -> Result<(), ValueError> {
    /// # let one = Size { width: 1, height: 1 };
    /// # let pattern = CfaPattern::new(one, &[CfaColor::Green])?;
    /// # // The levels of an EOS 5D Mark IV, then of a PowerShot G12. Then one that is as
    /// # // high as the largest sample, and one just above it.
    /// # for (bits, recorded, set) in [
    /// #     (14, 14008.0, Some(14008.0)),
    /// #     (12, 11202.0, None),
    /// #     (12, 4095.0, Some(4095.0)),
    /// #     (12, 4096.0, None),
    /// # ] {
    /// #     let mut mosaic = Mosaic::new(one, Samples::U16(vec![300]), bits, pattern.clone())?;
    /// #     set_white_level_if_none(&mut mosaic)?;
    /// #     assert_eq!(mosaic.white_level(), None);
    /// #     mosaic.set_recorded_white_level(recorded)?;
    /// #     set_white_level_if_none(&mut mosaic)?;
    /// #     assert_eq!(mosaic.white_level(), set);
    /// #     // A level that the mosaic has stays.
    /// #     mosaic.set_white_level(4000.0)?;
    /// #     set_white_level_if_none(&mut mosaic)?;
    /// #     assert_eq!(mosaic.white_level(), Some(4000.0));
    /// # }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// Such a level is the program's choice, and not a measured one. On most files
    /// highlights then clip early, and lose light that the samples still tell apart. On an
    /// EOS 50D they clip too late, and can take on a color. A mosaic can still be without a level
    /// afterward, and what to do then is the program's to decide.
    #[must_use]
    pub fn recorded_white_level(&self) -> Option<f32> {
        self.recorded_white_level
    }

    /// The gains that balance the colors as the camera would have, for the
    /// picture as shot. `None` when the file records none, or records numbers
    /// that are not its raw data's gains. A multiple exposure in a Canon CR2 is such a
    /// file, since its samples seem to be balanced already.
    ///
    /// They have a gain for every color of the [`pattern`](Self::pattern).
    /// Those read from a file have green's at 1.0.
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
    /// [`RawDamage`] says what damage cannot be told.
    #[must_use]
    pub fn damage(&self) -> Option<&RawDamage> {
        self.damage.as_ref()
    }

    /// The mosaic made ready for a demosaic algorithm: the black level
    /// removed, the range from the grid's largest black level to the white
    /// level scaled to 1.0, and each color multiplied by its gain of `white`.
    ///
    /// [`BalancedMosaic`] says what each number means. Nothing is clipped.
    /// The mosaic stays as it is.
    ///
    /// `white` is the caller's choice. The white of the picture as shot is
    /// [`white_balance_gains`](Self::white_balance_gains). A gain for a color
    /// the pattern does not have is not used.
    ///
    /// The levels are [`black_levels`](Self::black_levels) and
    /// [`white_level`](Self::white_level). raw-files knows no white level for
    /// many files, among them every Canon CR2, and no black one for some. A program that
    /// does sets them first, with [`set_black_levels`](Self::set_black_levels) and
    /// [`set_white_level`](Self::set_white_level). An example of
    /// [`recorded_white_level`](Self::recorded_white_level) sets a white level from
    /// the one that the file records.
    ///
    /// The steps of [`opcode_list`](Self::opcode_list) are not done, and the
    /// balanced mosaic does not give them:
    ///
    /// - Those of [`Stored`](OpcodeStage::Stored) come before the levels. A program
    ///   does them first, and balances a mosaic of the samples they give.
    /// - Those of [`Linearized`](OpcodeStage::Linearized) come after the levels and
    ///   before the gains. Balanced with a gain of 1.0 for each color, the samples
    ///   are the ones they work on, but for the clipping. A program does the steps on
    ///   those, and multiplies by the gains itself.
    /// - Those of [`Demosaiced`](OpcodeStage::Demosaiced) come later.
    ///
    /// The balanced samples take 4 bytes each, beside the mosaic's own. They
    /// are held to [`Limits::max_raw_image_bytes`] of `limits`: pass those
    /// the file was opened with, which
    /// [`CameraFile::limits`](crate::CameraFile::limits) gives.
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`ValueError::NoBlackLevels`]: the mosaic has no black levels to
    ///   develop with.
    /// - [`ValueError::NoWhiteLevel`]: it has no white level to develop with.
    /// - [`ValueError::WhiteLevelNotAboveBlack`]: the white level is not
    ///   above the black level of every place of the grid.
    /// - [`ValueError::NoGainForColor`]: `white` has none for a color of the
    ///   pattern.
    /// - [`ValueError::BalancedMosaicAboveLimit`]: the balanced samples take
    ///   more bytes than `limits` allows. Nothing was allocated.
    /// - [`ValueError::BalancedMosaicTooLargeForPlatform`]: they take more
    ///   memory than the platform can give.
    ///
    /// # Examples
    ///
    /// Read a file, and balance it with the camera's white:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, RawImage};
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let file = CameraFile::open("DSC00001.ARW")?;
    ///     let Some(RawImage::Mosaic(mosaic)) = file.read_raw_image()? else {
    ///         return Err("the file holds no mosaic".into());
    ///     };
    ///     let white = mosaic
    ///         .white_balance_gains()
    ///         .ok_or("the file records no white balance")?;
    ///     let balanced = mosaic.balanced(&white, &file.limits())?;
    ///     println!("{} samples, {}", balanced.size(), balanced.pattern());
    ///     Ok(())
    /// }
    /// ```
    ///
    /// The samples that the steps of [`Linearized`](OpcodeStage::Linearized) work
    /// on, with a gain of 1.0 for each color:
    ///
    /// ```
    /// use raw_files::{BalancedMosaic, Limits, Mosaic, ValueError, WhiteBalanceGains};
    ///
    /// fn linearized(mosaic: &Mosaic, limits: &Limits) -> Result<BalancedMosaic, ValueError> {
    ///     let mut ones = WhiteBalanceGains::default();
    ///     for &color in mosaic.pattern().colors() {
    ///         ones = ones.with_gain(color, 1.0)?;
    ///     }
    ///     mosaic.balanced(&ones, limits)
    /// }
    /// # use raw_files::{BlackLevels, CfaColor, CfaPattern, Samples, Size};
    /// # fn main() -> Result<(), ValueError> {
    /// # let one = Size { width: 1, height: 1 };
    /// # let pattern = CfaPattern::new(one, &[CfaColor::Green])?;
    /// # let mut mosaic = Mosaic::new(one, Samples::U16(vec![300]), 12, pattern)?;
    /// # mosaic.set_black_levels(BlackLevels::new(one, &[100.0])?);
    /// # mosaic.set_white_level(500.0)?;
    /// # assert_eq!(linearized(&mosaic, &Limits::default())?.samples(), [0.5]);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// A mosaic with levels the program knows:
    ///
    /// ```
    /// use raw_files::{
    ///     BlackLevels, CfaColor, CfaPattern, Limits, Mosaic, Samples, Size, WhiteBalanceGains,
    /// };
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// use CfaColor::{Blue, Green, Red};
    ///
    /// let size = Size { width: 2, height: 2 };
    /// let pattern = CfaPattern::new(size, &[Red, Green, Green, Blue])?;
    /// // Halfway, black, white, and a little below black.
    /// let samples = Samples::U16(vec![8448, 512, 16384, 448]);
    /// let mut mosaic = Mosaic::new(size, samples, 15, pattern)?;
    /// mosaic.set_black_levels(BlackLevels::new(Size { width: 1, height: 1 }, &[512.0])?);
    /// mosaic.set_white_level(16384.0)?;
    ///
    /// let white = WhiteBalanceGains::default()
    ///     .with_gain(Red, 2.0)?
    ///     .with_gain(Green, 1.0)?
    ///     .with_gain(Blue, 1.5)?;
    /// let balanced = mosaic.balanced(&white, &Limits::default())?;
    /// assert_eq!(balanced.samples()[..3], [1.0, 0.0, 1.0]);
    /// assert!(balanced.samples()[3] < 0.0);
    /// assert_eq!(balanced.clip_point(Red), Some(2.0));
    /// # Ok(())
    /// # }
    /// ```
    pub fn balanced(
        &self,
        white: &WhiteBalanceGains,
        limits: &Limits,
    ) -> Result<BalancedMosaic, ValueError> {
        BalancedMosaic::new(self, white, limits)
    }

    /// Sets the samples and their depth, in place of those the mosaic had. The size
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
    /// Checked in this order. A refused value leaves the mosaic as it was, and
    /// drops `samples`:
    ///
    /// - [`ValueError::SampleCountMismatch`]: the number of samples is not
    ///   the width of the grid times its height.
    /// - [`ValueError::BitDepthOutOfRange`]: `bit_depth` is not 1 to 16.
    /// - [`ValueError::SampleAboveBitDepth`]: a sample does not fit in
    ///   `bit_depth` bits.
    ///
    /// # Examples
    ///
    /// Fill in a bad pixel, and keep the white level:
    ///
    /// ```
    /// use raw_files::{CfaColor, CfaPattern, Mosaic, Samples, Size};
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let one = Size { width: 1, height: 1 };
    /// let pattern = CfaPattern::new(one, &[CfaColor::Green])?;
    /// let samples = Samples::U16(vec![700, 0, 900]);
    /// let mut mosaic = Mosaic::new(Size { width: 3, height: 1 }, samples, 12, pattern)?;
    /// mosaic.set_white_level(4095.0)?;
    ///
    /// let mut fixed = mosaic.samples().as_u16().ok_or("not 16 bits")?.to_vec();
    /// fixed[1] = (fixed[0] + fixed[2]) / 2;
    /// mosaic.set_samples(Samples::U16(fixed), mosaic.bit_depth())?;
    ///
    /// assert_eq!(mosaic.samples().as_u16(), Some(&[700, 800, 900][..]));
    /// assert_eq!(mosaic.white_level(), Some(4095.0));
    /// # Ok(())
    /// # }
    /// ```
    pub fn set_samples(&mut self, samples: Samples, bit_depth: u32) -> Result<(), ValueError> {
        samples.check_grid(self.size)?;
        samples.check_bit_depth(bit_depth)?;
        self.samples = samples;
        self.bit_depth = bit_depth;
        Ok(())
    }

    /// Sets how the places lie on the sensor.
    pub fn set_layout(&mut self, layout: CfaLayout) {
        self.layout = layout;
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
    /// - [`ValueError::RectangleOffGrid`]: `crop` does not lie inside the grid.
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

    /// Sets the gains of the picture as shot, kept as given.
    ///
    /// # Errors
    ///
    /// [`ValueError::NoGainForColor`]: `gains` has none for a color of the
    /// pattern. A gain for a color the pattern does not have is kept.
    pub fn set_white_balance_gains(&mut self, gains: WhiteBalanceGains) -> Result<(), ValueError> {
        check_gains(&gains, self.pattern.colors())?;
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
        damage.check_samples(self.size.area())?;
        self.damage = Some(damage);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
