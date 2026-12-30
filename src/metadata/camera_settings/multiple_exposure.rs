// SPDX-License-Identifier: GPL-3.0-or-later

//! The multiple exposure, a picture that the camera merged from several:
//! [`MultipleExposure`], with how the exposures were merged,
//! [`MultipleExposureControl`].
//!
//! [`CameraSettings::multiple_exposure`](crate::CameraSettings::multiple_exposure)
//! gives it for a file.

use std::fmt;

/// Canon's multiple exposure: whether the camera merged several exposures
/// into this picture, and, when it did, how, and how many.
///
/// There is no `Default`: a file that records no multiple exposure gives
/// `None` for
/// [`CameraSettings::multiple_exposure`](crate::CameraSettings::multiple_exposure).
/// A file that records it off gives one that [`is_on`](Self::is_on) says
/// is off, with no parts.
///
/// # Examples
///
/// ```
/// use raw_files::{MultipleExposure, MultipleExposureControl};
///
/// let merged = MultipleExposure::on()
///     .with_control(MultipleExposureControl::Average)
///     .with_exposure_count(9);
/// assert!(merged.is_on());
/// assert_eq!(merged.control(), Some(MultipleExposureControl::Average));
/// assert_eq!(merged.exposure_count(), Some(9));
///
/// assert!(!MultipleExposure::off().is_on());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MultipleExposure {
    pub(crate) on: bool,
    pub(crate) control: Option<MultipleExposureControl>,
    pub(crate) exposure_count: Option<u32>,
}

impl MultipleExposure {
    /// A multiple exposure that was on, with no parts yet; the `with_…`
    /// methods add them.
    #[must_use]
    pub fn on() -> Self {
        Self {
            on: true,
            control: None,
            exposure_count: None,
        }
    }

    /// Multiple exposure that was off, with no parts.
    #[must_use]
    pub fn off() -> Self {
        Self {
            on: false,
            ..Self::on()
        }
    }

    /// This multiple exposure with the control `control`, in place of any it
    /// had. It is stored as given, whether or not multiple exposure is on: the
    /// readers give a part only when it is.
    #[must_use]
    pub fn with_control(self, control: MultipleExposureControl) -> Self {
        Self {
            control: Some(control),
            ..self
        }
    }

    /// This multiple exposure with the number of exposures `count`, in place of
    /// any it had, stored as given, as [`with_control`](Self::with_control)
    /// stores its part.
    #[must_use]
    pub fn with_exposure_count(self, count: u32) -> Self {
        Self {
            exposure_count: Some(count),
            ..self
        }
    }

    /// Whether the picture was merged from several exposures.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// How the camera merged the exposures, the Multi-expos ctrl of its menu.
    ///
    /// `None` when multiple exposure was off, or the file holds a code the list
    /// does not name.
    #[must_use]
    pub fn control(&self) -> Option<MultipleExposureControl> {
        self.control
    }

    /// How many exposures the picture has, from 2 to 9 in the menu, or `None`
    /// when multiple exposure was off.
    #[must_use]
    pub fn exposure_count(&self) -> Option<u32> {
        self.exposure_count
    }
}

/// How a Canon camera merged the exposures of a [`MultipleExposure`], as
/// its manuals name the choices.
///
/// The measured files hold additive and average.
///
/// `MultipleExposureControl` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Additive",
/// "Average", "Bright" and "Dark".
///
/// # Examples
///
/// ```
/// use raw_files::MultipleExposureControl;
///
/// assert_eq!(MultipleExposureControl::Additive.name(), "Additive");
/// assert_eq!(MultipleExposureControl::Dark.to_string(), "Dark");
/// assert!(MultipleExposureControl::Additive < MultipleExposureControl::Dark);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum MultipleExposureControl {
    /// The exposures were added up.
    Additive,
    /// The exposures were averaged, as each was made darker by their
    /// number.
    Average,
    /// At each place, the brightest exposure was kept.
    Bright,
    /// At each place, the darkest exposure was kept.
    Dark,
}

impl MultipleExposureControl {
    /// The choice's name, for an information panel, such as "Average"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            MultipleExposureControl::Additive => "Additive",
            MultipleExposureControl::Average => "Average",
            MultipleExposureControl::Bright => "Bright",
            MultipleExposureControl::Dark => "Dark",
        }
    }
}

impl fmt::Display for MultipleExposureControl {
    /// Writes [`name`](MultipleExposureControl::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
