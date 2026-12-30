// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn a_scene_gives_its_makers_word_and_its_name() {
    for text in ["AUTO", "AUTO(FLASH OFF)", "TOY CAMERA"] {
        let scene = Scene::Nikon(text.to_owned());
        assert_eq!(scene.setting_name(), "Scene mode");
        assert_eq!(scene.name(), text);
    }
    for selection in all_scene_selections() {
        let scene = Scene::from(selection);
        assert_eq!(scene, Scene::Sony(selection));
        assert_eq!(scene.setting_name(), "Scene Selection");
        assert_eq!(scene.name(), selection.name());
    }
    for mode in all_special_scene_modes() {
        let scene = Scene::from(mode);
        assert_eq!(scene, Scene::Canon(mode));
        assert_eq!(scene.setting_name(), "Special scene mode");
        assert_eq!(scene.name(), mode.name());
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

fn all_special_scene_modes() -> [SpecialSceneMode; 71] {
    use SpecialSceneMode::*;
    let all = [
        FullAuto,
        Landscape,
        FastShutter,
        SlowShutter,
        Night,
        GrayScale,
        Sepia,
        Portrait,
        Sports,
        Macro,
        BlackAndWhite,
        PanFocus,
        Vivid,
        Neutral,
        FlashOff,
        LongShutter,
        SuperMacro,
        Foliage,
        Indoor,
        Fireworks,
        Beach,
        Underwater,
        Snow,
        KidsAndPets,
        NightSnapshot,
        DigitalMacro,
        MyColors,
        MovieSnap,
        ColorAccent,
        ColorSwap,
        Aquarium,
        Iso3200,
        Iso6400,
        CreativeLightEffect,
        Easy,
        QuickShot,
        CreativeAuto,
        ZoomBlur,
        LowLight,
        Nostalgic,
        SuperVivid,
        PosterEffect,
        FaceSelfTimer,
        Smile,
        WinkSelfTimer,
        FishEyeEffect,
        MiniatureEffect,
        HighSpeedBurst,
        BestImageSelection,
        HighDynamicRange,
        HandheldNightScene,
        MovieDigest,
        LiveViewControl,
        Discreet,
        BlurReduction,
        Monochrome,
        ToyCameraEffect,
        SceneIntelligentAuto,
        HighSpeedBurstHq,
        SmoothSkin,
        SoftFocus,
        Food,
        HdrArtStandard,
        HdrArtVivid,
        HdrArtBold,
        Spotlight,
        NightPlus,
        SuperNight,
        Sunset,
        NightScene,
        Surface,
    ];
    for mode in all {
        match mode {
            FullAuto | Landscape | FastShutter | SlowShutter | Night | GrayScale | Sepia
            | Portrait | Sports | Macro | BlackAndWhite | PanFocus | Vivid | Neutral | FlashOff
            | LongShutter | SuperMacro | Foliage | Indoor | Fireworks | Beach | Underwater
            | Snow | KidsAndPets | NightSnapshot | DigitalMacro | MyColors | MovieSnap
            | ColorAccent | ColorSwap | Aquarium | Iso3200 | Iso6400 | CreativeLightEffect
            | Easy | QuickShot | CreativeAuto | ZoomBlur | LowLight | Nostalgic | SuperVivid
            | PosterEffect | FaceSelfTimer | Smile | WinkSelfTimer | FishEyeEffect
            | MiniatureEffect | HighSpeedBurst | BestImageSelection | HighDynamicRange
            | HandheldNightScene | MovieDigest | LiveViewControl | Discreet | BlurReduction
            | Monochrome | ToyCameraEffect | SceneIntelligentAuto | HighSpeedBurstHq
            | SmoothSkin | SoftFocus | Food | HdrArtStandard | HdrArtVivid | HdrArtBold
            | Spotlight | NightPlus | SuperNight | Sunset | NightScene | Surface => {}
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
    assert_names(
        &all_special_scene_modes(),
        SpecialSceneMode::name,
        &[
            "Full auto",
            "Landscape",
            "Fast shutter",
            "Slow shutter",
            "Night",
            "Gray scale",
            "Sepia",
            "Portrait",
            "Sports",
            "Macro",
            "Black & white",
            "Pan focus",
            "Vivid",
            "Neutral",
            "Flash off",
            "Long shutter",
            "Super macro",
            "Foliage",
            "Indoor",
            "Fireworks",
            "Beach",
            "Underwater",
            "Snow",
            "Kids & pets",
            "Night snapshot",
            "Digital macro",
            "My Colors",
            "Movie snap",
            "Color accent",
            "Color swap",
            "Aquarium",
            "ISO 3200",
            "ISO 6400",
            "Creative light effect",
            "Easy",
            "Quick shot",
            "Creative auto",
            "Zoom blur",
            "Low light",
            "Nostalgic",
            "Super vivid",
            "Poster effect",
            "Face self-timer",
            "Smile",
            "Wink self-timer",
            "Fish-eye effect",
            "Miniature effect",
            "High-speed burst",
            "Best image selection",
            "High dynamic range",
            "Handheld night scene",
            "Movie digest",
            "Live view control",
            "Discreet",
            "Blur reduction",
            "Monochrome",
            "Toy camera effect",
            "Scene intelligent auto",
            "High-speed burst HQ",
            "Smooth skin",
            "Soft focus",
            "Food",
            "HDR art standard",
            "HDR art vivid",
            "HDR art bold",
            "Spotlight",
            "Night+",
            "Super night",
            "Sunset",
            "Night scene",
            "Surface",
        ],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_scene_selections());
    assert_ordered(&all_special_scene_modes());
}
