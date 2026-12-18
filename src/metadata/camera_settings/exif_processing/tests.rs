// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_contrasts() -> [Contrast; 3] {
    use Contrast::*;
    let all = [Normal, Soft, Hard];
    for contrast in all {
        match contrast {
            Normal | Soft | Hard => {}
        }
    }
    all
}

fn all_saturations() -> [Saturation; 3] {
    use Saturation::*;
    let all = [Normal, Low, High];
    for saturation in all {
        match saturation {
            Normal | Low | High => {}
        }
    }
    all
}

fn all_sharpnesses() -> [Sharpness; 3] {
    use Sharpness::*;
    let all = [Normal, Soft, Hard];
    for sharpness in all {
        match sharpness {
            Normal | Soft | Hard => {}
        }
    }
    all
}

fn all_scene_capture_types() -> [SceneCaptureType; 4] {
    use SceneCaptureType::*;
    let all = [Standard, Landscape, Portrait, NightScene];
    for scene in all {
        match scene {
            Standard | Landscape | Portrait | NightScene => {}
        }
    }
    all
}

fn all_gain_controls() -> [GainControl; 5] {
    use GainControl::*;
    let all = [
        NoAdjustment,
        LowGainUp,
        HighGainUp,
        LowGainDown,
        HighGainDown,
    ];
    for gain in all {
        match gain {
            NoAdjustment | LowGainUp | HighGainUp | LowGainDown | HighGainDown => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_contrasts(),
        Contrast::name,
        &["Normal", "Soft", "Hard"],
    );
    assert_names(
        &all_saturations(),
        Saturation::name,
        &["Normal", "Low", "High"],
    );
    assert_names(
        &all_sharpnesses(),
        Sharpness::name,
        &["Normal", "Soft", "Hard"],
    );
    assert_names(
        &all_scene_capture_types(),
        SceneCaptureType::name,
        &["Standard", "Landscape", "Portrait", "Night scene"],
    );
    assert_names(
        &all_gain_controls(),
        GainControl::name,
        &[
            "None",
            "Low gain up",
            "High gain up",
            "Low gain down",
            "High gain down",
        ],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_contrasts());
    assert_ordered(&all_saturations());
    assert_ordered(&all_sharpnesses());
    assert_ordered(&all_scene_capture_types());
    assert_ordered(&all_gain_controls());
}
