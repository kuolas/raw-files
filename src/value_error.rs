// SPDX-License-Identifier: GPL-3.0-or-later

//! The error of a function that refuses its arguments: the rule they broke.

use std::fmt;

/// Why a function refused its arguments: the one rule they broke.
///
/// A program builds values without a file for its tests, such as a
/// [`DateTime`](crate::DateTime), a [`Rational`](crate::Rational) or a
/// [`Focus`](crate::Focus). A function that checks its arguments returns
/// a `ValueError` when they break one of its rules. Each variant names
/// one rule, and each function's `# Errors` section lists the variants it
/// returns.
///
/// So does a method that changes a decoded raw image or balances one, such as
/// [`Mosaic::set_white_level`](crate::Mosaic::set_white_level) and
/// [`Mosaic::balanced`](crate::Mosaic::balanced).
///
/// A function checks its rules in the order its `# Errors` section lists
/// them. When several rules are broken, the first in that order is
/// returned.
///
/// `ValueError` is not a [`raw_files::Error`](crate::Error), which comes
/// from reading a file, and does not convert into one. A function that
/// opens a file and builds values returns a `Box<dyn std::error::Error>`,
/// which `?` fills from either.
///
/// `ValueError` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`Display`](fmt::Display) text says the rule in lowercase, with no
/// final period, so that it reads inside a caller's own message.
///
/// # Examples
///
/// A focus area that does not fit around its center, as a test might
/// build by mistake, and the rule it broke:
///
/// ```
/// use raw_files::{Focus, FocusOrigin, Point, Size, ValueError};
///
/// # fn main() -> Result<(), ValueError> {
/// let frame = Size { width: 100, height: 100 };
/// let focus = Focus::new(frame, Point { x: 10, y: 50 }, FocusOrigin::Recorded)?;
/// let err = focus.with_size(Size { width: 30, height: 30 }).unwrap_err();
/// assert_eq!(err, ValueError::AreaOffFrame);
/// assert_eq!(
///     err.to_string(),
///     "the area does not fit inside the frame around its center"
/// );
/// # Ok(())
/// # }
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValueError {
    /// A fraction's denominator is zero, which makes it no number.
    ZeroDenominator,
    /// The year is above 9999, which the four digits of a time's ISO 8601
    /// form cannot show.
    YearOutOfRange,
    /// The month is not 1 to 12.
    MonthOutOfRange,
    /// The day is 0, or past the last day of its month.
    DayOutOfRange,
    /// The hour is above 23.
    HourOutOfRange,
    /// The minute is above 59.
    MinuteOutOfRange,
    /// The second is above 59: a leap second is not accepted.
    SecondOutOfRange,
    /// The number of sub-second digits is not 1 to 9.
    SubsecondDigitsOutOfRange,
    /// The nanoseconds make a whole second or more: 1 000 000 000 or more.
    NanosecondOutOfRange,
    /// The nanoseconds do not fit in the sub-second digits: 855 000 000
    /// with 2 digits would lose its last 5.
    NanosecondFinerThanDigits,
    /// The offset lies more than 14 hours from UTC, beyond `-14:00` to
    /// `+14:00`.
    OffsetOutOfRange,
    /// The minutes of arc are 60 or more.
    ArcMinutesOutOfRange,
    /// The seconds of arc are 60 or more.
    ArcSecondsOutOfRange,
    /// The degrees, minutes and seconds come to more than 90°.
    LatitudeOutOfRange,
    /// The degrees, minutes and seconds come to more than 180°.
    LongitudeOutOfRange,
    /// The angle is 360° or more: a full turn is 0°.
    DirectionOutOfRange,
    /// A side of the frame is zero.
    ZeroFrameSide,
    /// The center lies outside the frame: its x is more than the frame's
    /// width, or its y more than its height.
    CenterOffFrame,
    /// A side of the area is zero.
    ZeroAreaSide,
    /// The area does not fit inside the frame around its center, by the
    /// rule [`Focus::with_size`](crate::Focus::with_size) states.
    AreaOffFrame,
    /// The list has no point at that index.
    PointIndexOutOfRange,
    /// The layout has no points.
    NoPoints,
    /// A point's number is 0, or not above the number of the point before
    /// it.
    PointNumbersNotRising,
    /// The number of stars is 0, or above 5: a rating gives a picture
    /// more than 0 and at most 5 stars.
    StarsOutOfRange,
    /// A side of a grid of samples is zero.
    ZeroGridSide,
    /// The number of samples is not the width of the grid times its
    /// height, times the number of colors of a pixel for a
    /// [`LinearRaw`](crate::LinearRaw).
    SampleCountMismatch,
    /// A side of the tile, the few values that repeat over a grid, is not 1
    /// to 6.
    TileSideOutOfRange,
    /// The number of colors is not the width of the tile times its height.
    ColorCountMismatch,
    /// The number of levels is not the width of the tile times its height.
    LevelCountMismatch,
    /// A level of a black level's tile is below zero, or infinite or not a
    /// number.
    BlackLevelOutOfRange,
    /// A white balance gain is zero, below zero, infinite or not a number.
    WhiteBalanceGainOutOfRange,
    /// The damage counts no sample, which is no damage.
    NoDamagedSamples,
    /// The bit depth is not 1 to 16.
    BitDepthOutOfRange,
    /// A sample does not fit in the bit depth: it is 2 to that power, or
    /// more.
    SampleAboveBitDepth,
    /// A side of the rectangle, a crop or an active area, is zero.
    ZeroRectangleSide,
    /// The rectangle, a crop or an active area, does not lie inside the grid.
    RectangleOffGrid,
    /// A white level is zero, below zero, infinite or not a number.
    WhiteLevelOutOfRange,
    /// The white balance gains have none for a color of the pattern, or of a
    /// [`LinearRaw`](crate::LinearRaw).
    NoGainForColor,
    /// The damage counts more samples than the image holds.
    DamagedSamplesOutOfRange,
    /// A chroma plane does not have the size that the subsampling gives it
    /// from the luma plane's.
    ChromaSizeMismatch,
    /// The chroma's zero is below zero, infinite or not a number.
    ChromaZeroOutOfRange,
    /// The mosaic has no black levels to develop with.
    NoBlackLevels,
    /// The mosaic has no white level to develop with.
    NoWhiteLevel,
    /// The white level is not above every black level.
    WhiteLevelNotAboveBlack,
    /// The samples of the balanced mosaic take more bytes than
    /// [`Limits::max_raw_image_bytes`](crate::Limits::max_raw_image_bytes)
    /// allows.
    BalancedMosaicAboveLimit,
    /// The samples of the balanced mosaic take more memory than the
    /// platform can give.
    BalancedMosaicTooLargeForPlatform,
    /// A difference of the black level, by column or by row, is infinite or
    /// not a number, or so large that the level of some place could be.
    BlackLevelDeltaOutOfRange,
    /// The number of colors of a pixel is not 1 to 4.
    ColorsPerPixelOutOfRange,
    /// The number of black levels, or of white ones, is not the number of
    /// samples a pixel has.
    LevelsPerPixelMismatch,
}

impl fmt::Display for ValueError {
    /// Writes the rule that was broken, such as "the hour is above 23".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ZeroDenominator => "the denominator of a fraction is zero",
            Self::YearOutOfRange => "the year is above 9999",
            Self::MonthOutOfRange => "the month is not 1 to 12",
            Self::DayOutOfRange => "the day is 0 or past the last day of its month",
            Self::HourOutOfRange => "the hour is above 23",
            Self::MinuteOutOfRange => "the minute is above 59",
            Self::SecondOutOfRange => "the second is above 59",
            Self::SubsecondDigitsOutOfRange => "the number of sub-second digits is not 1 to 9",
            Self::NanosecondOutOfRange => "the nanoseconds make a whole second or more",
            Self::NanosecondFinerThanDigits => {
                "the nanoseconds do not fit in the sub-second digits"
            }
            Self::OffsetOutOfRange => "the offset lies more than 14 hours from UTC",
            Self::ArcMinutesOutOfRange => "the minutes of arc are 60 or more",
            Self::ArcSecondsOutOfRange => "the seconds of arc are 60 or more",
            Self::LatitudeOutOfRange => "the latitude is more than 90°",
            Self::LongitudeOutOfRange => "the longitude is more than 180°",
            Self::DirectionOutOfRange => "the direction is 360° or more",
            Self::ZeroFrameSide => "a side of the frame is zero",
            Self::CenterOffFrame => "the center lies outside the frame",
            Self::ZeroAreaSide => "a side of the area is zero",
            Self::AreaOffFrame => "the area does not fit inside the frame around its center",
            Self::PointIndexOutOfRange => "the list has no point at that index",
            Self::NoPoints => "the layout has no points",
            Self::PointNumbersNotRising => {
                "a point's number is 0 or not above the number before it"
            }
            Self::StarsOutOfRange => "the number of stars is not above 0 and at most 5",
            Self::ZeroGridSide => "a side of the grid is zero",
            Self::SampleCountMismatch => "the number of samples is not the one that fills the grid",
            Self::TileSideOutOfRange => "a side of the tile is not 1 to 6",
            Self::ColorCountMismatch => {
                "the number of colors is not the tile's width times its height"
            }
            Self::LevelCountMismatch => {
                "the number of levels is not the tile's width times its height"
            }
            Self::BlackLevelOutOfRange => "a black level is below zero or not a finite number",
            Self::WhiteBalanceGainOutOfRange => {
                "a white balance gain is not a finite number above zero"
            }
            Self::NoDamagedSamples => "the damage counts no sample",
            Self::BitDepthOutOfRange => "the bit depth is not 1 to 16",
            Self::SampleAboveBitDepth => "a sample does not fit in the bit depth",
            Self::ZeroRectangleSide => "a side of the rectangle is zero",
            Self::RectangleOffGrid => "the rectangle does not lie inside the grid",
            Self::WhiteLevelOutOfRange => "a white level is not a finite number above zero",
            Self::NoGainForColor => "the white balance gains have none for a color of the image",
            Self::DamagedSamplesOutOfRange => "the damage counts more samples than the image holds",
            Self::ChromaSizeMismatch => {
                "a chroma plane's size is not the one the subsampling gives it"
            }
            Self::ChromaZeroOutOfRange => "the chroma's zero is below zero or not a finite number",
            Self::NoBlackLevels => "the mosaic has no black levels",
            Self::NoWhiteLevel => "the mosaic has no white level",
            Self::WhiteLevelNotAboveBlack => "the white level is not above every black level",
            Self::BalancedMosaicAboveLimit => {
                "the balanced mosaic is larger than max_raw_image_bytes allows"
            }
            Self::BalancedMosaicTooLargeForPlatform => {
                "the balanced mosaic is too large for this platform"
            }
            Self::BlackLevelDeltaOutOfRange => {
                "a black level difference does not leave every place a finite level"
            }
            Self::ColorsPerPixelOutOfRange => "the number of colors of a pixel is not 1 to 4",
            Self::LevelsPerPixelMismatch => {
                "the number of levels is not the number of samples a pixel has"
            }
        })
    }
}

impl std::error::Error for ValueError {}

#[cfg(test)]
mod tests;
