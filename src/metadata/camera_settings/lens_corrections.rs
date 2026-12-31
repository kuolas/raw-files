// SPDX-License-Identifier: GPL-3.0-or-later

//! The corrections the camera made for its lens: [`VignettingCorrection`]
//! and [`DistortionCorrection`], which hold Nikon's [`VignetteControl`] and
//! [`AutoDistortionControl`], Sony's [`LensCompensation`] or Canon's
//! [`LensAberrationCorrection`], and [`ChromaticAberrationCorrection`],
//! which holds Sony's or Canon's. Canon's [`DigitalLensOptimizer`] is a
//! setting of its own beside them.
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
///   three [`LensCompensation`]s;
/// - [`Canon`](Self::Canon) holds Canon's peripheral illumination
///   correction, a [`LensAberrationCorrection`].
///
/// Nikon's and Sony's are the maker's menu setting. Canon's says whether the
/// camera corrected the picture. All are read from the MakerNote, and none
/// from Exif 3.1's ShadingCorrection
/// ([`SHADING_CORRECTION`](crate::tags::exif::SHADING_CORRECTION)).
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
/// use raw_files::{
///     LensAberrationCorrection, LensCompensation, VignetteControl, VignettingCorrection,
/// };
///
/// let nikon = VignettingCorrection::from(VignetteControl::Normal);
/// let sony = VignettingCorrection::from(LensCompensation::Auto);
/// let canon = VignettingCorrection::from(LensAberrationCorrection::On);
///
/// for correction in [nikon, sony, canon] {
///     println!("{}: {}", correction.setting_name(), correction.name());
///     assert!(correction.is_on());
///     if let VignettingCorrection::Nikon(VignetteControl::High) = correction {
///         println!("the strongest that Nikon's menu has");
///     }
/// }
/// assert_eq!(nikon.setting_name(), "Vignette control");
/// assert_eq!(nikon.name(), "Normal");
/// assert_eq!(sony.setting_name(), "Shading Comp.");
/// assert_eq!(sony.name(), "Auto");
/// assert_eq!(canon.setting_name(), "Peripheral illumination correction");
/// assert_eq!(canon.name(), "On");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VignettingCorrection {
    /// Nikon's vignette control.
    Nikon(VignetteControl),
    /// Sony's shading compensation.
    Sony(LensCompensation),
    /// Canon's peripheral illumination correction.
    Canon(LensAberrationCorrection),
}

impl VignettingCorrection {
    /// The maker's word for the setting, for a viewer's label: "Vignette
    /// control", "Shading Comp.", as the ILCE-7M2's manual writes it, or
    /// "Peripheral illumination correction".
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            VignettingCorrection::Nikon(_) => "Vignette control",
            VignettingCorrection::Sony(_) => "Shading Comp.",
            VignettingCorrection::Canon(_) => "Peripheral illumination correction",
        }
    }

    /// The step's name, whichever maker's setting it is, such as
    /// "Normal": the `name` of the variant's own type,
    /// [`VignetteControl::name`], [`LensCompensation::name`] or
    /// [`LensAberrationCorrection::name`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            VignettingCorrection::Nikon(step) => step.name(),
            VignettingCorrection::Sony(compensation) => compensation.name(),
            VignettingCorrection::Canon(correction) => correction.name(),
        }
    }

    /// Whether the correction was on, whichever maker's it is: `false` for
    /// the maker's off, and `true` for any other value.
    ///
    /// For Nikon and Sony that is how the camera was set. For Canon it is
    /// whether the camera corrected the picture. A Canon camera that was set
    /// to correct, and had no data for the lens mounted, gives `false`.
    #[must_use]
    pub fn is_on(&self) -> bool {
        match self {
            VignettingCorrection::Nikon(step) => *step != VignetteControl::Off,
            VignettingCorrection::Sony(compensation) => *compensation != LensCompensation::Off,
            VignettingCorrection::Canon(correction) => *correction != LensAberrationCorrection::Off,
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
///   three [`LensCompensation`]s;
/// - [`Canon`](Self::Canon) holds Canon's distortion correction, a
///   [`LensAberrationCorrection`].
///
/// Nikon's and Sony's are the maker's menu setting. Canon's says whether the
/// camera corrected the picture. All are read from the MakerNote, and none
/// from Exif 3.1's DistortionCorrection
/// ([`DISTORTION_CORRECTION`](crate::tags::exif::DISTORTION_CORRECTION)).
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
/// use raw_files::{
///     AutoDistortionControl, DistortionCorrection, LensAberrationCorrection, LensCompensation,
/// };
///
/// let nikon = DistortionCorrection::from(AutoDistortionControl::OnUnderwater);
/// let sony = DistortionCorrection::from(LensCompensation::Off);
/// let canon = DistortionCorrection::from(LensAberrationCorrection::On);
///
/// for correction in [nikon, sony, canon] {
///     println!("{}: {}", correction.setting_name(), correction.name());
///     if let DistortionCorrection::Nikon(AutoDistortionControl::OnUnderwater) = correction {
///         println!("taken under water");
///     }
/// }
/// assert_eq!(nikon.setting_name(), "Auto distortion control");
/// assert_eq!(nikon.name(), "On (underwater)");
/// assert_eq!(sony.setting_name(), "Distortion Comp.");
/// assert_eq!(sony.name(), "Off");
/// assert_eq!(canon.setting_name(), "Distortion correction");
/// assert_eq!(canon.name(), "On");
/// assert!(nikon.is_on() && !sony.is_on() && canon.is_on());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DistortionCorrection {
    /// Nikon's auto distortion control.
    Nikon(AutoDistortionControl),
    /// Sony's distortion compensation.
    Sony(LensCompensation),
    /// Canon's distortion correction.
    Canon(LensAberrationCorrection),
}

impl DistortionCorrection {
    /// The maker's word for the setting, for a viewer's label: "Auto
    /// distortion control", "Distortion Comp.", as the ILCE-7M2's manual
    /// writes it, or "Distortion correction".
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            DistortionCorrection::Nikon(_) => "Auto distortion control",
            DistortionCorrection::Sony(_) => "Distortion Comp.",
            DistortionCorrection::Canon(_) => "Distortion correction",
        }
    }

    /// The choice's name, whichever maker's setting it is, such as "On":
    /// the `name` of the variant's own type,
    /// [`AutoDistortionControl::name`], [`LensCompensation::name`] or
    /// [`LensAberrationCorrection::name`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            DistortionCorrection::Nikon(control) => control.name(),
            DistortionCorrection::Sony(compensation) => compensation.name(),
            DistortionCorrection::Canon(correction) => correction.name(),
        }
    }

    /// Whether the correction was on, whichever maker's it is: `false` for
    /// the maker's off, and `true` for any other value. What that says of each
    /// maker's file is as for [`VignettingCorrection::is_on`].
    #[must_use]
    pub fn is_on(&self) -> bool {
        match self {
            DistortionCorrection::Nikon(control) => *control != AutoDistortionControl::Off,
            DistortionCorrection::Sony(compensation) => *compensation != LensCompensation::Off,
            DistortionCorrection::Canon(correction) => *correction != LensAberrationCorrection::Off,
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
///   one of its three [`LensCompensation`]s;
/// - [`Canon`](Self::Canon) holds Canon's chromatic aberration correction, a
///   [`LensAberrationCorrection`].
///
/// Nikon records no such setting in a plain tag, so it has no variant.
///
/// Sony's is the menu setting. Canon's says whether the camera corrected the
/// picture. Both are read from the MakerNote, and none from Exif 3.1's
/// ChromaticAberrationCorrection
/// ([`CHROMATIC_ABERRATION_CORRECTION`](crate::tags::exif::CHROMATIC_ABERRATION_CORRECTION)).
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
/// two makers' settings means anything. Each maker's type converts into it
/// with `From`.
///
/// # Examples
///
/// ```
/// use raw_files::{ChromaticAberrationCorrection, LensAberrationCorrection, LensCompensation};
///
/// let sony = ChromaticAberrationCorrection::from(LensCompensation::Auto);
/// assert_eq!(sony, ChromaticAberrationCorrection::Sony(LensCompensation::Auto));
/// assert_eq!(sony.setting_name(), "Chro. Aber. Comp.");
/// assert_eq!(sony.name(), "Auto");
///
/// let canon = ChromaticAberrationCorrection::from(LensAberrationCorrection::Off);
/// assert_eq!(canon.setting_name(), "Chromatic aberration correction");
/// assert_eq!(canon.name(), "Off");
/// assert!(sony.is_on() && !canon.is_on());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChromaticAberrationCorrection {
    /// Sony's chromatic aberration compensation.
    Sony(LensCompensation),
    /// Canon's chromatic aberration correction.
    Canon(LensAberrationCorrection),
}

impl ChromaticAberrationCorrection {
    /// The maker's word for the setting, for a viewer's label: "Chro. Aber.
    /// Comp.", as the ILCE-7M2's manual writes it, or "Chromatic aberration
    /// correction".
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            ChromaticAberrationCorrection::Sony(_) => "Chro. Aber. Comp.",
            ChromaticAberrationCorrection::Canon(_) => "Chromatic aberration correction",
        }
    }

    /// The choice's name, such as "Auto": the `name` of the variant's own
    /// type, [`LensCompensation::name`] or
    /// [`LensAberrationCorrection::name`].
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            ChromaticAberrationCorrection::Sony(compensation) => compensation.name(),
            ChromaticAberrationCorrection::Canon(correction) => correction.name(),
        }
    }

    /// Whether the correction was on, whichever maker's it is: `false` for
    /// the maker's off, and `true` for any other value. What that says of each
    /// maker's file is as for [`VignettingCorrection::is_on`].
    #[must_use]
    pub fn is_on(&self) -> bool {
        match self {
            ChromaticAberrationCorrection::Sony(compensation) => {
                *compensation != LensCompensation::Off
            }
            ChromaticAberrationCorrection::Canon(correction) => {
                *correction != LensAberrationCorrection::Off
            }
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

impl From<LensAberrationCorrection> for VignettingCorrection {
    /// Canon's lens aberration correction as a vignetting correction, its
    /// [`Canon`](VignettingCorrection::Canon) variant.
    fn from(correction: LensAberrationCorrection) -> Self {
        VignettingCorrection::Canon(correction)
    }
}

impl From<LensAberrationCorrection> for DistortionCorrection {
    /// Canon's lens aberration correction as a distortion correction, its
    /// [`Canon`](DistortionCorrection::Canon) variant.
    fn from(correction: LensAberrationCorrection) -> Self {
        DistortionCorrection::Canon(correction)
    }
}

impl From<LensAberrationCorrection> for ChromaticAberrationCorrection {
    /// Canon's lens aberration correction as a chromatic aberration
    /// correction, its [`Canon`](ChromaticAberrationCorrection::Canon)
    /// variant.
    fn from(correction: LensAberrationCorrection) -> Self {
        ChromaticAberrationCorrection::Canon(correction)
    }
}

/// One of Canon's corrections that its menu groups as Lens aberration
/// correction: whether the camera corrected the lens's peripheral
/// illumination, its distortion or its chromatic aberration.
///
/// Each is the `Canon` variant of a value of its own:
///
/// - the peripheral illumination correction of a [`VignettingCorrection`];
/// - the distortion correction of a [`DistortionCorrection`];
/// - the chromatic aberration correction of a
///   [`ChromaticAberrationCorrection`].
///
/// As far as the files show, it is what the camera did, and not only how it
/// was set: a second record, which seems to hold the settings, has a
/// correction on in some files where this one is off. So a camera that was
/// set to correct, and had no data for the lens mounted, gives
/// [`Off`](Self::Off). So the names are not Disable and Enable, the menus'
/// words for the setting.
///
/// `LensAberrationCorrection` is `#[non_exhaustive]`, so match on it with
/// a wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off" and "On".
///
/// # Examples
///
/// ```
/// use raw_files::LensAberrationCorrection;
///
/// assert_eq!(LensAberrationCorrection::Off.name(), "Off");
/// assert_eq!(LensAberrationCorrection::On.to_string(), "On");
/// assert!(LensAberrationCorrection::Off < LensAberrationCorrection::On);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LensAberrationCorrection {
    /// The picture was not corrected.
    Off,
    /// The picture was corrected.
    On,
}

impl LensAberrationCorrection {
    /// The choice's name, for an information panel, such as "On"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LensAberrationCorrection::Off => "Off",
            LensAberrationCorrection::On => "On",
        }
    }
}

impl fmt::Display for LensAberrationCorrection {
    /// Writes [`name`](LensAberrationCorrection::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Canon's Digital Lens Optimizer: how strongly the camera was set to
/// correct the lens's aberrations, its diffraction and the softening of
/// the low-pass filter, or that it was off.
///
/// Under it the camera corrects the chromatic aberration too, whatever
/// that setting of its own says. The names are those of Canon's menus.
///
/// `DigitalLensOptimizer` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. The steps are listed from the weakest to the strongest,
/// and `DigitalLensOptimizer` orders as they are listed. A new step is
/// added where the ladder puts it, between the existing ones if need be,
/// so two steps keep the order once observed between them. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Disable",
/// "Standard" and "High".
///
/// # Examples
///
/// ```
/// use raw_files::DigitalLensOptimizer;
///
/// assert_eq!(DigitalLensOptimizer::Off.name(), "Disable");
/// assert_eq!(DigitalLensOptimizer::High.to_string(), "High");
/// assert!(DigitalLensOptimizer::Off < DigitalLensOptimizer::High);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DigitalLensOptimizer {
    /// The optimizer off, Disable in the menu.
    Off,
    /// The standard step.
    Standard,
    /// The high step, which some later bodies offer. The camera needs
    /// longer for it.
    High,
}

impl DigitalLensOptimizer {
    /// The step's name, for an information panel, such as "Standard"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            DigitalLensOptimizer::Off => "Disable",
            DigitalLensOptimizer::Standard => "Standard",
            DigitalLensOptimizer::High => "High",
        }
    }
}

impl fmt::Display for DigitalLensOptimizer {
    /// Writes [`name`](DigitalLensOptimizer::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
