// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_image_areas() -> [ImageArea; 9] {
    use ImageArea::*;
    let all = [
        FullFrame, ApsC, Square, ApsCSquare, Wide, ApsCWide, FiveByFour, Crop1_3x, Crop2_7x,
    ];
    for area in all {
        match area {
            FullFrame | ApsC | Square | ApsCSquare | Wide | ApsCWide | FiveByFour | Crop1_3x
            | Crop2_7x => {}
        }
    }
    all
}

fn all_aps_c_captures() -> [ApsCCapture; 2] {
    use ApsCCapture::*;
    let all = [Off, On];
    for setting in all {
        match setting {
            Off | On => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_image_areas(),
        ImageArea::name,
        &[
            "Full frame",
            "APS-C",
            "1:1",
            "1:1 (APS-C)",
            "16:9",
            "16:9 (APS-C)",
            "5:4",
            "1.3x crop",
            "2.7x crop",
        ],
    );
    assert_names(&all_aps_c_captures(), ApsCCapture::name, &["Off", "On"]);
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_image_areas());
    assert_ordered(&all_aps_c_captures());
}
