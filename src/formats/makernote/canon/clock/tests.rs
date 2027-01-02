// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::written;
use super::super::{TIME_INFO, rules};
use super::*;

/// TimeInfo with the time zone `zone`, the city `city` and `daylight_saving` minutes.
fn time_info(zone: i32, city: u32, daylight_saving: u32) -> Record {
    let numbers = [16, zone.cast_unsigned(), city, daylight_saving];
    let (mut src, ifd) = written(|tiff, ifd| _ = tiff.long(ifd, TIME_INFO, &numbers));
    Record::read(&mut src, &ifd, rules::TIME_INFO)
        .unwrap()
        .expect("a sound record")
}

#[test]
fn the_offset_is_the_time_zone_with_no_hour_added() {
    for zone in [-480, -180, 0, 270, 660] {
        for daylight_saving in [0, 60] {
            let info = time_info(zone.into(), 20, daylight_saving);
            assert_eq!(offset(&info), Some(zone), "{zone}, {daylight_saving}");
        }
    }
}

#[test]
fn a_time_zone_with_no_city_is_an_offset_too() {
    // The two codes that name no city, and a zone of 0, as a PowerShot G15 has it.
    for city in [0, 32766] {
        for zone in [0, 540] {
            assert_eq!(
                offset(&time_info(zone.into(), city, 0)),
                Some(zone),
                "{city}"
            );
        }
    }
}

#[test]
fn a_time_zone_past_16_bits_is_none() {
    assert_eq!(offset(&time_info(32767, 0, 0)), Some(32767));
    for zone in [32768, -32769, i32::MIN] {
        assert_eq!(offset(&time_info(zone, 0, 0)), None, "{zone}");
    }
}

#[test]
fn daylight_saving_time_is_off_for_0_and_on_for_60() {
    let of = |minutes| daylight_saving_time(&time_info(60, 20, minutes));
    assert_eq!((of(0), of(60)), (Some(false), Some(true)));
    for minutes in [1, 30, 59, 61, 120, u32::MAX] {
        assert_eq!(of(minutes), None, "{minutes}");
    }
}

#[test]
fn a_record_that_ends_early_gives_what_it_holds() {
    let (mut src, ifd) = written(|tiff, ifd| _ = tiff.long(ifd, TIME_INFO, &[8, 60]));
    let info = Record::read(&mut src, &ifd, rules::TIME_INFO)
        .unwrap()
        .unwrap();
    assert_eq!(
        (offset(&info), daylight_saving_time(&info)),
        (Some(60), None)
    );
}
