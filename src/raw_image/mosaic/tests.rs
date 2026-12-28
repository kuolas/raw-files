// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;
use crate::{CfaColor, Point};

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<Mosaic>();

/// The commonest pattern, red at the top left.
fn rggb() -> CfaPattern {
    use CfaColor::{Blue, Green, Red};
    CfaPattern::new(size(2, 2), &[Red, Green, Green, Blue]).unwrap()
}

/// A mosaic of `width` by `height` whose samples are all 1, at 14 bits.
fn mosaic(width: u32, height: u32) -> Mosaic {
    let samples = vec![1; (width * height) as usize];
    Mosaic::new(size(width, height), Samples::U16(samples), 14, rggb()).unwrap()
}

/// A rectangle of `width` by `height` whose top-left corner is at `x`, `y`.
fn rectangle(x: u32, y: u32, width: u32, height: u32) -> Rectangle {
    Rectangle {
        top_left: Point { x, y },
        size: size(width, height),
    }
}

/// One level for the whole grid.
fn level(level: f32) -> BlackLevels {
    BlackLevels::new(size(1, 1), &[level]).unwrap()
}

/// The gains of `colors`, each 1.5.
fn gains(colors: &[CfaColor]) -> WhiteBalanceGains {
    colors
        .iter()
        .fold(WhiteBalanceGains::default(), |gains, &color| {
            gains.with_gain(color, 1.5).unwrap()
        })
}

#[test]
fn a_new_mosaic_holds_what_it_was_given_and_nothing_else() {
    let samples = Samples::U16(vec![1, 2, 3, 4, 5, 16383]);
    let mosaic = Mosaic::new(size(3, 2), samples.clone(), 14, rggb()).unwrap();
    assert_eq!(mosaic.size(), size(3, 2));
    assert_eq!(mosaic.bit_depth(), 14);
    assert_eq!(mosaic.samples(), &samples);
    assert_eq!(mosaic.pattern(), &rggb());
    assert_eq!(mosaic.layout(), CfaLayout::Rectangular);
    assert_eq!(mosaic.active_area(), None);
    assert_eq!(mosaic.default_crop(), None);
    assert_eq!(mosaic.black_levels(), None);
    assert_eq!(mosaic.recorded_black_levels(), None);
    assert_eq!(mosaic.white_level(), None);
    assert_eq!(mosaic.recorded_white_level(), None);
    assert_eq!(mosaic.white_balance_gains(), None);
    assert_eq!(mosaic.damage(), None);
    assert_eq!(mosaic.into_samples(), samples);
}

#[test]
fn every_optional_value_is_read_back_from_its_own_getter() {
    let area = rectangle(1, 0, 3, 2);
    let crop = rectangle(1, 0, 2, 2);
    let colors = [CfaColor::Red, CfaColor::Green, CfaColor::Blue];
    let damage = RawDamage::new(1, 2).unwrap();
    // The levels of a pair differ, so that a swap shows.
    let mut mosaic = mosaic(4, 2);
    mosaic.set_layout(CfaLayout::StaggeredB);
    mosaic.set_active_area(area).unwrap();
    mosaic.set_default_crop(crop).unwrap();
    mosaic.set_black_levels(level(128.0));
    mosaic.set_recorded_black_levels(level(512.0));
    mosaic.set_white_level(3840.0).unwrap();
    mosaic.set_recorded_white_level(15360.0).unwrap();
    mosaic.set_white_balance_gains(gains(&colors)).unwrap();
    mosaic.set_damage(damage.clone()).unwrap();
    assert_eq!(mosaic.layout(), CfaLayout::StaggeredB);
    assert_eq!(mosaic.active_area(), Some(area));
    assert_eq!(mosaic.default_crop(), Some(crop));
    assert_eq!(mosaic.black_levels(), Some(&level(128.0)));
    assert_eq!(mosaic.recorded_black_levels(), Some(&level(512.0)));
    assert_eq!(mosaic.white_level(), Some(3840.0));
    assert_eq!(mosaic.recorded_white_level(), Some(15360.0));
    assert_eq!(mosaic.white_balance_gains(), Some(gains(&colors)));
    assert_eq!(mosaic.damage(), Some(&damage));
}

#[test]
fn a_tile_that_a_getter_lends_lasts_as_long_as_the_mosaic() {
    let mut mosaic = mosaic(2, 2);
    mosaic.set_black_levels(level(3.0));
    mosaic.set_recorded_black_levels(level(12.0));
    // Each is a slice of a tile that no variable holds.
    let colors = mosaic.pattern().colors();
    let black = mosaic.black_levels().unwrap().levels();
    let recorded = mosaic.recorded_black_levels().unwrap().levels();
    assert_eq!(colors.len(), 4);
    assert_eq!((black, recorded), (&[3.0][..], &[12.0][..]));
}

#[test]
fn setting_one_level_of_a_pair_leaves_the_other_unset() {
    let mut black = mosaic(2, 2);
    black.set_black_levels(level(1.0));
    assert_eq!(black.recorded_black_levels(), None);
    let mut recorded = mosaic(2, 2);
    recorded.set_recorded_black_levels(level(1.0));
    assert_eq!(recorded.black_levels(), None);
    let mut white = mosaic(2, 2);
    white.set_white_level(1.0).unwrap();
    assert_eq!(white.recorded_white_level(), None);
    let mut recorded = mosaic(2, 2);
    recorded.set_recorded_white_level(1.0).unwrap();
    assert_eq!(recorded.white_level(), None);
}

#[test]
fn a_refused_value_leaves_the_mosaic_as_it_was() {
    use CfaColor::{Blue, Green, Red};
    let mut mosaic = mosaic(4, 2);
    mosaic.set_active_area(rectangle(1, 0, 3, 2)).unwrap();
    mosaic.set_default_crop(rectangle(1, 0, 2, 2)).unwrap();
    mosaic.set_white_level(3840.0).unwrap();
    mosaic.set_recorded_white_level(15360.0).unwrap();
    let white = gains(&[Red, Green, Blue]);
    mosaic.set_white_balance_gains(white).unwrap();
    mosaic.set_damage(RawDamage::new(1, 2).unwrap()).unwrap();
    let before = mosaic.clone();
    assert!(mosaic.set_active_area(rectangle(2, 0, 3, 2)).is_err());
    assert!(mosaic.set_default_crop(rectangle(1, 0, 4, 2)).is_err());
    assert!(mosaic.set_white_level(0.0).is_err());
    assert!(mosaic.set_recorded_white_level(-1.0).is_err());
    assert!(mosaic.set_white_balance_gains(gains(&[Red])).is_err());
    assert!(mosaic.set_damage(RawDamage::new(4, 5).unwrap()).is_err());
    assert_eq!(mosaic, before);
}

#[test]
fn taking_the_samples_out_copies_nothing() {
    let numbers = vec![1, 2, 3, 4];
    let address = numbers.as_ptr();
    let mosaic = Mosaic::new(size(2, 2), Samples::U16(numbers), 14, rggb()).unwrap();
    let Samples::U16(numbers) = mosaic.into_samples();
    assert_eq!(numbers.as_ptr(), address);
}

#[test]
fn a_mosaic_is_refused_by_its_first_broken_rule() {
    let new = |sides, samples, bit_depth| {
        Mosaic::new(sides, Samples::U16(samples), bit_depth, rggb()).err()
    };
    // Each row breaks its own rule and every one after it.
    for (sides, samples, bit_depth, error) in [
        (size(0, 2), vec![9], 0, ValueError::ZeroGridSide),
        (size(2, 2), vec![9], 0, ValueError::SampleCountMismatch),
        (size(2, 1), vec![9, 9], 0, ValueError::BitDepthOutOfRange),
        (size(2, 1), vec![9, 9], 17, ValueError::BitDepthOutOfRange),
        (
            size(2, 1),
            vec![9, 9],
            u32::MAX,
            ValueError::BitDepthOutOfRange,
        ),
        (size(2, 1), vec![7, 8], 3, ValueError::SampleAboveBitDepth),
    ] {
        assert_eq!(new(sides, samples, bit_depth), Some(error));
    }
}

#[test]
fn a_sample_fits_when_it_is_below_two_to_the_bit_depth() {
    for bit_depth in 1..=16 {
        let largest = u16::try_from((1_u32 << bit_depth) - 1).unwrap();
        let new = |sample| {
            Mosaic::new(size(2, 1), Samples::U16(vec![0, sample]), bit_depth, rggb()).err()
        };
        assert_eq!(new(largest), None, "{bit_depth}");
        if let Some(above) = largest.checked_add(1) {
            let error = Some(ValueError::SampleAboveBitDepth);
            assert_eq!(new(above), error, "{bit_depth}");
        }
    }
}

#[test]
fn a_rectangle_may_touch_every_edge_of_the_grid() {
    for rectangle in [
        rectangle(0, 0, 4, 2),
        rectangle(3, 1, 1, 1),
        rectangle(1, 0, 3, 2),
    ] {
        let mut cropped = mosaic(4, 2);
        cropped.set_default_crop(rectangle).unwrap();
        assert_eq!(cropped.default_crop(), Some(rectangle), "{rectangle}");
        let mut masked = mosaic(4, 2);
        masked.set_active_area(rectangle).unwrap();
        assert_eq!(masked.active_area(), Some(rectangle), "{rectangle}");
    }
}

#[test]
fn a_rectangle_off_the_grid_or_empty_is_refused() {
    for (rectangle, error) in [
        // One pixel past the right edge, and past the bottom one.
        (rectangle(1, 0, 4, 2), ValueError::RectangleOffGrid),
        (rectangle(0, 1, 4, 2), ValueError::RectangleOffGrid),
        // A corner outside, and sums that a u32 cannot hold.
        (rectangle(4, 0, 1, 1), ValueError::RectangleOffGrid),
        (rectangle(u32::MAX, 0, 2, 1), ValueError::RectangleOffGrid),
        (rectangle(0, 1, 1, u32::MAX), ValueError::RectangleOffGrid),
        // Empty, and off the grid too: the side comes first.
        (rectangle(9, 9, 0, 1), ValueError::ZeroRectangleSide),
        (rectangle(9, 9, 1, 0), ValueError::ZeroRectangleSide),
    ] {
        let cropped = mosaic(4, 2).set_default_crop(rectangle);
        assert_eq!(cropped, Err(error), "{rectangle}");
        let masked = mosaic(4, 2).set_active_area(rectangle);
        assert_eq!(masked, Err(error), "{rectangle}");
    }
}

#[test]
fn a_white_level_not_above_zero_or_not_finite_is_refused() {
    let error = Some(ValueError::WhiteLevelOutOfRange);
    for level in [0.0, -0.0, -1.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        assert_eq!(mosaic(2, 2).set_white_level(level).err(), error, "{level}");
        let recorded = mosaic(2, 2).set_recorded_white_level(level).err();
        assert_eq!(recorded, error, "{level}");
    }
}

#[test]
fn gains_must_cover_the_colors_of_the_pattern() {
    use CfaColor::{Blue, Cyan, Green, Magenta, Red, Yellow};
    let set = |colors: &[CfaColor]| mosaic(2, 2).set_white_balance_gains(gains(colors)).err();
    let error = Some(ValueError::NoGainForColor);
    assert_eq!(set(&[]), error);
    assert_eq!(set(&[Red, Green]), error);
    assert_eq!(set(&[Green, Blue]), error);
    assert_eq!(set(&[Cyan, Magenta, Yellow]), error);
    assert_eq!(set(&[Red, Green, Blue]), None);
    // A gain for a color the pattern does not have is kept.
    let more = gains(&[Red, Green, Blue, Cyan]);
    let mut balanced = mosaic(2, 2);
    balanced.set_white_balance_gains(more).unwrap();
    assert_eq!(balanced.white_balance_gains(), Some(more));
}

#[test]
fn damage_to_more_samples_than_there_are_is_refused() {
    let set = |out_of_range, missing| {
        let damage = RawDamage::new(out_of_range, missing).unwrap();
        mosaic(4, 2).set_damage(damage).err()
    };
    let error = Some(ValueError::DamagedSamplesOutOfRange);
    assert_eq!(set(8, 0), None);
    assert_eq!(set(3, 5), None);
    assert_eq!(set(4, 5), error);
    assert_eq!(set(0, 9), error);
    // A sum that a u64 cannot hold.
    assert_eq!(set(u64::MAX, 1), error);
}

#[test]
fn debug_of_a_million_samples_is_short() {
    let printed = format!("{:?}", mosaic(1000, 1000));
    assert!(printed.contains("U16 { len: 1000000, .. }"), "{printed}");
    assert!(printed.len() < 600, "{} bytes", printed.len());
}
