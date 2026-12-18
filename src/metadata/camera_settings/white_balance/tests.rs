// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::nikon_white_balance;
use super::*;
use crate::testing::signed_fraction;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn the_empty_record_has_no_value() {
    let white_balance = WhiteBalance::default();
    assert_eq!(white_balance.mode(), None);
    assert_eq!(white_balance.color_temperature(), None);
    assert_eq!(white_balance.fine_tune(), None);
    assert_eq!(white_balance.preset_slot(), None);
    assert_eq!(white_balance.fluorescent_lamp(), None);
}

#[test]
fn getters_return_what_was_set() {
    let white_balance = nikon_white_balance();
    assert_eq!(white_balance.mode(), Some(WhiteBalanceMode::Auto));
    assert_eq!(white_balance.color_temperature(), Some(5_200));
    let fine_tune = white_balance.fine_tune().unwrap();
    assert_eq!(fine_tune.amber_blue(), signed_fraction(-24, 4));
    assert_eq!(fine_tune.green_magenta(), signed_fraction(4, 4));
    assert_eq!(white_balance.preset_slot(), Some(2));
    assert_eq!(
        white_balance.fluorescent_lamp(),
        Some(FluorescentLamp::CoolWhite)
    );
}

#[test]
fn each_white_balance_builder_sets_its_own_value_and_no_other() {
    let fine_tune = WhiteBalanceFineTune {
        amber_blue: signed_fraction(1, 2),
        green_magenta: signed_fraction(-1, 2),
    };
    for start in [WhiteBalance::default(), nikon_white_balance()] {
        let cases = [
            (
                start.clone().with_mode(WhiteBalanceMode::ColorTemperature),
                WhiteBalance {
                    mode: Some(WhiteBalanceMode::ColorTemperature),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_color_temperature(3_200),
                WhiteBalance {
                    color_temperature: Some(3_200),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_fine_tune(fine_tune),
                WhiteBalance {
                    fine_tune: Some(fine_tune),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_preset_slot(0),
                WhiteBalance {
                    preset_slot: Some(0),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_fluorescent_lamp(FluorescentLamp::WarmWhite),
                WhiteBalance {
                    fluorescent_lamp: Some(FluorescentLamp::WarmWhite),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
}

#[test]
fn a_later_value_replaces_an_earlier_one() {
    let white_balance = WhiteBalance::default()
        .with_mode(WhiteBalanceMode::Daylight)
        .with_color_temperature(1)
        .with_fine_tune(WhiteBalanceFineTune::new(
            signed_fraction(1, 1),
            signed_fraction(1, 1),
        ))
        .with_preset_slot(4)
        .with_fluorescent_lamp(FluorescentLamp::Daylight)
        .with_mode(WhiteBalanceMode::Auto)
        .with_color_temperature(5_200)
        .with_fine_tune(WhiteBalanceFineTune::new(
            signed_fraction(-24, 4),
            signed_fraction(4, 4),
        ))
        .with_preset_slot(2)
        .with_fluorescent_lamp(FluorescentLamp::CoolWhite);
    assert_eq!(white_balance, nikon_white_balance());
}

#[test]
fn a_fine_tune_keeps_both_shifts_as_given() {
    // Two different shifts, so that one given for the other is caught.
    let fine_tune = WhiteBalanceFineTune::new(signed_fraction(-6, 1), signed_fraction(2, 4));
    assert_eq!(fine_tune.amber_blue(), signed_fraction(-6, 1));
    assert_eq!(fine_tune.green_magenta(), signed_fraction(2, 4));
    // As stored: -24/4 is not -6/1, and a zero shift is a value.
    assert_ne!(
        WhiteBalanceFineTune::new(signed_fraction(-24, 4), signed_fraction(2, 4)),
        fine_tune
    );
    let zero = WhiteBalanceFineTune::new(signed_fraction(0, 4), signed_fraction(0, 4));
    assert_eq!(zero.amber_blue(), signed_fraction(0, 4));
    assert_eq!(zero.green_magenta(), signed_fraction(0, 4));
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_white_balance_modes() -> [WhiteBalanceMode; 10] {
    use WhiteBalanceMode::*;
    let all = [
        Auto,
        Daylight,
        Cloudy,
        Shade,
        Tungsten,
        Fluorescent,
        Flash,
        Underwater,
        Custom,
        ColorTemperature,
    ];
    for mode in all {
        match mode {
            Auto | Daylight | Cloudy | Shade | Tungsten | Fluorescent | Flash | Underwater
            | Custom | ColorTemperature => {}
        }
    }
    all
}

fn all_fluorescent_lamps() -> [FluorescentLamp; 5] {
    use FluorescentLamp::*;
    let all = [Daylight, DayWhite, CoolWhite, White, WarmWhite];
    for lamp in all {
        match lamp {
            Daylight | DayWhite | CoolWhite | White | WarmWhite => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_white_balance_modes(),
        WhiteBalanceMode::name,
        &[
            "Auto",
            "Daylight",
            "Cloudy",
            "Shade",
            "Tungsten",
            "Fluorescent",
            "Flash",
            "Underwater",
            "Custom",
            "Color temperature",
        ],
    );
    assert_names(
        &all_fluorescent_lamps(),
        FluorescentLamp::name,
        &[
            "Daylight fluorescent",
            "Day white fluorescent",
            "Cool white fluorescent",
            "White fluorescent",
            "Warm white fluorescent",
        ],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_white_balance_modes());
    assert_ordered(&all_fluorescent_lamps());
}
