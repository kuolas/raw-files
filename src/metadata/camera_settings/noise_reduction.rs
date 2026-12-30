// SPDX-License-Identifier: GPL-3.0-or-later

//! The noise reductions: [`HighIsoNoiseReduction`], which smooths the noise
//! of pictures taken at high sensitivities, and
//! [`LongExposureNoiseReduction`], which subtracts the noise of a long
//! exposure.
//!
//! [`CameraSettings::high_iso_noise_reduction`](crate::CameraSettings::high_iso_noise_reduction)
//! and
//! [`CameraSettings::long_exposure_noise_reduction`](crate::CameraSettings::long_exposure_noise_reduction)
//! give them for a file. Sony's multi-frame noise reduction is on or off, a
//! value that `CameraSettings` holds itself.

use std::fmt;

/// How strongly the camera reduced the noise of pictures taken at high
/// sensitivities, in its maker's steps. One list holds them for all three
/// makers, as their menus name the setting nearly alike: High ISO NR, and
/// Canon's High ISO speed NR:
///
/// - Nikon's steps: [`Off`](Self::Off), [`Minimal`](Self::Minimal),
///   [`Low`](Self::Low), [`MediumLow`](Self::MediumLow),
///   [`Normal`](Self::Normal), [`MediumHigh`](Self::MediumHigh) and
///   [`High`](Self::High);
/// - Sony's steps: [`Off`](Self::Off), [`Low`](Self::Low),
///   [`Normal`](Self::Normal), [`High`](Self::High) and
///   [`Auto`](Self::Auto);
/// - Canon's steps: [`Off`](Self::Off), [`Low`](Self::Low),
///   [`Standard`](Self::Standard) and [`High`](Self::High).
///
/// The D600's manual offers high, normal, low and off, and says that under
/// off the camera still reduces noise at high sensitivities, by less than
/// under low. Sony's SLT-A99 manual offers normal, low and off. Nikon's
/// minimal step follows off as the documentation numbers Nikon's codes, 0
/// and 1; which of the two reduces more is not known. Canon's menu calls
/// off Disable. Its Multi Shot Noise Reduction has no variant: no
/// documented code stands for it.
///
/// A maker's code is named where it is in a list that its published
/// documentation gives and that the measured files agree with, as the
/// [decision to read the metadata from the standard tags](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr011-metadata-from-standard-tags.md)
/// says; any other code gives `None`.
///
/// `HighIsoNoiseReduction` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. The steps are listed from the weakest to the strongest,
/// as the documentation numbers each maker's codes, then auto, so that
/// each maker's ladder runs in that order, and
/// `HighIsoNoiseReduction` orders as they are listed. A new step is added
/// where its maker's ladder puts it, between the existing ones if need
/// be, so two steps keep the order once observed between them. Across
/// makers the order is only the list's: Nikon's
/// [`Normal`](Self::Normal) and Sony's are one variant, but not the same
/// strength, and Canon's [`Standard`](Self::Standard) is not known to be
/// stronger than either. Its [`name`](Self::name)s, which `Display` writes
/// too, are "Off", "Minimal", "Low", "Medium low", "Normal", "Standard",
/// "Medium high", "High" and "Auto".
///
/// # Examples
///
/// ```
/// use raw_files::HighIsoNoiseReduction;
///
/// assert_eq!(HighIsoNoiseReduction::MediumLow.name(), "Medium low");
/// assert_eq!(HighIsoNoiseReduction::Normal.to_string(), "Normal");
/// assert!(HighIsoNoiseReduction::Low < HighIsoNoiseReduction::High);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum HighIsoNoiseReduction {
    /// Every maker's off, which Canon's menu calls Disable.
    Off,
    /// Nikon's minimal step, which its files of the D3200, the D600 and
    /// the D7100 hold beside off; what sets the two apart is not known.
    Minimal,
    /// Every maker's low step.
    Low,
    /// Nikon's medium low step.
    MediumLow,
    /// Nikon's and Sony's normal step.
    Normal,
    /// Canon's standard step, its default.
    Standard,
    /// Nikon's medium high step.
    MediumHigh,
    /// Every maker's high step.
    High,
    /// Sony's auto: the camera chose the step.
    Auto,
}

impl HighIsoNoiseReduction {
    /// The step's name, for an information panel, such as "Medium low";
    /// the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            HighIsoNoiseReduction::Off => "Off",
            HighIsoNoiseReduction::Minimal => "Minimal",
            HighIsoNoiseReduction::Low => "Low",
            HighIsoNoiseReduction::MediumLow => "Medium low",
            HighIsoNoiseReduction::Normal => "Normal",
            HighIsoNoiseReduction::Standard => "Standard",
            HighIsoNoiseReduction::MediumHigh => "Medium high",
            HighIsoNoiseReduction::High => "High",
            HighIsoNoiseReduction::Auto => "Auto",
        }
    }
}

impl fmt::Display for HighIsoNoiseReduction {
    /// Writes [`name`](HighIsoNoiseReduction::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Whether the camera reduced the noise of a long exposure, by taking a dark
/// frame after the shot and subtracting it, or was set to.
///
/// Nikon's and Sony's menus call the setting Long exposure NR, and offer on
/// and off. Canon's calls it Long exp. noise reduction, and has a third
/// choice between its Disable and its Enable, Auto: the camera takes the
/// dark frame only where it finds the noise of a long exposure.
///
/// `LongExposureNoiseReduction` is `#[non_exhaustive]`, so match on it with
/// a wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off", "On" and
/// "Auto".
///
/// # Examples
///
/// ```
/// use raw_files::LongExposureNoiseReduction;
///
/// assert_eq!(LongExposureNoiseReduction::On.name(), "On");
/// assert_eq!(LongExposureNoiseReduction::Auto.to_string(), "Auto");
/// assert!(LongExposureNoiseReduction::Off < LongExposureNoiseReduction::On);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LongExposureNoiseReduction {
    /// The reduction off, Canon's Disable.
    Off,
    /// The reduction on for every long exposure, Canon's Enable.
    On,
    /// Canon's Auto: on where the camera finds the noise of a long exposure.
    Auto,
}

impl LongExposureNoiseReduction {
    /// The choice's name, for an information panel, such as "On"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LongExposureNoiseReduction::Off => "Off",
            LongExposureNoiseReduction::On => "On",
            LongExposureNoiseReduction::Auto => "Auto",
        }
    }
}

impl fmt::Display for LongExposureNoiseReduction {
    /// Writes [`name`](LongExposureNoiseReduction::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
