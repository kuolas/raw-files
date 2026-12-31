// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{directory, record_of, written};
use super::super::{LEVEL_INFO, SHOT_INFO};
use super::*;
use crate::canon_builder::{long_record, record, signed};
use crate::error::ErrorKind;
use crate::testing::{FAR, FailsFar, fraction};
use crate::tiff_builder::{Order, TiffBuilder};
use std::io::Cursor;

/// The state that a ShotInfo of `count` numbers gives, with `numbers` at their places,
/// for a picture of the release mode `release_mode`.
fn state(count: usize, numbers: &[(usize, u16)], release_mode: Option<ReleaseMode>) -> CameraState {
    let numbers = record(count, numbers);
    let shot_info = record_of(&numbers).unwrap();
    let (mut src, ifd) = written(|tiff, ifd| _ = tiff.short(ifd, SHOT_INFO, &numbers));
    camera_state(&mut src, &ifd, Some(&shot_info), release_mode).unwrap()
}

#[test]
fn the_temperature_is_the_recorded_number_less_128() {
    let of = |number| state(34, &[(12, number)], None).camera_temperature();
    for (number, degrees) in [(153, 25), (128, 0), (127, -1), (1, -127), (255, 127)] {
        assert_eq!(of(number), Some(degrees), "{number}");
    }
    // Not recorded, and past what the number can be.
    for number in [0, 256, signed(-1281), u16::MAX] {
        assert_eq!(of(number), None, "{number}");
    }
}

#[test]
fn a_shot_info_of_fewer_than_34_numbers_gives_no_temperature() {
    // The oldest bodies write 27.
    let of = |count| state(count, &[(12, 153)], None).camera_temperature();
    assert_eq!((of(27), of(33)), (None, None));
    assert_eq!((of(34), of(40)), (Some(25), Some(25)));
}

#[test]
fn the_place_in_a_burst_is_given_in_continuous_drive_alone() {
    let of = |number, release_mode| state(34, &[(9, number)], release_mode).sequence_number();
    let continuous = Some(ReleaseMode::Continuous);
    assert_eq!(of(1, continuous), Some(1));
    assert_eq!(of(2, continuous), Some(2));
    // What an EOS body writes, and a negative number.
    assert_eq!(of(0, continuous), None);
    assert_eq!(of(signed(-1), continuous), None);
    for release_mode in [
        None,
        Some(ReleaseMode::Single),
        Some(ReleaseMode::SelfTimer),
    ] {
        assert_eq!(of(1, release_mode), None, "{release_mode:?}");
    }
}

#[test]
fn a_file_without_shot_info_gives_no_state() {
    let (mut src, ifd) = written(|tiff, ifd| _ = tiff.short(ifd, 0x4001, &[1]));
    let state = camera_state(&mut src, &ifd, None, Some(ReleaseMode::Continuous));
    assert_eq!(state.unwrap(), CameraState::default());
}

/// The roll and the pitch that the LevelInfo `numbers` gives.
fn held(numbers: &[u32]) -> (Option<Rational>, Option<Rational>) {
    let (mut src, ifd) = written(|tiff, ifd| _ = tiff.long(ifd, LEVEL_INFO, numbers));
    let state = camera_state(&mut src, &ifd, None, None).unwrap();
    assert_eq!(state.yaw(), None);
    (state.roll(), state.pitch())
}

#[test]
fn the_roll_and_the_pitch_are_given_in_degrees_as_stored() {
    let of = |roll, pitch| held(&long_record(10, &[(4, roll), (5, pitch)]));
    let both = |roll, pitch| (Some(fraction(roll, 10)), Some(fraction(pitch, 10)));
    // An EOS R6 Mark III turned 3.5 degrees clockwise, and an EOS R5 Mark II that looks
    // down.
    assert_eq!(of(3565, 2), both(3565, 2));
    assert_eq!(of(31, 3233), both(31, 3233));
    assert_eq!(of(0, 0), both(0, 0));
    assert_eq!(of(3599, 3599), both(3599, 3599));
    // A full turn, or more, in either.
    for (roll, pitch) in [(3600, 2), (2, 3600), (u32::MAX, 2)] {
        assert_eq!(of(roll, pitch), (None, None), "{roll}, {pitch}");
    }
}

#[test]
fn a_level_info_that_is_not_sound_gives_no_angles() {
    let sound = long_record(10, &[(4, 31), (5, 32)]);
    assert!(held(&sound).0.is_some());
    assert_eq!(held(&sound[1..]), (None, None));
    assert_eq!(held(&long_record(5, &[(4, 31)])), (None, None));
}

/// What a file of `model` gave, whose temperature is 25 degrees.
fn of_model(model: &str) -> Metadata {
    let mut metadata = Metadata::default();
    metadata.camera.recorded_model = Some(model.to_owned());
    metadata.camera_state.camera_temperature = Some(25);
    metadata
}

/// A CameraInfo of `len` bytes, all `FF` but the temperature `stored` and the count
/// 149, each at its place.
fn camera_info(len: usize, temperature_at: usize, stored: u8, count_at: usize) -> Vec<u8> {
    let mut info = vec![0xFF; len.max(count_at + 4)];
    info[temperature_at] = stored;
    info[count_at..count_at + 4].copy_from_slice(&149_u32.to_le_bytes());
    info.truncate(len);
    info
}

/// The count that the CameraInfo `info` gives in a file that gave `metadata`.
fn count(info: &[u8], metadata: &Metadata) -> Option<u32> {
    let (mut src, ifd) = written(|tiff, ifd| _ = tiff.undefined(ifd, CAMERA_INFO, info));
    shutter_count(&mut src, &ifd, metadata).unwrap()
}

/// The nine bodies, with the bytes of the temperature and of the count, and the length
/// of the record that their files hold.
const BODIES: [(&str, usize, usize, usize); 9] = [
    ("Canon EOS R5", 2522, 2801, 4608),
    ("Canon EOS R6", 2522, 2801, 4608),
    ("Canon EOS R6m2", 3058, 3369, 4608),
    ("Canon EOS R8", 3058, 3369, 4608),
    ("Canon EOS R50", 3058, 3369, 4608),
    ("Canon EOS R7", 2912, 3219, 4608),
    ("Canon EOS R10", 2912, 3219, 4608),
    ("Canon EOS RP", 83, 2400, 2560),
    ("Canon PowerShot G5 X Mark II", 2438, 2709, 4608),
];

#[test]
fn each_body_has_its_count_where_its_files_have_it() {
    for (model, temperature_at, count_at, len) in BODIES {
        let info = camera_info(len, temperature_at, 153, count_at);
        assert_eq!(count(&info, &of_model(model)), Some(149), "{model}");
        // Bodies with a name that starts alike, and those whose place is not known.
        for other in [
            &format!("{model} Mark III"),
            "Canon EOS R5m2",
            "Canon EOS R100",
            "",
        ] {
            assert_eq!(count(&info, &of_model(other)), None, "{other}");
        }
    }
}

#[test]
fn a_count_is_given_where_the_two_temperatures_agree() {
    let r8 = of_model("Canon EOS R8");
    let of = |stored| count(&camera_info(4608, 3058, stored, 3369), &r8);
    assert_eq!(of(153), Some(149));
    for stored in [0, 25, 152, 154, 255] {
        assert_eq!(of(stored), None, "{stored}");
    }
    // A file whose ShotInfo gives none checks nothing, whatever CameraInfo holds.
    let mut unchecked = r8.clone();
    unchecked.camera_state.camera_temperature = None;
    for stored in [0, 128, 153] {
        let info = camera_info(4608, 3058, stored, 3369);
        assert_eq!(count(&info, &unchecked), None, "{stored}");
    }
    let mut unnamed = r8;
    unnamed.camera.recorded_model = None;
    assert_eq!(count(&camera_info(4608, 3058, 153, 3369), &unnamed), None);
}

#[test]
fn a_number_that_stands_for_no_count_gives_none() {
    let of = |number: u32| {
        let mut info = camera_info(4608, 2912, 153, 3219);
        info[3219..3223].copy_from_slice(&number.to_le_bytes());
        count(&info, &of_model("Canon EOS R7"))
    };
    assert_eq!((of(0), of(65_535)), (None, None));
    for number in [1, 65_534, 65_536, 300_000] {
        assert_eq!(of(number), Some(number));
    }
}

#[test]
fn a_camera_info_that_ends_before_the_count_gives_none() {
    let r8 = of_model("Canon EOS R8");
    let of = |len| count(&camera_info(len, 3058, 153, 3369), &r8);
    assert_eq!(of(3373), Some(149));
    assert_eq!((of(3372), of(3059)), (None, None));
    assert_eq!(count(&[0xFF; 3058], &r8), None);
    // Of another type, or not there.
    let (mut src, ifd) = written(|tiff, ifd| {
        tiff.short(ifd, CAMERA_INFO, &[0x9999; 2304]);
    });
    assert_eq!(shutter_count(&mut src, &ifd, &r8).unwrap(), None);
    let (mut src, ifd) = written(|tiff, ifd| _ = tiff.short(ifd, 0x4001, &[1]));
    assert_eq!(shutter_count(&mut src, &ifd, &r8).unwrap(), None);
}

#[test]
fn a_count_is_read_in_the_byte_order_of_its_directory() {
    let mut tiff = TiffBuilder::new(Order::Big);
    let ifd = tiff.ifd();
    let mut info = camera_info(4608, 3058, 153, 3369);
    info[3369..3373].reverse();
    tiff.undefined(ifd, CAMERA_INFO, &info);
    let (mut src, ifd) = directory(tiff.build().bytes);
    let count = shutter_count(&mut src, &ifd, &of_model("Canon EOS R8"));
    assert_eq!(count.unwrap(), Some(149));
}

/// The reader fails from [`FAR`] on: at the temperature, and then at the count alone.
#[test]
fn a_reader_that_fails_at_camera_info_is_an_error() {
    let far = usize::try_from(FAR).unwrap();
    for before in [far, far - 3200] {
        let mut tiff = TiffBuilder::new(Order::Little);
        let ifd = tiff.ifd();
        let info = camera_info(4608, 3058, 153, 3369);
        tiff.unsorted(ifd)
            .undefined(ifd, 0x4001, &vec![0; before])
            .undefined(ifd, CAMERA_INFO, &info);
        let bytes = tiff.build().bytes;
        let (mut whole, ifd) = directory(bytes.clone());
        let r8 = of_model("Canon EOS R8");
        assert_eq!(shutter_count(&mut whole, &ifd, &r8).unwrap(), Some(149));
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let err = shutter_count(&mut src, &ifd, &r8).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Io, "{before}");
    }
}
