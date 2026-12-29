// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;
use crate::{Point, WhiteBalanceGains};

use CfaColor::{Blue, Cyan, Green, Red};

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<LinearRaw>();

const RGB: [CfaColor; 3] = [Red, Green, Blue];

/// An image of `width` by `height` of red, green and blue, whose samples are
/// all 1, at 14 bits.
fn image(width: u32, height: u32) -> LinearRaw {
    let samples = vec![1; (width * height * 3) as usize];
    LinearRaw::new(size(width, height), Samples::U16(samples), 14, &RGB).unwrap()
}

/// A rectangle of `width` by `height` whose top-left corner is at `x`, `y`.
fn rectangle(x: u32, y: u32, width: u32, height: u32) -> Rectangle {
    Rectangle {
        top_left: Point { x, y },
        size: size(width, height),
    }
}

/// One level for the whole grid, for each of `levels`.
fn black(levels: &[f32]) -> Vec<BlackLevels> {
    levels
        .iter()
        .map(|&level| BlackLevels::new(size(1, 1), &[level]).unwrap())
        .collect()
}

/// The gains of `colors`, each 1.5.
fn gains(colors: &[CfaColor]) -> WhiteBalanceGains {
    colors
        .iter()
        .fold(WhiteBalanceGains::default(), |gains, &color| {
            gains.with_gain(color, 1.5).unwrap()
        })
}

/// An image of 4 by 2 with every optional value set. The levels of a pair
/// differ, and so do those of the colors, so that a swap shows.
fn full() -> LinearRaw {
    let mut image = image(4, 2);
    image.set_active_area(rectangle(1, 0, 3, 2)).unwrap();
    image.set_default_crop(rectangle(1, 0, 2, 2)).unwrap();
    image.set_black_levels(black(&[1.0, 2.0, 3.0])).unwrap();
    let recorded = black(&[4.0, 5.0, 6.0]);
    image.set_recorded_black_levels(recorded).unwrap();
    image.set_white_levels(&[10.0, 11.0, 12.0]).unwrap();
    let recorded = [13.0, 14.0, 15.0];
    image.set_recorded_white_levels(&recorded).unwrap();
    image.set_white_balance_gains(gains(&RGB)).unwrap();
    image.set_damage(RawDamage::new(1, 2).unwrap()).unwrap();
    image
}

#[test]
fn a_new_image_holds_what_it_was_given_and_nothing_else() {
    let samples = Samples::U16(vec![1, 2, 3, 4, 5, 16383]);
    let image = LinearRaw::new(size(1, 2), samples.clone(), 14, &RGB).unwrap();
    assert_eq!(image.size(), size(1, 2));
    assert_eq!(image.bit_depth(), 14);
    assert_eq!(image.colors(), RGB);
    assert_eq!(image.samples(), &samples);
    assert_eq!(image.active_area(), None);
    assert_eq!(image.default_crop(), None);
    assert_eq!(image.black_levels(), None);
    assert_eq!(image.recorded_black_levels(), None);
    assert_eq!(image.white_levels(), None);
    assert_eq!(image.recorded_white_levels(), None);
    assert_eq!(image.white_balance_gains(), None);
    assert_eq!(image.damage(), None);
    assert_eq!(image.into_samples(), samples);
}

#[test]
fn every_optional_value_is_read_back_from_its_own_getter() {
    let image = full();
    assert_eq!(image.active_area(), Some(rectangle(1, 0, 3, 2)));
    assert_eq!(image.default_crop(), Some(rectangle(1, 0, 2, 2)));
    assert_eq!(image.black_levels(), Some(&black(&[1.0, 2.0, 3.0])[..]));
    let recorded = black(&[4.0, 5.0, 6.0]);
    assert_eq!(image.recorded_black_levels(), Some(&recorded[..]));
    assert_eq!(image.white_levels(), Some(&[10.0, 11.0, 12.0][..]));
    let recorded = [13.0, 14.0, 15.0];
    assert_eq!(image.recorded_white_levels(), Some(&recorded[..]));
    assert_eq!(image.white_balance_gains(), Some(gains(&RGB)));
    assert_eq!(image.damage(), Some(&RawDamage::new(1, 2).unwrap()));
}

#[test]
fn setting_one_level_of_a_pair_leaves_the_other_unset() {
    let mut levels = image(1, 1);
    levels.set_black_levels(black(&[1.0; 3])).unwrap();
    levels.set_white_levels(&[1.0; 3]).unwrap();
    assert_eq!(levels.recorded_black_levels(), None);
    assert_eq!(levels.recorded_white_levels(), None);
    let mut recorded = image(1, 1);
    let black = black(&[1.0; 3]);
    recorded.set_recorded_black_levels(black).unwrap();
    recorded.set_recorded_white_levels(&[1.0; 3]).unwrap();
    assert_eq!(recorded.black_levels(), None);
    assert_eq!(recorded.white_levels(), None);
}

#[test]
fn a_refused_value_leaves_the_image_as_it_was() {
    let mut image = full();
    let before = image.clone();
    assert!(image.set_active_area(rectangle(2, 0, 3, 2)).is_err());
    assert!(image.set_default_crop(rectangle(1, 0, 4, 2)).is_err());
    assert!(image.set_black_levels(black(&[1.0])).is_err());
    assert!(image.set_recorded_black_levels(black(&[1.0])).is_err());
    assert!(image.set_white_levels(&[1.0, 1.0, 0.0]).is_err());
    let recorded = [1.0, 1.0, f32::NAN];
    assert!(image.set_recorded_white_levels(&recorded).is_err());
    assert!(image.set_white_balance_gains(gains(&[Red])).is_err());
    let damage = RawDamage::new(12, 13).unwrap();
    assert!(image.set_damage(damage).is_err());
    assert_eq!(image, before);
}

#[test]
fn an_image_is_refused_by_its_first_broken_rule() {
    let new = |sides, samples, bit_depth, colors: &[CfaColor]| {
        LinearRaw::new(sides, Samples::U16(samples), bit_depth, colors).err()
    };
    // Each row breaks its own rule and every one after it that it can.
    for (sides, samples, bit_depth, colors, error) in [
        (size(0, 1), vec![9], 0, &[][..], ValueError::ZeroGridSide),
        (size(1, 0), vec![9], 0, &[], ValueError::ZeroGridSide),
        (
            size(1, 1),
            vec![9],
            0,
            &[],
            ValueError::ColorsPerPixelOutOfRange,
        ),
        (
            size(1, 1),
            vec![9],
            0,
            &[Red; 5],
            ValueError::ColorsPerPixelOutOfRange,
        ),
        // One sample a pixel, where there are three colors.
        (
            size(1, 1),
            vec![9],
            0,
            &RGB,
            ValueError::SampleCountMismatch,
        ),
        (
            size(1, 1),
            vec![9; 3],
            0,
            &RGB,
            ValueError::BitDepthOutOfRange,
        ),
        (
            size(1, 1),
            vec![9; 3],
            17,
            &RGB,
            ValueError::BitDepthOutOfRange,
        ),
        (
            size(1, 1),
            vec![7, 7, 8],
            3,
            &RGB,
            ValueError::SampleAboveBitDepth,
        ),
    ] {
        assert_eq!(new(sides, samples, bit_depth, colors), Some(error));
    }
    // These sides have 2 to the power of 62 places and one more. Four times as
    // many is more than a `u64` counts, which would wrap around to 4.
    let sides = size((1 << 31) - (1 << 16) + 1, (1 << 31) + (1 << 16) + 1);
    assert_eq!(sides.area(), (1 << 62) + 1);
    let refused = new(sides, vec![9; 4], 14, &[Red; 4]);
    assert_eq!(refused, Some(ValueError::SampleCountMismatch));
}

#[test]
fn a_pixel_has_one_to_four_colors_and_one_can_be_there_twice() {
    for colors in [&[Green][..], &[Red, Cyan], &RGB, &[Red, Green, Green, Blue]] {
        let samples = Samples::U16(vec![1; 2 * colors.len()]);
        let mut image = LinearRaw::new(size(2, 1), samples, 14, colors).unwrap();
        assert_eq!(image.colors(), colors);
        let levels = vec![1.0; colors.len()];
        image.set_white_levels(&levels).unwrap();
        image.set_black_levels(black(&levels)).unwrap();
        image.set_white_balance_gains(gains(colors)).unwrap();
    }
}

#[test]
fn levels_are_one_for_each_sample_of_a_pixel() {
    let error = Err(ValueError::LevelsPerPixelMismatch);
    for count in [0, 1, 2, 4] {
        let levels = vec![1.0; count];
        let mut image = image(2, 1);
        assert_eq!(image.set_black_levels(black(&levels)), error);
        assert_eq!(image.set_recorded_black_levels(black(&levels)), error);
        assert_eq!(image.set_white_levels(&levels), error);
        assert_eq!(image.set_recorded_white_levels(&levels), error);
    }
    // The count comes before the levels.
    assert_eq!(image(1, 1).set_white_levels(&[0.0]), error);
}

#[test]
fn a_white_level_not_above_zero_or_not_finite_is_refused() {
    let error = Err(ValueError::WhiteLevelOutOfRange);
    for level in [0.0, -1.0, f32::INFINITY, f32::NAN] {
        // In the last place, so that every one is looked at.
        let levels = [1.0, 1.0, level];
        assert_eq!(image(1, 1).set_white_levels(&levels), error, "{level}");
        let recorded = image(1, 1).set_recorded_white_levels(&levels);
        assert_eq!(recorded, error, "{level}");
    }
}

#[test]
fn rectangles_are_held_to_the_grid_of_pixels() {
    // Three samples a pixel make no more columns.
    for (rectangle, error) in [
        (rectangle(0, 0, 4, 2), None),
        (rectangle(1, 0, 4, 2), Some(ValueError::RectangleOffGrid)),
        (rectangle(0, 1, 4, 2), Some(ValueError::RectangleOffGrid)),
        (rectangle(9, 9, 0, 1), Some(ValueError::ZeroRectangleSide)),
    ] {
        let area = image(4, 2).set_active_area(rectangle).err();
        assert_eq!(area, error, "{rectangle}");
        let crop = image(4, 2).set_default_crop(rectangle).err();
        assert_eq!(crop, error, "{rectangle}");
    }
}

#[test]
fn gains_must_cover_the_colors() {
    let set = |colors: &[CfaColor]| image(1, 1).set_white_balance_gains(gains(colors));
    let error = Err(ValueError::NoGainForColor);
    assert_eq!(set(&[Red, Green]), error);
    assert_eq!(set(&[Green, Blue, Cyan]), error);
    assert_eq!(set(&[Red, Green, Blue, Cyan]), Ok(()));
}

#[test]
fn damage_counts_every_sample_of_a_pixel() {
    let set = |out_of_range, missing| {
        let damage = RawDamage::new(out_of_range, missing).unwrap();
        image(4, 2).set_damage(damage).err()
    };
    let error = Some(ValueError::DamagedSamplesOutOfRange);
    assert_eq!(set(20, 4), None);
    assert_eq!(set(20, 5), error);
}

#[test]
fn taking_the_samples_out_copies_nothing() {
    let numbers = vec![1, 2, 3];
    let address = numbers.as_ptr();
    let image = LinearRaw::new(size(1, 1), Samples::U16(numbers), 14, &RGB).unwrap();
    let Samples::U16(numbers) = image.into_samples();
    assert_eq!(numbers.as_ptr(), address);
}

#[test]
fn debug_of_a_million_samples_is_short() {
    let printed = format!("{:?}", image(1000, 1000));
    assert!(printed.contains("U16 { len: 3000000, .. }"), "{printed}");
    assert!(printed.len() < 600, "{} bytes", printed.len());
}
