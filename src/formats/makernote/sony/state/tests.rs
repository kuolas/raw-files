// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::focus_file;
use super::super::{FOCUS_MODE, cipher};
use super::*;
use crate::formats::makernote::{Picture, Reader};
use crate::formats::standard_tags::Standard;
use crate::metadata::Metadata;
use crate::metadata::camera::Camera;
use crate::metadata::camera_state::CameraState;
use crate::tiff_builder::Order;

#[test]
fn each_body_is_listed_once_and_the_first_bytes_in_order() {
    assert!(AMBIENT.is_sorted_by(|a, b| a.0 < b.0));
    let mut bodies: Vec<&str> = AMBIENT
        .iter()
        .flat_map(|&(_, bodies)| bodies)
        .copied()
        .collect();
    assert_eq!(bodies.len(), 54);
    bodies.sort_unstable();
    bodies.dedup();
    assert_eq!(bodies.len(), 54);
}

#[test]
fn each_head_holds_the_bytes_read_from_it() {
    for at in [SHAPE_AT, AMBIENT_AT, FOCUS_MODE_AT] {
        assert!(at < HEAD_9402 as usize);
    }
    assert!(CAMERA_AT < HEAD_9403 as usize);
    assert!(BATTERY_AT < HEAD_9406 as usize);
    assert!(POWER_UP_AT + 4 <= HEAD_9400 as usize);
}

#[test]
fn no_listed_first_byte_is_one_the_cipher_leaves_as_it_is() {
    // A record enciphered twice shows another first byte only where
    // the cipher changes that byte.
    let firsts = AMBIENT
        .iter()
        .map(|&(first, _)| first)
        .chain([FIRST_9403, FIRST_9406, FIRST_9400]);
    for first in firsts {
        assert_ne!(
            super::super::cipher::encipher(&[first]),
            [first],
            "{first:#04x}"
        );
    }
}

/// A 0x9402 record of 400 bytes, all 0x11 but 1 at byte 1, `ambient`
/// at byte 4 and `focus` at byte 22, enciphered, whose first byte as
/// stored is `first`.
fn record_9402(first: u8, ambient: u8, focus: u8) -> Vec<u8> {
    let mut plain = vec![0x11; 400];
    plain[1] = 1;
    plain[4] = ambient;
    plain[22] = focus;
    let mut record = cipher::encipher(&plain);
    record[0] = first;
    record
}

/// A 0x9403 record of 1,000 bytes, all 0x11 but `camera` at byte 5,
/// enciphered, whose first byte as stored is `first`.
fn record_9403(first: u8, camera: u8) -> Vec<u8> {
    let mut plain = vec![0x11; 1000];
    plain[5] = camera;
    let mut record = cipher::encipher(&plain);
    record[0] = first;
    record
}

/// The camera's state that [`MakerNote::metadata`] gives for a
/// little-endian file of the body `model` whose MakerNote holds
/// `focus_mode` as its plain 0x201B, if any, and each of `records`
/// under its tag, read under `cipher`.
///
/// [`MakerNote::metadata`]: Reader::metadata
fn records_state_of(
    model: &str,
    focus_mode: Option<u8>,
    records: &[(u16, &[u8])],
    cipher: Cipher,
) -> CameraState {
    let (mut src, makernote) = focus_file(Order::Little, b"", |builder, ifd| {
        if let Some(mode) = focus_mode {
            builder.byte(ifd, FOCUS_MODE, &[mode]);
        }
        for &(tag, record) in records {
            builder.undefined(ifd, tag, record);
        }
    });
    let standard = Standard {
        metadata: Metadata::default().with_camera(Camera::default().with_recorded_model(model)),
        ..Standard::default()
    };
    makernote
        .metadata(&mut src, standard, Picture::Raw, cipher)
        .unwrap()
        .camera_state()
        .clone()
}

/// The ambient temperature of a file of the body `model` whose plain
/// focus mode is `focus_mode` and whose 0x9402 is `record`, read
/// under Sony's cipher.
fn ambient_of(model: &str, focus_mode: Option<u8>, record: &[u8]) -> Option<i32> {
    records_state_of(model, focus_mode, &[(0x9402, record)], Cipher::Sony).ambient_temperature()
}

#[test]
fn the_ambient_temperature_is_read_where_the_focus_mode_agrees() {
    // Three listed bodies, each with the first byte its files store.
    for (model, first) in [("ILCE-7M2", 0xd7), ("ILCE-7M3", 0x6c), ("ZV-E10M2", 0xc5)] {
        // 25 degrees, in AF-C, with and without the high bit that is
        // not part of the focus mode.
        for focus in [3, 0x83] {
            assert_eq!(
                ambient_of(model, Some(3), &record_9402(first, 25, focus)),
                Some(25),
                "{model}, {focus:#04x}"
            );
        }
        // A signed byte: 10 degrees below zero.
        assert_eq!(
            ambient_of(model, Some(2), &record_9402(first, 0xF6, 2)),
            Some(-10),
            "{model}"
        );
        // In manual focus, where both modes are 0.
        assert_eq!(
            ambient_of(model, Some(0), &record_9402(first, 30, 0)),
            Some(30),
            "{model}"
        );
    }
    // The record gives the ambient temperature alone.
    assert_eq!(
        records_state_of(
            "ILCE-7M3",
            Some(3),
            &[(0x9402, &record_9402(0x6c, 25, 3))],
            Cipher::Sony
        ),
        CameraState::default().with_ambient_temperature(25)
    );
}

#[test]
fn a_body_not_listed_gives_no_ambient_temperature() {
    // A-mount bodies, whose 0x9402 is another record; bodies whose
    // measured files are all in manual focus; a compact whose focus
    // mode differs; a body not measured, and a Model of no body.
    for model in [
        "SLT-A99V",
        "ILCA-99M2",
        "ILCE-7CR",
        "ILCE-9M3",
        "DSC-RX100M3",
        "ILCE-7M9",
        "?",
    ] {
        for first in [0xd7, 0x13, 0x39, 0x07] {
            assert_eq!(
                ambient_of(model, Some(3), &record_9402(first, 25, 3)),
                None,
                "{model}, {first:#04x}"
            );
        }
    }
}

#[test]
fn a_0x9402_that_does_not_check_gives_no_ambient_temperature() {
    let (model, first) = ("ILCE-7M2", 0xd7);
    let sound = record_9402(first, 25, 3);
    assert_eq!(ambient_of(model, Some(3), &sound), Some(25));
    // The record's focus mode is not the file's, and the file
    // records none.
    assert_eq!(ambient_of(model, Some(2), &sound), None);
    assert_eq!(ambient_of(model, None, &sound), None);
    // The second byte is not 1.
    let mut plain = vec![0x11; 400];
    (plain[4], plain[22]) = (25, 3);
    let mut other_shape = cipher::encipher(&plain);
    other_shape[0] = first;
    assert_eq!(ambient_of(model, Some(3), &other_shape), None);
    // A first byte the body does not write: another body's, here the
    // ILCE-7M3's.
    assert_eq!(ambient_of(model, Some(3), &record_9402(0x6c, 25, 3)), None);
    // No reading.
    assert_eq!(ambient_of(model, Some(3), &record_9402(first, 0, 3)), None);
    // A record that ends before the focus mode, and one that holds it.
    assert_eq!(ambient_of(model, Some(3), &sound[..22]), None);
    assert_eq!(ambient_of(model, Some(3), &sound[..23]), Some(25));
    // Under any cipher but Sony's, even where the stored bytes, read
    // as they are, would pass.
    let mut stored = sound.clone();
    (stored[1], stored[4], stored[22]) = (1, 25, 3);
    assert_eq!(
        records_state_of(model, Some(3), &[(0x9402, &stored)], Cipher::None),
        CameraState::default()
    );
}

#[test]
fn a_0x9402_enciphered_twice_gives_no_ambient_temperature() {
    // As ExifTool 9.04 to 9.10 rewrote a file. In manual focus the
    // record's focus mode is 0, which the cipher leaves as it is, as
    // it leaves the 1 before it: only the first byte shows the second
    // encipherment, and the temperature would read as another.
    let once = record_9402(0xd7, 25, 0);
    assert_eq!(ambient_of("ILCE-7M2", Some(0), &once), Some(25));
    let twice = cipher::encipher(&once);
    assert_ne!(twice[0], 0xd7);
    assert_eq!((twice[1], twice[22]), (once[1], once[22]));
    assert_eq!(ambient_of("ILCE-7M2", Some(0), &twice), None);
}

/// The camera's temperature of a file of the body `model` whose
/// 0x9403 is `record`, read under Sony's cipher.
fn camera_temperature_of(model: &str, record: &[u8]) -> Option<i32> {
    records_state_of(model, None, &[(0x9403, record)], Cipher::Sony).camera_temperature()
}

#[test]
fn the_cameras_temperature_is_read_on_the_ilce_7m2() {
    // 31 degrees; 5 below zero, a signed byte; and 0, as recorded.
    for (stored, expected) in [(31, 31), (0xFB, -5), (0, 0)] {
        assert_eq!(
            camera_temperature_of("ILCE-7M2", &record_9403(0x1b, stored)),
            Some(expected),
            "{stored}"
        );
    }
    // The record gives the camera's temperature alone.
    assert_eq!(
        records_state_of(
            "ILCE-7M2",
            None,
            &[(0x9403, &record_9403(0x1b, 31))],
            Cipher::Sony
        ),
        CameraState::default().with_camera_temperature(31)
    );
}

#[test]
fn a_0x9403_of_another_body_or_shape_gives_no_temperature() {
    let sound = record_9403(0x1b, 31);
    // Bodies that write the same first byte, and hold a temperature
    // or another number there.
    for model in ["ILCE-7M3", "ILCE-7C", "ILCE-9M2", "DSC-HX95", "?"] {
        assert_eq!(camera_temperature_of(model, &sound), None, "{model}");
    }
    // Another first byte, as the older bodies write, and a record
    // enciphered twice.
    assert_eq!(
        camera_temperature_of("ILCE-7M2", &record_9403(0x01, 31)),
        None
    );
    assert_eq!(
        camera_temperature_of("ILCE-7M2", &cipher::encipher(&sound)),
        None
    );
    // A record that ends before the temperature, and one that holds
    // it.
    assert_eq!(camera_temperature_of("ILCE-7M2", &sound[..5]), None);
    assert_eq!(camera_temperature_of("ILCE-7M2", &sound[..6]), Some(31));
    // Under any cipher but Sony's, even where the stored byte, read
    // as it is, is a temperature.
    let mut stored = sound.clone();
    stored[5] = 31;
    assert_eq!(
        records_state_of("ILCE-7M2", None, &[(0x9403, &stored)], Cipher::None),
        CameraState::default()
    );
}

/// A 0x9406 record of 64 bytes, all 0x11 but `level` at byte 7,
/// enciphered, whose first byte as stored is `first`.
fn record_9406(first: u8, level: u8) -> Vec<u8> {
    let mut plain = vec![0x11; 64];
    plain[7] = level;
    let mut record = cipher::encipher(&plain);
    record[0] = first;
    record
}

/// The battery level of a file of the body `model` whose 0x9406 is
/// `record`, read under Sony's cipher.
fn battery_level_of(model: &str, record: &[u8]) -> Option<u32> {
    records_state_of(model, None, &[(0x9406, record)], Cipher::Sony).battery_level()
}

#[test]
fn the_battery_level_is_read_on_the_ilce_7m2_as_stored() {
    // A level, an empty battery, and one above 100, which is kept.
    for level in [57, 0, 108, 255] {
        assert_eq!(
            battery_level_of("ILCE-7M2", &record_9406(0x08, level)),
            Some(u32::from(level)),
            "{level}"
        );
    }
    // The record gives the battery level alone.
    assert_eq!(
        records_state_of(
            "ILCE-7M2",
            None,
            &[(0x9406, &record_9406(0x08, 57))],
            Cipher::Sony
        ),
        CameraState::default().with_battery_level(57)
    );
}

#[test]
fn a_0x9406_of_another_body_or_layout_gives_no_battery_level() {
    let sound = record_9406(0x08, 57);
    // Bodies that write the same first byte, or another.
    for model in ["ILCE-7", "ILCE-7S", "ILCE-7M3", "ILCE-6700", "?"] {
        assert_eq!(battery_level_of(model, &sound), None, "{model}");
    }
    // The first bytes of the later bodies' records, the second of
    // them the other layout's, and a record enciphered twice.
    for first in [0x1b, 0x40] {
        assert_eq!(
            battery_level_of("ILCE-7M2", &record_9406(first, 57)),
            None,
            "{first:#04x}"
        );
    }
    assert_eq!(
        battery_level_of("ILCE-7M2", &cipher::encipher(&sound)),
        None
    );
    // A record that ends before the level, and one that holds it.
    assert_eq!(battery_level_of("ILCE-7M2", &sound[..7]), None);
    assert_eq!(battery_level_of("ILCE-7M2", &sound[..8]), Some(57));
    // Under any cipher but Sony's, even where the stored byte, read
    // as it is, is a level.
    let mut stored = sound.clone();
    stored[7] = 57;
    assert_eq!(
        records_state_of("ILCE-7M2", None, &[(0x9406, &stored)], Cipher::None),
        CameraState::default()
    );
}

/// A 0x9400 record of 556 bytes, all 0x11 but the shots since
/// power-up `count` at bytes 10 to 13 in byte order `order`,
/// enciphered, whose first byte as stored is `first`.
fn record_9400(order: Order, first: u8, count: u32) -> Vec<u8> {
    let mut plain = vec![0x11; 556];
    plain[10..14].copy_from_slice(&order.u32(count));
    let mut record = cipher::encipher(&plain);
    record[0] = first;
    record
}

/// The shots since power-up of a little-endian file of the body
/// `model` whose 0x9400 is `record`, read under Sony's cipher.
fn shots_of(model: &str, record: &[u8]) -> Option<u32> {
    records_state_of(model, None, &[(0x9400, record)], Cipher::Sony).shots_since_power_up()
}

#[test]
fn the_shots_since_power_up_are_read_on_the_ilce_7m2_but_0() {
    for count in [1, 2, 123, 0x0102_0304] {
        assert_eq!(
            shots_of("ILCE-7M2", &record_9400(Order::Little, 0x24, count)),
            Some(count),
            "{count}"
        );
    }
    // A count that includes the picture cannot be 0.
    assert_eq!(
        shots_of("ILCE-7M2", &record_9400(Order::Little, 0x24, 0)),
        None
    );
    // The record gives the shots since power-up alone.
    assert_eq!(
        records_state_of(
            "ILCE-7M2",
            None,
            &[(0x9400, &record_9400(Order::Little, 0x24, 5))],
            Cipher::Sony
        ),
        CameraState::default().with_shots_since_power_up(5)
    );
}

#[test]
fn a_big_endian_file_gives_the_shots_since_power_up_in_its_order() {
    let (mut src, makernote) = focus_file(Order::Big, b"", |builder, ifd| {
        builder.undefined(ifd, 0x9400, &record_9400(Order::Big, 0x24, 0x0102_0304));
    });
    let standard = Standard {
        metadata: Metadata::default()
            .with_camera(Camera::default().with_recorded_model("ILCE-7M2")),
        ..Standard::default()
    };
    let state = makernote
        .metadata(&mut src, standard, Picture::Raw, Cipher::Sony)
        .unwrap()
        .camera_state()
        .clone();
    assert_eq!(state.shots_since_power_up(), Some(0x0102_0304));
}

#[test]
fn a_0x9400_of_another_body_or_first_byte_gives_no_shots_since_power_up() {
    let sound = record_9400(Order::Little, 0x24, 5);
    // Bodies that store the same first byte, and others.
    for model in ["ILCE-7S", "ILCE-7RM2", "ILCE-7M3", "ILCE-9", "?"] {
        assert_eq!(shots_of(model, &sound), None, "{model}");
    }
    // Other bodies' first bytes, and a record enciphered twice.
    for first in [0x26, 0x31, 0x0a] {
        assert_eq!(
            shots_of("ILCE-7M2", &record_9400(Order::Little, first, 5)),
            None,
            "{first:#04x}"
        );
    }
    assert_eq!(shots_of("ILCE-7M2", &cipher::encipher(&sound)), None);
    // A record that ends inside the number, and one that ends with it.
    assert_eq!(shots_of("ILCE-7M2", &sound[..13]), None);
    assert_eq!(shots_of("ILCE-7M2", &sound[..14]), Some(5));
    // Under any cipher but Sony's, even where the stored bytes, read
    // as they are, are a count.
    let mut stored = sound.clone();
    stored[10..14].copy_from_slice(&5_u32.to_le_bytes());
    assert_eq!(
        records_state_of("ILCE-7M2", None, &[(0x9400, &stored)], Cipher::None),
        CameraState::default()
    );
}
