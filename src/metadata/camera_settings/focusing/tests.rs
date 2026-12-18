// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn on_and_off_build_an_af_fine_tune_that_says_so() {
    assert!(AfFineTune::on().is_on());
    assert!(!AfFineTune::off().is_on());
}

#[test]
fn an_af_fine_tune_starts_without_a_value_and_takes_one() {
    for (fine_tune, on) in [(AfFineTune::off(), false), (AfFineTune::on(), true)] {
        assert_eq!(fine_tune.is_on(), on);
        assert_eq!(fine_tune.value(), None);
        // A negative value, then a second that replaces it, each kept
        // as given, whether on or off.
        let nearer = fine_tune.with_value(-20);
        assert_eq!((nearer.is_on(), nearer.value()), (on, Some(-20)));
        let farther = nearer.with_value(7);
        assert_eq!((farther.is_on(), farther.value()), (on, Some(7)));
        assert_eq!(farther.tele_value(), None);
        // A long end's value beside it, then a second that replaces
        // it, the value at the short end kept.
        let zoom = farther.with_tele_value(-3).with_tele_value(4);
        assert_eq!(
            (zoom.is_on(), zoom.value(), zoom.tele_value()),
            (on, Some(7), Some(4))
        );
    }
    assert_ne!(AfFineTune::on(), AfFineTune::off());
    assert_ne!(AfFineTune::on(), AfFineTune::on().with_value(0));
    assert_ne!(
        AfFineTune::on().with_value(0),
        AfFineTune::on().with_value(0).with_tele_value(0)
    );
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_focus_modes() -> [FocusMode; 6] {
    use FocusMode::*;
    let all = [
        Manual,
        Single,
        Continuous,
        Automatic,
        FullTime,
        DirectManual,
    ];
    for mode in all {
        match mode {
            Manual | Single | Continuous | Automatic | FullTime | DirectManual => {}
        }
    }
    all
}

fn all_focus_area_modes() -> [FocusAreaMode; 6] {
    use FocusAreaMode::*;
    let all = [Single, Dynamic, Auto, Tracking, Pinpoint, Zone];
    for mode in all {
        match mode {
            Single | Dynamic | Auto | Tracking | Pinpoint | Zone => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_focus_modes(),
        FocusMode::name,
        &[
            "Manual focus",
            "Single AF",
            "Continuous AF",
            "Automatic AF",
            "Full-time AF",
            "Direct manual focus",
        ],
    );
    assert_names(
        &all_focus_area_modes(),
        FocusAreaMode::name,
        &[
            "Single point",
            "Dynamic area",
            "Auto area",
            "Tracking",
            "Pinpoint",
            "Zone",
        ],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_focus_modes());
    assert_ordered(&all_focus_area_modes());
}
