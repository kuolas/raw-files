// SPDX-License-Identifier: GPL-3.0-or-later

//! The dynamic range optimization, which keeps detail in a picture's
//! highlights and shadows: [`DynamicRangeOptimization`] holds Nikon's
//! [`ActiveDLighting`] or Sony's [`DRangeOptimizer`].
//!
//! [`CameraSettings::dynamic_range_optimization`](crate::CameraSettings::dynamic_range_optimization)
//! gives it for a file.

use std::fmt;

/// How the camera optimized the picture's dynamic range, under its
/// maker's own name: the variant says which maker's setting it is, and
/// holds that setting's own type.
///
/// The setting keeps detail in a picture's highlights and shadows. Each
/// maker names it and cuts its steps in its own way, so each keeps its own
/// type:
///
/// - [`ActiveDLighting`](Self::ActiveDLighting), Nikon's Active
///   D-Lighting;
/// - [`DRangeOptimizer`](Self::DRangeOptimizer), Sony's D-Range
///   Optimizer.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`name`](Self::name) the step's
/// name, whichever maker's it is.
///
/// `DynamicRangeOptimization` is `#[non_exhaustive]`, so match on it with
/// a wildcard arm: another maker's setting is added as a variant. It is
/// `Copy`, and has no `Default`: a setting is always one maker's. It has
/// no `Display` either, as [`PictureStyle`](crate::PictureStyle) has none: a
/// viewer writes the setting's name and the step's together. Each maker's type
/// converts into it with `From`.
///
/// # Examples
///
/// Each maker's setting, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{ActiveDLighting, DRangeOptimizer, DynamicRangeOptimization};
///
/// let nikon = DynamicRangeOptimization::from(ActiveDLighting::Auto);
/// let sony = DynamicRangeOptimization::from(DRangeOptimizer::Level3);
///
/// for optimization in [nikon, sony] {
///     println!("{}: {}", optimization.setting_name(), optimization.name());
///     let chosen_by_the_camera = match optimization {
///         DynamicRangeOptimization::ActiveDLighting(step) => step == ActiveDLighting::Auto,
///         DynamicRangeOptimization::DRangeOptimizer(step) => step == DRangeOptimizer::Auto,
///         _ => false,
///     };
///     println!("chosen by the camera: {chosen_by_the_camera}");
/// }
/// assert_eq!(nikon.setting_name(), "Active D-Lighting");
/// assert_eq!(nikon.name(), "Auto");
/// assert_eq!(sony.setting_name(), "D-Range Optimizer");
/// assert_eq!(sony.name(), "Level 3");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DynamicRangeOptimization {
    /// Nikon's Active D-Lighting.
    ActiveDLighting(ActiveDLighting),
    /// Sony's D-Range Optimizer.
    DRangeOptimizer(DRangeOptimizer),
}

impl DynamicRangeOptimization {
    /// The maker's word for the setting, for a viewer's label: "Active
    /// D-Lighting" or "D-Range Optimizer".
    pub fn setting_name(&self) -> &'static str {
        match self {
            DynamicRangeOptimization::ActiveDLighting(_) => "Active D-Lighting",
            DynamicRangeOptimization::DRangeOptimizer(_) => "D-Range Optimizer",
        }
    }

    /// The step's name, whichever maker's setting it is, such as "Auto":
    /// the `name` of the variant's own type, [`ActiveDLighting::name`] or
    /// [`DRangeOptimizer::name`].
    pub fn name(&self) -> &'static str {
        match self {
            DynamicRangeOptimization::ActiveDLighting(step) => step.name(),
            DynamicRangeOptimization::DRangeOptimizer(step) => step.name(),
        }
    }
}

impl From<ActiveDLighting> for DynamicRangeOptimization {
    /// The Active D-Lighting step as a dynamic range optimization, its
    /// [`ActiveDLighting`](DynamicRangeOptimization::ActiveDLighting)
    /// variant.
    fn from(step: ActiveDLighting) -> Self {
        DynamicRangeOptimization::ActiveDLighting(step)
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
    /// [`DRangeOptimizer`](DynamicRangeOptimization::DRangeOptimizer)
    /// variant.
    fn from(step: DRangeOptimizer) -> Self {
        DynamicRangeOptimization::DRangeOptimizer(step)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{assert_names, assert_ordered};

    #[test]
    fn a_dynamic_range_optimization_gives_its_makers_word_and_its_step() {
        for step in all_active_d_lightings() {
            let optimization = DynamicRangeOptimization::from(step);
            assert_eq!(
                optimization,
                DynamicRangeOptimization::ActiveDLighting(step)
            );
            assert_eq!(optimization.setting_name(), "Active D-Lighting");
            assert_eq!(optimization.name(), step.name());
        }
        for step in all_d_range_optimizers() {
            let optimization = DynamicRangeOptimization::from(step);
            assert_eq!(
                optimization,
                DynamicRangeOptimization::DRangeOptimizer(step)
            );
            assert_eq!(optimization.setting_name(), "D-Range Optimizer");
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
    }

    #[test]
    fn every_enum_orders_as_its_variants_are_listed() {
        // A program may key a sorted map by these enums, and the order is
        // a promise: a variant moved, or added before the others, fails.
        assert_ordered(&all_active_d_lightings());
        assert_ordered(&all_d_range_optimizers());
    }
}
