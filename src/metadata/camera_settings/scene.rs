// SPDX-License-Identifier: GPL-3.0-or-later

//! The scene the camera was set for, or its auto mode: [`Scene`] holds
//! Nikon's scene mode, its own text, or Sony's [`SceneSelection`].
//!
//! [`CameraSettings::scene`](crate::CameraSettings::scene) gives it for a
//! file.

use std::fmt;

/// The scene the photographer set the camera for, or its auto mode, under
/// its maker's own name: the variant says which maker's setting it is,
/// and holds that setting's own value.
///
/// Each maker names the setting and records it in its own way, so each
/// keeps its own value:
///
/// - [`SceneMode`](Self::SceneMode), Nikon's scene mode, the camera's
///   own text, as it writes it;
/// - [`SceneSelection`](Self::SceneSelection), Sony's Scene Selection,
///   from its documented list of codes.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`name`](Self::name) the scene's
/// name, whichever maker's it is.
///
/// Exif's scene capture type, [`SceneCaptureType`](crate::SceneCaptureType), is
/// a value of its own: a program may set it without a scene mode, as Nikon's
/// Picture Controls do.
///
/// `Scene` is `#[non_exhaustive]`, so match on it with a wildcard arm:
/// another maker's setting is added as a variant. It is `Clone` and not
/// `Copy`, since Nikon's holds a text, and has no `Default`: a setting is
/// always one maker's. It has no `Display` either, as
/// [`DynamicRangeOptimization`](crate::DynamicRangeOptimization) has none: a
/// viewer writes the setting's name and the scene's together. Sony's type
/// converts into it with `From`; Nikon's text does not, since a text is not
/// always a scene.
///
/// # Examples
///
/// Each maker's setting, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{Scene, SceneSelection};
///
/// let nikon = Scene::SceneMode("PORTRAIT".to_owned());
/// let sony = Scene::from(SceneSelection::Portrait);
///
/// for scene in [&nikon, &sony] {
///     println!("{}: {}", scene.setting_name(), scene.name());
///     let portrait = match scene {
///         Scene::SceneMode(text) => text == "PORTRAIT",
///         Scene::SceneSelection(selection) => *selection == SceneSelection::Portrait,
///         _ => false,
///     };
///     assert!(portrait);
/// }
/// assert_eq!(nikon.setting_name(), "Scene mode");
/// assert_eq!(nikon.name(), "PORTRAIT");
/// assert_eq!(sony.setting_name(), "Scene Selection");
/// assert_eq!(sony.name(), "Portrait");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scene {
    /// Nikon's scene mode: the camera's text, as it writes it, such as
    /// `PORTRAIT` or `AUTO`.
    SceneMode(String),
    /// Sony's Scene Selection.
    SceneSelection(SceneSelection),
}

impl Scene {
    /// The maker's word for the setting, for a viewer's label: "Scene
    /// mode" or "Scene Selection".
    pub fn setting_name(&self) -> &'static str {
        match self {
            Scene::SceneMode(_) => "Scene mode",
            Scene::SceneSelection(_) => "Scene Selection",
        }
    }

    /// The scene's name, whichever maker's setting it is: Nikon's text,
    /// as the camera writes it, such as `PORTRAIT`, or the
    /// [`name`](SceneSelection::name) of Sony's, such as "Portrait".
    pub fn name(&self) -> &str {
        match self {
            Scene::SceneMode(text) => text,
            Scene::SceneSelection(selection) => selection.name(),
        }
    }
}

impl From<SceneSelection> for Scene {
    /// Sony's Scene Selection as a scene, its
    /// [`SceneSelection`](Scene::SceneSelection) variant.
    fn from(selection: SceneSelection) -> Self {
        Scene::SceneSelection(selection)
    }
}

/// Sony's Scene Selection: the scene the photographer set the camera for,
/// or the auto mode the camera was in.
///
/// The variants follow ExifTool's documentation, with Sony's own word
/// where the SLT-A99's manual has one: Sports Action for the
/// documentation's Sports, Hand-held Twilight for Handheld Night Shot,
/// Intelligent Auto for Auto. That Sports Action and Hand-held Twilight
/// are the documentation's Sports and Handheld Night Shot is a reading of
/// the names. The auto modes are kinds of the scene, as Nikon's scene
/// mode holds its own: [`IntelligentAuto`](Self::IntelligentAuto),
/// [`AutoPlus`](Self::AutoPlus) and [`SuperiorAuto`](Self::SuperiorAuto).
/// Sony's 0, the documentation's "Standard", which the files hold under
/// the program, priority and manual modes, is no scene, and gives `None`
/// for [`CameraSettings::scene`](crate::CameraSettings::scene).
///
/// `SceneSelection` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, first in the order
/// of Sony's codes; a new variant is added after the existing ones,
/// whatever its code, so an order once observed holds. Its [`name`](Self::name)s, which
/// `Display` writes too, are "Portrait", "Text", "Night scene", "Sunset",
/// "Sports action", "Landscape", "Night portrait", "Macro", "Super
/// macro", "Intelligent auto", "Night view/portrait", "Sweep panorama",
/// "Hand-held twilight", "Anti motion blur", "Continuous priority AE",
/// "Auto+", "3D sweep panorama", "Superior auto", "High sensitivity",
/// "Fireworks", "Food", "Pet" and "HDR".
///
/// # Examples
///
/// ```
/// use raw_files::SceneSelection;
///
/// assert_eq!(SceneSelection::SportsAction.name(), "Sports action");
/// assert_eq!(SceneSelection::SweepPanorama3d.to_string(), "3D sweep panorama");
/// assert!(SceneSelection::Portrait < SceneSelection::IntelligentAuto);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SceneSelection {
    /// The portrait scene.
    Portrait,
    /// The documentation's Text.
    Text,
    /// The night scene.
    NightScene,
    /// The sunset scene.
    Sunset,
    /// Sports Action, the documentation's Sports.
    SportsAction,
    /// The landscape scene.
    Landscape,
    /// The night portrait scene.
    NightPortrait,
    /// The macro scene.
    Macro,
    /// The documentation's Super Macro.
    SuperMacro,
    /// Intelligent Auto, the documentation's Auto: an auto mode.
    IntelligentAuto,
    /// The documentation's Night View/Portrait.
    NightViewPortrait,
    /// The documentation's Sweep Panorama.
    SweepPanorama,
    /// Hand-held Twilight, the documentation's Handheld Night Shot.
    HandHeldTwilight,
    /// The documentation's Anti Motion Blur.
    AntiMotionBlur,
    /// The documentation's Cont. Priority AE.
    ContinuousPriorityAe,
    /// The documentation's Auto+: an auto mode.
    AutoPlus,
    /// The documentation's 3D Sweep Panorama.
    SweepPanorama3d,
    /// Superior Auto: an auto mode.
    SuperiorAuto,
    /// The documentation's High Sensitivity.
    HighSensitivity,
    /// The documentation's Fireworks.
    Fireworks,
    /// The documentation's Food.
    Food,
    /// The documentation's Pet.
    Pet,
    /// The documentation's HDR.
    Hdr,
}

impl SceneSelection {
    /// The scene's name, for an information panel, such as "Sports
    /// action"; the type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            SceneSelection::Portrait => "Portrait",
            SceneSelection::Text => "Text",
            SceneSelection::NightScene => "Night scene",
            SceneSelection::Sunset => "Sunset",
            SceneSelection::SportsAction => "Sports action",
            SceneSelection::Landscape => "Landscape",
            SceneSelection::NightPortrait => "Night portrait",
            SceneSelection::Macro => "Macro",
            SceneSelection::SuperMacro => "Super macro",
            SceneSelection::IntelligentAuto => "Intelligent auto",
            SceneSelection::NightViewPortrait => "Night view/portrait",
            SceneSelection::SweepPanorama => "Sweep panorama",
            SceneSelection::HandHeldTwilight => "Hand-held twilight",
            SceneSelection::AntiMotionBlur => "Anti motion blur",
            SceneSelection::ContinuousPriorityAe => "Continuous priority AE",
            SceneSelection::AutoPlus => "Auto+",
            SceneSelection::SweepPanorama3d => "3D sweep panorama",
            SceneSelection::SuperiorAuto => "Superior auto",
            SceneSelection::HighSensitivity => "High sensitivity",
            SceneSelection::Fireworks => "Fireworks",
            SceneSelection::Food => "Food",
            SceneSelection::Pet => "Pet",
            SceneSelection::Hdr => "HDR",
        }
    }
}

impl fmt::Display for SceneSelection {
    /// Writes [`name`](SceneSelection::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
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
                Portrait | Text | NightScene | Sunset | SportsAction | Landscape
                | NightPortrait | Macro | SuperMacro | IntelligentAuto | NightViewPortrait
                | SweepPanorama | HandHeldTwilight | AntiMotionBlur | ContinuousPriorityAe
                | AutoPlus | SweepPanorama3d | SuperiorAuto | HighSensitivity | Fireworks
                | Food | Pet | Hdr => {}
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
}
