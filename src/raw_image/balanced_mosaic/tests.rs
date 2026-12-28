// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;
use crate::{BlackLevels, Point};

use CfaColor::{Blue, Cyan, Green, Magenta, Red, Yellow};

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<BalancedMosaic>();

/// The limits every test uses that is not about them.
fn limits() -> Limits {
    Limits::default()
}

/// Gains that differ by color, for every color there is.
fn white() -> WhiteBalanceGains {
    [
        (Red, 2.5),
        (Green, 1.0),
        (Blue, 1.5),
        (Cyan, 1.25),
        (Magenta, 1.75),
        (Yellow, 0.75),
    ]
    .into_iter()
    .fold(WhiteBalanceGains::default(), |gains, (color, gain)| {
        gains.with_gain(color, gain).unwrap()
    })
}

/// A 2 x 2 tile of `colors`.
fn pattern(colors: [CfaColor; 4]) -> CfaPattern {
    CfaPattern::new(size(2, 2), &colors).unwrap()
}

/// A mosaic of `samples` at 16 bits with no level, behind red, green, green
/// and blue.
fn bare(sides: Size, samples: Vec<u16>) -> Mosaic {
    let pattern = pattern([Red, Green, Green, Blue]);
    Mosaic::new(sides, Samples::U16(samples), 16, pattern).unwrap()
}

/// `mosaic` with one black level for the whole grid, and a white one.
fn with_levels(mut mosaic: Mosaic, black: f32, white: f32) -> Mosaic {
    mosaic.set_black_levels(BlackLevels::new(size(1, 1), &[black]).unwrap());
    mosaic.set_white_level(white).unwrap();
    mosaic
}

/// The samples of the tests by place. The black level is 256, 512, 128 and
/// 384 at the four places of its tile, and white is 1536. The first two rows
/// hold a sample at the black level and one at the white level of each place.
const SAMPLES: [u16; 16] = [
    256, 512, 1536, 1536, //
    128, 384, 1536, 1536, //
    768, 1024, 0, 0, //
    640, 896, 2048, 2048,
];

/// Every phase of the commonest pattern, and one of four colors, with what
/// [`SAMPLES`] become. The numbers were worked out in exact fractions, apart
/// from raw-files, and an `f32` holds each exactly.
const BALANCED: [([CfaColor; 4], [f32; 16]); 5] = [
    (
        [Red, Green, Green, Blue],
        [
            0.0, 0.0, 3.125, 1.0, //
            0.0, 0.0, 1.375, 1.6875, //
            1.25, 0.5, -0.625, -0.5, //
            0.5, 0.75, 1.875, 2.4375,
        ],
    ),
    (
        [Green, Red, Blue, Green],
        [
            0.0, 0.0, 1.25, 2.5, //
            0.0, 0.0, 2.0625, 1.125, //
            0.5, 1.25, -0.25, -1.25, //
            0.75, 0.5, 2.8125, 1.625,
        ],
    ),
    (
        [Green, Blue, Red, Green],
        [
            0.0, 0.0, 1.25, 1.5, //
            0.0, 0.0, 3.4375, 1.125, //
            0.5, 0.75, -0.25, -0.75, //
            1.25, 0.5, 4.6875, 1.625,
        ],
    ),
    (
        [Blue, Green, Green, Red],
        [
            0.0, 0.0, 1.875, 1.0, //
            0.0, 0.0, 1.375, 2.8125, //
            0.75, 0.5, -0.375, -0.5, //
            0.5, 1.25, 1.875, 4.0625,
        ],
    ),
    (
        [Cyan, Yellow, Green, Magenta],
        [
            0.0, 0.0, 1.5625, 0.75, //
            0.0, 0.0, 1.375, 1.96875, //
            0.625, 0.375, -0.3125, -0.375, //
            0.5, 0.875, 1.875, 2.84375,
        ],
    ),
];

#[test]
fn every_sample_goes_by_the_black_of_its_place_and_the_gain_of_its_color() {
    let black = BlackLevels::new(size(2, 2), &[256.0, 512.0, 128.0, 384.0]).unwrap();
    for (colors, expected) in BALANCED {
        let samples = Samples::U16(SAMPLES.to_vec());
        let mut mosaic = Mosaic::new(size(4, 4), samples, 16, pattern(colors)).unwrap();
        mosaic.set_black_levels(black.clone());
        mosaic.set_white_level(1536.0).unwrap();
        let balanced = mosaic.balanced(&white(), &limits()).unwrap();
        assert_eq!(balanced.samples(), expected, "{colors:?}");
    }
}

#[test]
fn black_is_zero_and_white_the_gain_to_the_last_bit() {
    // From 512 to 16383, a factor of gain by range misses the gains of red
    // and blue by their last bit.
    let gains = WhiteBalanceGains::default()
        .with_gain(Red, 1.9375)
        .and_then(|gains| gains.with_gain(Green, 1.1))
        .and_then(|gains| gains.with_gain(Blue, 1.9492188))
        .unwrap();
    for (black, white) in [(512_u16, 16383_u16), (1008, 15892), (0, 4095), (127, 3827)] {
        let samples = [
            [black; 4],
            [white; 4],
            [black - black.min(1); 4],
            [white + 1; 4],
        ]
        .concat();
        let mosaic = with_levels(bare(size(2, 8), samples), black.into(), white.into());
        let balanced = mosaic.balanced(&gains, &limits()).unwrap();
        let gains = [Red, Green, Green, Blue].map(|color| gains.gain(color).unwrap());
        let label = format!("{black} to {white}");
        assert_eq!(balanced.samples()[..4], [0.0; 4], "{label}");
        assert_eq!(balanced.samples()[4..8], gains, "{label}");
        for (index, gain) in gains.into_iter().enumerate() {
            assert!(balanced.samples()[8 + index] < f32::from(u8::from(black == 0)));
            assert!(balanced.samples()[12 + index] > gain, "{label}");
        }
    }
}

#[test]
fn tiles_of_any_sides_repeat_over_the_whole_grid() {
    // A tile of 5 colors a row and one of 6 by 4 levels, over a grid
    // wider and higher than the 60 places after which they repeat.
    let colors = [
        Red, Green, Blue, Cyan, Magenta, Yellow, Red, Red, Green, Blue,
    ];
    let pattern = CfaPattern::new(size(5, 2), &colors).unwrap();
    let levels: Vec<f32> = (0_u8..24).map(f32::from).collect();
    let black = BlackLevels::new(size(6, 4), &levels).unwrap();
    let sides = size(151, 130);
    let samples: Vec<u16> = (0..151 * 130).collect();
    let numbers = Samples::U16(samples.clone());
    let mut mosaic = Mosaic::new(sides, numbers, 16, pattern.clone()).unwrap();
    mosaic.set_black_levels(black.clone());
    mosaic.set_white_level(1047.0).unwrap();
    let balanced = mosaic.balanced(&white(), &limits()).unwrap();
    assert_eq!(balanced.samples().len(), samples.len());
    let mut index = 0;
    for y in 0..130 {
        for x in 0..151 {
            // White less the largest black is 1024, so the numbers are exact.
            let gain = white().gain(pattern.color_at(x, y)).unwrap();
            let expected = (f32::from(samples[index]) - black.level_at(x, y)) * gain / 1024.0;
            assert_eq!(balanced.samples()[index], expected, "({x}, {y})");
            index += 1;
        }
    }
}

#[test]
fn differences_by_column_and_row_count_in_every_place_and_in_the_scale() {
    // Wider and higher than the 60 places after which tiles repeat, with
    // lists that end before the grid does.
    let sides = size(151, 70);
    let columns: Vec<f32> = (0_u8..131).map(|x| f32::from(x % 7) - 8.0).collect();
    let rows: Vec<f32> = (0_u8..65).map(|y| f32::from(y % 5) * 0.5).collect();
    let tile = BlackLevels::new(size(2, 2), &[8.0, 24.0, 16.0, 40.0]).unwrap();
    let black = tile.with_column_deltas(&columns).unwrap();
    let black = black.with_row_deltas(&rows).unwrap();
    // 40 of the tile, 0 of a column past its list, and 2 of a row.
    let largest = 42.0;
    let samples: Vec<u16> = (0..151 * 70).collect();
    let mut mosaic = bare(sides, samples.clone());
    mosaic.set_black_levels(black.clone());
    mosaic.set_white_level(largest + 1024.0).unwrap();
    let balanced = mosaic.balanced(&white(), &limits()).unwrap();
    let mut index = 0;
    for y in 0..70 {
        for x in 0..151 {
            // The numbers are exact: each is a few binary digits long.
            let gain = white().gain(mosaic.pattern().color_at(x, y)).unwrap();
            let expected = (f32::from(samples[index]) - black.level_at(x, y)) / 1024.0 * gain;
            assert_eq!(balanced.samples()[index], expected, "({x}, {y})");
            index += 1;
        }
    }
}

#[test]
fn differences_by_row_alone_count_and_so_do_those_by_column_alone() {
    let one = || BlackLevels::new(size(1, 1), &[1.0]).unwrap();
    let balanced = |black: BlackLevels| {
        let mut mosaic = bare(size(2, 2), vec![9; 4]);
        mosaic.set_black_levels(black);
        mosaic.set_white_level(9.0).unwrap();
        mosaic.balanced(&white(), &limits()).unwrap().into_samples()
    };
    // From 5, the largest level, to 9.
    let rows = one().with_row_deltas(&[4.0, 0.0]).unwrap();
    assert_eq!(balanced(rows), [2.5, 1.0, 2.0, 3.0]);
    let columns = one().with_column_deltas(&[4.0, 0.0]).unwrap();
    assert_eq!(balanced(columns), [2.5, 2.0, 1.0, 3.0]);
}

#[test]
fn the_scale_starts_from_the_largest_level_of_the_grid() {
    let one = BlackLevels::new(size(1, 1), &[10.0]).unwrap();
    // Every column and row of the grid is below the tile's own level.
    let lower = one.with_column_deltas(&[-2.0, -3.0]).unwrap();
    let lower = lower.with_row_deltas(&[-1.0, -1.0]).unwrap();
    let mut mosaic = bare(size(2, 2), vec![9; 4]);
    mosaic.set_black_levels(lower);
    // Below 10, and above the 7 of the first place.
    mosaic.set_white_level(9.0).unwrap();
    let balanced = mosaic.balanced(&white(), &limits()).unwrap();
    assert_eq!(balanced.samples(), [2.5, 1.5, 1.0, 2.25]);
    // The part that light reached says nothing of the scale.
    let mut masked = mosaic.clone();
    let area = Rectangle {
        top_left: Point { x: 1, y: 0 },
        size: size(1, 2),
    };
    masked.set_active_area(area).unwrap();
    let same = masked.balanced(&white(), &limits()).unwrap();
    assert_eq!(same.samples(), balanced.samples());
    mosaic.set_white_level(7.0).unwrap();
    let refused = mosaic.balanced(&white(), &limits()).err();
    assert_eq!(refused, Some(ValueError::WhiteLevelNotAboveBlack));
}

#[test]
fn a_level_that_no_place_of_a_small_grid_has_does_not_count() {
    let tile = BlackLevels::new(size(2, 1), &[1.0, 100.0]).unwrap();
    let mut mosaic = bare(size(1, 2), vec![9, 17]);
    mosaic.set_black_levels(tile);
    mosaic.set_white_level(17.0).unwrap();
    let balanced = mosaic.balanced(&white(), &limits()).unwrap();
    assert_eq!(balanced.samples(), [1.25, 1.0]);
}

#[test]
fn levels_below_zero_and_the_largest_there_are_give_no_nan() {
    let zero = BlackLevels::new(size(1, 1), &[0.0]).unwrap();
    for (delta, white_level) in [(-4.0, 4.0), (f32::MIN, 4.0), (f32::MIN, f32::MAX)] {
        let black = zero.clone().with_column_deltas(&[delta, delta]).unwrap();
        let mut mosaic = bare(size(2, 2), vec![0, 4, 5, u16::MAX]);
        mosaic.set_black_levels(black);
        mosaic.set_white_level(white_level).unwrap();
        let balanced = mosaic.balanced(&white(), &limits()).unwrap();
        assert!(balanced.samples().iter().all(|sample| !sample.is_nan()));
        if white_level == 4.0 {
            assert!(balanced.samples()[1] >= 1.0, "{delta}");
        }
    }
}

#[test]
fn what_describes_the_samples_is_the_mosaics() {
    let crop = Rectangle {
        top_left: Point { x: 1, y: 0 },
        size: size(2, 2),
    };
    let area = Rectangle {
        top_left: Point { x: 1, y: 0 },
        size: size(3, 2),
    };
    let damage = RawDamage::new(1, 2).unwrap().with_offset(77);
    let bare = with_levels(bare(size(4, 2), vec![9; 8]), 1.0, 17.0);
    let plain = bare.balanced(&white(), &limits()).unwrap();
    assert_eq!(plain.layout(), CfaLayout::Rectangular);
    assert_eq!(plain.active_area(), None);
    assert_eq!(plain.default_crop(), None);
    assert_eq!(plain.damage(), None);

    let mut mosaic = bare;
    mosaic.set_layout(CfaLayout::StaggeredH);
    mosaic.set_active_area(area).unwrap();
    mosaic.set_default_crop(crop).unwrap();
    mosaic.set_damage(damage.clone()).unwrap();
    let balanced = mosaic.balanced(&white(), &limits()).unwrap();
    assert_eq!(balanced.size(), size(4, 2));
    assert_eq!(balanced.pattern(), mosaic.pattern());
    assert_eq!(balanced.layout(), CfaLayout::StaggeredH);
    assert_eq!(balanced.active_area(), Some(area));
    assert_eq!(balanced.default_crop(), Some(crop));
    assert_eq!(balanced.damage(), Some(&damage));
}

#[test]
fn a_clip_point_is_the_gain_of_a_color_the_pattern_has() {
    let mosaic = with_levels(bare(size(2, 2), vec![9; 4]), 1.0, 17.0);
    let balanced = mosaic.balanced(&white(), &limits()).unwrap();
    assert_eq!(balanced.clip_point(Red), Some(2.5));
    assert_eq!(balanced.clip_point(Green), Some(1.0));
    assert_eq!(balanced.clip_point(Blue), Some(1.5));
    // The gains given have one for each of these too.
    for color in [Cyan, Magenta, Yellow] {
        assert_eq!(balanced.clip_point(color), None, "{color}");
    }
}

#[test]
fn a_recorded_level_or_gain_is_never_taken_for_one_to_balance_with() {
    let level = BlackLevels::new(size(1, 1), &[1.0]).unwrap();
    let mut mosaic = bare(size(2, 2), vec![9; 4]);
    mosaic.set_recorded_black_levels(level.clone());
    mosaic.set_recorded_white_level(17.0).unwrap();
    mosaic.set_white_balance_gains(white()).unwrap();
    let refused = |mosaic: &Mosaic, gains| mosaic.balanced(&gains, &limits()).err();
    assert_eq!(refused(&mosaic, white()), Some(ValueError::NoBlackLevels));
    mosaic.set_black_levels(level);
    assert_eq!(refused(&mosaic, white()), Some(ValueError::NoWhiteLevel));
    mosaic.set_white_level(17.0).unwrap();
    let none = WhiteBalanceGains::default();
    assert_eq!(refused(&mosaic, none), Some(ValueError::NoGainForColor));
}

#[test]
fn a_mosaic_is_refused_by_its_first_broken_rule() {
    let bare = bare(size(2, 2), vec![9; 4]);
    let black = BlackLevels::new(size(2, 1), &[1.0, 8.0]).unwrap();
    // No blue.
    let gains = WhiteBalanceGains::default()
        .with_gain(Red, 1.0)
        .and_then(|gains| gains.with_gain(Green, 1.0))
        .unwrap();
    let tight = limits().with_max_raw_image_bytes(15);
    let mut only_black = bare.clone();
    only_black.set_black_levels(black);
    let mut white_too_low = only_black.clone();
    white_too_low.set_white_level(8.0).unwrap();
    // Each row breaks its own rule and every one after it that it can.
    for (mosaic, white, limits, error) in [
        (bare.clone(), gains, tight, ValueError::NoBlackLevels),
        (only_black, gains, tight, ValueError::NoWhiteLevel),
        (
            // Above the first black level, and not above the largest.
            white_too_low,
            gains,
            tight,
            ValueError::WhiteLevelNotAboveBlack,
        ),
        (
            with_levels(bare.clone(), 8.0, 8.5),
            gains,
            tight,
            ValueError::NoGainForColor,
        ),
        (
            with_levels(bare, 8.0, 8.5),
            white(),
            tight,
            ValueError::BalancedMosaicAboveLimit,
        ),
    ] {
        assert_eq!(mosaic.balanced(&white, &limits).err(), Some(error));
    }
}

#[test]
fn balanced_samples_may_take_the_whole_cap_and_no_more() {
    // Six samples: 12 bytes in the mosaic, and 24 balanced.
    let mosaic = with_levels(bare(size(3, 2), vec![9; 6]), 1.0, 17.0);
    let under = |cap| {
        let limits = Limits::unlimited().with_max_raw_image_bytes(cap);
        mosaic.balanced(&white(), &limits).err()
    };
    assert_eq!(under(24), None);
    assert_eq!(under(23), Some(ValueError::BalancedMosaicAboveLimit));
    assert_eq!(under(12), Some(ValueError::BalancedMosaicAboveLimit));
    assert_eq!(under(u64::MAX), None);
}

#[test]
fn a_buffer_the_platform_cannot_give_is_refused_and_not_a_panic() {
    // More bytes than any allocation may take, and more than a u64 counts.
    for count in [usize::MAX / 8 + 1, usize::MAX / 4 + 1, usize::MAX] {
        let refused = buffer(count, &Limits::unlimited()).err();
        let error = ValueError::BalancedMosaicTooLargeForPlatform;
        assert_eq!(refused, Some(error), "{count}");
        // A cap comes first.
        let refused = buffer(count, &limits()).err();
        assert_eq!(refused, Some(ValueError::BalancedMosaicAboveLimit));
    }
}

#[test]
fn taking_the_samples_out_copies_nothing() {
    let mosaic = with_levels(bare(size(2, 2), vec![9; 4]), 1.0, 17.0);
    let balanced = mosaic.balanced(&white(), &limits()).unwrap();
    let address = balanced.samples().as_ptr();
    let samples = balanced.into_samples();
    assert_eq!(samples.as_ptr(), address);
    assert_eq!(samples, [1.25, 0.5, 0.5, 0.75]);
}

#[test]
fn debug_prints_no_sample() {
    let mosaic = with_levels(bare(size(1000, 1000), vec![9; 1_000_000]), 1.0, 17.0);
    let printed = format!("{:?}", mosaic.balanced(&white(), &limits()).unwrap());
    assert!(printed.starts_with("BalancedMosaic { size: "), "{printed}");
    assert!(printed.contains("Red: 2.5"), "{printed}");
    assert!(!printed.contains("Cyan"), "{printed}");
    assert!(printed.ends_with(", .. }"), "{printed}");
    assert!(printed.len() < 600, "{} bytes", printed.len());
}
