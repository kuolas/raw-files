// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::record_of;
use super::*;
use crate::canon_builder::{record, signed};

/// The state that a ShotInfo of `count` numbers gives, with `numbers` at their places,
/// for a picture of the release mode `release_mode`.
fn state(count: usize, numbers: &[(usize, u16)], release_mode: Option<ReleaseMode>) -> CameraState {
    let shot_info = record_of(&record(count, numbers)).unwrap();
    camera_state(Some(&shot_info), release_mode)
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
    let state = camera_state(None, Some(ReleaseMode::Continuous));
    assert_eq!(state, CameraState::default());
}
