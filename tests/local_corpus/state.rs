// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the rest of the camera's state: its temperatures, its
//! battery level and its angles. It checks the roll against the
//! orientation.

use std::collections::BTreeMap;
use std::fmt::{self, Write};

use raw_files::{Camera, Metadata, Orientation, Rational};

use crate::rolled;
use crate::support::samples::roll_agrees;

/// How many files give a value, with the lowest and the highest of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Spread {
    files: usize,
    /// The lowest and the highest value, `None` until a file gives one.
    range: Option<(i64, i64)>,
}

impl Spread {
    fn record(&mut self, value: Option<i64>) {
        let Some(value) = value else {
            return;
        };
        self.files += 1;
        let (lowest, highest) = self.range.unwrap_or((value, value));
        self.range = Some((lowest.min(value), highest.max(value)));
    }
}

impl std::fmt::Display for Spread {
    /// The count, then the range where there is one: `12, from 14 to 42`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.files)?;
        match self.range {
            Some((lowest, highest)) => write!(f, ", from {lowest} to {highest}"),
            None => Ok(()),
        }
    }
}

/// The fewest turned files with a roll before the test judges how many
/// of them disagree with their orientation. On fewer, one file says
/// little: a camera pointed straight up or down records a roll of its
/// own.
pub(crate) const MIN_TURNED: usize = 20;

/// A roll may disagree with its file's orientation on at most one turned
/// file in this many, before the test fails. A roll read at a wrong place
/// disagrees on every turned file.
pub(crate) const TURNED_PER_DISAGREEMENT: usize = 100;

/// What the files say of the camera's state beside its shutter counts,
/// in counts: the temperatures and the battery level, each with its
/// lowest and highest value, and the camera's angles. No angle is
/// printed.
#[derive(Default)]
pub(crate) struct StateTally {
    /// Files with an ambient temperature, in degrees Celsius.
    ambient_temperature: Spread,
    /// Files with a camera temperature, in degrees Celsius.
    camera_temperature: Spread,
    /// Files with a battery level.
    battery_level: Spread,
    /// Files with a roll, of which `pitch` have a pitch and `yaw` a yaw.
    roll: usize,
    pitch: usize,
    yaw: usize,
    /// Files with a pitch or a yaw and no roll, which the reader never
    /// gives.
    pub(crate) without_roll: usize,
    /// Files with a roll whose orientation is a quarter turn with no
    /// mirror, by body: its recorded Make and Model, never printed.
    pub(crate) turned: BTreeMap<(String, String), Turned>,
}

/// A body's files turned by their orientation that give a roll, of which
/// `agreeing` hold a roll that says the same turn ([`roll_agrees`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Turned {
    files: usize,
    agreeing: usize,
}

impl StateTally {
    pub(crate) fn record(&mut self, metadata: &Metadata) {
        let state = metadata.camera_state();
        self.ambient_temperature
            .record(state.ambient_temperature().map(i64::from));
        self.camera_temperature
            .record(state.camera_temperature().map(i64::from));
        self.battery_level
            .record(state.battery_level().map(i64::from));
        let Some(roll) = state.roll() else {
            self.without_roll += usize::from(state.pitch().is_some() || state.yaw().is_some());
            return;
        };
        self.roll += 1;
        self.pitch += usize::from(state.pitch().is_some());
        self.yaw += usize::from(state.yaw().is_some());
        if let Some(agrees) = roll_agrees(metadata.orientation(), roll) {
            let camera = metadata.camera();
            let body = (
                camera.recorded_make().unwrap_or_default().to_owned(),
                camera.recorded_model().unwrap_or_default().to_owned(),
            );
            let turned = self.turned.entry(body).or_default();
            turned.files += 1;
            turned.agreeing += usize::from(agrees);
        }
    }

    /// The turned files with a roll over every body.
    fn turned_total(&self) -> Turned {
        self.turned
            .values()
            .fold(Turned::default(), |sum, body| Turned {
                files: sum.files + body.files,
                agreeing: sum.agreeing + body.agreeing,
            })
    }

    /// Whether a body has at least [`MIN_TURNED`] turned files with a
    /// roll, and more of them disagree with their orientation than
    /// [`TURNED_PER_DISAGREEMENT`] allows.
    pub(crate) fn roll_disagrees_too_often(&self) -> bool {
        self.turned.values().any(|body| {
            let disagreeing = body.files - body.agreeing;
            body.files >= MIN_TURNED && disagreeing * TURNED_PER_DISAGREEMENT > body.files
        })
    }

    pub(crate) fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(
            out,
            "files with an ambient temperature: {}; a camera temperature: {}; a battery level: {}",
            self.ambient_temperature, self.camera_temperature, self.battery_level
        )?;
        let turned = self.turned_total();
        writeln!(
            out,
            "files with a roll: {}, of which with a pitch: {}, a yaw: {}; turned files with a roll: {}, of which the roll agrees with the orientation: {}",
            self.roll, self.pitch, self.yaw, turned.files, turned.agreeing
        )?;
        Ok(())
    }
}

/// The metadata of a file whose orientation is `orientation` and whose
/// camera's state is `state`.
fn held(orientation: Orientation, state: raw_files::CameraState) -> Metadata {
    Metadata::default()
        .with_orientation(orientation)
        .with_camera_state(state)
}

#[test]
fn the_state_tally_counts_each_value_with_its_lowest_and_highest() {
    let mut tally = StateTally::default();
    let empty = raw_files::CameraState::default;
    for state in [
        empty()
            .with_ambient_temperature(25)
            .with_camera_temperature(31),
        empty().with_ambient_temperature(-4).with_battery_level(108),
        empty().with_ambient_temperature(12),
        empty().with_battery_level(0),
        empty(),
    ] {
        tally.record(&held(Orientation::NoTransforms, state));
    }
    let spread = |files, range| Spread { files, range };
    assert_eq!(tally.ambient_temperature, spread(3, Some((-4, 25))));
    assert_eq!(tally.camera_temperature, spread(1, Some((31, 31))));
    assert_eq!(tally.battery_level, spread(2, Some((0, 108))));
    assert_eq!(tally.ambient_temperature.to_string(), "3, from -4 to 25");
    assert_eq!(Spread::default().to_string(), "0");
    assert_eq!((tally.roll, tally.pitch, tally.yaw), (0, 0, 0));
}

#[test]
fn the_state_tally_judges_the_roll_of_the_turned_files_alone() {
    let mut tally = StateTally::default();
    let angle = |degrees: u32| Rational::new(degrees * 65_536, 65_536).unwrap();
    // Upright, mirrored and upside-down files are counted, not judged,
    // whatever their roll: 180 is a picture taken upside down, 90 one
    // taken with the rotation setting off.
    for (orientation, degrees) in [
        (Orientation::NoTransforms, 1),
        (Orientation::NoTransforms, 180),
        (Orientation::NoTransforms, 90),
        (Orientation::Rotate90FlipH, 0),
        (Orientation::Rotate180, 0),
    ] {
        tally.record(&held(orientation, rolled(degrees)));
    }
    assert_eq!((tally.roll, tally.turned_total().files), (5, 0));
    // A picture to turn 270 degrees clockwise holds a roll near 90, and
    // one to turn 90 a roll near 270.
    for (orientation, degrees, agrees) in [
        (Orientation::Rotate270, 90, true),
        (Orientation::Rotate270, 46, true),
        (Orientation::Rotate270, 134, true),
        (Orientation::Rotate90, 270, true),
        (Orientation::Rotate270, 270, false),
        (Orientation::Rotate90, 90, false),
        (Orientation::Rotate90, 1, false),
        (Orientation::Rotate270, 359, false),
        (Orientation::Rotate270, 136, false),
    ] {
        let before = tally.turned_total();
        tally.record(&held(orientation, rolled(degrees)));
        assert_eq!(
            tally.turned_total(),
            Turned {
                files: before.files + 1,
                agreeing: before.agreeing + usize::from(agrees),
            },
            "{orientation:?}, {degrees}"
        );
    }
    // The pitch and the yaw are counted beside a roll, and a file that
    // gives either without a roll is counted apart.
    let all = rolled(2).with_pitch(angle(358)).with_yaw(angle(120));
    tally.record(&held(Orientation::NoTransforms, all));
    let no_roll = raw_files::CameraState::default().with_pitch(angle(3));
    tally.record(&held(Orientation::NoTransforms, no_roll));
    assert_eq!((tally.roll, tally.pitch, tally.yaw), (15, 1, 1));
    assert_eq!(tally.without_roll, 1);
}

#[test]
fn a_roll_that_disagrees_on_more_than_one_turned_file_in_a_hundred_fails() {
    // `agreeing` turned files whose roll says the orientation's turn,
    // and `disagreeing` whose roll is near 0, as one read at a wrong
    // place is.
    let tally_of = |agreeing: usize, disagreeing: usize| {
        let mut tally = StateTally::default();
        for _ in 0..agreeing {
            tally.record(&held(Orientation::Rotate270, rolled(90)));
        }
        for _ in 0..disagreeing {
            tally.record(&held(Orientation::Rotate270, rolled(0)));
        }
        tally
    };
    // One in 100 is allowed, two are not.
    assert!(!tally_of(100, 0).roll_disagrees_too_often());
    assert!(!tally_of(99, 1).roll_disagrees_too_often());
    assert!(tally_of(98, 2).roll_disagrees_too_often());
    // A wrong place: every turned file disagrees.
    assert!(tally_of(0, 20).roll_disagrees_too_often());
    // Fewer than 20 turned files are not judged.
    assert!(!tally_of(0, 19).roll_disagrees_too_often());
    assert!(!tally_of(10, 9).roll_disagrees_too_often());
    assert!(tally_of(10, 10).roll_disagrees_too_often());
    // No turned file at all.
    assert!(!StateTally::default().roll_disagrees_too_often());
    // Each body is judged apart: one read at a wrong place fails among
    // the agreeing files of another.
    let mut tally = tally_of(10_000, 0);
    for _ in 0..MIN_TURNED {
        let metadata = held(Orientation::Rotate270, rolled(0))
            .with_camera(Camera::default().with_recorded_model("NIKON Z 30"));
        tally.record(&metadata);
    }
    assert!(tally.roll_disagrees_too_often());
}
