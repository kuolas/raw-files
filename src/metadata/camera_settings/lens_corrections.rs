// SPDX-License-Identifier: GPL-3.0-or-later

//! The corrections the camera made for its lens: [`VignettingCorrection`]
//! and [`DistortionCorrection`], which hold Nikon's [`VignetteControl`] and
//! [`AutoDistortionControl`] or Sony's [`LensCompensation`], and
//! [`ChromaticAberrationCorrection`], which holds Sony's alone.
//! [`CameraSettings`](crate::CameraSettings) gives each for a file through a
//! getter of its own, such as
//! [`vignetting_correction`](crate::CameraSettings::vignetting_correction).

use std::fmt;

/// How the camera corrected the drop in brightness toward the picture's
/// edges, its vignetting: the variant names the maker, and holds that
/// maker's own type.
///
/// Each maker names the setting and its steps in its own way, so each
/// keeps its own type:
///
/// - [`Nikon`](Self::Nikon) holds a [`VignetteControl`], Nikon's vignette
///   control;
/// - [`Sony`](Self::Sony) holds Sony's shading compensation, one of its
///   three [`LensCompensation`]s.
///
/// It is the maker's menu setting, read from its MakerNote, and not Exif
/// 3.1's ShadingCorrection
/// ([`SHADING_CORRECTION`](crate::tags::exif::SHADING_CORRECTION)),
/// which says whether the camera applied a correction.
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
/// viewer writes the setting's name and the step's together. Nor has it
/// `Ord`: its variants are different makers' settings, and no order between
/// them means anything. Each maker's type converts into it with `From`.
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
///         VignettingCorrection::Nikon(step) => step != VignetteControl::Off,
///         VignettingCorrection::Sony(compensation) => {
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
    Nikon(VignetteControl),
    /// Sony's shading compensation.
    Sony(LensCompensation),
}

impl VignettingCorrection {
    /// The maker's word for the setting, for a viewer's label: "Vignette
    /// control", or "Shading Comp.", as the ILCE-7M2's manual writes it.
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            VignettingCorrection::Nikon(_) => "Vignette control",
            VignettingCorrection::Sony(_) => "Shading Comp.",
        }
    }

    /// The step's name, whichever maker's setting it is, such as
    /// "Normal": the `name` of the variant's own type,
    /// [`VignetteControl::name`] or [`LensCompensation::name`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            VignettingCorrection::Nikon(step) => step.name(),
            VignettingCorrection::Sony(compensation) => compensation.name(),
        }
    }
}

impl From<VignetteControl> for VignettingCorrection {
    /// The vignette control's step as a vignetting correction, its
    /// [`Nikon`](VignettingCorrection::Nikon) variant.
    fn from(step: VignetteControl) -> Self {
        VignettingCorrection::Nikon(step)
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
    #[must_use]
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
/// straight lines toward or away from the picture's center: the variant
/// names the maker, and holds that maker's own type.
///
/// Each maker names the setting and its choices in its own way, so each
/// keeps its own type:
///
/// - [`Nikon`](Self::Nikon) holds an [`AutoDistortionControl`], Nikon's
///   auto distortion control;
/// - [`Sony`](Self::Sony) holds Sony's distortion compensation, one of its
///   three [`LensCompensation`]s.
///
/// It is the maker's menu setting, read from its MakerNote, and not Exif
/// 3.1's DistortionCorrection
/// ([`DISTORTION_CORRECTION`](crate::tags::exif::DISTORTION_CORRECTION)),
/// which says whether the camera applied a correction.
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
/// viewer writes the setting's name and the choice's together. Nor has it
/// `Ord`: its variants are different makers' settings, and no order between
/// them means anything. Each maker's type converts into it with `From`.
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
///         DistortionCorrection::Nikon(control) => {
///             control != AutoDistortionControl::Off
///         }
///         DistortionCorrection::Sony(compensation) => {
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
    Nikon(AutoDistortionControl),
    /// Sony's distortion compensation.
    Sony(LensCompensation),
}

impl DistortionCorrection {
    /// The maker's word for the setting, for a viewer's label: "Auto
    /// distortion control", or "Distortion Comp.", as the ILCE-7M2's
    /// manual writes it.
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            DistortionCorrection::Nikon(_) => "Auto distortion control",
            DistortionCorrection::Sony(_) => "Distortion Comp.",
        }
    }

    /// The choice's name, whichever maker's setting it is, such as "On":
    /// the `name` of the variant's own type,
    /// [`AutoDistortionControl::name`] or [`LensCompensation::name`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            DistortionCorrection::Nikon(control) => control.name(),
            DistortionCorrection::Sony(compensation) => compensation.name(),
        }
    }
}

impl From<AutoDistortionControl> for DistortionCorrection {
    /// The auto distortion control as a distortion correction, its
    /// [`Nikon`](DistortionCorrection::Nikon) variant.
    fn from(control: AutoDistortionControl) -> Self {
        DistortionCorrection::Nikon(control)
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
    #[must_use]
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

/// How the camera corrected the lens's chromatic aberration, the color
/// fringes toward the picture's corners: the variant names the maker, and
/// holds that maker's own type.
///
/// - [`Sony`](Self::Sony) holds Sony's chromatic aberration compensation,
///   one of its three [`LensCompensation`]s.
///
/// Nikon records no such setting in a plain tag, so it has no variant.
///
/// It is the maker's menu setting, read from its MakerNote, and not Exif
/// 3.1's ChromaticAberrationCorrection
/// ([`CHROMATIC_ABERRATION_CORRECTION`](crate::tags::exif::CHROMATIC_ABERRATION_CORRECTION)),
/// which says whether the camera applied a correction.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`name`](Self::name) the choice's
/// name.
///
/// `ChromaticAberrationCorrection` is `#[non_exhaustive]`, so match on it
/// with a wildcard arm: another maker's setting is added as a variant. It
/// is `Copy`, and has no `Default`, no `Display` and no `Ord`, as
/// [`DistortionCorrection`] has none: a setting is always one maker's, a
/// viewer writes its name and the choice's together, and no order between
/// two makers' settings means anything. Sony's type converts into it with
/// `From`.
///
/// # Examples
///
/// ```
/// use raw_files::{ChromaticAberrationCorrection, LensCompensation};
///
/// let sony = ChromaticAberrationCorrection::from(LensCompensation::Auto);
/// assert_eq!(sony, ChromaticAberrationCorrection::Sony(LensCompensation::Auto));
/// assert_eq!(sony.setting_name(), "Chro. Aber. Comp.");
/// assert_eq!(sony.name(), "Auto");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChromaticAberrationCorrection {
    /// Sony's chromatic aberration compensation.
    Sony(LensCompensation),
}

impl ChromaticAberrationCorrection {
    /// The maker's word for the setting, for a viewer's label: "Chro. Aber.
    /// Comp.", as the ILCE-7M2's manual writes it.
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            ChromaticAberrationCorrection::Sony(_) => "Chro. Aber. Comp.",
        }
    }

    /// The choice's name, such as "Auto": the `name` of the variant's own
    /// type, [`LensCompensation::name`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            ChromaticAberrationCorrection::Sony(compensation) => compensation.name(),
        }
    }
}

impl From<LensCompensation> for VignettingCorrection {
    /// Sony's lens compensation as a vignetting correction, its
    /// [`Sony`](VignettingCorrection::Sony) variant: of Sony's three, the
    /// shading compensation alone corrects the vignetting.
    fn from(compensation: LensCompensation) -> Self {
        VignettingCorrection::Sony(compensation)
    }
}

impl From<LensCompensation> for DistortionCorrection {
    /// Sony's lens compensation as a distortion correction, its
    /// [`Sony`](DistortionCorrection::Sony) variant: of Sony's three, the
    /// distortion compensation alone corrects the distortion.
    fn from(compensation: LensCompensation) -> Self {
        DistortionCorrection::Sony(compensation)
    }
}

impl From<LensCompensation> for ChromaticAberrationCorrection {
    /// Sony's lens compensation as a chromatic aberration correction, its
    /// [`Sony`](ChromaticAberrationCorrection::Sony) variant: of Sony's
    /// three, the chromatic aberration compensation alone corrects the
    /// color fringes.
    fn from(compensation: LensCompensation) -> Self {
        ChromaticAberrationCorrection::Sony(compensation)
    }
}

/// One of Sony's three lens compensations, which its menu groups as Lens
/// Comp.: whether the camera corrected the lens's shading, its chromatic
/// aberration or its distortion for the lens mounted, or that it was off.
///
/// Each is the `Sony` variant of a value of its own:
///
/// - the shading compensation of a [`VignettingCorrection`];
/// - the chromatic aberration compensation of a
///   [`ChromaticAberrationCorrection`];
/// - the distortion compensation of a [`DistortionCorrection`].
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
    #[must_use]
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

#[cfg(test)]
mod tests;
