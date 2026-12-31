// SPDX-License-Identifier: GPL-3.0-or-later

//! The dynamic range optimization, which keeps detail in a picture's
//! highlights and shadows: [`DynamicRangeOptimization`] holds Nikon's
//! [`ActiveDLighting`], Sony's [`DRangeOptimizer`] or Canon's
//! [`AutoLightingOptimizer`]. Canon's [`HighlightTonePriority`] is a setting
//! of its own beside it.
//!
//! [`CameraSettings::dynamic_range_optimization`](crate::CameraSettings::dynamic_range_optimization)
//! and
//! [`CameraSettings::highlight_tone_priority`](crate::CameraSettings::highlight_tone_priority)
//! give them for a file.

use std::fmt;

/// How the camera optimized the picture's dynamic range: the variant
/// names the maker, and holds that maker's own type.
///
/// The setting keeps detail in a picture's highlights and shadows. Each
/// maker names it and cuts its steps in its own way, so each keeps its own
/// type:
///
/// - [`Nikon`](Self::Nikon) holds an [`ActiveDLighting`], Nikon's Active
///   D-Lighting;
/// - [`Sony`](Self::Sony) holds a [`DRangeOptimizer`], Sony's D-Range
///   Optimizer;
/// - [`Canon`](Self::Canon) holds an [`AutoLightingOptimizer`], Canon's
///   Auto Lighting Optimizer.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`name`](Self::name) the step's
/// name, whichever maker's it is.
///
/// `DynamicRangeOptimization` is `#[non_exhaustive]`, so match on it with
/// a wildcard arm: another maker's setting is added as a variant. It is
/// `Copy`, and has no `Default`: a setting is always one maker's. It has
/// no `Display` either, as [`PictureStyle`](crate::PictureStyle) has none: a
/// viewer writes the setting's name and the step's together. Nor has it
/// `Ord`: its variants are different makers' settings, and no order between
/// them means anything. Each maker's type converts into it with `From`.
///
/// # Examples
///
/// Each maker's setting, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{
///     ActiveDLighting, AutoLightingOptimizer, DRangeOptimizer, DynamicRangeOptimization,
/// };
///
/// let nikon = DynamicRangeOptimization::from(ActiveDLighting::Auto);
/// let sony = DynamicRangeOptimization::from(DRangeOptimizer::Level3);
/// let canon = DynamicRangeOptimization::from(AutoLightingOptimizer::Off);
///
/// for optimization in [nikon, sony, canon] {
///     println!("{}: {}", optimization.setting_name(), optimization.name());
///     let chosen_by_the_camera = match optimization {
///         DynamicRangeOptimization::Nikon(step) => step == ActiveDLighting::Auto,
///         DynamicRangeOptimization::Sony(step) => step == DRangeOptimizer::Auto,
///         // Canon's steps have no auto.
///         _ => false,
///     };
///     println!("chosen by the camera: {chosen_by_the_camera}");
/// }
/// assert_eq!(nikon.setting_name(), "Active D-Lighting");
/// assert_eq!(nikon.name(), "Auto");
/// assert_eq!(sony.setting_name(), "D-Range Optimizer");
/// assert_eq!(sony.name(), "Level 3");
/// assert_eq!(canon.setting_name(), "Auto Lighting Optimizer");
/// assert_eq!(canon.name(), "Disable");
/// assert!(nikon.is_on() && sony.is_on() && !canon.is_on());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DynamicRangeOptimization {
    /// Nikon's Active D-Lighting.
    Nikon(ActiveDLighting),
    /// Sony's D-Range Optimizer.
    Sony(DRangeOptimizer),
    /// Canon's Auto Lighting Optimizer.
    Canon(AutoLightingOptimizer),
}

impl DynamicRangeOptimization {
    /// The maker's word for the setting, for a viewer's label: "Active
    /// D-Lighting", "D-Range Optimizer" or "Auto Lighting Optimizer".
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            DynamicRangeOptimization::Nikon(_) => "Active D-Lighting",
            DynamicRangeOptimization::Sony(_) => "D-Range Optimizer",
            DynamicRangeOptimization::Canon(_) => "Auto Lighting Optimizer",
        }
    }

    /// The step's name, whichever maker's setting it is, such as "Auto":
    /// the `name` of the variant's own type, [`ActiveDLighting::name`],
    /// [`DRangeOptimizer::name`] or [`AutoLightingOptimizer::name`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            DynamicRangeOptimization::Nikon(step) => step.name(),
            DynamicRangeOptimization::Sony(step) => step.name(),
            DynamicRangeOptimization::Canon(step) => step.name(),
        }
    }

    /// Whether the optimization was on, whichever maker's it is: `false` for
    /// the maker's off, and `true` for any other step, auto included.
    ///
    /// It says that the setting was on, and not that the picture changed.
    /// Under auto the camera chooses the strength.
    #[must_use]
    pub fn is_on(&self) -> bool {
        match self {
            DynamicRangeOptimization::Nikon(step) => *step != ActiveDLighting::Off,
            DynamicRangeOptimization::Sony(step) => *step != DRangeOptimizer::Off,
            DynamicRangeOptimization::Canon(step) => *step != AutoLightingOptimizer::Off,
        }
    }
}

impl From<ActiveDLighting> for DynamicRangeOptimization {
    /// The Active D-Lighting step as a dynamic range optimization, its
    /// [`Nikon`](DynamicRangeOptimization::Nikon) variant.
    fn from(step: ActiveDLighting) -> Self {
        DynamicRangeOptimization::Nikon(step)
    }
}

/// Nikon's Active D-Lighting: how strongly the camera kept detail in the
/// highlights and shadows, by adjusting the exposure before the shot, or
/// that it was off.
///
/// The steps are those of Nikon's cameras: the D600's manual offers auto,
/// extra high, high, normal, low and off. ExifTool's documentation also
/// gives four numbered steps past extra high, Extra High 1 to Extra High
/// 4, which no Nikon manual read for raw-files names; their variants rest
/// on the documentation's words.
///
/// `ActiveDLighting` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. The steps are listed from the weakest to the strongest,
/// then auto, and `ActiveDLighting` orders as they are listed. A new step
/// is added where the ladder puts it, between the existing ones if need
/// be, so two steps keep the order once observed between them. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off", "Low",
/// "Normal", "High", "Extra high", "Extra high 1" to "Extra high 4" and
/// "Auto".
///
/// # Examples
///
/// ```
/// use raw_files::ActiveDLighting;
///
/// assert_eq!(ActiveDLighting::ExtraHigh.name(), "Extra high");
/// assert_eq!(ActiveDLighting::ExtraHigh2.to_string(), "Extra high 2");
/// assert!(ActiveDLighting::Low < ActiveDLighting::High);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ActiveDLighting {
    /// Active D-Lighting off.
    Off,
    /// The low step.
    Low,
    /// The normal step.
    Normal,
    /// The high step.
    High,
    /// The extra high step.
    ExtraHigh,
    /// The documentation's Extra High 1, the first numbered step past
    /// extra high.
    ExtraHigh1,
    /// The documentation's Extra High 2.
    ExtraHigh2,
    /// The documentation's Extra High 3.
    ExtraHigh3,
    /// The documentation's Extra High 4, the strongest.
    ExtraHigh4,
    /// The camera chose the strength from the scene.
    Auto,
}

impl ActiveDLighting {
    /// The step's name, for an information panel, such as "Extra high";
    /// the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            ActiveDLighting::Off => "Off",
            ActiveDLighting::Low => "Low",
            ActiveDLighting::Normal => "Normal",
            ActiveDLighting::High => "High",
            ActiveDLighting::ExtraHigh => "Extra high",
            ActiveDLighting::ExtraHigh1 => "Extra high 1",
            ActiveDLighting::ExtraHigh2 => "Extra high 2",
            ActiveDLighting::ExtraHigh3 => "Extra high 3",
            ActiveDLighting::ExtraHigh4 => "Extra high 4",
            ActiveDLighting::Auto => "Auto",
        }
    }
}

impl fmt::Display for ActiveDLighting {
    /// Writes [`name`](ActiveDLighting::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl From<DRangeOptimizer> for DynamicRangeOptimization {
    /// The D-Range Optimizer's step as a dynamic range optimization, its
    /// [`Sony`](DynamicRangeOptimization::Sony) variant.
    fn from(step: DRangeOptimizer) -> Self {
        DynamicRangeOptimization::Sony(step)
    }
}

/// Sony's D-Range Optimizer: how the camera set the picture's brightness
/// and gradation from its contrast, analyzed area by area, or that it was
/// off.
///
/// Sony's manual for the SLT-A99 names the setting and gives no list of
/// its levels. The variants follow ExifTool's documentation, whose words
/// for the levels are "Advanced Lv1" to "Advanced Lv5" and "Lv1" to
/// "Lv8":
///
/// - [`Off`](Self::Off), and [`Auto`](Self::Auto), under which the camera
///   chose the level;
/// - [`Standard`](Self::Standard) and [`AdvancedAuto`](Self::AdvancedAuto),
///   which the measured files hold on A-mount DSLRs alone;
/// - [`AdvancedLevel1`](Self::AdvancedLevel1) to
///   [`AdvancedLevel5`](Self::AdvancedLevel5);
/// - [`Level1`](Self::Level1) to [`Level8`](Self::Level8), a level the
///   photographer chose, from the weakest to the strongest.
///
/// `DRangeOptimizer` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, first in the order
/// of Sony's codes; a new variant is added after the existing ones,
/// whatever its code, so an order once observed holds. Its [`name`](Self::name)s, which
/// `Display` writes too, are "Off", "Standard", "Advanced auto", "Auto",
/// "Advanced level 1" to "Advanced level 5" and "Level 1" to "Level 8".
///
/// # Examples
///
/// ```
/// use raw_files::DRangeOptimizer;
///
/// assert_eq!(DRangeOptimizer::AdvancedAuto.name(), "Advanced auto");
/// assert_eq!(DRangeOptimizer::Level5.to_string(), "Level 5");
/// assert!(DRangeOptimizer::Level1 < DRangeOptimizer::Level8);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DRangeOptimizer {
    /// The D-Range Optimizer off.
    Off,
    /// The standard step of the A-mount DSLRs.
    Standard,
    /// The advanced auto step of the A-mount DSLRs.
    AdvancedAuto,
    /// The camera chose the level.
    Auto,
    /// The documentation's Advanced Lv1, the weakest advanced level.
    AdvancedLevel1,
    /// The documentation's Advanced Lv2.
    AdvancedLevel2,
    /// The documentation's Advanced Lv3.
    AdvancedLevel3,
    /// The documentation's Advanced Lv4.
    AdvancedLevel4,
    /// The documentation's Advanced Lv5, the strongest advanced level.
    AdvancedLevel5,
    /// The documentation's Lv1, the weakest level.
    Level1,
    /// The documentation's Lv2.
    Level2,
    /// The documentation's Lv3.
    Level3,
    /// The documentation's Lv4.
    Level4,
    /// The documentation's Lv5.
    Level5,
    /// The documentation's Lv6.
    Level6,
    /// The documentation's Lv7.
    Level7,
    /// The documentation's Lv8, the strongest level.
    Level8,
}

impl DRangeOptimizer {
    /// The step's name, for an information panel, such as "Level 3"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            DRangeOptimizer::Off => "Off",
            DRangeOptimizer::Standard => "Standard",
            DRangeOptimizer::AdvancedAuto => "Advanced auto",
            DRangeOptimizer::Auto => "Auto",
            DRangeOptimizer::AdvancedLevel1 => "Advanced level 1",
            DRangeOptimizer::AdvancedLevel2 => "Advanced level 2",
            DRangeOptimizer::AdvancedLevel3 => "Advanced level 3",
            DRangeOptimizer::AdvancedLevel4 => "Advanced level 4",
            DRangeOptimizer::AdvancedLevel5 => "Advanced level 5",
            DRangeOptimizer::Level1 => "Level 1",
            DRangeOptimizer::Level2 => "Level 2",
            DRangeOptimizer::Level3 => "Level 3",
            DRangeOptimizer::Level4 => "Level 4",
            DRangeOptimizer::Level5 => "Level 5",
            DRangeOptimizer::Level6 => "Level 6",
            DRangeOptimizer::Level7 => "Level 7",
            DRangeOptimizer::Level8 => "Level 8",
        }
    }
}

impl fmt::Display for DRangeOptimizer {
    /// Writes [`name`](DRangeOptimizer::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl From<AutoLightingOptimizer> for DynamicRangeOptimization {
    /// The Auto Lighting Optimizer's step as a dynamic range optimization,
    /// its [`Canon`](DynamicRangeOptimization::Canon) variant.
    fn from(step: AutoLightingOptimizer) -> Self {
        DynamicRangeOptimization::Canon(step)
    }
}

/// Canon's Auto Lighting Optimizer: how strongly the camera corrected the
/// brightness and the contrast of a dark picture, or of one with too
/// little or too much contrast, or that it was off.
///
/// The steps are those of Canon's menus, and so are their names. That the
/// optimizer is Canon's counterpart of Active D-Lighting and of the
/// D-Range Optimizer is a reading of the makers' manuals.
/// [`HighlightTonePriority`] is a setting beside it.
///
/// `AutoLightingOptimizer` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. The steps are listed from the weakest to the strongest,
/// and `AutoLightingOptimizer` orders as they are listed. A new step is
/// added where the ladder puts it, between the existing ones if need be,
/// so two steps keep the order once observed between them. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Disable",
/// "Low", "Standard" and "High".
///
/// # Examples
///
/// ```
/// use raw_files::AutoLightingOptimizer;
///
/// assert_eq!(AutoLightingOptimizer::Off.name(), "Disable");
/// assert_eq!(AutoLightingOptimizer::High.to_string(), "High");
/// assert!(AutoLightingOptimizer::Low < AutoLightingOptimizer::High);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AutoLightingOptimizer {
    /// The optimizer off, Disable in the menu.
    Off,
    /// The low step.
    Low,
    /// The standard step, the default.
    Standard,
    /// The high step, the documentation's Strong.
    High,
}

impl AutoLightingOptimizer {
    /// The step's name, for an information panel, such as "Standard"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            AutoLightingOptimizer::Off => "Disable",
            AutoLightingOptimizer::Low => "Low",
            AutoLightingOptimizer::Standard => "Standard",
            AutoLightingOptimizer::High => "High",
        }
    }
}

impl fmt::Display for AutoLightingOptimizer {
    /// Writes [`name`](AutoLightingOptimizer::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Canon's Highlight tone priority: whether the camera kept more gradation
/// in the picture's highlights, at the cost of a little noise in its
/// shadows.
///
/// The names are those of Canon's menus. A body has this setting beside
/// its [`AutoLightingOptimizer`].
///
/// `HighlightTonePriority` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. The steps are listed from the weakest to the strongest,
/// and `HighlightTonePriority` orders as they are listed. A new step is
/// added where the ladder puts it, between the existing ones if need be,
/// so two steps keep the order once observed between them. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Disable",
/// "Enable" and "Enhanced".
///
/// # Examples
///
/// ```
/// use raw_files::HighlightTonePriority;
///
/// assert_eq!(HighlightTonePriority::Off.name(), "Disable");
/// assert_eq!(HighlightTonePriority::Enhanced.to_string(), "Enhanced");
/// assert!(HighlightTonePriority::On < HighlightTonePriority::Enhanced);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum HighlightTonePriority {
    /// Highlight tone priority off, Disable in the menu.
    Off,
    /// Highlight tone priority on, Enable in the menu.
    On,
    /// The enhanced step, which some later bodies offer: it keeps still
    /// more of the highlights.
    Enhanced,
}

impl HighlightTonePriority {
    /// The step's name, for an information panel, such as "Enhanced"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            HighlightTonePriority::Off => "Disable",
            HighlightTonePriority::On => "Enable",
            HighlightTonePriority::Enhanced => "Enhanced",
        }
    }
}

impl fmt::Display for HighlightTonePriority {
    /// Writes [`name`](HighlightTonePriority::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
