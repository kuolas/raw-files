// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::written;
use super::*;
use crate::canon_builder::{SHOT_INFO, WB_INFO, record, wb_info};

/// What the record `info` gives with the white balance `code`.
fn read(code: u16, info: &[u8]) -> Option<[f64; 3]> {
    let (mut src, ifd) = written(|tiff, ifd| {
        tiff.short(ifd, SHOT_INFO, &record(34, &[(7, code)]))
            .byte(ifd, WB_INFO, info);
    });
    as_shot(&mut src, &ifd).unwrap()
}

#[test]
fn each_setting_has_a_set_of_its_own_and_every_other_code_none() {
    // The code of the white balance, and where the documentation has the set of its name,
    // in 32-bit numbers.
    let places = [
        (0, 2),
        (1, 10),
        (2, 18),
        (3, 26),
        (4, 34),
        (5, 50),
        (17, 58),
        (15, 66),
        (16, 74),
    ];
    for code in 0..=300 {
        let place = places.iter().find(|&&(of, _)| of == code);
        // Every number of the record is its place.
        let info: Vec<u8> = (0..512_u32).flat_map(u32::to_le_bytes).collect();
        let expected = place.map(|&(_, at)| [at + 1, at, at + 2].map(f64::from));
        assert_eq!(read(code, &info), expected, "{code}");
    }
}

#[test]
fn a_record_of_another_length_says_nothing() {
    let info = wb_info(66, [820, 1901, 1584, 820]);
    assert_eq!(read(15, &info), Some([1901.0, 820.0, 1584.0]));
    assert_eq!(read(15, &info[..2044]), None);
    let longer = [&info[..], &[0; 4]].concat();
    assert_eq!(read(15, &longer), None);
}

#[test]
fn a_level_below_zero_is_read_as_one() {
    let info = wb_info(66, [820, -3, 1584, 820]);
    assert_eq!(read(15, &info), Some([-3.0, 820.0, 1584.0]));
}
