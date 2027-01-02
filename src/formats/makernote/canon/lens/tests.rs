// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::record_of;
use super::*;
use crate::canon_builder::{record, settings};
use crate::testing::fraction;

/// CameraSettings with the lens's number `number`.
fn numbered(number: u16) -> Record {
    record_of(&settings(46, number, 1)).unwrap()
}

#[test]
fn a_lens_other_than_an_rf_one_has_its_number_in_camera_settings() {
    // FileInfo's number is an RF lens's alone, so it is not asked here.
    let file_info = record_of(&record(91, &[(61, 303)])).unwrap();
    for (number, expected) in [
        (1, Some(LensIdentifier::CanonEf(1))),
        (4154, Some(LensIdentifier::CanonEf(4154))),
        (61181, Some(LensIdentifier::CanonEf(61181))),
        (61183, Some(LensIdentifier::CanonEf(61183))),
        (65534, Some(LensIdentifier::CanonEf(65534))),
        (0, None),
        (65535, None),
    ] {
        assert_eq!(identifier(&numbered(number), None), expected, "{number}");
        let with_file_info = identifier(&numbered(number), Some(&file_info));
        assert_eq!(with_file_info, expected, "{number}, with FileInfo");
    }
    // A record that ends before the number.
    let short = record_of(&record(22, &[])).unwrap();
    assert_eq!(identifier(&short, Some(&file_info)), None);
}

#[test]
fn an_rf_lens_has_its_number_in_file_info() {
    let rf = numbered(61182);
    let with = |file_info: &[u16]| identifier(&rf, Some(&record_of(file_info).unwrap()));
    // The place before and the place after hold other numbers.
    let numbers = record(63, &[(60, 5), (61, 303), (62, 7)]);
    assert_eq!(with(&numbers), Some(LensIdentifier::CanonRf(303)));
    // The record's last number.
    let last = record(62, &[(61, 266)]);
    assert_eq!(with(&last), Some(LensIdentifier::CanonRf(266)));
    // A number of 0, a FileInfo that ends before it, and none.
    assert_eq!(with(&record(91, &[])), None);
    assert_eq!(with(&record(61, &[])), None);
    assert_eq!(identifier(&rf, None), None);
}

#[test]
fn the_focal_lengths_are_fractions_of_the_units_recorded() {
    let of = |longest, shortest, units| {
        let numbers = record(46, &[(23, longest), (24, shortest), (25, units)]);
        range(&record_of(&numbers).unwrap())
    };
    let both = |shortest, longest| [Some(shortest), Some(longest), None, None];
    assert_eq!(of(105, 24, 1), both(fraction(24, 1), fraction(105, 1)));
    // A compact's, of 6.1 to 30.5 mm, in thousandths.
    assert_eq!(
        of(30500, 6100, 1000),
        both(fraction(6100, 1000), fraction(30500, 1000))
    );
    // More than a signed number holds.
    assert_eq!(
        of(60000, 40000, 100),
        both(fraction(40000, 100), fraction(60000, 100))
    );
    // Each alone, and units of 0, which make no fraction.
    assert_eq!(of(0, 24, 1), [Some(fraction(24, 1)), None, None, None]);
    assert_eq!(of(105, 0, 1), [None, Some(fraction(105, 1)), None, None]);
    assert_eq!(of(105, 24, 0), [None; 4]);
    // The longest of a lens whose range the camera does not know, in any units. The
    // shortest is then no length either.
    assert_eq!(of(65535, 1, 1), [None; 4]);
    assert_eq!(of(65535, 24, 100), [None; 4]);
    assert_eq!(of(65534, 1, 1), both(fraction(1, 1), fraction(65534, 1)));
    // A record that ends before the units.
    let short = record(25, &[(23, 105), (24, 24)]);
    assert_eq!(range(&record_of(&short).unwrap()), [None; 4]);
}
