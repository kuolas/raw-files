// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_exposure_programs() -> [ExposureProgram; 8] {
    use ExposureProgram::*;
    let all = [
        Manual,
        Program,
        AperturePriority,
        ShutterPriority,
        Creative,
        Action,
        Portrait,
        Landscape,
    ];
    for program in all {
        match program {
            Manual | Program | AperturePriority | ShutterPriority | Creative | Action
            | Portrait | Landscape => {}
        }
    }
    all
}

fn all_metering_modes() -> [MeteringMode; 7] {
    use MeteringMode::*;
    let all = [
        Average,
        CenterWeighted,
        Spot,
        MultiSpot,
        MultiSegment,
        Partial,
        Other,
    ];
    for mode in all {
        match mode {
            Average | CenterWeighted | Spot | MultiSpot | MultiSegment | Partial | Other => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_exposure_programs(),
        ExposureProgram::name,
        &[
            "Manual",
            "Program",
            "Aperture priority",
            "Shutter priority",
            "Creative",
            "Action",
            "Portrait",
            "Landscape",
        ],
    );
    assert_names(
        &all_metering_modes(),
        MeteringMode::name,
        &[
            "Average",
            "Center-weighted average",
            "Spot",
            "Multi-spot",
            "Multi-segment",
            "Partial",
            "Other",
        ],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_exposure_programs());
    assert_ordered(&all_metering_modes());
}
