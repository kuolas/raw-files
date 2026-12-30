// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::full_hdr;
use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn getters_return_what_was_set() {
    let hdr = full_hdr();
    assert!(hdr.is_on());
    assert_eq!(hdr.strength(), Some(HdrStrength::ExtraHigh));
    assert_eq!(
        hdr.exposure_differential(),
        Some(HdrExposureDifferential::Ev(Rational {
            numerator: 2,
            denominator: 1
        }))
    );
    assert_eq!(hdr.smoothing(), Some(HdrSmoothing::High));
}

#[test]
fn on_and_off_build_an_hdr_that_says_so_with_no_parts() {
    for (hdr, on) in [(Hdr::on(), true), (Hdr::off(), false)] {
        assert_eq!(hdr.is_on(), on);
        assert_eq!(hdr.strength(), None);
        assert_eq!(hdr.exposure_differential(), None);
        assert_eq!(hdr.smoothing(), None);
    }
    // A part is stored as given, even on an HDR that was off.
    let off = Hdr::off().with_strength(HdrStrength::Normal);
    assert!(!off.is_on());
    assert_eq!(off.strength(), Some(HdrStrength::Normal));
}

#[test]
fn on_and_off_build_an_auto_hdr_that_says_so_with_no_difference() {
    for (auto_hdr, on) in [(AutoHdr::on(), true), (AutoHdr::off(), false)] {
        assert_eq!(auto_hdr.is_on(), on);
        assert_eq!(auto_hdr.exposure_difference(), None);
    }
    // The difference is stored as given, even on an Auto HDR that was
    // off, and a later one replaces an earlier one.
    let halves = AutoHdrExposureDifference::Ev(Rational {
        numerator: 5,
        denominator: 2,
    });
    let off = AutoHdr::off()
        .with_exposure_difference(AutoHdrExposureDifference::Auto)
        .with_exposure_difference(halves);
    assert!(!off.is_on());
    assert_eq!(off.exposure_difference(), Some(halves));
}

#[test]
fn a_high_dynamic_range_gives_its_makers_word_and_whether_it_was_on() {
    for (hdr_mode, on) in [(CanonHdrMode::on(), true), (CanonHdrMode::off(), false)] {
        assert_eq!(hdr_mode.is_on(), on);
        let setting = HighDynamicRange::from(hdr_mode);
        assert_eq!(setting, HighDynamicRange::Canon(hdr_mode));
        assert_eq!(setting.setting_name(), "HDR Mode");
        assert_eq!(setting.is_on(), on);
    }
    for hdr in [Hdr::on(), Hdr::off(), full_hdr()] {
        let setting = HighDynamicRange::from(hdr);
        assert_eq!(setting, HighDynamicRange::Nikon(hdr));
        assert_eq!(setting.setting_name(), "HDR");
        assert_eq!(setting.is_on(), hdr.is_on());
    }
    let auto = AutoHdr::on().with_exposure_difference(AutoHdrExposureDifference::Auto);
    for auto_hdr in [AutoHdr::on(), AutoHdr::off(), auto] {
        let setting = HighDynamicRange::from(auto_hdr);
        assert_eq!(setting, HighDynamicRange::Sony(auto_hdr));
        assert_eq!(setting.setting_name(), "Auto HDR");
        assert_eq!(setting.is_on(), auto_hdr.is_on());
    }
}

#[test]
fn a_later_value_replaces_an_earlier_one() {
    let hdr = Hdr::on()
        .with_strength(HdrStrength::Low)
        .with_exposure_differential(HdrExposureDifferential::Auto)
        .with_smoothing(HdrSmoothing::Off)
        .with_strength(HdrStrength::ExtraHigh)
        .with_exposure_differential(HdrExposureDifferential::Ev(Rational {
            numerator: 2,
            denominator: 1,
        }))
        .with_smoothing(HdrSmoothing::High);
    assert_eq!(hdr, full_hdr());
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_hdr_strengths() -> [HdrStrength; 5] {
    use HdrStrength::*;
    let all = [Low, Normal, High, ExtraHigh, Auto];
    for step in all {
        match step {
            Low | Normal | High | ExtraHigh | Auto => {}
        }
    }
    all
}

fn all_hdr_smoothings() -> [HdrSmoothing; 5] {
    use HdrSmoothing::*;
    let all = [Off, Low, Normal, High, Auto];
    for step in all {
        match step {
            Off | Low | Normal | High | Auto => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_hdr_strengths(),
        HdrStrength::name,
        &["Low", "Normal", "High", "Extra high", "Auto"],
    );
    assert_names(
        &all_hdr_smoothings(),
        HdrSmoothing::name,
        &["Off", "Low", "Normal", "High", "Auto"],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_hdr_strengths());
    assert_ordered(&all_hdr_smoothings());
}
