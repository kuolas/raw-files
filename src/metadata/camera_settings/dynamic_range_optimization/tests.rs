// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn a_dynamic_range_optimization_gives_its_makers_word_and_its_step() {
    for step in all_active_d_lightings() {
        let optimization = DynamicRangeOptimization::from(step);
        assert_eq!(optimization, DynamicRangeOptimization::Nikon(step));
        assert_eq!(optimization.is_on(), step != ActiveDLighting::Off);
        assert_eq!(optimization.setting_name(), "Active D-Lighting");
        assert_eq!(optimization.name(), step.name());
    }
    for step in all_d_range_optimizers() {
        let optimization = DynamicRangeOptimization::from(step);
        assert_eq!(optimization, DynamicRangeOptimization::Sony(step));
        assert_eq!(optimization.is_on(), step != DRangeOptimizer::Off);
        assert_eq!(optimization.setting_name(), "D-Range Optimizer");
        assert_eq!(optimization.name(), step.name());
    }
    for step in all_auto_lighting_optimizers() {
        let optimization = DynamicRangeOptimization::from(step);
        assert_eq!(optimization, DynamicRangeOptimization::Canon(step));
        assert_eq!(optimization.is_on(), step != AutoLightingOptimizer::Off);
        assert_eq!(optimization.setting_name(), "Auto Lighting Optimizer");
        assert_eq!(optimization.name(), step.name());
    }
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_active_d_lightings() -> [ActiveDLighting; 10] {
    use ActiveDLighting::*;
    let all = [
        Off, Low, Normal, High, ExtraHigh, ExtraHigh1, ExtraHigh2, ExtraHigh3, ExtraHigh4, Auto,
    ];
    for step in all {
        match step {
            Off | Low | Normal | High | ExtraHigh | ExtraHigh1 | ExtraHigh2 | ExtraHigh3
            | ExtraHigh4 | Auto => {}
        }
    }
    all
}

fn all_d_range_optimizers() -> [DRangeOptimizer; 17] {
    use DRangeOptimizer::*;
    let all = [
        Off,
        Standard,
        AdvancedAuto,
        Auto,
        AdvancedLevel1,
        AdvancedLevel2,
        AdvancedLevel3,
        AdvancedLevel4,
        AdvancedLevel5,
        Level1,
        Level2,
        Level3,
        Level4,
        Level5,
        Level6,
        Level7,
        Level8,
    ];
    for step in all {
        match step {
            Off | Standard | AdvancedAuto | Auto | AdvancedLevel1 | AdvancedLevel2
            | AdvancedLevel3 | AdvancedLevel4 | AdvancedLevel5 | Level1 | Level2 | Level3
            | Level4 | Level5 | Level6 | Level7 | Level8 => {}
        }
    }
    all
}

fn all_auto_lighting_optimizers() -> [AutoLightingOptimizer; 4] {
    use AutoLightingOptimizer::*;
    let all = [Off, Low, Standard, High];
    for step in all {
        match step {
            Off | Low | Standard | High => {}
        }
    }
    all
}

fn all_highlight_tone_priorities() -> [HighlightTonePriority; 3] {
    use HighlightTonePriority::*;
    let all = [Off, On, Enhanced];
    for step in all {
        match step {
            Off | On | Enhanced => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_active_d_lightings(),
        ActiveDLighting::name,
        &[
            "Off",
            "Low",
            "Normal",
            "High",
            "Extra high",
            "Extra high 1",
            "Extra high 2",
            "Extra high 3",
            "Extra high 4",
            "Auto",
        ],
    );
    assert_names(
        &all_d_range_optimizers(),
        DRangeOptimizer::name,
        &[
            "Off",
            "Standard",
            "Advanced auto",
            "Auto",
            "Advanced level 1",
            "Advanced level 2",
            "Advanced level 3",
            "Advanced level 4",
            "Advanced level 5",
            "Level 1",
            "Level 2",
            "Level 3",
            "Level 4",
            "Level 5",
            "Level 6",
            "Level 7",
            "Level 8",
        ],
    );
    assert_names(
        &all_auto_lighting_optimizers(),
        AutoLightingOptimizer::name,
        &["Disable", "Low", "Standard", "High"],
    );
    assert_names(
        &all_highlight_tone_priorities(),
        HighlightTonePriority::name,
        &["Disable", "Enable", "Enhanced"],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_active_d_lightings());
    assert_ordered(&all_d_range_optimizers());
    assert_ordered(&all_auto_lighting_optimizers());
    assert_ordered(&all_highlight_tone_priorities());
}
