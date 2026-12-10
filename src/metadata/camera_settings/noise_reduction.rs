// SPDX-License-Identifier: GPL-3.0-or-later

//! The high ISO noise reduction, which smooths the noise of pictures taken
//! at high sensitivities: [`HighIsoNoiseReduction`].
//!
//! [`CameraSettings::high_iso_noise_reduction`](crate::CameraSettings::high_iso_noise_reduction)
//! gives it for a file. The long exposure and multi-frame noise reductions
//! are on or off, values that `CameraSettings` holds itself.

use std::fmt;

/// How strongly the camera reduced the noise of pictures taken at high
/// sensitivities, in its maker's steps, which one list holds for both
/// makers, as their menus name the setting alike, High ISO NR:
///
/// - Nikon's steps: [`Off`](Self::Off), [`Minimal`](Self::Minimal),
///   [`Low`](Self::Low), [`MediumLow`](Self::MediumLow),
///   [`Normal`](Self::Normal), [`MediumHigh`](Self::MediumHigh) and
///   [`High`](Self::High);
/// - Sony's steps: [`Off`](Self::Off), [`Low`](Self::Low),
///   [`Normal`](Self::Normal), [`High`](Self::High) and
///   [`Auto`](Self::Auto).
///
/// The D600's manual offers high, normal, low and off, and says that under
/// off the camera still reduces noise at high sensitivities, by less than
/// under low. Sony's SLT-A99 manual offers normal, low and off. Nikon's
/// minimal step follows off as the documentation numbers Nikon's codes, 0
/// and 1; which of the two reduces more is not known.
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
/// strength. Its [`name`](Self::name)s, which `Display` writes too, are
/// "Off", "Minimal", "Low", "Medium low", "Normal", "Medium high", "High"
/// and "Auto".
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
    /// Nikon's and Sony's off.
    Off,
    /// Nikon's minimal step, which its files of the D3200, the D600 and
    /// the D7100 hold beside off; what sets the two apart is not known.
    Minimal,
    /// Nikon's and Sony's low step.
    Low,
    /// Nikon's medium low step.
    MediumLow,
    /// Nikon's and Sony's normal step.
    Normal,
    /// Nikon's medium high step.
    MediumHigh,
    /// Nikon's and Sony's high step.
    High,
    /// Sony's auto: the camera chose the step.
    Auto,
}

impl HighIsoNoiseReduction {
    /// The step's name, for an information panel, such as "Medium low";
    /// the type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            HighIsoNoiseReduction::Off => "Off",
            HighIsoNoiseReduction::Minimal => "Minimal",
            HighIsoNoiseReduction::Low => "Low",
            HighIsoNoiseReduction::MediumLow => "Medium low",
            HighIsoNoiseReduction::Normal => "Normal",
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{assert_names, assert_ordered};

    // Every variant of each enum, in the order of its declaration. Each
    // `match` has no wildcard arm, so a variant added later does not
    // compile until it is listed here too, and the test below then fails
    // until its name is listed there.

    fn all_high_iso_noise_reductions() -> [HighIsoNoiseReduction; 8] {
        use HighIsoNoiseReduction::*;
        let all = [Off, Minimal, Low, MediumLow, Normal, MediumHigh, High, Auto];
        for step in all {
            match step {
                Off | Minimal | Low | MediumLow | Normal | MediumHigh | High | Auto => {}
            }
        }
        all
    }

    #[test]
    fn every_name_is_the_one_documented_and_display_writes_it() {
        // The names are stable once released: a program may show or store
        // them, so a changed one fails here.
        assert_names(
            &all_high_iso_noise_reductions(),
            HighIsoNoiseReduction::name,
            &[
                "Off",
                "Minimal",
                "Low",
                "Medium low",
                "Normal",
                "Medium high",
                "High",
                "Auto",
            ],
        );
    }

    #[test]
    fn every_enum_orders_as_its_variants_are_listed() {
        // A program may key a sorted map by these enums, and the order is
        // a promise: a variant moved, or added before the others, fails.
        assert_ordered(&all_high_iso_noise_reductions());
    }
}
