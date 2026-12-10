// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera processed a picture, as Exif names it: its [`Contrast`],
//! [`Saturation`], [`Sharpness`], [`SceneCaptureType`] and [`GainControl`].
//!
//! [`CameraSettings`](crate::CameraSettings) gives each for a file through
//! a getter of its own, such as
//! [`contrast`](crate::CameraSettings::contrast).

use std::fmt;

/// The direction of the contrast processing the camera applied, as Exif's
/// Contrast names it (Exif 3.1, 4.6.6.7.42): 0 normal, 1 soft and 2 hard.
/// A code Exif reserves gives `None`.
///
/// `Contrast` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "Normal", "Soft" and "Hard".
///
/// # Examples
///
/// ```
/// use raw_files::Contrast;
///
/// assert_eq!(Contrast::Soft.name(), "Soft");
/// assert_eq!(Contrast::Hard.to_string(), "Hard");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Contrast {
    /// The camera's normal contrast.
    Normal,
    /// Lower contrast than normal.
    Soft,
    /// Higher contrast than normal.
    Hard,
}

impl Contrast {
    /// The direction's name, for an information panel: "Normal", "Soft" or
    /// "Hard".
    pub fn name(self) -> &'static str {
        match self {
            Contrast::Normal => "Normal",
            Contrast::Soft => "Soft",
            Contrast::Hard => "Hard",
        }
    }
}

impl fmt::Display for Contrast {
    /// Writes [`name`](Contrast::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The direction of the saturation processing the camera applied, as
/// Exif's Saturation names it (Exif 3.1, 4.6.6.7.43): 0 normal, 1 low
/// saturation and 2 high saturation. A code Exif reserves gives `None`.
///
/// `Saturation` is `#[non_exhaustive]`, so match on it with a wildcard arm.
/// It orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "Normal", "Low" and "High".
///
/// # Examples
///
/// ```
/// use raw_files::Saturation;
///
/// assert_eq!(Saturation::Low.name(), "Low");
/// assert_eq!(Saturation::High.to_string(), "High");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Saturation {
    /// The camera's normal saturation.
    Normal,
    /// Lower saturation than normal: Exif's "low saturation".
    Low,
    /// Higher saturation than normal: Exif's "high saturation".
    High,
}

impl Saturation {
    /// The direction's name, for an information panel: "Normal", "Low" or
    /// "High".
    pub fn name(self) -> &'static str {
        match self {
            Saturation::Normal => "Normal",
            Saturation::Low => "Low",
            Saturation::High => "High",
        }
    }
}

impl fmt::Display for Saturation {
    /// Writes [`name`](Saturation::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The direction of the sharpening the camera applied, as Exif's Sharpness
/// names it (Exif 3.1, 4.6.6.7.44): 0 normal, 1 soft and 2 hard. A code
/// Exif reserves gives `None`.
///
/// `Sharpness` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "Normal", "Soft" and "Hard".
///
/// # Examples
///
/// ```
/// use raw_files::Sharpness;
///
/// assert_eq!(Sharpness::Soft.name(), "Soft");
/// assert_eq!(Sharpness::Hard.to_string(), "Hard");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Sharpness {
    /// The camera's normal sharpening.
    Normal,
    /// Less sharpening than normal.
    Soft,
    /// More sharpening than normal.
    Hard,
}

impl Sharpness {
    /// The direction's name, for an information panel: "Normal", "Soft" or
    /// "Hard".
    pub fn name(self) -> &'static str {
        match self {
            Sharpness::Normal => "Normal",
            Sharpness::Soft => "Soft",
            Sharpness::Hard => "Hard",
        }
    }
}

impl fmt::Display for Sharpness {
    /// Writes [`name`](Sharpness::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The type of scene the camera was set for, as Exif's SceneCaptureType
/// names it (Exif 3.1, 4.6.6.7.40): 0 standard, 1 landscape, 2 portrait
/// and 3 night scene. A code Exif reserves gives `None`.
///
/// `SceneCaptureType` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant is
/// added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Standard",
/// "Landscape", "Portrait" and "Night scene".
///
/// # Examples
///
/// ```
/// use raw_files::SceneCaptureType;
///
/// assert_eq!(SceneCaptureType::Landscape.name(), "Landscape");
/// assert_eq!(SceneCaptureType::NightScene.to_string(), "Night scene");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SceneCaptureType {
    /// A standard scene: a type the camera recorded, not the absence of
    /// one.
    Standard,
    /// A landscape.
    Landscape,
    /// A portrait.
    Portrait,
    /// A scene at night.
    NightScene,
}

impl SceneCaptureType {
    /// The type's name, for an information panel, such as "Night scene";
    /// the type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            SceneCaptureType::Standard => "Standard",
            SceneCaptureType::Landscape => "Landscape",
            SceneCaptureType::Portrait => "Portrait",
            SceneCaptureType::NightScene => "Night scene",
        }
    }
}

impl fmt::Display for SceneCaptureType {
    /// Writes [`name`](SceneCaptureType::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The degree of overall gain adjustment the camera applied, as Exif's
/// GainControl names it (Exif 3.1, 4.6.6.7.41): 0 none, 1 low gain up, 2
/// high gain up, 3 low gain down and 4 high gain down. A code Exif reserves
/// gives `None`.
///
/// Exif's "None" is the variant [`NoAdjustment`](Self::NoAdjustment), so
/// that a recorded value never reads `Some(GainControl::None)`; its
/// [`name`](Self::name) is the standard's word.
///
/// `GainControl` is `#[non_exhaustive]`, so match on it with a wildcard arm.
/// It orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "None", "Low gain up", "High gain up",
/// "Low gain down" and "High gain down".
///
/// # Examples
///
/// ```
/// use raw_files::GainControl;
///
/// assert_eq!(GainControl::NoAdjustment.name(), "None");
/// assert_eq!(GainControl::LowGainUp.to_string(), "Low gain up");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum GainControl {
    /// No gain adjustment: Exif's "None".
    NoAdjustment,
    /// A small adjustment of the gain upward.
    LowGainUp,
    /// A large adjustment of the gain upward.
    HighGainUp,
    /// A small adjustment of the gain downward.
    LowGainDown,
    /// A large adjustment of the gain downward.
    HighGainDown,
}

impl GainControl {
    /// The adjustment's name, for an information panel, such as "Low gain
    /// up"; the type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            GainControl::NoAdjustment => "None",
            GainControl::LowGainUp => "Low gain up",
            GainControl::HighGainUp => "High gain up",
            GainControl::LowGainDown => "Low gain down",
            GainControl::HighGainDown => "High gain down",
        }
    }
}

impl fmt::Display for GainControl {
    /// Writes [`name`](GainControl::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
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
}
