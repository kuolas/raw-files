// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn the_empty_state_has_no_value() {
    let state = CameraState::default();
    assert_eq!(state.shutter_count(), None);
    assert_eq!(state.mechanical_shutter_count(), None);
    assert_eq!(state.ambient_temperature(), None);
    assert_eq!(state.camera_temperature(), None);
    assert_eq!(state.battery_level(), None);
    assert_eq!(state.roll(), None);
    assert_eq!(state.pitch(), None);
    assert_eq!(state.yaw(), None);
    assert_eq!(state.sequence_number(), None);
    assert_eq!(state.shots_since_power_up(), None);
}

#[test]
fn each_with_method_sets_its_own_value_and_replaces_the_last() {
    let state = CameraState::default().with_shutter_count(7);
    assert_eq!(state.shutter_count(), Some(7));
    assert_eq!(state.mechanical_shutter_count(), None);
    let state = state.with_shutter_count(8).with_mechanical_shutter_count(3);
    assert_eq!(state.shutter_count(), Some(8));
    assert_eq!(state.mechanical_shutter_count(), Some(3));
    let state = state.with_mechanical_shutter_count(4);
    assert_eq!(state.shutter_count(), Some(8));
    assert_eq!(state.mechanical_shutter_count(), Some(4));
}

#[test]
fn each_temperature_is_set_alone_and_may_be_below_zero() {
    let empty = CameraState::default();
    assert_eq!(
        empty.clone().with_ambient_temperature(-5),
        CameraState {
            ambient_temperature: Some(-5),
            ..empty.clone()
        }
    );
    assert_eq!(
        empty.clone().with_camera_temperature(31),
        CameraState {
            camera_temperature: Some(31),
            ..empty.clone()
        }
    );
    let state = empty
        .with_ambient_temperature(-5)
        .with_camera_temperature(31)
        .with_ambient_temperature(22);
    assert_eq!(state.ambient_temperature(), Some(22));
    assert_eq!(state.camera_temperature(), Some(31));
}

#[test]
fn the_battery_level_is_set_alone_and_kept_above_100() {
    let empty = CameraState::default();
    assert_eq!(
        empty.clone().with_battery_level(108),
        CameraState {
            battery_level: Some(108),
            ..empty.clone()
        }
    );
    let state = empty.with_battery_level(108).with_battery_level(0);
    assert_eq!(state.battery_level(), Some(0));
}

#[test]
fn each_angle_is_set_alone_and_kept_as_given() {
    let degrees = |numerator| Rational {
        numerator,
        denominator: 65_536,
    };
    let empty = CameraState::default();
    assert_eq!(
        empty.clone().with_roll(degrees(1)),
        CameraState {
            roll: Some(degrees(1)),
            ..empty.clone()
        }
    );
    assert_eq!(
        empty.clone().with_pitch(degrees(2)),
        CameraState {
            pitch: Some(degrees(2)),
            ..empty.clone()
        }
    );
    assert_eq!(
        empty.clone().with_yaw(degrees(3)),
        CameraState {
            yaw: Some(degrees(3)),
            ..empty.clone()
        }
    );
    // Not reduced, and no range asked of it: 720/2 stays 720/2.
    let half_turns = Rational {
        numerator: 720,
        denominator: 2,
    };
    let state = empty
        .with_roll(degrees(1))
        .with_pitch(degrees(2))
        .with_yaw(degrees(3))
        .with_roll(half_turns);
    assert_eq!(state.roll(), Some(half_turns));
    assert_eq!(state.pitch(), Some(degrees(2)));
    assert_eq!(state.yaw(), Some(degrees(3)));
}

#[test]
fn the_sequence_number_is_set_alone_and_kept_as_given() {
    let empty = CameraState::default();
    assert_eq!(
        empty.clone().with_sequence_number(3),
        CameraState {
            sequence_number: Some(3),
            ..empty.clone()
        }
    );
    let state = empty.with_sequence_number(3).with_sequence_number(0);
    assert_eq!(state.sequence_number(), Some(0));
}

#[test]
fn the_shots_since_power_up_are_set_alone_and_replace_the_last() {
    let empty = CameraState::default();
    assert_eq!(
        empty.clone().with_shots_since_power_up(42),
        CameraState {
            shots_since_power_up: Some(42),
            ..empty.clone()
        }
    );
    let state = empty
        .with_shots_since_power_up(42)
        .with_sequence_number(2)
        .with_shots_since_power_up(43);
    assert_eq!(state.shots_since_power_up(), Some(43));
    assert_eq!(state.sequence_number(), Some(2));
}
