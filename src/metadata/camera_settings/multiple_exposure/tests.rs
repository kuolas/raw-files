// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn on_and_off_build_a_multiple_exposure_that_says_so_with_no_parts() {
    for (exposure, on) in [
        (MultipleExposure::on(), true),
        (MultipleExposure::off(), false),
    ] {
        assert_eq!(exposure.is_on(), on);
        assert_eq!(
            (exposure.blend_mode(), exposure.exposure_count()),
            (None, None)
        );
    }
}

#[test]
fn each_builder_sets_its_own_part_and_a_later_one_replaces_it() {
    let blended = MultipleExposure::on().with_blend_mode(MultipleExposureBlendMode::Dark);
    assert_eq!(blended.blend_mode(), Some(MultipleExposureBlendMode::Dark));
    assert_eq!(blended.exposure_count(), None);
    let both = blended
        .with_exposure_count(2)
        .with_exposure_count(3)
        .with_blend_mode(MultipleExposureBlendMode::Bright);
    assert_eq!(both.blend_mode(), Some(MultipleExposureBlendMode::Bright));
    assert_eq!(both.exposure_count(), Some(3));
    // A part is stored as given, even where multiple exposure was off.
    let off = MultipleExposure::off().with_exposure_count(2);
    assert_eq!((off.is_on(), off.exposure_count()), (false, Some(2)));
}

// Every variant of the enum, in the order of its declaration. The `match`
// has no wildcard arm, so a variant added later does not compile until it is
// listed here too, and the test below then fails until its name is listed
// there.

fn all_multiple_exposure_blend_modes() -> [MultipleExposureBlendMode; 4] {
    use MultipleExposureBlendMode::*;
    let all = [Additive, Average, Bright, Dark];
    for mode in all {
        match mode {
            Additive | Average | Bright | Dark => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_multiple_exposure_blend_modes(),
        MultipleExposureBlendMode::name,
        &["Additive", "Average", "Bright", "Dark"],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by the enum, and the order is a
    // promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_multiple_exposure_blend_modes());
}
