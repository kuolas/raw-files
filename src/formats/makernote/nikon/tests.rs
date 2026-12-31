// SPDX-License-Identifier: GPL-3.0-or-later

use super::testing::{
    ORDERS, Z9, af_info2, entry_at, exif_file, expected, jpeg_metadata_of, makernote_metadata,
    metadata_of, nikon_file, read_file, retyped, shot_info, tags_block, whole,
};
use super::*;
use crate::containers::tiff::tags::MAKER_NOTE;
use crate::containers::tiff::{self, walk};
use crate::error::ErrorKind;
use crate::formats::standard_tags;
use crate::limits::Limits;
use crate::metadata::camera_state::CameraState;
use crate::rational::Rational;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{Order, UNDEFINED};
use std::io::Cursor;

#[test]
fn the_shutter_counts_are_read_as_recorded_in_a_raw_file_and_a_jpeg() {
    // A Z 9's two counts: it has no mechanical shutter, so the second
    // is 0, as on the public samples 5146 to 5148.
    for order in ORDERS {
        let block = tags_block(order, |inner, ifd| {
            inner
                .long(ifd, MECHANICAL_SHUTTER_COUNT, &[0])
                .long(ifd, SHUTTER_COUNT, &[123_456]);
        })
        .0;
        let raw = metadata_of(exif_file(order, &block, whole(&block), |_, _| {}));
        let jpeg = jpeg_metadata_of(
            exif_file(order, &block, whole(&block), |_, _| {}),
            [6000, 4000],
        );
        for (picture, metadata) in [("raw", raw), ("JPEG", jpeg)] {
            let state = &metadata.camera_state;
            assert_eq!(state.shutter_count, Some(123_456), "{order:?}, {picture}");
            assert_eq!(
                state.mechanical_shutter_count,
                Some(0),
                "{order:?}, {picture}"
            );
        }
    }
}

#[test]
fn each_shutter_count_is_read_without_the_other() {
    // A D300 writes ShutterCount alone (public sample 928), and no
    // body measured writes MechanicalShutterCount alone.
    for order in ORDERS {
        let metadata = makernote_metadata(order, |inner, ifd| {
            inner.long(ifd, SHUTTER_COUNT, &[4_321]);
        });
        assert_eq!(
            metadata.camera_state.shutter_count,
            Some(4_321),
            "{order:?}"
        );
        assert_eq!(
            metadata.camera_state.mechanical_shutter_count, None,
            "{order:?}"
        );
        let metadata = makernote_metadata(order, |inner, ifd| {
            inner.long(ifd, MECHANICAL_SHUTTER_COUNT, &[17]);
        });
        assert_eq!(metadata.camera_state.shutter_count, None, "{order:?}");
        assert_eq!(
            metadata.camera_state.mechanical_shutter_count,
            Some(17),
            "{order:?}"
        );
    }
}

#[test]
fn a_shutter_count_of_another_type_or_count_is_not_read() {
    for order in ORDERS {
        for tag in [SHUTTER_COUNT, MECHANICAL_SHUTTER_COUNT] {
            // One SHORT, which holds the same number in the entry;
            // and two LONGs, stored out of line.
            let short = tags_block(order, |inner, ifd| {
                inner.short(ifd, tag, &[7]);
            })
            .0;
            let two = tags_block(order, |inner, ifd| {
                inner.long(ifd, tag, &[7, 8]);
            })
            .0;
            // One LONG declared as an UNDEFINED of four bytes.
            let long = tags_block(order, |inner, ifd| {
                inner.long(ifd, tag, &[7]);
            });
            let undefined = retyped(order, long.0, long.1, UNDEFINED, 4);
            for (label, block) in [
                ("SHORT", short),
                ("two LONGs", two),
                ("UNDEFINED", undefined),
            ] {
                let metadata = metadata_of(exif_file(order, &block, whole(&block), |_, _| {}));
                assert_eq!(
                    metadata.camera_state,
                    CameraState::default(),
                    "{order:?}, {tag:#06x}, {label}"
                );
            }
        }
    }
}

/// The camera's state that [`metadata`](fn@metadata) gives for a
/// file in byte order `order` of the body `model` whose MakerNote
/// holds `record` as its ShotInfo, read as `picture` with `key`.
fn state_with_shot_info(
    order: Order,
    model: &str,
    record: &[u8],
    picture: Picture,
    key: Option<Key>,
) -> CameraState {
    let block = tags_block(order, |inner, ifd| {
        inner.undefined(ifd, SHOT_INFO, record);
    })
    .0;
    let (mut src, makernote, mut standard) =
        read_file(exif_file(order, &block, whole(&block), |_, _| {}));
    standard.metadata.camera.recorded_model = Some(model.to_owned());
    metadata(&mut src, &makernote, standard, picture, key)
        .unwrap()
        .camera_state
}

#[test]
fn the_cameras_angles_are_read_from_shot_info_in_a_raw_file_and_a_jpeg() {
    // 90.5, 358.25 and 271 degrees, each over 65,536, at the place a
    // Z 9's offset points at.
    let key = Key::new(0x1B, 0x4E);
    let numbers = [5_931_008, 23_478_272, 17_760_256];
    let record = shot_info(key, b"0805", 3000, (132, 2500), (2500, numbers));
    let [roll, pitch, yaw] = numbers.map(|numerator| Rational {
        numerator,
        denominator: 65_536,
    });
    let expected = CameraState::default()
        .with_roll(roll)
        .with_pitch(pitch)
        .with_yaw(yaw);
    for order in ORDERS {
        for picture in [Picture::Raw, Picture::Rendered] {
            assert_eq!(
                state_with_shot_info(order, "NIKON Z 9", &record, picture, Some(key)),
                expected,
                "{order:?}, {picture:?}"
            );
            // Another body, and a file that gives no key.
            assert_eq!(
                state_with_shot_info(order, "NIKON Z 8", &record, picture, Some(key)),
                CameraState::default(),
                "{order:?}, {picture:?}"
            );
            assert_eq!(
                state_with_shot_info(order, "NIKON Z 9", &record, picture, None),
                CameraState::default(),
                "{order:?}, {picture:?}"
            );
        }
    }
}

#[test]
fn a_reader_failure_while_reading_the_angles_is_an_error() {
    // The block placed so that ShotInfo's head lies before FAR and
    // the orientation record, 500 bytes before its end, from FAR on:
    // the value's byte 1000 is at FAR.
    let order = Order::Little;
    let key = Key::new(0x1B, 0x4E);
    let numbers = [5_931_008, 23_478_272, 17_760_256];
    let record = shot_info(key, b"0805", 3000, (132, 2500), (2500, numbers));
    let block = tags_block(order, |inner, ifd| {
        inner.undefined(ifd, SHOT_INFO, &record);
    })
    .0;
    let at = FAR - (whole(&block) - 2000);
    let bytes = nikon_file(order, at, &block, 0, |builder, exif| {
        entry_at(builder, exif, MAKER_NOTE, UNDEFINED, at, whole(&block));
    });
    // The file is sound, for a reader that does not fail.
    let (mut src, makernote, mut standard) = read_file(bytes.clone());
    standard.metadata.camera.recorded_model = Some("NIKON Z 9".to_owned());
    let state = metadata(&mut src, &makernote, standard, Picture::Raw, Some(key))
        .unwrap()
        .camera_state;
    assert!(state.roll.is_some() && state.pitch.is_some() && state.yaw.is_some());

    // The same file behind a reader that fails from FAR on, as a
    // format's reader has it before it calls `metadata`.
    let failing = |bytes: Vec<u8>| {
        let limits = Limits::default();
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = tiff::Block::file(src.len());
        let tree = walk(&mut src, &file_block, &limits).unwrap();
        let makernote = read(&mut src, &tree, &limits)
            .unwrap()
            .expect("a MakerNote");
        let mut standard = standard_tags::read(&mut src, &tree).unwrap();
        standard.metadata.camera.recorded_model = Some("NIKON Z 9".to_owned());
        (src, makernote, standard)
    };
    let (mut src, makernote, standard) = failing(bytes.clone());
    let err = metadata(&mut src, &makernote, standard, Picture::Raw, Some(key))
        .expect_err("the read fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    // Without a key the record is not read, and nothing fails.
    let (mut src, makernote, standard) = failing(bytes);
    let state = metadata(&mut src, &makernote, standard, Picture::Raw, None)
        .unwrap()
        .camera_state;
    assert_eq!(state, CameraState::default());
}

#[test]
fn a_reader_failure_while_reading_af_info2_is_an_error() {
    // The block placed so that its inner header and MakerNote IFD lie
    // before FAR and AFInfo2's value, its last 80 bytes, from FAR on.
    let order = Order::Little;
    let block = tags_block(order, |inner, ifd| {
        inner.undefined(ifd, AF_INFO2, &af_info2(order, "0400", Z9));
    })
    .0;
    let at = FAR - (whole(&block) - 80);
    let bytes = nikon_file(order, at, &block, 0, |builder, exif| {
        entry_at(builder, exif, MAKER_NOTE, UNDEFINED, at, whole(&block));
    });
    // The file is sound, for a reader that does not fail.
    assert_eq!(
        metadata_of(bytes.clone())
            .focus_points()
            .and_then(FocusPoints::primary_focus),
        Some(expected(Z9, Some(true)))
    );

    let limits = Limits::default();
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let file_block = tiff::Block::file(src.len());
    let tree = walk(&mut src, &file_block, &limits).unwrap();
    let makernote = read(&mut src, &tree, &limits)
        .unwrap()
        .expect("a MakerNote");
    let standard = standard_tags::read(&mut src, &tree).unwrap();
    let err =
        metadata(&mut src, &makernote, standard, Picture::Raw, None).expect_err("the read fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
}
