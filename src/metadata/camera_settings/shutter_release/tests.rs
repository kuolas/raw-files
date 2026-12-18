// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_shutters() -> [Shutter; 3] {
    let all = [
        Shutter::Mechanical,
        Shutter::Electronic,
        Shutter::ElectronicFrontCurtain,
    ];
    for shutter in all {
        match shutter {
            Shutter::Mechanical | Shutter::Electronic | Shutter::ElectronicFrontCurtain => {}
        }
    }
    all
}

fn all_release_modes() -> [ReleaseMode; 4] {
    use ReleaseMode::*;
    let all = [Single, Continuous, SelfTimer, Remote];
    for mode in all {
        match mode {
            Single | Continuous | SelfTimer | Remote => {}
        }
    }
    all
}

fn all_bracketings() -> [Bracketing; 4] {
    use Bracketing::*;
    let all = [Off, Exposure, WhiteBalance, DynamicRange];
    for bracketing in all {
        match bracketing {
            Off | Exposure | WhiteBalance | DynamicRange => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_shutters(),
        Shutter::name,
        &["Mechanical", "Electronic", "Electronic front curtain"],
    );
    assert_names(
        &all_release_modes(),
        ReleaseMode::name,
        &["Single frame", "Continuous", "Self-timer", "Remote"],
    );
    assert_names(
        &all_bracketings(),
        Bracketing::name,
        &["Off", "Exposure", "White balance", "Dynamic range"],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_shutters());
    assert_ordered(&all_release_modes());
    assert_ordered(&all_bracketings());
}
