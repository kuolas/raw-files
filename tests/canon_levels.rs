// SPDX-License-Identifier: GPL-3.0-or-later

//! The levels and the white balance's gains of a CR2's mosaic, read by
//! `CameraFile::read_raw_frame` from tiny files built in code ([`support::cr2`]).
//!
//! Canon's ColorData records the black level in up to two ways. The level of each color is
//! given at its places, and one number for the whole grid is given to develop with. The
//! white level is given as recorded alone, so a mosaic is balanced once a program has set
//! one. The gains are ColorData's, or those of a record of the PowerShot G9. A multiple
//! exposure has none. A record that is missing, or of a layout that no file shows, costs
//! its own values and nothing else of the image.

mod support;

use raw_files::{
    BlackLevels, CameraFile, CfaColor, Limits, Mosaic, RawImage, Size, ValueError,
    WhiteBalanceGains,
};
use support::canon::{
    COLOR_DATA, MULTI_EXP, SHOT_INFO, WB_INFO, color_data, long_record, record, wb_info,
};
use support::cr2::{Cr2File, PATTERN, RAW_SIZE, cr2, stream};

/// The mosaic of `file`, whose raw frame at `at` is read.
fn mosaic_at(file: &Cr2File, at: usize) -> Mosaic {
    let bytes = file.bytes();
    let file = CameraFile::from_bytes(&bytes).unwrap();
    match file.read_raw_frame(&file.raw_frames()[at]) {
        Ok(RawImage::Mosaic(mosaic)) => {
            assert_eq!(mosaic.damage(), None);
            mosaic
        }
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The mosaic of a file of samples of `bits` bits whose ColorData is `numbers`.
fn with_color_data(bits: u8, numbers: &[u16]) -> Mosaic {
    let mut file = cr2();
    file.raw_strips(&[&stream(RAW_SIZE, bits)])
        .color_data(numbers);
    mosaic_at(&file, 0)
}

/// One black level for the whole grid.
fn everywhere(level: f32) -> Option<BlackLevels> {
    let one = Size {
        width: 1,
        height: 1,
    };
    Some(BlackLevels::new(one, &[level]).unwrap())
}

/// Four black levels, in rows from the top.
fn by_place(levels: [f32; 4]) -> Option<BlackLevels> {
    let tile = Size {
        width: 2,
        height: 2,
    };
    Some(BlackLevels::new(tile, &levels).unwrap())
}

/// The black level to develop with and the recorded one, then the same of the white level.
type Levels = (
    Option<BlackLevels>,
    Option<BlackLevels>,
    Option<f32>,
    Option<f32>,
);

fn levels(mosaic: &Mosaic) -> Levels {
    (
        mosaic.black_levels().cloned(),
        mosaic.recorded_black_levels().cloned(),
        mosaic.white_level(),
        mosaic.recorded_white_level(),
    )
}

const NONE: Levels = (None, None, None, None);

/// The gains of red, green and blue.
fn gains(mosaic: &Mosaic) -> Option<[f32; 3]> {
    let gains = mosaic.white_balance_gains()?;
    Some([CfaColor::Red, CfaColor::Green, CfaColor::Blue].map(|color| gains.gain(color).unwrap()))
}

/// A ColorData of version 7 with an average of 2048, four blacks that differ, a higher
/// white level of 13584, and gains of 2 and 1.5. Its second green is another number.
fn version_7() -> Vec<u16> {
    let numbers = [
        (63, 2048),
        (64, 1024),
        (65, 1026),
        (66, 1536),
        (231, 2048),
        (232, 2048),
        (233, 2048),
        (234, 2048),
        (715, 2046),
        (716, 2047),
        (717, 2049),
        (718, 2054),
        (719, 13072),
        (720, 13584),
    ];
    color_data(7, 1251, &numbers)
}

#[test]
fn the_average_is_developed_with_and_each_colors_level_is_recorded_at_its_places() {
    let mosaic = with_color_data(14, &version_7());
    let recorded = by_place([2046.0, 2047.0, 2049.0, 2054.0]);
    let expected = (everywhere(2048.0), recorded, None, Some(13584.0));
    assert_eq!(levels(&mosaic), expected);
}

#[test]
fn the_recorded_levels_follow_the_colors_of_the_pattern() {
    let mut file = cr2();
    file.color_data(&version_7());
    let raw = file.chain[3];
    file.tiff.remove(raw, PATTERN).long(raw, PATTERN, &[3]);
    let mosaic = mosaic_at(&file, 0);
    assert_eq!(mosaic.pattern().to_string(), "GBRG");
    // The green of blue's rows, blue, red, and the green of red's rows.
    let recorded = by_place([2049.0, 2054.0, 2046.0, 2047.0]);
    assert_eq!(mosaic.recorded_black_levels().cloned(), recorded);
    assert_eq!(mosaic.black_levels().cloned(), everywhere(2048.0));
}

#[test]
fn an_average_recorded_alone_is_both_levels() {
    let record = color_data(3, 692, &[(231, 1024)]);
    let expected = (everywhere(1024.0), everywhere(1024.0), None, None);
    assert_eq!(levels(&with_color_data(14, &record)), expected);
}

#[test]
fn without_an_average_the_mean_of_the_four_is_developed_with() {
    let blacks = [(196, 256), (197, 256), (198, 255), (199, 256)];
    let mosaic = with_color_data(12, &color_data(1, 796, &blacks));
    let recorded = by_place([256.0, 256.0, 255.0, 256.0]);
    assert_eq!(levels(&mosaic), (everywhere(255.75), recorded, None, None));
}

#[test]
fn a_record_stored_as_bytes_is_read() {
    let numbers = [(264, 128), (265, 129), (266, 130), (267, 133), (662, 11202)];
    let mosaic = with_color_data(12, &color_data(-3, 2560, &numbers));
    let recorded = by_place([128.0, 129.0, 130.0, 133.0]);
    let expected = (everywhere(130.0), recorded, None, Some(11202.0));
    assert_eq!(levels(&mosaic), expected);
}

#[test]
fn version_5_counts_in_units_of_14_bits_and_no_other_does() {
    let numbers = [
        (231, 1022),
        (692, 1022),
        (693, 1022),
        (694, 1021),
        (695, 1021),
        (697, 16383),
    ];
    let record = color_data(5, 1227, &numbers);
    for (bits, level) in [(12, 255.5), (14, 1022.0)] {
        let mosaic = with_color_data(bits, &record);
        let recorded = by_place([1022.0, 1022.0, 1021.0, 1021.0]);
        let expected = (everywhere(level), recorded, None, Some(16383.0));
        assert_eq!(levels(&mosaic), expected, "{bits} bits");
    }
    // Version 4 has the same places.
    let other = with_color_data(12, &color_data(4, 702, &numbers));
    assert_eq!(other.black_levels().cloned(), everywhere(1022.0));
}

#[test]
fn a_black_level_above_every_sample_is_recorded_alone() {
    for (level, developed) in [(4095, everywhere(4095.0)), (4096, None)] {
        let record = color_data(3, 692, &[(231, level)]);
        let mosaic = with_color_data(12, &record);
        assert_eq!(mosaic.black_levels().cloned(), developed, "{level}");
        let recorded = everywhere(f32::from(level));
        assert_eq!(mosaic.recorded_black_levels().cloned(), recorded);
    }
}

#[test]
fn a_white_level_of_zero_is_none() {
    let mut record = version_7();
    record[720] = 0;
    let mosaic = with_color_data(14, &record);
    assert_eq!(mosaic.recorded_white_level(), None);
    assert_eq!(mosaic.black_levels().cloned(), everywhere(2048.0));
}

#[test]
fn a_layout_that_no_file_shows_costs_its_own_values_alone() {
    let without = mosaic_at(&cr2(), 0);
    assert_eq!(levels(&without), NONE);
    let mut longer = version_7();
    longer.push(1);
    let mut another_version = version_7();
    another_version[0] = 8;
    for record in [longer, another_version, vec![7]] {
        assert_eq!(with_color_data(14, &record), without, "{}", record.len());
    }
}

#[test]
fn a_second_raw_frame_has_the_levels_and_gains_that_the_file_records_once() {
    let mut file = cr2();
    file.second_raw(Some(RAW_SIZE));
    file.color_data(&version_7());
    let [first, second] = [0, 1].map(|at| mosaic_at(&file, at));
    assert_ne!(levels(&first), NONE);
    assert_eq!(levels(&second), levels(&first));
    assert_eq!(gains(&second), Some([2.0, 1.0, 1.5]));
}

#[test]
fn the_gains_are_over_the_first_green_whatever_the_pattern() {
    let mut file = cr2();
    file.color_data(&version_7());
    assert_eq!(gains(&mosaic_at(&file, 0)), Some([2.0, 1.0, 1.5]));
    let raw = file.chain[3];
    file.tiff.remove(raw, PATTERN).long(raw, PATTERN, &[3]);
    assert_eq!(gains(&mosaic_at(&file, 0)), Some([2.0, 1.0, 1.5]));
}

#[test]
fn the_oldest_records_give_gains_and_no_level() {
    // Their first number is no version.
    for (len, at) in [(582, 25), (653, 34)] {
        for first in [7, 900] {
            let set = [(at, 1400), (at + 1, 1000), (at + 2, 1000), (at + 3, 2000)];
            let mosaic = with_color_data(12, &color_data(first, len, &set));
            assert_eq!(gains(&mosaic), Some([1.4, 1.0, 2.0]), "{len}");
            assert_eq!(levels(&mosaic), NONE, "{len}");
        }
    }
}

#[test]
fn a_level_of_zero_gives_no_gains_and_costs_no_other_value() {
    for place in [63, 64, 66] {
        let mut record = version_7();
        record[place] = 0;
        let mosaic = with_color_data(14, &record);
        assert_eq!(gains(&mosaic), None, "{place}");
        assert_eq!(mosaic.black_levels().cloned(), everywhere(2048.0));
    }
}

#[test]
fn a_multiple_exposure_has_its_levels_and_no_gains() {
    // Off, on, on for RAW, and a code of unknown meaning.
    for (code, balanced) in [(0, false), (1, true), (2, true), (3, false)] {
        let mut file = cr2();
        file.color_data(&version_7());
        let record = long_record(5, &[(1, code)]);
        file.tiff.long(file.makernote, MULTI_EXP, &record);
        let mosaic = mosaic_at(&file, 0);
        let expected = (!balanced).then_some([2.0, 1.0, 1.5]);
        assert_eq!(gains(&mosaic), expected, "{code}");
        assert_eq!(mosaic.black_levels().cloned(), everywhere(2048.0));
    }
}

#[test]
fn the_record_of_the_powershot_g9_is_asked_only_without_a_color_data() {
    let mut file = cr2();
    file.tiff
        .remove(file.makernote, SHOT_INFO)
        .short(file.makernote, SHOT_INFO, &record(34, &[(7, 15)]))
        .byte(
            file.makernote,
            WB_INFO,
            &wb_info(66, [800, 1600, 1200, 800]),
        );
    let mosaic = mosaic_at(&file, 0);
    assert_eq!(gains(&mosaic), Some([2.0, 1.0, 1.5]));
    assert_eq!(levels(&mosaic), NONE);
    // One of an unknown layout gives nothing, and leaves nothing to the other record.
    file.tiff.short(file.makernote, COLOR_DATA, &[7; 100]);
    assert_eq!(gains(&mosaic_at(&file, 0)), None);
}

#[test]
fn a_mosaic_is_balanced_once_a_program_has_set_a_white_level() {
    let mut mosaic = with_color_data(14, &version_7());
    let white: WhiteBalanceGains = mosaic.white_balance_gains().unwrap();
    let limits = Limits::default();
    let refused = mosaic.balanced(&white, &limits);
    assert_eq!(refused.unwrap_err(), ValueError::NoWhiteLevel);
    let recorded = mosaic.recorded_white_level().unwrap();
    mosaic.set_white_level(recorded).unwrap();
    let balanced = mosaic.balanced(&white, &limits).unwrap();
    // The first place is red.
    let sample = mosaic.samples().as_u16().unwrap()[0];
    let expected = 2.0 * (f32::from(sample) - 2048.0) / (13584.0 - 2048.0);
    assert!((balanced.samples()[0] - expected).abs() < 1e-6);
}
