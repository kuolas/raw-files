// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::assert_ordered;
use std::collections::HashSet;

const fn assert_traits<T: Send + Sync + Copy + 'static>() {}
const _: () = assert_traits::<ValueError>();

/// Every variant, in the order they are declared.
const ALL: [ValueError; 49] = [
    ValueError::ZeroDenominator,
    ValueError::YearOutOfRange,
    ValueError::MonthOutOfRange,
    ValueError::DayOutOfRange,
    ValueError::HourOutOfRange,
    ValueError::MinuteOutOfRange,
    ValueError::SecondOutOfRange,
    ValueError::SubsecondDigitsOutOfRange,
    ValueError::NanosecondOutOfRange,
    ValueError::NanosecondFinerThanDigits,
    ValueError::OffsetOutOfRange,
    ValueError::ArcMinutesOutOfRange,
    ValueError::ArcSecondsOutOfRange,
    ValueError::LatitudeOutOfRange,
    ValueError::LongitudeOutOfRange,
    ValueError::DirectionOutOfRange,
    ValueError::ZeroFrameSide,
    ValueError::CenterOffFrame,
    ValueError::ZeroAreaSide,
    ValueError::AreaOffFrame,
    ValueError::PointIndexOutOfRange,
    ValueError::NoPoints,
    ValueError::PointNumbersNotRising,
    ValueError::StarsOutOfRange,
    ValueError::ZeroGridSide,
    ValueError::SampleCountMismatch,
    ValueError::TileSideOutOfRange,
    ValueError::ColorCountMismatch,
    ValueError::LevelCountMismatch,
    ValueError::BlackLevelOutOfRange,
    ValueError::WhiteBalanceGainOutOfRange,
    ValueError::NoDamagedSamples,
    ValueError::BitDepthOutOfRange,
    ValueError::SampleAboveBitDepth,
    ValueError::ZeroRectangleSide,
    ValueError::RectangleOffGrid,
    ValueError::WhiteLevelOutOfRange,
    ValueError::NoGainForColor,
    ValueError::DamagedSamplesOutOfRange,
    ValueError::ChromaSizeMismatch,
    ValueError::ChromaZeroOutOfRange,
    ValueError::NoBlackLevels,
    ValueError::NoWhiteLevel,
    ValueError::WhiteLevelNotAboveBlack,
    ValueError::BalancedMosaicAboveLimit,
    ValueError::BalancedMosaicTooLargeForPlatform,
    ValueError::BlackLevelDeltaOutOfRange,
    ValueError::ColorsPerPixelOutOfRange,
    ValueError::LevelsPerPixelMismatch,
];

#[test]
fn every_variant_has_a_text_of_its_own() {
    let texts: HashSet<String> = ALL.iter().map(ToString::to_string).collect();
    assert_eq!(texts.len(), ALL.len(), "{texts:?}");
}

#[test]
fn every_text_is_lowercase_with_no_final_period() {
    for err in ALL {
        let text = err.to_string();
        assert!(
            text.starts_with(|c: char| c.is_ascii_lowercase()),
            "{err:?}: {text}"
        );
        assert!(!text.ends_with('.'), "{err:?}: {text}");
    }
}

#[test]
fn orders_as_listed() {
    assert_ordered(&ALL);
}

#[test]
fn is_one_byte() {
    assert_eq!(size_of::<ValueError>(), 1);
}

#[test]
fn display_writes_the_rule() {
    assert_eq!(
        ValueError::HourOutOfRange.to_string(),
        "the hour is above 23"
    );
    assert_eq!(
        ValueError::AreaOffFrame.to_string(),
        "the area does not fit inside the frame around its center"
    );
}
