// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{COUNT, EXIF_TIME, STORED_TIME, focus_file, plain_9050};
use super::super::{ELECTRONIC_FRONT_CURTAIN, cipher};
use super::*;
use crate::formats::makernote::{Picture, Reader};
use crate::formats::standard_tags::Standard;
use crate::metadata::Metadata;
use crate::metadata::camera::Camera;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::shutter_release::Shutter;
use crate::metadata::camera_state::CameraState;
use crate::metadata::exposure::Exposure;
use crate::tiff_builder::{ORDERS, Order};

/// [`plain_9050`]'s record, enciphered as a camera writes it.
fn record_9050(time_at: usize, count_at: usize, count: [u8; 4]) -> Vec<u8> {
    cipher::encipher(&plain_9050(time_at, count_at, count))
}

/// The camera's state that [`MakerNote::metadata`] gives for a Sony
/// file in byte order `order` of the body `model` whose Exif records
/// the exposure time `exposure_time` and whose MakerNote holds
/// `record` as its 0x9050, read under `cipher`.
///
/// [`MakerNote::metadata`]: Reader::metadata
fn state_of(
    order: Order,
    model: Option<&str>,
    exposure_time: Option<Rational>,
    record: &[u8],
    cipher: Cipher,
) -> CameraState {
    let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
        builder.undefined(ifd, 0x9050, record);
    });
    let camera = match model {
        Some(model) => Camera::default().with_recorded_model(model),
        None => Camera::default(),
    };
    let exposure = match exposure_time {
        Some(time) => Exposure::default().with_exposure_time(time),
        None => Exposure::default(),
    };
    let standard = Standard {
        metadata: Metadata::default()
            .with_camera(camera)
            .with_exposure(exposure),
        ..Standard::default()
    };
    makernote
        .metadata(&mut src, standard, Picture::Raw, cipher)
        .unwrap()
        .camera_state()
        .clone()
}

/// [`state_of`] a little-endian file whose Exif records [`EXIF_TIME`],
/// read under Sony's cipher.
fn sony_state_of(model: &str, record: &[u8]) -> CameraState {
    state_of(
        Order::Little,
        Some(model),
        Some(EXIF_TIME),
        record,
        Cipher::Sony,
    )
}

#[test]
fn the_shutter_count_is_read_at_the_place_of_the_bodys_layout() {
    // Layout a: the exposure time at byte 58, the count at 50; b or c,
    // as documented and on a body the documentation gives a: 70 and
    // 58; d: 26 and 10, the mechanical shutter's count. Each record
    // holds 0x11 at the other places.
    let exposures = CameraState::default().with_shutter_count(12_345);
    let mechanical = CameraState::default().with_mechanical_shutter_count(12_345);
    for order in ORDERS {
        for (model, time_at, count_at, expected) in [
            ("ILCE-7M2", 58, 50, &exposures),
            ("SLT-A99V", 58, 50, &exposures),
            ("ILCE-9", 70, 58, &exposures),
            ("ILCE-7M4", 70, 58, &exposures),
            ("ILCE-6700", 26, 10, &mechanical),
        ] {
            let record = record_9050(time_at, count_at, COUNT);
            assert_eq!(
                &state_of(order, Some(model), Some(EXIF_TIME), &record, Cipher::Sony),
                expected,
                "{order:?}, {model}"
            );
        }
    }
}

#[test]
fn a_body_with_no_checked_layout_gives_no_count() {
    // The exposure time and the count at every layout's places, on
    // bodies whose files pass no layout, a body not measured, and a
    // file with no Model.
    let mut plain = vec![0x11; 300];
    for at in [26, 58, 70] {
        plain[at..at + 2].copy_from_slice(&STORED_TIME);
    }
    for at in [10, 50] {
        plain[at..at + 4].copy_from_slice(&COUNT);
    }
    let record = cipher::encipher(&plain);
    for model in [
        Some("ILCE-9M3"),
        Some("ILCE-7M5"),
        Some("DSC-RX100M7"),
        Some("ILCE-7M9"),
        None,
    ] {
        assert_eq!(
            state_of(Order::Little, model, Some(EXIF_TIME), &record, Cipher::Sony),
            CameraState::default(),
            "{model:?}"
        );
    }
}

#[test]
fn a_record_whose_exposure_time_disagrees_with_exifs_gives_no_count() {
    let record = record_9050(70, 58, COUNT);
    // Within a third of a stop of 1/256 s, and just past it.
    for (exif, read) in [
        ((10, 2500), true),
        ((1, 320), true),
        ((1, 205), true),
        ((1, 330), false),
        ((1, 200), false),
        ((1, 125), false),
        ((1, 0), false),
        ((0, 1), false),
    ] {
        let exif = Rational::new(exif.0, exif.1).unwrap_or(Rational {
            numerator: exif.0,
            denominator: exif.1,
        });
        let expected = if read {
            CameraState::default().with_shutter_count(12_345)
        } else {
            CameraState::default()
        };
        assert_eq!(
            state_of(
                Order::Little,
                Some("ILCE-7M4"),
                Some(exif),
                &record,
                Cipher::Sony
            ),
            expected,
            "{exif:?}"
        );
    }
    // No exposure time in Exif: nothing to check the record with.
    assert_eq!(
        state_of(Order::Little, Some("ILCE-7M4"), None, &record, Cipher::Sony),
        CameraState::default()
    );
}

#[test]
fn a_record_enciphered_twice_gives_no_count() {
    // As ExifTool 9.04 to 9.10 rewrote a file: deciphered once, the
    // record is still enciphered, and its exposure time disagrees.
    let twice = cipher::encipher(&record_9050(70, 58, COUNT));
    assert_eq!(sony_state_of("ILCE-7M4", &twice), CameraState::default());
}

#[test]
fn a_count_of_ff_bytes_gives_none() {
    // As in a record mostly filled with FF, which the cipher leaves
    // as it is; a high byte of FF alone does not matter.
    let none = record_9050(70, 58, [0xFF; 4]);
    assert_eq!(sony_state_of("ILCE-7M4", &none), CameraState::default());
    let some = record_9050(70, 58, [0xFE, 0xFF, 0xFF, 0xFF]);
    assert_eq!(
        sony_state_of("ILCE-7M4", &some),
        CameraState::default().with_shutter_count(0xFF_FFFE)
    );
}

#[test]
fn a_record_too_short_for_its_fields_gives_none() {
    // Layout b or c's exposure time ends at byte 72.
    let whole = record_9050(70, 58, COUNT);
    assert_eq!(
        sony_state_of("ILCE-7M4", &whole[..72]),
        CameraState::default().with_shutter_count(12_345)
    );
    assert_eq!(
        sony_state_of("ILCE-7M4", &whole[..71]),
        CameraState::default()
    );
}

#[test]
fn a_record_read_under_no_cipher_gives_no_count() {
    let record = record_9050(70, 58, COUNT);
    assert_eq!(
        state_of(
            Order::Little,
            Some("ILCE-7M4"),
            Some(EXIF_TIME),
            &record,
            Cipher::None
        ),
        CameraState::default()
    );
}

/// [`plain_9050`]'s record for a body of layout a, b or c, with
/// `words` as the shutter's three words, at byte 32 in layout a and
/// 38 in b and c, enciphered as a camera writes it.
fn shutter_9050(layout_a: bool, words: [u8; 6]) -> Vec<u8> {
    let (time_at, count_at, words_at) = if layout_a { (58, 50, 32) } else { (70, 58, 38) };
    let mut plain = plain_9050(time_at, count_at, COUNT);
    plain[words_at..words_at + 6].copy_from_slice(&words);
    cipher::encipher(&plain)
}

/// The shutter that [`MakerNote::metadata`] gives for a little-endian
/// file of the body `model` whose Exif records [`EXIF_TIME`], and whose
/// MakerNote holds `record` as its 0x9050 and, if any, `setting` as its
/// ElectronicFrontCurtainShutter.
///
/// [`MakerNote::metadata`]: Reader::metadata
fn shutter_of(model: &str, record: &[u8], setting: Option<u32>) -> Option<Shutter> {
    settings_9050_of(model, record, setting).shutter()
}

/// The camera settings that [`MakerNote::metadata`] gives for the file
/// [`shutter_of`] describes.
///
/// [`MakerNote::metadata`]: Reader::metadata
fn settings_9050_of(model: &str, record: &[u8], setting: Option<u32>) -> CameraSettings {
    let (mut src, makernote) = focus_file(Order::Little, b"", |builder, ifd| {
        builder.undefined(ifd, 0x9050, record);
        if let Some(code) = setting {
            builder.long(ifd, ELECTRONIC_FRONT_CURTAIN, &[code]);
        }
    });
    let standard = Standard {
        metadata: Metadata::default()
            .with_camera(Camera::default().with_recorded_model(model))
            .with_exposure(Exposure::default().with_exposure_time(EXIF_TIME)),
        ..Standard::default()
    };
    makernote
        .metadata(&mut src, standard, Picture::Raw, Cipher::Sony)
        .unwrap()
        .camera_settings()
        .clone()
}

/// Three zero words: a silent, electronic release.
const ZERO_WORDS: [u8; 6] = [0; 6];

/// Three words of a release that was not electronic, as an ILCE-7M2
/// records them.
const SET_WORDS: [u8; 6] = [0x5A, 0x0B, 0xDA, 0x14, 0xDF, 0x19];

#[test]
fn three_zero_words_are_the_electronic_shutter_whatever_the_setting() {
    // Layout a, b as documented, and b or c on a body documented as a.
    for (model, layout_a) in [("ILCE-7M2", true), ("ILCE-9", false), ("ILCE-7M4", false)] {
        let record = shutter_9050(layout_a, ZERO_WORDS);
        for setting in [Some(1), Some(0), None] {
            assert_eq!(
                shutter_of(model, &record, setting),
                Some(Shutter::Electronic),
                "{model}, {setting:?}"
            );
        }
    }
}

#[test]
fn other_words_are_the_front_curtain_or_the_mechanical_shutter_by_the_setting() {
    for (model, layout_a) in [("ILCE-7M2", true), ("ILCE-9", false), ("ILCE-7M4", false)] {
        let record = shutter_9050(layout_a, SET_WORDS);
        for (setting, expected) in [
            (Some(1), Some(Shutter::ElectronicFrontCurtain)),
            (Some(0), Some(Shutter::Mechanical)),
            // No setting recorded, or one of a code no file holds.
            (None, None),
            (Some(2), None),
        ] {
            assert_eq!(
                shutter_of(model, &record, setting),
                expected,
                "{model}, {setting:?}"
            );
        }
    }
}

#[test]
fn the_words_are_read_at_the_place_of_the_bodys_layout() {
    // Zero words at the other layout's place, set ones at the body's.
    let mut plain = plain_9050(58, 50, COUNT);
    plain[32..38].copy_from_slice(&SET_WORDS);
    plain[38..44].copy_from_slice(&ZERO_WORDS);
    let record = cipher::encipher(&plain);
    assert_eq!(
        shutter_of("ILCE-7M2", &record, Some(0)),
        Some(Shutter::Mechanical)
    );
    let mut plain = plain_9050(70, 58, COUNT);
    plain[32..38].copy_from_slice(&ZERO_WORDS);
    plain[38..44].copy_from_slice(&SET_WORDS);
    let record = cipher::encipher(&plain);
    assert_eq!(
        shutter_of("ILCE-9", &record, Some(0)),
        Some(Shutter::Mechanical)
    );
}

#[test]
fn layout_d_and_a_record_that_does_not_check_give_no_shutter() {
    // Layout d holds no words: zeros where a, b and c hold them change
    // nothing.
    let mut plain = plain_9050(26, 10, COUNT);
    plain[32..44].fill(0);
    let record = cipher::encipher(&plain);
    assert_eq!(shutter_of("ILCE-6700", &record, Some(1)), None);
    // A record whose exposure time disagrees with Exif's, a body with
    // no checked layout, and words all FF.
    let mut plain = plain_9050(70, 58, COUNT);
    plain[38..44].fill(0);
    plain[70..72].copy_from_slice(&[0x00, 0x10]);
    assert_eq!(
        shutter_of("ILCE-9", &cipher::encipher(&plain), Some(1)),
        None
    );
    let record = shutter_9050(false, ZERO_WORDS);
    assert_eq!(shutter_of("ILCE-9M3", &record, Some(1)), None);
    let record = shutter_9050(false, [0xFF; 6]);
    assert_eq!(shutter_of("ILCE-9", &record, Some(1)), None);
}

/// [`plain_9050`]'s record for a body of layout `a` or of b or c,
/// with `byte` at 276, enciphered as a camera writes it.
fn aps_c_9050(layout_a: bool, byte: u8) -> Vec<u8> {
    let (time_at, count_at) = if layout_a { (58, 50) } else { (70, 58) };
    let mut plain = plain_9050(time_at, count_at, COUNT);
    plain[276] = byte;
    cipher::encipher(&plain)
}

/// The APS-C capture setting the file [`settings_9050_of`] describes
/// gives.
fn aps_c_of(model: &str, record: &[u8]) -> Option<ApsCCapture> {
    settings_9050_of(model, record, None).aps_c_capture_setting()
}

#[test]
fn byte_276_is_the_aps_c_capture_setting_of_the_full_frame_bodies_of_layout_a() {
    for model in ["ILCE-7", "ILCE-7M2", "ILCE-7R", "ILCE-7S", "SLT-A99V"] {
        for (byte, expected) in [
            (0, Some(ApsCCapture::Off)),
            (1, Some(ApsCCapture::On)),
            (2, None),
            (0x11, None),
        ] {
            assert_eq!(
                aps_c_of(model, &aps_c_9050(true, byte)),
                expected,
                "{model}, {byte}"
            );
        }
    }
}

#[test]
fn other_bodies_give_no_aps_c_capture_setting() {
    // An APS-C body of layout a, a body of layout b as documented, one
    // of layout c, one documented as a that passes b or c, one of
    // layout d, and a body with no checked layout.
    for (model, layout_a) in [
        ("ILCE-6000", true),
        ("SLT-A77V", true),
        ("ILCE-7M3", false),
        ("ILCE-1", false),
        ("ILCE-7M4", false),
        ("ILCE-9M3", false),
    ] {
        assert_eq!(aps_c_of(model, &aps_c_9050(layout_a, 1)), None, "{model}");
    }
    let mut plain = plain_9050(26, 10, COUNT);
    plain[276] = 1;
    assert_eq!(aps_c_of("ILCE-6700", &cipher::encipher(&plain)), None);
}

#[test]
fn a_record_too_short_or_that_does_not_check_gives_no_aps_c_capture_setting() {
    // A record that ends before byte 276 still gives its count.
    let record = aps_c_9050(true, 1);
    let settings = settings_9050_of("ILCE-7M2", &record[..276], None);
    assert_eq!(settings.aps_c_capture_setting(), None);
    assert_eq!(aps_c_of("ILCE-7M2", &record[..277]), Some(ApsCCapture::On));
    assert_eq!(
        sony_state_of("ILCE-7M2", &record[..276]),
        CameraState::default().with_shutter_count(12_345)
    );
    // An exposure time that disagrees with Exif's.
    let mut plain = plain_9050(58, 50, COUNT);
    plain[276] = 1;
    plain[58..60].copy_from_slice(&[0x00, 0x10]);
    assert_eq!(aps_c_of("ILCE-7M2", &cipher::encipher(&plain)), None);
}
