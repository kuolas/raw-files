// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the counts in capture order: the shutter count, the
//! mechanical shutter's count, a picture's place in its burst and the shots
//! since power-up.

use std::collections::BTreeMap;
use std::fmt::{self, Write};

use raw_files::{Camera, DateTime, Metadata};

/// A camera, as the files record it: its Make, Model and serial number.
type CameraKey = (String, String, String);

/// One file's counts, kept to put a camera's files in capture order:
/// when it was taken, its file name, which breaks ties between files
/// taken in the same second, and its four counts.
pub(crate) struct Release {
    time: i128,
    name: String,
    counts: [Option<u32>; 4],
}

/// The names of the four counts, in the order of [`Release::counts`]:
/// the two shutter counts, the picture's place in its burst
/// ([`CameraState::sequence_number`](raw_files::CameraState::sequence_number))
/// and the shots since power-up.
pub(crate) const COUNTS: [&str; 4] = [
    "shutter count",
    "mechanical shutter count",
    "place in a burst",
    "shots since power-up",
];

/// Whether each count of [`COUNTS`] starts again at 1: the place in a
/// burst with each burst, the shots since power-up each time the camera
/// is switched on. The shutter counts never do.
///
/// So the check shows a body whose field is no counter of bursts or of
/// shots, not a reader that is wrong now and then. A 1 read in place of
/// a later frame's number counts as a restart: real bursts start again
/// within [`SAME_RUN`] often, 167 times on my Z 9's files. A reader that
/// always gives 1 only ties, and one that reads the bytes in the wrong
/// order still rises. The unit tests hold the reader to each value, and
/// the sample rows the place in a burst: 3 rows give a later frame's
/// number, the rest 1 or none. One sample row gives the shots since
/// power-up, the ILCE-7M2's file 968, and it gives 4.
const STARTS_AGAIN: [bool; 4] = [false, false, true, true];

/// How far apart two files of one camera may be, in nanoseconds, for a
/// count that starts again at 1 to be judged when it falls to another
/// number: 1.5 s. The frames of a burst lie closer, and on my ILCE-7M2
/// and Z 9 files every fall between two frames that close is a fall to
/// the number 1. A fall between files further apart is a run whose first
/// frames are not among the files, as in a folder that holds some frames
/// of each burst.
const SAME_RUN: i128 = 1_500_000_000;

/// A count may fall from one file to the next in capture order on at most
/// one step in this many of a camera's, before the test fails. A count
/// read at a wrong place falls on far more: my ILCE-7M2's raw files fall
/// on 2 steps in 3,160, and read at another layout's place on 832.
pub(crate) const STEPS_PER_FALL: usize = 100;

/// The fewest steps a camera's count must take before the test judges
/// its falls. On fewer files, one fall says little: a camera whose clock
/// was reset puts its files out of order, and two cameras of a model that
/// record no serial number count as one.
pub(crate) const MIN_STEPS: usize = 20;

/// How each camera's counts move in capture order, in counts: no count,
/// no time, no file name and no Model is printed.
///
/// A camera is its Make, Model and serial number, as the files record
/// them; without a serial number, it is every file of its Model. Its
/// files are sorted by capture time, then by file name, and each step
/// from one file to the next rises, ties or falls. A count that starts
/// again at 1 ([`STARTS_AGAIN`]) restarts where it steps to 1 from
/// another number, and where it falls to another number between files
/// [`SAME_RUN`] or more apart, the step is a gap, not judged. The steps
/// are summed by the maker the library names, such as "Nikon".
#[derive(Default)]
pub(crate) struct CountTally {
    /// The files with a capture time and any of the counts, by camera.
    pub(crate) cameras: BTreeMap<CameraKey, Vec<Release>>,
    /// The maker the library names for each camera, "other" for none.
    makers: BTreeMap<CameraKey, String>,
    /// Files with a count, each count apart.
    with_count: [usize; 4],
    /// Files with a count but no capture time, which cannot be put in
    /// order.
    without_time: usize,
}

/// How a count moves along one camera's files, or the sum over several.
/// Only a count that starts again at 1 restarts or has gaps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Steps {
    rises: usize,
    ties: usize,
    falls: usize,
    restarts: usize,
    gaps: usize,
}

impl Steps {
    fn add(&mut self, other: Steps) {
        self.rises += other.rises;
        self.ties += other.ties;
        self.falls += other.falls;
        self.restarts += other.restarts;
        self.gaps += other.gaps;
    }

    /// The steps judged: every step but the gaps.
    fn total(self) -> usize {
        self.rises + self.ties + self.falls + self.restarts
    }

    /// Whether the count takes at least [`MIN_STEPS`] steps, and falls on
    /// more of them than [`STEPS_PER_FALL`] allows.
    fn falls_too_often(self) -> bool {
        self.total() >= MIN_STEPS && self.falls * STEPS_PER_FALL > self.total()
    }
}

impl CountTally {
    /// Keeps the counts of the file `name`, whose metadata is `metadata`.
    pub(crate) fn record(&mut self, metadata: &Metadata, name: &str) {
        let state = metadata.camera_state();
        let counts = [
            state.shutter_count(),
            state.mechanical_shutter_count(),
            state.sequence_number(),
            state.shots_since_power_up(),
        ];
        if counts == [None; 4] {
            return;
        }
        for (with, count) in self.with_count.iter_mut().zip(counts) {
            *with += usize::from(count.is_some());
        }
        let Some(time) = metadata.capture_time() else {
            self.without_time += 1;
            return;
        };
        let camera = metadata.camera();
        let key = (
            camera.recorded_make().unwrap_or_default().to_owned(),
            camera.recorded_model().unwrap_or_default().to_owned(),
            camera.serial_number().unwrap_or_default().to_owned(),
        );
        let maker = camera.make().map_or("other", |make| make.name());
        self.makers.insert(key.clone(), maker.to_owned());
        self.cameras.entry(key).or_default().push(Release {
            time: time.to_local_nanoseconds(),
            name: name.to_owned(),
            counts,
        });
    }

    /// How count `which` of [`COUNTS`] moves along each camera's files in
    /// capture order, by camera, for each camera whose files hold it.
    fn steps(&self, which: usize) -> BTreeMap<&CameraKey, Steps> {
        let mut by_camera = BTreeMap::new();
        for (camera, releases) in &self.cameras {
            let mut order: Vec<&Release> = releases.iter().collect();
            order.sort_by(|a, b| (a.time, &a.name).cmp(&(b.time, &b.name)));
            let counts: Vec<(i128, u32)> = order
                .iter()
                .filter_map(|r| Some((r.time, r.counts[which]?)))
                .collect();
            if counts.is_empty() {
                continue;
            }
            let mut steps = Steps::default();
            for pair in counts.windows(2) {
                let ((before, from), (after, to)) = (pair[0], pair[1]);
                match to.cmp(&from) {
                    std::cmp::Ordering::Greater => steps.rises += 1,
                    std::cmp::Ordering::Equal => steps.ties += 1,
                    std::cmp::Ordering::Less if STARTS_AGAIN[which] && to == 1 => {
                        steps.restarts += 1;
                    }
                    std::cmp::Ordering::Less
                        if STARTS_AGAIN[which] && after - before >= SAME_RUN =>
                    {
                        steps.gaps += 1;
                    }
                    std::cmp::Ordering::Less => steps.falls += 1,
                }
            }
            by_camera.insert(camera, steps);
        }
        by_camera
    }

    /// How many cameras' count `which` falls too often
    /// ([`Steps::falls_too_often`]).
    pub(crate) fn falling(&self, which: usize) -> usize {
        self.steps(which)
            .into_values()
            .filter(|steps| steps.falls_too_often())
            .count()
    }

    pub(crate) fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(
            out,
            "files with a shutter count: {}, a mechanical shutter count: {}, a place in a burst: {}, shots since power-up: {}, any but no capture time: {}",
            self.with_count[0],
            self.with_count[1],
            self.with_count[2],
            self.with_count[3],
            self.without_time
        )?;
        for (which, name) in COUNTS.iter().enumerate() {
            let mut by_maker: BTreeMap<&str, (usize, usize, Steps)> = BTreeMap::new();
            for (camera, steps) in self.steps(which) {
                let (cameras, judged, sum) = by_maker.entry(&self.makers[camera]).or_default();
                *cameras += 1;
                *judged += usize::from(steps.total() >= MIN_STEPS);
                sum.add(steps);
            }
            let rows: Vec<String> = by_maker
                .iter()
                .filter(|(_, (_, _, steps))| *steps != Steps::default())
                .map(|(maker, (cameras, judged, s))| {
                    let restarts = if STARTS_AGAIN[which] {
                        format!(", {} restarts at 1, {} gaps", s.restarts, s.gaps)
                    } else {
                        String::new()
                    };
                    format!(
                        "{maker}: {cameras} cameras, {judged} of at least {MIN_STEPS} steps, {} rises, {} ties, {} falls{restarts}",
                        s.rises, s.ties, s.falls
                    )
                })
                .collect();
            writeln!(
                out,
                "{name} in capture order, by maker: {{{}}}",
                rows.join("; ")
            )?;
        }
        Ok(())
    }
}

/// The metadata of a file of the camera of serial number `serial`, an
/// ILCE-7M2, taken `second` seconds into a day, whose counts are
/// `counts`.
fn released(serial: &str, second: u8, counts: [Option<u32>; 2]) -> Metadata {
    let mut state = raw_files::CameraState::default();
    if let Some(count) = counts[0] {
        state = state.with_shutter_count(count);
    }
    if let Some(count) = counts[1] {
        state = state.with_mechanical_shutter_count(count);
    }
    Metadata::default()
        .with_camera(
            Camera::default()
                .with_recorded_make("SONY")
                .with_recorded_model("ILCE-7M2")
                .with_serial_number(serial),
        )
        .with_capture_time(DateTime::new(2025, 7, 11, 16, second / 60, second % 60).unwrap())
        .with_camera_state(state)
}

#[test]
fn the_count_tally_orders_by_time_then_file_name_and_each_camera_apart() {
    let mut tally = CountTally::default();
    // Recorded out of order: two files of one second, which their names
    // order, and a second camera, whose files would fall between the
    // first's were the two one camera.
    tally.record(&released("1", 2, [Some(12), None]), "DSC00012.ARW");
    tally.record(&released("1", 1, [Some(11), None]), "DSC00011.ARW");
    tally.record(&released("1", 1, [Some(10), None]), "DSC00010.ARW");
    tally.record(&released("2", 1, [Some(30), None]), "DSC00030.ARW");
    tally.record(&released("2", 3, [Some(31), None]), "DSC00031.ARW");
    // The time comes before the name: the file numbers of a third camera
    // start again after 9999, and its counts still rise.
    tally.record(&released("3", 5, [Some(100), None]), "DSC09999.ARW");
    tally.record(&released("3", 6, [Some(101), None]), "DSC00001.ARW");
    // A bracket's next picture, made from the same exposure, holds the
    // same count: a tie.
    tally.record(&released("1", 2, [Some(12), None]), "DSC00016.ARW");
    // No time: counted, not ordered.
    tally.record(
        &Metadata::default()
            .with_camera_state(raw_files::CameraState::default().with_shutter_count(1)),
        "DSC00001.ARW",
    );
    // No count: not counted.
    tally.record(&released("1", 4, [None, None]), "DSC00014.ARW");
    assert_eq!(tally.with_count, [9, 0, 0, 0]);
    assert_eq!(tally.without_time, 1);
    let steps: Vec<Steps> = tally.steps(0).into_values().collect();
    let rises = |rises, ties| Steps {
        rises,
        ties,
        ..Steps::default()
    };
    assert_eq!(steps, [rises(2, 1), rises(1, 0), rises(1, 0)]);
    assert_eq!(tally.falling(0), 0);
    // No file holds the mechanical count: no camera has its steps.
    assert!(tally.steps(1).is_empty());
}

/// The metadata of a file of an ILCE-7M2 taken `millis` milliseconds
/// into a minute, whose place in its burst is `place` and whose shots
/// since power-up are `shots`.
fn framed(millis: u32, place: Option<u32>, shots: Option<u32>) -> Metadata {
    let mut state = raw_files::CameraState::default();
    if let Some(place) = place {
        state = state.with_sequence_number(place);
    }
    if let Some(shots) = shots {
        state = state.with_shots_since_power_up(shots);
    }
    let second = u8::try_from(millis / 1_000).unwrap();
    let time = DateTime::new(2025, 7, 11, 16, 0, second)
        .unwrap()
        .with_subseconds(millis % 1_000 * 1_000_000, 3)
        .unwrap();
    Metadata::default()
        .with_camera(
            Camera::default()
                .with_recorded_make("SONY")
                .with_recorded_model("ILCE-7M2")
                .with_serial_number("1"),
        )
        .with_capture_time(time)
        .with_camera_state(state)
}

#[test]
fn a_count_that_starts_again_restarts_at_one_and_falls_only_within_a_run() {
    let mut tally = CountTally::default();
    // A burst of three frames, a second burst at once, and a third whose
    // first frame the folder lacks, two seconds on: a gap. Then a fall
    // from 3 to 2 within a run, which no camera writes.
    for (millis, place) in [
        (0, 1),
        (300, 2),
        (600, 3),
        (900, 1),
        (1_200, 2),
        (1_500, 3),
        (3_500, 2),
        (3_800, 3),
        (4_100, 2),
    ] {
        tally.record(&framed(millis, Some(place), None), &format!("{millis}"));
    }
    let steps = tally.steps(2).into_values().next().unwrap();
    assert_eq!(
        steps,
        Steps {
            rises: 5,
            ties: 0,
            falls: 1,
            restarts: 1,
            gaps: 1,
        }
    );
    assert_eq!(steps.total(), 7);
    assert_eq!(tally.with_count, [0, 0, 9, 0]);
    // The shots since power-up are judged the same way, apart.
    let mut tally = CountTally::default();
    for (millis, shots) in [(0, 7), (500, 1), (5_000, 1), (5_400, 4), (5_800, 3)] {
        tally.record(&framed(millis, None, Some(shots)), &format!("{millis}"));
    }
    let steps = tally.steps(3).into_values().next().unwrap();
    assert_eq!(
        (steps.restarts, steps.ties, steps.rises, steps.falls),
        (1, 1, 1, 1)
    );
    assert!(tally.steps(2).is_empty());
    // A shutter count never starts again: a step to 1, or a fall between
    // files far apart, is a fall.
    let mut tally = CountTally::default();
    tally.record(&released("1", 1, [Some(5), None]), "DSC00005.ARW");
    tally.record(&released("1", 2, [Some(1), None]), "DSC00001.ARW");
    tally.record(&released("1", 30, [Some(0), None]), "DSC00000.ARW");
    let steps = tally.steps(0).into_values().next().unwrap();
    assert_eq!((steps.falls, steps.restarts, steps.gaps), (2, 0, 0));
}

#[test]
fn a_place_in_a_burst_that_falls_within_runs_too_often_fails() {
    // 21 frames 0.1 s apart: 20 steps, each a rise but `falls` of them.
    let tally_with = |falls: &[u32]| {
        let mut tally = CountTally::default();
        for frame in 0..=20_u32 {
            let place = if falls.contains(&frame) { 2 } else { frame + 5 };
            tally.record(&framed(frame * 100, Some(place), None), &format!("{frame}"));
        }
        tally
    };
    assert_eq!(tally_with(&[]).falling(2), 0);
    assert_eq!(
        tally_with(&[10])
            .steps(2)
            .into_values()
            .next()
            .unwrap()
            .falls,
        1
    );
    assert_eq!(tally_with(&[10]).falling(2), 1);
    assert_eq!(tally_with(&[10]).falling(0), 0);
}

#[test]
fn a_count_that_falls_on_more_than_one_step_in_a_hundred_fails() {
    // 101 files, 100 steps: one fall is allowed, a second is not. The
    // mechanical count is checked on its own.
    let tally_with = |falls: &[u8], mechanical_falls: &[u8]| {
        let mut tally = CountTally::default();
        for second in 0..=100_u8 {
            let count = |fall: &[u8]| {
                Some(u32::from(second) * 10 - if fall.contains(&second) { 15 } else { 0 })
            };
            tally.record(
                &released("1", second, [count(falls), count(mechanical_falls)]),
                &format!("DSC{second:05}.ARW"),
            );
        }
        tally
    };
    let one = tally_with(&[50], &[]);
    assert_eq!(one.steps(0).into_values().next().unwrap().falls, 1);
    assert_eq!(one.falling(0), 0);
    let two = tally_with(&[50, 70], &[]);
    assert_eq!(two.falling(0), 1);
    assert_eq!(two.falling(1), 0);
    let mechanical = tally_with(&[], &[20, 30]);
    assert_eq!(mechanical.falling(0), 0);
    assert_eq!(mechanical.falling(1), 1);
}

#[test]
fn a_camera_of_fewer_than_twenty_steps_is_not_judged() {
    // 20 files, 19 steps, falling on every second: printed, not judged.
    // One file more, and the same falls fail.
    let tally_of = |files: u8| {
        let mut tally = CountTally::default();
        for second in 0..files {
            let count = 100 + u32::from(second) * 10 - if second % 2 == 1 { 15 } else { 0 };
            tally.record(
                &released("1", second, [Some(count), None]),
                &format!("DSC{second:05}.ARW"),
            );
        }
        tally
    };
    let nineteen = tally_of(20);
    assert_eq!(nineteen.steps(0).into_values().next().unwrap().falls, 10);
    assert_eq!(nineteen.falling(0), 0);
    assert_eq!(tally_of(21).falling(0), 1);
}
