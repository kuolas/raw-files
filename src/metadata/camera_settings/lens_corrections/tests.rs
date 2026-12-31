// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn a_vignetting_correction_gives_its_makers_word_and_its_step() {
    for step in all_vignette_controls() {
        let correction = VignettingCorrection::from(step);
        assert_eq!(correction, VignettingCorrection::Nikon(step));
        assert_eq!(correction.is_on(), step != VignetteControl::Off);
        assert_eq!(correction.setting_name(), "Vignette control");
        assert_eq!(correction.name(), step.name());
    }
    for compensation in all_lens_compensations() {
        let correction = VignettingCorrection::from(compensation);
        assert_eq!(correction, VignettingCorrection::Sony(compensation));
        assert_eq!(correction.is_on(), compensation != LensCompensation::Off);
        assert_eq!(correction.setting_name(), "Shading Comp.");
        assert_eq!(correction.name(), compensation.name());
    }
}

#[test]
fn a_distortion_correction_gives_its_makers_word_and_its_choice() {
    for control in all_auto_distortion_controls() {
        let correction = DistortionCorrection::from(control);
        assert_eq!(correction, DistortionCorrection::Nikon(control));
        assert_eq!(correction.is_on(), control != AutoDistortionControl::Off);
        assert_eq!(correction.setting_name(), "Auto distortion control");
        assert_eq!(correction.name(), control.name());
    }
    for compensation in all_lens_compensations() {
        let correction = DistortionCorrection::from(compensation);
        assert_eq!(correction, DistortionCorrection::Sony(compensation));
        assert_eq!(correction.is_on(), compensation != LensCompensation::Off);
        assert_eq!(correction.setting_name(), "Distortion Comp.");
        assert_eq!(correction.name(), compensation.name());
    }
}

#[test]
fn a_chromatic_aberration_correction_gives_its_makers_word_and_its_choice() {
    for compensation in all_lens_compensations() {
        let correction = ChromaticAberrationCorrection::from(compensation);
        assert_eq!(
            correction,
            ChromaticAberrationCorrection::Sony(compensation)
        );
        assert_eq!(correction.is_on(), compensation != LensCompensation::Off);
        assert_eq!(correction.setting_name(), "Chro. Aber. Comp.");
        assert_eq!(correction.name(), compensation.name());
    }
}

#[test]
fn canons_correction_is_one_type_that_three_values_share() {
    for choice in all_lens_aberration_corrections() {
        let vignetting = VignettingCorrection::from(choice);
        assert_eq!(vignetting, VignettingCorrection::Canon(choice));
        let distortion = DistortionCorrection::from(choice);
        assert_eq!(distortion, DistortionCorrection::Canon(choice));
        let chromatic = ChromaticAberrationCorrection::from(choice);
        assert_eq!(chromatic, ChromaticAberrationCorrection::Canon(choice));
        let words = [
            vignetting.setting_name(),
            distortion.setting_name(),
            chromatic.setting_name(),
        ];
        let expected = [
            "Peripheral illumination correction",
            "Distortion correction",
            "Chromatic aberration correction",
        ];
        assert_eq!(words, expected);
        let names = [vignetting.name(), distortion.name(), chromatic.name()];
        assert_eq!(names, [choice.name(); 3]);
        let on = [vignetting.is_on(), distortion.is_on(), chromatic.is_on()];
        assert_eq!(on, [choice != LensAberrationCorrection::Off; 3]);
    }
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_vignette_controls() -> [VignetteControl; 4] {
    use VignetteControl::*;
    let all = [Off, Low, Normal, High];
    for step in all {
        match step {
            Off | Low | Normal | High => {}
        }
    }
    all
}

fn all_auto_distortion_controls() -> [AutoDistortionControl; 3] {
    use AutoDistortionControl::*;
    let all = [Off, On, OnUnderwater];
    for control in all {
        match control {
            Off | On | OnUnderwater => {}
        }
    }
    all
}

fn all_lens_compensations() -> [LensCompensation; 2] {
    use LensCompensation::*;
    let all = [Off, Auto];
    for compensation in all {
        match compensation {
            Off | Auto => {}
        }
    }
    all
}

fn all_lens_aberration_corrections() -> [LensAberrationCorrection; 2] {
    use LensAberrationCorrection::*;
    let all = [Off, On];
    for correction in all {
        match correction {
            Off | On => {}
        }
    }
    all
}

fn all_digital_lens_optimizers() -> [DigitalLensOptimizer; 3] {
    use DigitalLensOptimizer::*;
    let all = [Off, Standard, High];
    for step in all {
        match step {
            Off | Standard | High => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_vignette_controls(),
        VignetteControl::name,
        &["Off", "Low", "Normal", "High"],
    );
    assert_names(
        &all_auto_distortion_controls(),
        AutoDistortionControl::name,
        &["Off", "On", "On (underwater)"],
    );
    assert_names(
        &all_lens_compensations(),
        LensCompensation::name,
        &["Off", "Auto"],
    );
    assert_names(
        &all_lens_aberration_corrections(),
        LensAberrationCorrection::name,
        &["Off", "On"],
    );
    assert_names(
        &all_digital_lens_optimizers(),
        DigitalLensOptimizer::name,
        &["Disable", "Standard", "High"],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_vignette_controls());
    assert_ordered(&all_auto_distortion_controls());
    assert_ordered(&all_lens_compensations());
    assert_ordered(&all_lens_aberration_corrections());
    assert_ordered(&all_digital_lens_optimizers());
}
