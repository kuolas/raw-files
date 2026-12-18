// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn on_and_off_build_a_stabilization_that_says_so() {
    assert!(Stabilization::on().is_on());
    assert!(!Stabilization::off().is_on());
}

#[test]
fn a_stabilization_starts_without_a_mode_and_takes_one() {
    for (stabilization, on) in [(Stabilization::off(), false), (Stabilization::on(), true)] {
        assert_eq!(stabilization.is_on(), on);
        assert_eq!(stabilization.mode(), None);
        // A mode, then a second that replaces it, each kept as given,
        // whether on or off.
        let normal = stabilization.with_mode(StabilizationMode::Normal);
        assert_eq!(
            (normal.is_on(), normal.mode()),
            (on, Some(StabilizationMode::Normal))
        );
        let sport = normal.with_mode(StabilizationMode::Sport);
        assert_eq!(
            (sport.is_on(), sport.mode()),
            (on, Some(StabilizationMode::Sport))
        );
    }
    assert_ne!(Stabilization::on(), Stabilization::off());
    assert_ne!(
        Stabilization::on(),
        Stabilization::on().with_mode(StabilizationMode::Normal)
    );
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_stabilization_modes() -> [StabilizationMode; 3] {
    use StabilizationMode::*;
    let all = [Normal, Active, Sport];
    for mode in all {
        match mode {
            Normal | Active | Sport => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_stabilization_modes(),
        StabilizationMode::name,
        &["Normal", "Active", "Sport"],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_stabilization_modes());
}
