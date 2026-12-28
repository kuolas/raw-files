// SPDX-License-Identifier: GPL-3.0-or-later

//! A mosaic made ready for a demosaic algorithm: black removed, scaled to
//! the white level, and each color multiplied by its gain.

use std::fmt;

use super::black_levels::level;
use crate::{
    CfaColor, CfaLayout, CfaPattern, Limits, Mosaic, Point, RawDamage, Rectangle, Samples, Size,
    ValueError, WhiteBalanceGains,
};

/// After how many columns, and rows, the levels and the colors of the places
/// repeat. A tile has 1 to 6 of each, and 60 is a whole number of them all.
const PERIOD: usize = 60;

/// A mosaic ready for a demosaic algorithm, as [`Mosaic::balanced`] makes it:
/// one floating-point sample a place, each of one color, on a scale that has
/// the same meaning for every camera.
///
/// **The scale.** A sample is
///
/// ```text
/// (sample - black level of its place) / (white level - largest black level) * gain of its color
/// ```
///
/// The largest black level is that of the whole grid, its border included.
///
/// - 0.0 is no light. What lies below the black level is noise, and is kept
///   as a negative number, so that averaging dark samples stays true.
/// - A color's [`clip_point`](Self::clip_point) is its gain. Every sample
///   that was at the white level or above is at the clip point or above. It
///   may have been too bright to measure. Nothing is clipped: a program
///   decides what to do with such samples.
///
/// The first two steps are the DNG standard's black subtraction and
/// rescaling. Its last one, clipping, is not done. One scale serves the
/// whole grid, so equal light gives equal numbers at every place of a color.
///
/// Where the black levels are all equal, only samples at the white level or
/// above reach the clip point. Where a place's level is below the largest,
/// samples below the white level by up to that difference reach it too.
///
/// No sample is a NaN.
///
/// **The grid** is the mosaic's, its border included. The
/// [`pattern`](Self::pattern), the [`layout`](Self::layout), the
/// [`active_area`](Self::active_area) and the
/// [`default_crop`](Self::default_crop) are the mosaic's too, and count from
/// the same top-left sample.
///
/// **What is left to do.** It gives no opcode list. The steps that a DNG asks
/// for are in [`Mosaic::opcode_list`], and none of them is done here.
///
/// There is no constructor and no `Default`: a program's test builds a
/// [`Mosaic`] and balances it. There is no `Eq` and no `Hash`, since the
/// samples are floating-point numbers. [`Debug`](fmt::Debug) prints no
/// sample.
///
/// # Examples
///
/// The samples a demosaic algorithm of your own starts from, with those at
/// the clip point told apart:
///
/// ```
/// use raw_files::{BalancedMosaic, CfaColor};
///
/// /// How many samples of `color` are at its clip point or above.
/// fn clipped(mosaic: &BalancedMosaic, color: CfaColor) -> usize {
///     let Some(clip_point) = mosaic.clip_point(color) else {
///         return 0;
///     };
///     let rows = mosaic.samples().chunks_exact(mosaic.size().width as usize);
///     (0..)
///         .zip(rows)
///         .flat_map(|(y, row)| (0..).zip(row).map(move |(x, sample)| (x, y, sample)))
///         .filter(|&(x, y, _)| mosaic.pattern().color_at(x, y) == color)
///         .filter(|&(.., &sample)| sample >= clip_point)
///         .count()
/// }
/// # use raw_files::{BlackLevels, CfaPattern, Limits, Mosaic, Samples, Size, WhiteBalanceGains};
/// # fn main() -> Result<(), raw_files::ValueError> {
/// # use CfaColor::{Blue, Cyan, Green, Red};
/// # let tile = Size { width: 2, height: 2 };
/// # let pattern = CfaPattern::new(tile, &[Red, Green, Green, Blue])?;
/// # let samples = Samples::U16(vec![16383, 600, 700, 16383, 16383, 600, 900, 512]);
/// # let gains = WhiteBalanceGains::default()
/// #     .with_gain(Red, 2.0)?
/// #     .with_gain(Green, 1.0)?
/// #     .with_gain(Blue, 1.5)?;
/// # let mut mosaic = Mosaic::new(Size { width: 4, height: 2 }, samples, 14, pattern)?;
/// # mosaic.set_black_levels(BlackLevels::new(Size { width: 1, height: 1 }, &[512.0])?);
/// # mosaic.set_white_level(16383.0)?;
/// # let balanced = mosaic.balanced(&gains, &Limits::default())?;
/// # assert_eq!(clipped(&balanced, Red), 1);
/// # assert_eq!(clipped(&balanced, Green), 2);
/// # assert_eq!(clipped(&balanced, Blue), 0);
/// # assert_eq!(clipped(&balanced, Cyan), 0);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, PartialEq)]
pub struct BalancedMosaic {
    size: Size,
    samples: Vec<f32>,
    pattern: CfaPattern,
    layout: CfaLayout,
    active_area: Option<Rectangle>,
    default_crop: Option<Rectangle>,
    /// The gains the caller gave, of the pattern's colors alone.
    clip_points: WhiteBalanceGains,
    damage: Option<RawDamage>,
}

impl BalancedMosaic {
    /// `mosaic` balanced with `white`, by the rules and in the order that
    /// [`Mosaic::balanced`] states.
    pub(super) fn new(
        mosaic: &Mosaic,
        white: &WhiteBalanceGains,
        limits: &Limits,
    ) -> Result<Self, ValueError> {
        let black = mosaic.black_levels().ok_or(ValueError::NoBlackLevels)?;
        let white_level = mosaic.white_level().ok_or(ValueError::NoWhiteLevel)?;
        let size = mosaic.size();
        let grid = Rectangle {
            top_left: Point { x: 0, y: 0 },
            size,
        };
        // A grid always has a place.
        let largest_black = black
            .largest_level_in(grid)
            .ok_or(ValueError::ZeroGridSide)?;
        if white_level <= largest_black {
            return Err(ValueError::WhiteLevelNotAboveBlack);
        }
        let pattern = mosaic.pattern();
        let mut clip_points = WhiteBalanceGains::default();
        for &color in pattern.colors() {
            let gain = white.gain(color).ok_or(ValueError::NoGainForColor)?;
            clip_points = clip_points.with_gain(color, gain)?;
        }

        let Samples::U16(numbers) = mosaic.samples();
        let mut samples = buffer(numbers.len(), limits)?;
        let range = white_level - largest_black;
        // The tile's level and the gain of each place, worked out once and not
        // for every row: a file may declare millions of rows of one sample.
        let places: Vec<[(f32, f32); PERIOD]> = (0..PERIOD as u32)
            .map(|y| {
                std::array::from_fn(|x| {
                    let x = x as u32;
                    // Every color of the pattern has a gain by now.
                    let gain = clip_points.gain(pattern.color_at(x, y)).unwrap_or(1.0);
                    (black.tile_level_at(x, y), gain)
                })
            })
            .collect();
        // The grid has a row, so its width is at most the number of samples.
        let rows = numbers.chunks_exact(size.width as usize);
        let rows = rows.zip(places.iter().cycle());
        // Divided and then multiplied: a sample at the white level is then its
        // color's gain to the last bit, which a factor worked out before would
        // often miss.
        let balance =
            |sample: u16, black: f32, gain: f32| (f32::from(sample) - black) / range * gain;
        if black.column_deltas().is_empty() && black.row_deltas().is_empty() {
            for (row, places) in rows {
                for run in row.chunks(PERIOD) {
                    samples.extend(
                        run.iter()
                            .zip(places)
                            .map(|(&sample, &(black, gain))| balance(sample, black, gain)),
                    );
                }
            }
        } else {
            let zeros = || std::iter::repeat(&0.0);
            let row_deltas = black.row_deltas().iter().chain(zeros());
            for ((row, places), &row_delta) in rows.zip(row_deltas) {
                let column_deltas = black.column_deltas().iter().chain(zeros());
                let places = places.iter().cycle().zip(column_deltas);
                samples.extend(row.iter().zip(places).map(
                    |(&sample, (&(tile, gain), &column_delta))| {
                        balance(sample, level(tile, column_delta, row_delta), gain)
                    },
                ));
            }
        }
        Ok(Self {
            size,
            samples,
            pattern: pattern.clone(),
            layout: mosaic.layout(),
            active_area: mosaic.active_area(),
            default_crop: mosaic.default_crop(),
            clip_points,
            damage: mosaic.damage().cloned(),
        })
    }

    /// The number of columns and rows of the grid, its border included, as
    /// [`Mosaic::size`] gives it.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// The samples, in rows from the top, with no padding. The sample of
    /// column `x` and row `y` is at index `y * width + x`.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// The samples, taken out without a copy. What else the image holds is
    /// dropped, so read it first.
    #[must_use]
    pub fn into_samples(self) -> Vec<f32> {
        self.samples
    }

    /// Which color each sample measured.
    #[must_use]
    pub fn pattern(&self) -> &CfaPattern {
        &self.pattern
    }

    /// How the places lie on the sensor, as [`Mosaic::layout`] gives it.
    #[must_use]
    pub fn layout(&self) -> CfaLayout {
        self.layout
    }

    /// The part of the grid that light reached. The samples outside it were
    /// masked, and are no picture. `None` when the mosaic had no such
    /// rectangle.
    #[must_use]
    pub fn active_area(&self) -> Option<Rectangle> {
        self.active_area
    }

    /// Where the picture lies in the grid, without the border, before any
    /// [`Orientation`](crate::Orientation) is applied. `None` when the
    /// mosaic had no such rectangle.
    #[must_use]
    pub fn default_crop(&self) -> Option<Rectangle> {
        self.default_crop
    }

    /// The number that every sample of `color` reaches which was at the white
    /// level or above, and so may have been too bright to measure. It is the
    /// gain `color` was balanced with. `None` for a color the pattern does not
    /// have.
    ///
    /// Samples just below the white level can reach it too, where the black
    /// levels differ by place, as [the type](Self) says.
    #[must_use]
    pub fn clip_point(&self, color: CfaColor) -> Option<f32> {
        self.clip_points.gain(color)
    }

    /// The damage that decoding the mosaic met, or `None` when it met none.
    /// [`RawDamage`] says what damage cannot be told.
    ///
    /// A missing sample is zero in the mosaic. It was balanced as any other,
    /// so it is below zero here when its black level is above zero.
    #[must_use]
    pub fn damage(&self) -> Option<&RawDamage> {
        self.damage.as_ref()
    }
}

impl fmt::Debug for BalancedMosaic {
    /// Writes all but the samples: an image holds millions.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BalancedMosaic")
            .field("size", &self.size)
            .field("pattern", &self.pattern)
            .field("layout", &self.layout)
            .field("active_area", &self.active_area)
            .field("default_crop", &self.default_crop)
            .field("clip_points", &self.clip_points)
            .field("damage", &self.damage)
            .finish_non_exhaustive()
    }
}

/// An empty buffer with room for `count` balanced samples.
///
/// # Errors
///
/// [`BalancedMosaicAboveLimit`](ValueError::BalancedMosaicAboveLimit),
/// before anything is allocated, then
/// [`BalancedMosaicTooLargeForPlatform`](ValueError::BalancedMosaicTooLargeForPlatform).
fn buffer(count: usize, limits: &Limits) -> Result<Vec<f32>, ValueError> {
    // A count too large for a `u64` of bytes is above every cap but the
    // largest, under which the platform refuses it.
    let bytes = (count as u64).saturating_mul(size_of::<f32>() as u64);
    if bytes > limits.max_raw_image_bytes() {
        return Err(ValueError::BalancedMosaicAboveLimit);
    }
    let mut samples = Vec::new();
    samples
        .try_reserve_exact(count)
        .map_err(|_| ValueError::BalancedMosaicTooLargeForPlatform)?;
    Ok(samples)
}

#[cfg(test)]
mod tests;
