// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::signed_fraction;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn fired_and_not_fired_build_a_flash_that_says_so() {
    assert!(Flash::fired().has_fired());
    assert!(!Flash::not_fired().has_fired());
}

#[test]
fn a_flash_starts_without_a_mode_and_takes_one() {
    for (flash, fired) in [(Flash::not_fired(), false), (Flash::fired(), true)] {
        assert_eq!(flash.has_fired(), fired);
        assert_eq!(flash.mode(), None);
        let auto = flash.with_mode(FlashMode::Auto);
        assert_eq!(auto.has_fired(), fired);
        assert_eq!(auto.mode(), Some(FlashMode::Auto));
        // A second mode replaces the first.
        let off = auto.with_mode(FlashMode::Off);
        assert_eq!(off.has_fired(), fired);
        assert_eq!(off.mode(), Some(FlashMode::Off));
        // Nothing else was set.
        assert!(!off.red_eye_reduction());
        assert_eq!(off.return_light(), None);
        assert_eq!(off.source(), None);
        assert_eq!(off.control(), None);
        assert_eq!(off.sync(), None);
        assert_eq!(off.compensation(), None);
    }
}

#[test]
fn a_flash_takes_its_compensation_as_given() {
    let flash = Flash::fired().with_sync(FlashSync::RearCurtain);
    // Set, then set again, which replaces it; each kept as given, so
    // -10/10 is not -1/1, and a zero is a value.
    let minus = flash.with_compensation(signed_fraction(-10, 10));
    assert_eq!(minus.compensation(), Some(signed_fraction(-10, 10)));
    assert_ne!(minus.compensation(), Some(signed_fraction(-1, 1)));
    let zero = minus.with_compensation(signed_fraction(0, 6));
    assert_eq!(zero.compensation(), Some(signed_fraction(0, 6)));
    // The other parts stay as they were.
    assert!(zero.has_fired());
    assert_eq!(zero.sync(), Some(FlashSync::RearCurtain));
    assert_eq!(zero.mode(), None);
}

#[test]
fn a_flash_takes_its_sync() {
    let flash = Flash::not_fired().with_source(FlashSource::BuiltIn);
    // Set, then set again, which replaces it.
    let rear = flash.with_sync(FlashSync::RearCurtain);
    assert_eq!(rear.sync(), Some(FlashSync::RearCurtain));
    let slow = rear.with_sync(FlashSync::SlowRearCurtain);
    assert_eq!(slow.sync(), Some(FlashSync::SlowRearCurtain));
    // The other parts stay as they were.
    assert!(!slow.has_fired());
    assert_eq!(slow.source(), Some(FlashSource::BuiltIn));
    assert_eq!(slow.control(), None);
}

#[test]
fn a_flash_takes_its_source_and_control() {
    let flash = Flash::fired().with_mode(FlashMode::Auto);
    // Each set, then set again, which replaces it.
    let built_in = flash.with_source(FlashSource::BuiltIn);
    assert_eq!(built_in.source(), Some(FlashSource::BuiltIn));
    let unit = built_in.with_source(FlashSource::External);
    assert_eq!(unit.source(), Some(FlashSource::External));
    let manual = unit.with_control(FlashControl::Manual);
    assert_eq!(manual.control(), Some(FlashControl::Manual));
    let repeating = manual.with_control(FlashControl::Repeating);
    assert_eq!(repeating.control(), Some(FlashControl::Repeating));
    // The other parts stay as they were.
    assert!(repeating.has_fired());
    assert_eq!(repeating.mode(), Some(FlashMode::Auto));
    assert_eq!(repeating.source(), Some(FlashSource::External));
    assert_eq!(repeating.return_light(), None);
}

#[test]
fn a_flash_takes_red_eye_reduction_and_its_return_light() {
    for (flash, fired) in [(Flash::not_fired(), false), (Flash::fired(), true)] {
        assert!(!flash.red_eye_reduction());
        assert_eq!(flash.return_light(), None);
        // Each set, then set again the other way, which replaces it.
        let on = flash.with_red_eye_reduction(true);
        assert!(on.red_eye_reduction());
        assert!(!on.with_red_eye_reduction(false).red_eye_reduction());
        let detected = on.with_return_light(true);
        assert_eq!(detected.return_light(), Some(true));
        let missed = detected.with_return_light(false);
        assert_eq!(missed.return_light(), Some(false));
        // The other parts stay as they were.
        assert_eq!(missed.has_fired(), fired);
        assert_eq!(missed.mode(), None);
        assert!(missed.red_eye_reduction());
    }
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_flash_modes() -> [FlashMode; 3] {
    let all = [FlashMode::Fill, FlashMode::Off, FlashMode::Auto];
    for mode in all {
        match mode {
            FlashMode::Fill | FlashMode::Off | FlashMode::Auto => {}
        }
    }
    all
}

fn all_flash_sources() -> [FlashSource; 2] {
    let all = [FlashSource::BuiltIn, FlashSource::External];
    for source in all {
        match source {
            FlashSource::BuiltIn | FlashSource::External => {}
        }
    }
    all
}

fn all_flash_controls() -> [FlashControl; 4] {
    use FlashControl::*;
    let all = [Ttl, AutoAperture, Manual, Repeating];
    for control in all {
        match control {
            Ttl | AutoAperture | Manual | Repeating => {}
        }
    }
    all
}

fn all_flash_syncs() -> [FlashSync; 4] {
    use FlashSync::*;
    let all = [FrontCurtain, RearCurtain, Slow, SlowRearCurtain];
    for sync in all {
        match sync {
            FrontCurtain | RearCurtain | Slow | SlowRearCurtain => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_flash_modes(),
        FlashMode::name,
        &["Fill flash", "Flash off", "Auto flash"],
    );
    assert_names(
        &all_flash_sources(),
        FlashSource::name,
        &["Built-in", "External"],
    );
    assert_names(
        &all_flash_controls(),
        FlashControl::name,
        &["TTL", "Auto aperture", "Manual", "Repeating"],
    );
    assert_names(
        &all_flash_syncs(),
        FlashSync::name,
        &[
            "Front curtain",
            "Rear curtain",
            "Slow sync",
            "Slow rear-curtain sync",
        ],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_flash_modes());
    assert_ordered(&all_flash_sources());
    assert_ordered(&all_flash_controls());
    assert_ordered(&all_flash_syncs());
}
