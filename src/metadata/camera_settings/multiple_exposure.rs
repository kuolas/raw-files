// SPDX-License-Identifier: GPL-3.0-or-later

//! The multiple exposure, a picture that the camera merged from several:
//! [`MultipleExposure`], with how the exposures were blended,
//! [`MultipleExposureBlendMode`].
//!
//! [`CameraSettings::multiple_exposure`](crate::CameraSettings::multiple_exposure)
//! gives it for a file.

use std::fmt;

/// A multiple exposure: whether the camera merged several exposures into this
/// picture, and, when it did, how, and how many.
///
/// Read from Canon's MakerNote. Nikon's cameras record one too, which
/// raw-files does not read.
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
/// use raw_files::{MultipleExposure, MultipleExposureBlendMode};
///
/// let merged = MultipleExposure::on()
///     .with_blend_mode(MultipleExposureBlendMode::Average)
///     .with_exposure_count(9);
/// assert!(merged.is_on());
/// assert_eq!(merged.blend_mode(), Some(MultipleExposureBlendMode::Average));
/// assert_eq!(merged.exposure_count(), Some(9));
///
/// assert!(!MultipleExposure::off().is_on());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MultipleExposure {
    pub(crate) on: bool,
    pub(crate) blend_mode: Option<MultipleExposureBlendMode>,
    pub(crate) exposure_count: Option<u32>,
}

impl MultipleExposure {
    /// A multiple exposure that was on, with no parts yet; the `with_…`
    /// methods add them.
    #[must_use]
    pub fn on() -> Self {
        Self {
            on: true,
            blend_mode: None,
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

    /// This multiple exposure with the blend mode `mode`, in place of any it
    /// had. It is stored as given, whether or not multiple exposure is on: the
    /// readers give a part only when it is.
    #[must_use]
    pub fn with_blend_mode(self, mode: MultipleExposureBlendMode) -> Self {
        Self {
            blend_mode: Some(mode),
            ..self
        }
    }

    /// This multiple exposure with the number of exposures `count`, in place of
    /// any it had, stored as given, as [`with_blend_mode`](Self::with_blend_mode)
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

    /// How the camera blended the exposures. Canon's menu calls it Multi-expos
    /// ctrl.
    ///
    /// `None` when multiple exposure was off, or the file holds a code the list
    /// does not name.
    #[must_use]
    pub fn blend_mode(&self) -> Option<MultipleExposureBlendMode> {
        self.blend_mode
    }

    /// How many exposures the picture has, from 2 to 9 in the menu, or `None`
    /// when multiple exposure was off.
    #[must_use]
    pub fn exposure_count(&self) -> Option<u32> {
        self.exposure_count
    }
}

/// How the camera blended the exposures of a [`MultipleExposure`] into one
/// picture.
///
/// The words are those of Canon's manuals. The measured files hold additive and
/// average.
///
/// `MultipleExposureBlendMode` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Additive",
/// "Average", "Bright" and "Dark".
///
/// # Examples
///
/// ```
/// use raw_files::MultipleExposureBlendMode;
///
/// assert_eq!(MultipleExposureBlendMode::Additive.name(), "Additive");
/// assert_eq!(MultipleExposureBlendMode::Dark.to_string(), "Dark");
/// assert!(MultipleExposureBlendMode::Additive < MultipleExposureBlendMode::Dark);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum MultipleExposureBlendMode {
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

impl MultipleExposureBlendMode {
    /// The choice's name, for an information panel, such as "Average"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            MultipleExposureBlendMode::Additive => "Additive",
            MultipleExposureBlendMode::Average => "Average",
            MultipleExposureBlendMode::Bright => "Bright",
            MultipleExposureBlendMode::Dark => "Dark",
        }
    }
}

impl fmt::Display for MultipleExposureBlendMode {
    /// Writes [`name`](MultipleExposureBlendMode::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
