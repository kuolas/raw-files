// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{self, ORDERS, exif_file, read_file, tags_block, whole};
use super::*;
use crate::tiff_builder::Order;

/// A key the tests encrypt with, as a camera would.
const KEY: Key = Key::new(0x1B, 0x4E);

/// 90.5 degrees, 358.25 degrees and 271 degrees, as stored.
const ROLL: u32 = 90 * DEGREE + DEGREE / 2;
const PITCH: u32 = 358 * DEGREE + DEGREE / 4;
const YAW: u32 = 271 * DEGREE;

/// `stored` as the angle read from it.
fn degrees(stored: u32) -> Option<Rational> {
    Some(Rational {
        numerator: stored,
        denominator: DEGREE,
    })
}

/// [`testing::shot_info`] encrypted with [`KEY`].
fn shot_info(
    version: &[u8; 4],
    len: usize,
    offset: (usize, u32),
    record: (usize, [u32; 3]),
) -> Vec<u8> {
    testing::shot_info(KEY, version, len, offset, record)
}

/// A Z 9's ShotInfo of 3,000 bytes whose offset points at byte 2,500,
/// where the three angles are.
fn z9_shot_info() -> Vec<u8> {
    shot_info(b"0805", 3000, (132, 2500), (2500, [ROLL, PITCH, YAW]))
}

/// The angles [`read`] gives for a file in byte order `order` of the
/// body `model` whose MakerNote holds `record` as its ShotInfo, read
/// with `key`.
fn angles_of(order: Order, model: Option<&str>, record: &[u8], key: Option<Key>) -> Angles {
    let block = tags_block(order, |inner, ifd| {
        inner.undefined(ifd, SHOT_INFO, record);
    })
    .0;
    let (mut src, makernote, _) = read_file(exif_file(order, &block, whole(&block), |_, _| {}));
    let ifd = makernote.tagged().expect("a tagged MakerNote");
    read(&mut src, ifd, model, key).unwrap()
}

/// [`angles_of`] a little-endian file, read with [`KEY`].
fn keyed(model: &str, record: &[u8]) -> Angles {
    angles_of(Order::Little, Some(model), record, Some(KEY))
}

/// All three angles, as [`z9_shot_info`] holds them.
fn all_three() -> Angles {
    Angles {
        roll: degrees(ROLL),
        pitch: degrees(PITCH),
        yaw: degrees(YAW),
    }
}

#[test]
fn the_angles_are_read_where_the_bodys_offset_points() {
    // Each body's version and the place of its offset. The numbers
    // are little-endian whatever the file's byte order.
    for order in ORDERS {
        for (model, version, place) in [
            ("NIKON Z 9", b"0805", 132),
            ("NIKON D7200", b"0236", 132),
            ("NIKON Z 30", b"0807", 152),
        ] {
            let record = shot_info(version, 3000, (place, 2500), (2500, [ROLL, PITCH, YAW]));
            assert_eq!(
                angles_of(order, Some(model), &record, Some(KEY)),
                all_three(),
                "{order:?}, {model}"
            );
        }
    }
}

#[test]
fn an_angle_is_the_stored_number_over_65536() {
    // 0 degrees, which a level camera may record, and the largest
    // number under a full turn.
    let record = shot_info(b"0805", 3000, (132, 2500), (2500, [0, 1, FULL_TURN - 1]));
    let angles = keyed("NIKON Z 9", &record);
    assert_eq!(angles.roll, degrees(0));
    assert_eq!(angles.pitch, degrees(1));
    assert_eq!(angles.yaw, degrees(FULL_TURN - 1));
    let roll = all_three().roll.unwrap();
    assert_eq!((roll.numerator, roll.denominator), (5_931_008, 65_536));
    assert!((roll.to_f64() - 90.5).abs() < 1e-12);
}

#[test]
fn a_pitch_or_a_yaw_that_is_no_angle_is_none_on_its_own() {
    // As the D7200 records it: the roll, then FFFFFFFF twice.
    let d7200 = shot_info(
        b"0236",
        3000,
        (132, 2500),
        (2500, [ROLL, u32::MAX, u32::MAX]),
    );
    assert_eq!(
        keyed("NIKON D7200", &d7200),
        Angles {
            roll: degrees(ROLL),
            pitch: None,
            yaw: None
        }
    );
    // A full turn is no angle either.
    let full = shot_info(b"0805", 3000, (132, 2500), (2500, [ROLL, FULL_TURN, YAW]));
    assert_eq!(
        keyed("NIKON Z 9", &full),
        Angles {
            roll: degrees(ROLL),
            pitch: None,
            yaw: degrees(YAW)
        }
    );
}

#[test]
fn a_record_of_zeros_or_with_no_roll_gives_no_angle() {
    let zeros = shot_info(b"0805", 3000, (132, 2500), (2500, [0; 3]));
    assert_eq!(keyed("NIKON Z 9", &zeros), Angles::default());
    // A roll of a full turn or more, beside a sound pitch and yaw.
    for roll in [FULL_TURN, u32::MAX] {
        let record = shot_info(b"0805", 3000, (132, 2500), (2500, [roll, PITCH, YAW]));
        assert_eq!(keyed("NIKON Z 9", &record), Angles::default(), "{roll}");
    }
}

#[test]
fn a_body_not_listed_or_another_version_gives_no_angle() {
    let record = z9_shot_info();
    assert_eq!(keyed("NIKON Z 9", &record), all_three());
    // Bodies whose documented place no turned file singles out, a
    // body of another maker, and a file with no Model.
    for model in ["NIKON Z 8", "NIKON D810", "NIKON Z 6_2", "ILCE-7M2"] {
        assert_eq!(keyed(model, &record), Angles::default(), "{model}");
    }
    assert_eq!(
        angles_of(Order::Little, None, &record, Some(KEY)),
        Angles::default()
    );
    // A listed body whose ShotInfo carries another body's version, a
    // version no file holds, and no version.
    assert_eq!(keyed("NIKON D7200", &record), Angles::default());
    for version in [b"0806", b"0236", b"0899", b"\0\0\0\0"] {
        let other = shot_info(version, 3000, (132, 2500), (2500, [ROLL, PITCH, YAW]));
        assert_eq!(keyed("NIKON Z 9", &other), Angles::default(), "{version:?}");
    }
    // The Z 30's place on a Z 9, whose own place holds no offset.
    let at_152 = shot_info(b"0805", 3000, (152, 2500), (2500, [ROLL, PITCH, YAW]));
    assert_eq!(keyed("NIKON Z 9", &at_152), Angles::default());
}

#[test]
fn a_file_with_no_key_or_another_key_gives_no_angle() {
    let record = z9_shot_info();
    assert_eq!(
        angles_of(Order::Little, Some("NIKON Z 9"), &record, None),
        Angles::default()
    );
    // Another key decrypts the offset to a number past the record.
    assert_eq!(
        angles_of(
            Order::Little,
            Some("NIKON Z 9"),
            &record,
            Some(Key::new(0x1B, 0x4F))
        ),
        Angles::default()
    );
    // The record left plain, as if it were not encrypted, holds the
    // offset and the angles where they are read: it is decrypted all
    // the same, and gives none.
    let mut plain = record.clone();
    KEY.apply(&mut plain, 4);
    assert_eq!(keyed("NIKON Z 9", &plain), Angles::default());
}

#[test]
fn an_offset_that_points_at_no_record_gives_no_angle() {
    // Into the head, at three numbers that would pass as angles; the
    // offset's own place; and the first byte after the head, which is
    // read. 0, as a ShotInfo without the record holds, points at the
    // version's digits, which are no angle either way.
    for (offset, read) in [(0, false), (8, false), (132, false), (136, true)] {
        let at = if offset == 8 { 8 } else { 136 };
        let record = shot_info(b"0805", 3000, (132, offset), (at, [ROLL, PITCH, YAW]));
        let expected = if read { all_three() } else { Angles::default() };
        assert_eq!(keyed("NIKON Z 9", &record), expected, "{offset}");
    }
    // The record's last twelve bytes, and an offset one byte further,
    // past the end, and far past it.
    let last = shot_info(b"0805", 3000, (132, 2988), (2988, [ROLL, PITCH, YAW]));
    assert_eq!(keyed("NIKON Z 9", &last), all_three());
    for offset in [2989, 3000, 4_000_000, u32::MAX] {
        let record = shot_info(b"0805", 3000, (132, offset), (2988, [ROLL, PITCH, YAW]));
        assert_eq!(keyed("NIKON Z 9", &record), Angles::default(), "{offset}");
    }
}

#[test]
fn a_shot_info_too_short_for_its_offset_gives_no_angle() {
    // A ShotInfo that ends inside the offset, as the 148 bytes of
    // some D7200 JPEGs would if they were shorter still.
    let record = z9_shot_info();
    assert_eq!(keyed("NIKON Z 9", &record[..135]), Angles::default());
    assert_eq!(keyed("NIKON Z 9", &record[..4]), Angles::default());
    assert_eq!(keyed("NIKON Z 9", &[]), Angles::default());
}

#[test]
fn the_bodies_are_listed_once() {
    let mut bodies: Vec<&str> = PLACES.iter().map(|&(body, _, _)| body).collect();
    bodies.sort_unstable();
    bodies.dedup();
    assert_eq!(bodies.len(), PLACES.len());
}
