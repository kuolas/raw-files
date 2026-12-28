// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::Point;
use crate::testing::size;

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<Monochrome>();

/// An image of `width` by `height` whose samples are all 1, at 14 bits.
fn image(width: u32, height: u32) -> Monochrome {
    let samples = vec![1; (width * height) as usize];
    Monochrome::new(size(width, height), Samples::U16(samples), 14).unwrap()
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

/// An image of 4 by 2 with every optional value set. The levels of a pair
/// differ, so that a swap shows.
fn full() -> Monochrome {
    let mut image = image(4, 2);
    image.set_active_area(rectangle(1, 0, 3, 2)).unwrap();
    image.set_default_crop(rectangle(1, 0, 2, 2)).unwrap();
    image.set_black_levels(level(128.0));
    image.set_recorded_black_levels(level(512.0));
    image.set_white_level(3840.0).unwrap();
    image.set_recorded_white_level(15360.0).unwrap();
    image.set_damage(RawDamage::new(1, 2).unwrap()).unwrap();
    image
}

#[test]
fn a_new_image_holds_what_it_was_given_and_nothing_else() {
    let samples = Samples::U16(vec![1, 2, 3, 4, 5, 16383]);
    let image = Monochrome::new(size(3, 2), samples.clone(), 14).unwrap();
    assert_eq!(image.size(), size(3, 2));
    assert_eq!(image.bit_depth(), 14);
    assert_eq!(image.samples(), &samples);
    assert_eq!(image.active_area(), None);
    assert_eq!(image.default_crop(), None);
    assert_eq!(image.black_levels(), None);
    assert_eq!(image.recorded_black_levels(), None);
    assert_eq!(image.white_level(), None);
    assert_eq!(image.recorded_white_level(), None);
    assert_eq!(image.damage(), None);
    assert_eq!(image.into_samples(), samples);
}

#[test]
fn every_optional_value_is_read_back_from_its_own_getter() {
    let image = full();
    assert_eq!(image.active_area(), Some(rectangle(1, 0, 3, 2)));
    assert_eq!(image.default_crop(), Some(rectangle(1, 0, 2, 2)));
    assert_eq!(image.black_levels(), Some(&level(128.0)));
    assert_eq!(image.recorded_black_levels(), Some(&level(512.0)));
    assert_eq!(image.white_level(), Some(3840.0));
    assert_eq!(image.recorded_white_level(), Some(15360.0));
    assert_eq!(image.damage(), Some(&RawDamage::new(1, 2).unwrap()));
}

#[test]
fn setting_one_level_of_a_pair_leaves_the_other_unset() {
    let mut levels = image(1, 1);
    levels.set_black_levels(level(1.0));
    levels.set_white_level(1.0).unwrap();
    assert_eq!(levels.recorded_black_levels(), None);
    assert_eq!(levels.recorded_white_level(), None);
    let mut recorded = image(1, 1);
    recorded.set_recorded_black_levels(level(1.0));
    recorded.set_recorded_white_level(1.0).unwrap();
    assert_eq!(recorded.black_levels(), None);
    assert_eq!(recorded.white_level(), None);
}

#[test]
fn a_refused_value_leaves_the_image_as_it_was() {
    let mut image = full();
    let before = image.clone();
    let off = Err(ValueError::RectangleOffGrid);
    assert_eq!(image.set_active_area(rectangle(2, 0, 3, 2)), off);
    assert_eq!(image.set_default_crop(rectangle(1, 0, 4, 2)), off);
    let empty = Err(ValueError::ZeroRectangleSide);
    assert_eq!(image.set_active_area(rectangle(9, 0, 0, 2)), empty);
    assert_eq!(image.set_default_crop(rectangle(9, 0, 4, 0)), empty);
    let level = Err(ValueError::WhiteLevelOutOfRange);
    assert_eq!(image.set_white_level(0.0), level);
    assert_eq!(image.set_recorded_white_level(f32::NAN), level);
    let damage = RawDamage::new(4, 5).unwrap();
    let error = Err(ValueError::DamagedSamplesOutOfRange);
    assert_eq!(image.set_damage(damage), error);
    assert_eq!(image, before);
}

#[test]
fn an_image_is_refused_by_its_first_broken_rule() {
    let new =
        |sides, samples, bit_depth| Monochrome::new(sides, Samples::U16(samples), bit_depth).err();
    // Each row breaks its own rule and every one after it.
    for (sides, samples, bit_depth, error) in [
        (size(0, 2), vec![9], 0, ValueError::ZeroGridSide),
        (size(2, 2), vec![9], 0, ValueError::SampleCountMismatch),
        (size(2, 1), vec![9, 9], 17, ValueError::BitDepthOutOfRange),
        (size(2, 1), vec![7, 8], 3, ValueError::SampleAboveBitDepth),
    ] {
        assert_eq!(new(sides, samples, bit_depth), Some(error));
    }
}

#[test]
fn taking_the_samples_out_copies_nothing() {
    let numbers = vec![1, 2, 3, 4];
    let address = numbers.as_ptr();
    let image = Monochrome::new(size(2, 2), Samples::U16(numbers), 14).unwrap();
    let Samples::U16(numbers) = image.into_samples();
    assert_eq!(numbers.as_ptr(), address);
}

#[test]
fn debug_of_a_million_samples_is_short() {
    let printed = format!("{:?}", image(1000, 1000));
    assert!(printed.contains("U16 { len: 1000000, .. }"), "{printed}");
    assert!(printed.len() < 600, "{} bytes", printed.len());
}
