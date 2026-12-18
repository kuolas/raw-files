// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_high_iso_noise_reductions() -> [HighIsoNoiseReduction; 8] {
    use HighIsoNoiseReduction::*;
    let all = [Off, Minimal, Low, MediumLow, Normal, MediumHigh, High, Auto];
    for step in all {
        match step {
            Off | Minimal | Low | MediumLow | Normal | MediumHigh | High | Auto => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_high_iso_noise_reductions(),
        HighIsoNoiseReduction::name,
        &[
            "Off",
            "Minimal",
            "Low",
            "Medium low",
            "Normal",
            "Medium high",
            "High",
            "Auto",
        ],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_high_iso_noise_reductions());
}
