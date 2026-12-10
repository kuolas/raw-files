// SPDX-License-Identifier: GPL-3.0-or-later

//! The corrections the camera made for its lens: [`VignettingCorrection`]
//! and [`DistortionCorrection`], which hold Nikon's [`VignetteControl`] and
//! [`AutoDistortionControl`] or Sony's [`LensCompensation`], and Nikon's
//! [`DiffractionCompensation`]. [`CameraSettings`](crate::CameraSettings)
//! gives each for a file through a getter of its own, such as
//! [`vignetting_correction`](crate::CameraSettings::vignetting_correction).

use std::fmt;

/// How the camera corrected the drop in brightness toward the picture's
/// edges, its vignetting, under its maker's own name: the variant says
/// which maker's setting it is, and holds that setting's own type.
///
/// Each maker names the setting and its steps in its own way, so each
/// keeps its own type:
///
/// - [`VignetteControl`](Self::VignetteControl), Nikon's vignette
///   control;
/// - [`ShadingCompensation`](Self::ShadingCompensation), Sony's shading
///   compensation, one of its three [`LensCompensation`]s.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`name`](Self::name) the step's
/// name, whichever maker's it is.
///
/// `VignettingCorrection` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm: another maker's setting is added as a variant. It is
/// `Copy`, and has no `Default`: a setting is always one maker's. It has
/// no `Display` either, as
/// [`DynamicRangeOptimization`](crate::DynamicRangeOptimization) has none: a
/// viewer writes the setting's name and the step's together. Each maker's type
/// converts into it with `From`.
///
/// # Examples
///
/// Each maker's setting, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{LensCompensation, VignetteControl, VignettingCorrection};
///
/// let nikon = VignettingCorrection::from(VignetteControl::Normal);
/// let sony = VignettingCorrection::from(LensCompensation::Auto);
///
/// for correction in [nikon, sony] {
///     println!("{}: {}", correction.setting_name(), correction.name());
///     let corrected = match correction {
///         VignettingCorrection::VignetteControl(step) => step != VignetteControl::Off,
///         VignettingCorrection::ShadingCompensation(compensation) => {
///             compensation != LensCompensation::Off
///         }
///         _ => false,
///     };
///     assert!(corrected);
/// }
/// assert_eq!(nikon.setting_name(), "Vignette control");
/// assert_eq!(nikon.name(), "Normal");
/// assert_eq!(sony.setting_name(), "Shading Comp.");
/// assert_eq!(sony.name(), "Auto");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VignettingCorrection {
    /// Nikon's vignette control.
    VignetteControl(VignetteControl),
    /// Sony's shading compensation.
    ShadingCompensation(LensCompensation),
}

impl VignettingCorrection {
    /// The maker's word for the setting, for a viewer's label: "Vignette
    /// control", or "Shading Comp.", as the ILCE-7M2's manual writes it.
    pub fn setting_name(&self) -> &'static str {
        match self {
            VignettingCorrection::VignetteControl(_) => "Vignette control",
            VignettingCorrection::ShadingCompensation(_) => "Shading Comp.",
        }
    }

    /// The step's name, whichever maker's setting it is, such as
    /// "Normal": the `name` of the variant's own type,
    /// [`VignetteControl::name`] or [`LensCompensation::name`].
    pub fn name(&self) -> &'static str {
        match self {
            VignettingCorrection::VignetteControl(step) => step.name(),
            VignettingCorrection::ShadingCompensation(compensation) => compensation.name(),
        }
    }
}

impl From<VignetteControl> for VignettingCorrection {
    /// The vignette control's step as a vignetting correction, its
    /// [`VignetteControl`](VignettingCorrection::VignetteControl) variant.
    fn from(step: VignetteControl) -> Self {
        VignettingCorrection::VignetteControl(step)
    }
}

/// Nikon's vignette control: how strongly the camera brightened the
/// picture's edges, where the lens darkens them, or that it was off.
///
/// The steps are those of the D600's menu: high, normal, low and off. A
/// file holds the camera's choice for the lens mounted.
///
/// `VignetteControl` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. The steps are listed from the weakest to the strongest,
/// and `VignetteControl` orders as they are listed. A new step is added
/// where the ladder puts it, between the existing ones if need be, so two
/// steps keep the order once observed between them. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off", "Low",
/// "Normal" and "High".
///
/// # Examples
///
/// ```
/// use raw_files::VignetteControl;
///
/// assert_eq!(VignetteControl::Normal.name(), "Normal");
/// assert_eq!(VignetteControl::High.to_string(), "High");
/// assert!(VignetteControl::Low < VignetteControl::High);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum VignetteControl {
    /// Vignette control off.
    Off,
    /// The low step.
    Low,
    /// The normal step.
    Normal,
    /// The high step.
    High,
}

impl VignetteControl {
    /// The step's name, for an information panel, such as "Normal"; the
    /// type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            VignetteControl::Off => "Off",
            VignetteControl::Low => "Low",
            VignetteControl::Normal => "Normal",
            VignetteControl::High => "High",
        }
    }
}

impl fmt::Display for VignetteControl {
    /// Writes [`name`](VignetteControl::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// How the camera corrected the lens's distortion, the bending of
/// straight lines toward or away from the picture's center, under its
/// maker's own name: the variant says which maker's setting it is, and
/// holds that setting's own type.
///
/// Each maker names the setting and its choices in its own way, so each
/// keeps its own type:
///
/// - [`AutoDistortionControl`](Self::AutoDistortionControl), Nikon's
///   auto distortion control;
/// - [`DistortionCompensation`](Self::DistortionCompensation), Sony's
///   distortion compensation, one of its three [`LensCompensation`]s.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`name`](Self::name) the choice's
/// name, whichever maker's it is.
///
/// `DistortionCorrection` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm: another maker's setting is added as a variant. It is
/// `Copy`, and has no `Default`: a setting is always one maker's. It has
/// no `Display` either, as
/// [`DynamicRangeOptimization`](crate::DynamicRangeOptimization) has none: a
/// viewer writes the setting's name and the choice's together. Each maker's
/// type converts into it with `From`.
///
/// # Examples
///
/// Each maker's setting, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{AutoDistortionControl, DistortionCorrection, LensCompensation};
///
/// let nikon = DistortionCorrection::from(AutoDistortionControl::On);
/// let sony = DistortionCorrection::from(LensCompensation::Off);
///
/// for correction in [nikon, sony] {
///     println!("{}: {}", correction.setting_name(), correction.name());
///     let corrected = match correction {
///         DistortionCorrection::AutoDistortionControl(control) => {
///             control != AutoDistortionControl::Off
///         }
///         DistortionCorrection::DistortionCompensation(compensation) => {
///             compensation != LensCompensation::Off
///         }
///         _ => false,
///     };
///     println!("corrected: {corrected}");
/// }
/// assert_eq!(nikon.setting_name(), "Auto distortion control");
/// assert_eq!(nikon.name(), "On");
/// assert_eq!(sony.setting_name(), "Distortion Comp.");
/// assert_eq!(sony.name(), "Off");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DistortionCorrection {
    /// Nikon's auto distortion control.
    AutoDistortionControl(AutoDistortionControl),
    /// Sony's distortion compensation.
    DistortionCompensation(LensCompensation),
}

impl DistortionCorrection {
    /// The maker's word for the setting, for a viewer's label: "Auto
    /// distortion control", or "Distortion Comp.", as the ILCE-7M2's
    /// manual writes it.
    pub fn setting_name(&self) -> &'static str {
        match self {
            DistortionCorrection::AutoDistortionControl(_) => "Auto distortion control",
            DistortionCorrection::DistortionCompensation(_) => "Distortion Comp.",
        }
    }

    /// The choice's name, whichever maker's setting it is, such as "On":
    /// the `name` of the variant's own type,
    /// [`AutoDistortionControl::name`] or [`LensCompensation::name`].
    pub fn name(&self) -> &'static str {
        match self {
            DistortionCorrection::AutoDistortionControl(control) => control.name(),
            DistortionCorrection::DistortionCompensation(compensation) => compensation.name(),
        }
    }
}

impl From<AutoDistortionControl> for DistortionCorrection {
    /// The auto distortion control as a distortion correction, its
    /// [`AutoDistortionControl`](DistortionCorrection::AutoDistortionControl)
    /// variant.
    fn from(control: AutoDistortionControl) -> Self {
        DistortionCorrection::AutoDistortionControl(control)
    }
}

/// Nikon's auto distortion control: whether the camera corrected the
/// lens's barrel and pin-cushion distortion, and for which conditions.
///
/// The D600's manual offers on and off. ExifTool's documentation also
/// gives on for underwater, which no Nikon manual read for raw-files
/// names; its variant rests on the documentation's words.
///
/// `AutoDistortionControl` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off", "On" and
/// "On (underwater)".
///
/// # Examples
///
/// ```
/// use raw_files::AutoDistortionControl;
///
/// assert_eq!(AutoDistortionControl::On.name(), "On");
/// assert_eq!(AutoDistortionControl::OnUnderwater.to_string(), "On (underwater)");
/// assert!(AutoDistortionControl::Off < AutoDistortionControl::On);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AutoDistortionControl {
    /// Auto distortion control off.
    Off,
    /// Auto distortion control on.
    On,
    /// The documentation's on for underwater: on, corrected for a picture
    /// taken under water.
    OnUnderwater,
}

impl AutoDistortionControl {
    /// The choice's name, for an information panel, such as "On"; the
    /// type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            AutoDistortionControl::Off => "Off",
            AutoDistortionControl::On => "On",
            AutoDistortionControl::OnUnderwater => "On (underwater)",
        }
    }
}

impl fmt::Display for AutoDistortionControl {
    /// Writes [`name`](AutoDistortionControl::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl From<LensCompensation> for VignettingCorrection {
    /// Sony's lens compensation as a vignetting correction, its
    /// [`ShadingCompensation`](VignettingCorrection::ShadingCompensation)
    /// variant: of Sony's three, the shading compensation alone corrects
    /// the vignetting.
    fn from(compensation: LensCompensation) -> Self {
        VignettingCorrection::ShadingCompensation(compensation)
    }
}

impl From<LensCompensation> for DistortionCorrection {
    /// Sony's lens compensation as a distortion correction, its
    /// [`DistortionCompensation`](DistortionCorrection::DistortionCompensation)
    /// variant: of Sony's three, the distortion compensation alone
    /// corrects the distortion.
    fn from(compensation: LensCompensation) -> Self {
        DistortionCorrection::DistortionCompensation(compensation)
    }
}

/// One of Sony's three lens compensations, which its menu groups as Lens
/// Comp.: whether the camera corrected the lens's shading, its chromatic
/// aberration or its distortion for the lens mounted, or that it was off.
///
/// The shading compensation is a [`VignettingCorrection`], and the
/// distortion compensation a [`DistortionCorrection`]: Nikon has a
/// setting for each of those. The chromatic aberration compensation,
/// which Nikon records in no plain tag, is
/// [`CameraSettings::chromatic_aberration_compensation`](crate::CameraSettings::chromatic_aberration_compensation).
///
/// `LensCompensation` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off" and
/// "Auto".
///
/// # Examples
///
/// ```
/// use raw_files::LensCompensation;
///
/// assert_eq!(LensCompensation::Auto.name(), "Auto");
/// assert_eq!(LensCompensation::Off.to_string(), "Off");
/// assert!(LensCompensation::Off < LensCompensation::Auto);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LensCompensation {
    /// The compensation off.
    Off,
    /// The camera compensated as the lens mounted needs.
    Auto,
}

impl LensCompensation {
    /// The choice's name, for an information panel, such as "Auto"; the
    /// type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            LensCompensation::Off => "Off",
            LensCompensation::Auto => "Auto",
        }
    }
}

impl fmt::Display for LensCompensation {
    /// Writes [`name`](LensCompensation::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Nikon's diffraction compensation: whether the camera reduced the
/// softening that diffraction brings at small apertures.
/// [`CameraSettings::diffraction_compensation`](crate::CameraSettings::diffraction_compensation)
/// gives it.
///
/// The menu setting has the same value in the photo shooting menu and the
/// video recording menu, as the Z 9's Reference Guide says.
///
/// `DiffractionCompensation` is `#[non_exhaustive]`, so match on it with
/// a wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off" and "On".
///
/// # Examples
///
/// ```
/// use raw_files::DiffractionCompensation;
///
/// assert_eq!(DiffractionCompensation::On.name(), "On");
/// assert_eq!(DiffractionCompensation::Off.to_string(), "Off");
/// assert!(DiffractionCompensation::Off < DiffractionCompensation::On);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DiffractionCompensation {
    /// The compensation off.
    Off,
    /// The camera compensated for diffraction.
    On,
}

impl DiffractionCompensation {
    /// The setting's name, for an information panel: "Off" or "On".
    pub fn name(self) -> &'static str {
        match self {
            DiffractionCompensation::Off => "Off",
            DiffractionCompensation::On => "On",
        }
    }
}

impl fmt::Display for DiffractionCompensation {
    /// Writes [`name`](DiffractionCompensation::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{assert_names, assert_ordered};

    #[test]
    fn a_vignetting_correction_gives_its_makers_word_and_its_step() {
        for step in all_vignette_controls() {
            let correction = VignettingCorrection::from(step);
            assert_eq!(correction, VignettingCorrection::VignetteControl(step));
            assert_eq!(correction.setting_name(), "Vignette control");
            assert_eq!(correction.name(), step.name());
        }
        for compensation in all_lens_compensations() {
            let correction = VignettingCorrection::from(compensation);
            assert_eq!(
                correction,
                VignettingCorrection::ShadingCompensation(compensation)
            );
            assert_eq!(correction.setting_name(), "Shading Comp.");
            assert_eq!(correction.name(), compensation.name());
        }
    }

    #[test]
    fn a_distortion_correction_gives_its_makers_word_and_its_choice() {
        for control in all_auto_distortion_controls() {
            let correction = DistortionCorrection::from(control);
            assert_eq!(
                correction,
                DistortionCorrection::AutoDistortionControl(control)
            );
            assert_eq!(correction.setting_name(), "Auto distortion control");
            assert_eq!(correction.name(), control.name());
        }
        for compensation in all_lens_compensations() {
            let correction = DistortionCorrection::from(compensation);
            assert_eq!(
                correction,
                DistortionCorrection::DistortionCompensation(compensation)
            );
            assert_eq!(correction.setting_name(), "Distortion Comp.");
            assert_eq!(correction.name(), compensation.name());
        }
    }

    // Every variant of each enum, in the order of its declaration. Each
    // `match` has no wildcard arm, so a variant added later does not
    // compile until it is listed here too, and the test below then fails
    // until its name is listed there.

    fn all_vignette_controls() -> [VignetteControl; 4] {
        use VignetteControl::*;
        let all = [Off, Low, Normal, High];
        for step in all {
            match step {
                Off | Low | Normal | High => {}
            }
        }
        all
    }

    fn all_auto_distortion_controls() -> [AutoDistortionControl; 3] {
        use AutoDistortionControl::*;
        let all = [Off, On, OnUnderwater];
        for control in all {
            match control {
                Off | On | OnUnderwater => {}
            }
        }
        all
    }

    fn all_diffraction_compensations() -> [DiffractionCompensation; 2] {
        use DiffractionCompensation::*;
        let all = [Off, On];
        for setting in all {
            match setting {
                Off | On => {}
            }
        }
        all
    }

    fn all_lens_compensations() -> [LensCompensation; 2] {
        use LensCompensation::*;
        let all = [Off, Auto];
        for compensation in all {
            match compensation {
                Off | Auto => {}
            }
        }
        all
    }

    #[test]
    fn every_name_is_the_one_documented_and_display_writes_it() {
        // The names are stable once released: a program may show or store
        // them, so a changed one fails here.
        assert_names(
            &all_vignette_controls(),
            VignetteControl::name,
            &["Off", "Low", "Normal", "High"],
        );
        assert_names(
            &all_auto_distortion_controls(),
            AutoDistortionControl::name,
            &["Off", "On", "On (underwater)"],
        );
        assert_names(
            &all_lens_compensations(),
            LensCompensation::name,
            &["Off", "Auto"],
        );
        assert_names(
            &all_diffraction_compensations(),
            DiffractionCompensation::name,
            &["Off", "On"],
        );
    }

    #[test]
    fn every_enum_orders_as_its_variants_are_listed() {
        // A program may key a sorted map by these enums, and the order is
        // a promise: a variant moved, or added before the others, fails.
        assert_ordered(&all_vignette_controls());
        assert_ordered(&all_auto_distortion_controls());
        assert_ordered(&all_lens_compensations());
        assert_ordered(&all_diffraction_compensations());
    }
}
