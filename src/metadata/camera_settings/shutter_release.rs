// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera took a picture: the [`Shutter`] it used, its
//! [`ReleaseMode`], and the [`Bracketing`] of a series the picture is in.
//!
//! [`CameraSettings::shutter`](crate::CameraSettings::shutter),
//! [`release_mode`](crate::CameraSettings::release_mode) and
//! [`bracketing`](crate::CameraSettings::bracketing) give them for a file.

use std::fmt;

/// The shutter that took the picture.
///
/// `Shutter` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "Mechanical", "Electronic" and "Electronic
/// front curtain".
///
/// # Examples
///
/// ```
/// use raw_files::Shutter;
///
/// assert_eq!(Shutter::Mechanical.name(), "Mechanical");
/// assert_eq!(
///     Shutter::ElectronicFrontCurtain.to_string(),
///     "Electronic front curtain"
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Shutter {
    /// The mechanical shutter, which starts and ends the exposure.
    Mechanical,
    /// A fully electronic shutter, which starts and ends the exposure
    /// without moving.
    Electronic,
    /// The electronic front curtain: an electronic start of the exposure
    /// and a mechanical end.
    ElectronicFrontCurtain,
}

impl Shutter {
    /// The shutter's name, for an information panel: "Mechanical",
    /// "Electronic" or "Electronic front curtain".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Shutter::Mechanical => "Mechanical",
            Shutter::Electronic => "Electronic",
            Shutter::ElectronicFrontCurtain => "Electronic front curtain",
        }
    }
}

impl fmt::Display for Shutter {
    /// Writes [`name`](Shutter::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// How the shutter was released for a picture, in words that fit any
/// maker. Each maker's finer kinds fold into one variant:
///
/// - one frame for each press of the shutter button, Nikon's single
///   frame, quiet release and mirror up, which its ShootingMode records
///   alike, Sony's normal release, and Canon's single shooting, silent or not:
///   [`Single`](Self::Single);
/// - frames for as long as the button is held, Nikon's continuous low and
///   high speed, Sony's continuous release, and Canon's continuous shooting at any
///   speed: [`Continuous`](Self::Continuous);
/// - Nikon's and Canon's self-timer: [`SelfTimer`](Self::SelfTimer);
/// - Nikon's infrared remote: [`Remote`](Self::Remote).
///
/// A maker's code is named where it is in a list that its published
/// documentation gives and that the measured files agree with, as the
/// [decision to read the metadata from the standard tags](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr011-metadata-from-standard-tags.md)
/// says; any other code gives `None`.
///
/// `ReleaseMode` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Single frame",
/// "Continuous", "Self-timer" and "Remote".
///
/// # Examples
///
/// ```
/// use raw_files::ReleaseMode;
///
/// assert_eq!(ReleaseMode::Single.name(), "Single frame");
/// assert_eq!(ReleaseMode::SelfTimer.to_string(), "Self-timer");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ReleaseMode {
    /// One frame for each press of the shutter button.
    Single,
    /// Frames for as long as the shutter button was held.
    Continuous,
    /// The camera's self-timer released the shutter, after a delay.
    SelfTimer,
    /// A remote control released the shutter.
    Remote,
}

impl ReleaseMode {
    /// The mode's name, for an information panel, such as "Self-timer";
    /// the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            ReleaseMode::Single => "Single frame",
            ReleaseMode::Continuous => "Continuous",
            ReleaseMode::SelfTimer => "Self-timer",
            ReleaseMode::Remote => "Remote",
        }
    }
}

impl fmt::Display for ReleaseMode {
    /// Writes [`name`](ReleaseMode::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Whether a picture is one of a bracketed series, a few frames shot one
/// after the other with one setting varied, and which setting: in words
/// that fit any maker. Each maker's kinds fold into one variant:
///
/// - not part of a series: [`Off`](Self::Off);
/// - the exposure varied, Nikon's exposure bracketing, Canon's auto exposure
///   bracketing and Exif's auto bracket: [`Exposure`](Self::Exposure);
/// - the white balance varied, Nikon's, Sony's and Canon's white balance
///   bracketing: [`WhiteBalance`](Self::WhiteBalance);
/// - how far shadows and highlights were brought in, Nikon's Active
///   D-Lighting bracketing and Sony's DRO bracketing:
///   [`DynamicRange`](Self::DynamicRange).
///
/// A maker's code is named where it is in a list that its published
/// documentation gives and that the measured files agree with, as the
/// [decision to read the metadata from the standard tags](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr011-metadata-from-standard-tags.md)
/// says; any other code gives `None`.
///
/// `Bracketing` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off",
/// "Exposure", "White balance" and "Dynamic range".
///
/// # Examples
///
/// ```
/// use raw_files::Bracketing;
///
/// assert_eq!(Bracketing::WhiteBalance.name(), "White balance");
/// assert_eq!(Bracketing::Off.to_string(), "Off");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Bracketing {
    /// The picture is not one of a bracketed series.
    Off,
    /// One of a series shot at different exposures.
    Exposure,
    /// One of a series shot at different white balances.
    WhiteBalance,
    /// One of a series shot with shadows and highlights brought in by
    /// different amounts.
    DynamicRange,
}

impl Bracketing {
    /// The bracketing's name, for an information panel, such as "White
    /// balance"; the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Bracketing::Off => "Off",
            Bracketing::Exposure => "Exposure",
            Bracketing::WhiteBalance => "White balance",
            Bracketing::DynamicRange => "Dynamic range",
        }
    }
}

impl fmt::Display for Bracketing {
    /// Writes [`name`](Bracketing::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
