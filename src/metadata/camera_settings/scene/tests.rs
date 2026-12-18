// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn a_scene_gives_its_makers_word_and_its_name() {
    for text in ["AUTO", "AUTO(FLASH OFF)", "TOY CAMERA"] {
        let scene = Scene::SceneMode(text.to_owned());
        assert_eq!(scene.setting_name(), "Scene mode");
        assert_eq!(scene.name(), text);
    }
    for selection in all_scene_selections() {
        let scene = Scene::from(selection);
        assert_eq!(scene, Scene::SceneSelection(selection));
        assert_eq!(scene.setting_name(), "Scene Selection");
        assert_eq!(scene.name(), selection.name());
    }
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_scene_selections() -> [SceneSelection; 23] {
    use SceneSelection::*;
    let all = [
        Portrait,
        Text,
        NightScene,
        Sunset,
        SportsAction,
        Landscape,
        NightPortrait,
        Macro,
        SuperMacro,
        IntelligentAuto,
        NightViewPortrait,
        SweepPanorama,
        HandHeldTwilight,
        AntiMotionBlur,
        ContinuousPriorityAe,
        AutoPlus,
        SweepPanorama3d,
        SuperiorAuto,
        HighSensitivity,
        Fireworks,
        Food,
        Pet,
        Hdr,
    ];
    for selection in all {
        match selection {
            Portrait | Text | NightScene | Sunset | SportsAction | Landscape | NightPortrait
            | Macro | SuperMacro | IntelligentAuto | NightViewPortrait | SweepPanorama
            | HandHeldTwilight | AntiMotionBlur | ContinuousPriorityAe | AutoPlus
            | SweepPanorama3d | SuperiorAuto | HighSensitivity | Fireworks | Food | Pet | Hdr => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_scene_selections(),
        SceneSelection::name,
        &[
            "Portrait",
            "Text",
            "Night scene",
            "Sunset",
            "Sports action",
            "Landscape",
            "Night portrait",
            "Macro",
            "Super macro",
            "Intelligent auto",
            "Night view/portrait",
            "Sweep panorama",
            "Hand-held twilight",
            "Anti motion blur",
            "Continuous priority AE",
            "Auto+",
            "3D sweep panorama",
            "Superior auto",
            "High sensitivity",
            "Fireworks",
            "Food",
            "Pet",
            "HDR",
        ],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_scene_selections());
}
