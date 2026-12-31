// SPDX-License-Identifier: GPL-3.0-or-later

//! The scene the camera was set for, or its auto mode: [`Scene`] holds
//! Nikon's scene mode, its own text, Sony's [`SceneSelection`] or Canon's
//! [`SpecialSceneMode`].
//!
//! [`CameraSettings::scene`](crate::CameraSettings::scene) gives it for a
//! file.

use std::fmt;

/// The scene the photographer set the camera for, or its auto mode: the
/// variant names the maker, and holds that maker's own value.
///
/// Each maker names the setting and records it in its own way, so each
/// keeps its own value:
///
/// - [`Nikon`](Self::Nikon) holds Nikon's scene mode, the camera's own
///   text, as it writes it;
/// - [`Sony`](Self::Sony) holds a [`SceneSelection`], Sony's Scene
///   Selection, from its documented list of codes;
/// - [`Canon`](Self::Canon) holds a [`SpecialSceneMode`], Canon's special
///   scene mode, from its documented list of codes.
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
/// viewer writes the setting's name and the scene's together. Nor has it
/// `Ord`: its variants are different makers' settings, and no order between
/// them means anything. Sony's and Canon's types convert into it with
/// `From`; Nikon's text does not, since a text is not always a scene.
///
/// # Examples
///
/// Each maker's setting, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{Scene, SceneSelection, SpecialSceneMode};
///
/// let nikon = Scene::Nikon("PORTRAIT".to_owned());
/// let sony = Scene::from(SceneSelection::Portrait);
/// let canon = Scene::from(SpecialSceneMode::Portrait);
///
/// for scene in [&nikon, &sony, &canon] {
///     println!("{}: {}", scene.setting_name(), scene.name());
///     let portrait = match scene {
///         Scene::Nikon(text) => text == "PORTRAIT",
///         Scene::Sony(selection) => *selection == SceneSelection::Portrait,
///         Scene::Canon(mode) => *mode == SpecialSceneMode::Portrait,
///         _ => false,
///     };
///     assert!(portrait);
/// }
/// assert_eq!(nikon.setting_name(), "Scene mode");
/// assert_eq!(nikon.name(), "PORTRAIT");
/// assert_eq!(sony.setting_name(), "Scene Selection");
/// assert_eq!(sony.name(), "Portrait");
/// assert_eq!(canon.setting_name(), "Special scene mode");
/// assert_eq!(canon.name(), "Portrait");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Scene {
    /// Nikon's scene mode: the camera's text, as it writes it, such as
    /// `PORTRAIT` or `AUTO`.
    Nikon(String),
    /// Sony's Scene Selection.
    Sony(SceneSelection),
    /// Canon's special scene mode, or its auto mode.
    Canon(SpecialSceneMode),
}

impl Scene {
    /// The maker's word for the setting, for a viewer's label: "Scene
    /// mode", "Scene Selection" or "Special scene mode".
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            Scene::Nikon(_) => "Scene mode",
            Scene::Sony(_) => "Scene Selection",
            Scene::Canon(_) => "Special scene mode",
        }
    }

    /// The scene's name, whichever maker's setting it is: Nikon's text,
    /// as the camera writes it, such as `PORTRAIT`, or the `name` of
    /// Sony's or Canon's type, such as "Portrait":
    /// [`SceneSelection::name`] or [`SpecialSceneMode::name`].
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Scene::Nikon(text) => text,
            Scene::Sony(selection) => selection.name(),
            Scene::Canon(mode) => mode.name(),
        }
    }
}

impl From<SceneSelection> for Scene {
    /// Sony's Scene Selection as a scene, its
    /// [`Sony`](Scene::Sony) variant.
    fn from(selection: SceneSelection) -> Self {
        Scene::Sony(selection)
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
    #[must_use]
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

impl From<SpecialSceneMode> for Scene {
    /// Canon's special scene mode as a scene, its [`Canon`](Scene::Canon)
    /// variant.
    fn from(mode: SpecialSceneMode) -> Self {
        Scene::Canon(mode)
    }
}

/// Canon's special scene mode: the scene or the effect the photographer
/// set the camera for, or the auto mode it was in.
///
/// The variants follow ExifTool's documentation, whose words are kept,
/// with Canon's own spelling where the manual of the EOS R6 Mark II names
/// the same mode, as Fish-eye effect. The documentation numbers a few
/// modes twice, such as Night and Night 2, and one variant holds both. The
/// auto modes are kinds of the scene, as Nikon's and Sony's are:
/// [`FullAuto`](Self::FullAuto),
/// [`SceneIntelligentAuto`](Self::SceneIntelligentAuto) and
/// [`CreativeAuto`](Self::CreativeAuto). Canon's 1, the documentation's
/// "Manual", which files hold under the program, priority and manual
/// modes, is no scene, and gives `None` for
/// [`CameraSettings::scene`](crate::CameraSettings::scene).
///
/// `SpecialSceneMode` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, first in the order
/// of Canon's codes; a new variant is added after the existing ones,
/// whatever its code, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are the words of its
/// variants in sentence case, such as "Night snapshot", "Kids & pets" and
/// "HDR art vivid".
///
/// # Examples
///
/// ```
/// use raw_files::SpecialSceneMode;
///
/// assert_eq!(SpecialSceneMode::HandheldNightScene.name(), "Handheld night scene");
/// assert_eq!(SpecialSceneMode::Food.to_string(), "Food");
/// assert!(SpecialSceneMode::FullAuto < SpecialSceneMode::Food);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SpecialSceneMode {
    /// The documentation's Full auto: an auto mode.
    FullAuto,
    /// The documentation's Landscape.
    Landscape,
    /// The documentation's Fast shutter.
    FastShutter,
    /// The documentation's Slow shutter.
    SlowShutter,
    /// The documentation's Night, and its Night 2.
    Night,
    /// The documentation's Gray Scale.
    GrayScale,
    /// The documentation's Sepia.
    Sepia,
    /// The documentation's Portrait.
    Portrait,
    /// The documentation's Sports.
    Sports,
    /// The documentation's Macro.
    Macro,
    /// The documentation's Black & White.
    BlackAndWhite,
    /// The documentation's Pan focus.
    PanFocus,
    /// The documentation's Vivid.
    Vivid,
    /// The documentation's Neutral.
    Neutral,
    /// The documentation's Flash Off.
    FlashOff,
    /// The documentation's Long Shutter.
    LongShutter,
    /// The documentation's Super Macro, and its Super Macro 2.
    SuperMacro,
    /// The documentation's Foliage.
    Foliage,
    /// The documentation's Indoor.
    Indoor,
    /// The documentation's Fireworks.
    Fireworks,
    /// The documentation's Beach.
    Beach,
    /// The documentation's Underwater.
    Underwater,
    /// The documentation's Snow.
    Snow,
    /// The documentation's Kids & Pets.
    KidsAndPets,
    /// The documentation's Night Snapshot.
    NightSnapshot,
    /// The documentation's Digital Macro.
    DigitalMacro,
    /// The documentation's My Colors.
    MyColors,
    /// The documentation's Movie Snap.
    MovieSnap,
    /// The documentation's Color Accent.
    ColorAccent,
    /// The documentation's Color Swap.
    ColorSwap,
    /// The documentation's Aquarium.
    Aquarium,
    /// The documentation's ISO 3200.
    Iso3200,
    /// The documentation's ISO 6400.
    Iso6400,
    /// The documentation's Creative Light Effect.
    CreativeLightEffect,
    /// The documentation's Easy.
    Easy,
    /// The documentation's Quick Shot.
    QuickShot,
    /// The documentation's Creative Auto: an auto mode.
    CreativeAuto,
    /// The documentation's Zoom Blur.
    ZoomBlur,
    /// The documentation's Low Light, and its Low Light 2.
    LowLight,
    /// The documentation's Nostalgic.
    Nostalgic,
    /// The documentation's Super Vivid.
    SuperVivid,
    /// The documentation's Poster Effect.
    PosterEffect,
    /// The documentation's Face Self-timer.
    FaceSelfTimer,
    /// The documentation's Smile.
    Smile,
    /// The documentation's Wink Self-timer.
    WinkSelfTimer,
    /// The documentation's Fisheye Effect.
    FishEyeEffect,
    /// The documentation's Miniature Effect.
    MiniatureEffect,
    /// The documentation's High-speed Burst.
    HighSpeedBurst,
    /// The documentation's Best Image Selection.
    BestImageSelection,
    /// The documentation's High Dynamic Range.
    HighDynamicRange,
    /// The documentation's Handheld Night Scene.
    HandheldNightScene,
    /// The documentation's Movie Digest.
    MovieDigest,
    /// The documentation's Live View Control.
    LiveViewControl,
    /// The documentation's Discreet.
    Discreet,
    /// The documentation's Blur Reduction.
    BlurReduction,
    /// The documentation's Monochrome.
    Monochrome,
    /// The documentation's Toy Camera Effect.
    ToyCameraEffect,
    /// Scene Intelligent Auto: an auto mode.
    SceneIntelligentAuto,
    /// The documentation's High-speed Burst HQ.
    HighSpeedBurstHq,
    /// The documentation's Smooth Skin.
    SmoothSkin,
    /// The documentation's Soft Focus.
    SoftFocus,
    /// The documentation's Food.
    Food,
    /// The documentation's HDR Art Standard.
    HdrArtStandard,
    /// The documentation's HDR Art Vivid.
    HdrArtVivid,
    /// The documentation's HDR Art Bold.
    HdrArtBold,
    /// The documentation's Spotlight.
    Spotlight,
    /// The documentation's Night+.
    NightPlus,
    /// The documentation's Super Night.
    SuperNight,
    /// The documentation's Sunset.
    Sunset,
    /// The documentation's Night Scene.
    NightScene,
    /// The documentation's Surface.
    Surface,
}

impl SpecialSceneMode {
    /// The scene's name, for an information panel, such as "Handheld night
    /// scene"; the variants' docs say what each stands for.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            SpecialSceneMode::FullAuto => "Full auto",
            SpecialSceneMode::Landscape => "Landscape",
            SpecialSceneMode::FastShutter => "Fast shutter",
            SpecialSceneMode::SlowShutter => "Slow shutter",
            SpecialSceneMode::Night => "Night",
            SpecialSceneMode::GrayScale => "Gray scale",
            SpecialSceneMode::Sepia => "Sepia",
            SpecialSceneMode::Portrait => "Portrait",
            SpecialSceneMode::Sports => "Sports",
            SpecialSceneMode::Macro => "Macro",
            SpecialSceneMode::BlackAndWhite => "Black & white",
            SpecialSceneMode::PanFocus => "Pan focus",
            SpecialSceneMode::Vivid => "Vivid",
            SpecialSceneMode::Neutral => "Neutral",
            SpecialSceneMode::FlashOff => "Flash off",
            SpecialSceneMode::LongShutter => "Long shutter",
            SpecialSceneMode::SuperMacro => "Super macro",
            SpecialSceneMode::Foliage => "Foliage",
            SpecialSceneMode::Indoor => "Indoor",
            SpecialSceneMode::Fireworks => "Fireworks",
            SpecialSceneMode::Beach => "Beach",
            SpecialSceneMode::Underwater => "Underwater",
            SpecialSceneMode::Snow => "Snow",
            SpecialSceneMode::KidsAndPets => "Kids & pets",
            SpecialSceneMode::NightSnapshot => "Night snapshot",
            SpecialSceneMode::DigitalMacro => "Digital macro",
            SpecialSceneMode::MyColors => "My Colors",
            SpecialSceneMode::MovieSnap => "Movie snap",
            SpecialSceneMode::ColorAccent => "Color accent",
            SpecialSceneMode::ColorSwap => "Color swap",
            SpecialSceneMode::Aquarium => "Aquarium",
            SpecialSceneMode::Iso3200 => "ISO 3200",
            SpecialSceneMode::Iso6400 => "ISO 6400",
            SpecialSceneMode::CreativeLightEffect => "Creative light effect",
            SpecialSceneMode::Easy => "Easy",
            SpecialSceneMode::QuickShot => "Quick shot",
            SpecialSceneMode::CreativeAuto => "Creative auto",
            SpecialSceneMode::ZoomBlur => "Zoom blur",
            SpecialSceneMode::LowLight => "Low light",
            SpecialSceneMode::Nostalgic => "Nostalgic",
            SpecialSceneMode::SuperVivid => "Super vivid",
            SpecialSceneMode::PosterEffect => "Poster effect",
            SpecialSceneMode::FaceSelfTimer => "Face self-timer",
            SpecialSceneMode::Smile => "Smile",
            SpecialSceneMode::WinkSelfTimer => "Wink self-timer",
            SpecialSceneMode::FishEyeEffect => "Fish-eye effect",
            SpecialSceneMode::MiniatureEffect => "Miniature effect",
            SpecialSceneMode::HighSpeedBurst => "High-speed burst",
            SpecialSceneMode::BestImageSelection => "Best image selection",
            SpecialSceneMode::HighDynamicRange => "High dynamic range",
            SpecialSceneMode::HandheldNightScene => "Handheld night scene",
            SpecialSceneMode::MovieDigest => "Movie digest",
            SpecialSceneMode::LiveViewControl => "Live view control",
            SpecialSceneMode::Discreet => "Discreet",
            SpecialSceneMode::BlurReduction => "Blur reduction",
            SpecialSceneMode::Monochrome => "Monochrome",
            SpecialSceneMode::ToyCameraEffect => "Toy camera effect",
            SpecialSceneMode::SceneIntelligentAuto => "Scene intelligent auto",
            SpecialSceneMode::HighSpeedBurstHq => "High-speed burst HQ",
            SpecialSceneMode::SmoothSkin => "Smooth skin",
            SpecialSceneMode::SoftFocus => "Soft focus",
            SpecialSceneMode::Food => "Food",
            SpecialSceneMode::HdrArtStandard => "HDR art standard",
            SpecialSceneMode::HdrArtVivid => "HDR art vivid",
            SpecialSceneMode::HdrArtBold => "HDR art bold",
            SpecialSceneMode::Spotlight => "Spotlight",
            SpecialSceneMode::NightPlus => "Night+",
            SpecialSceneMode::SuperNight => "Super night",
            SpecialSceneMode::Sunset => "Sunset",
            SpecialSceneMode::NightScene => "Night scene",
            SpecialSceneMode::Surface => "Surface",
        }
    }
}

impl fmt::Display for SpecialSceneMode {
    /// Writes [`name`](SpecialSceneMode::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
