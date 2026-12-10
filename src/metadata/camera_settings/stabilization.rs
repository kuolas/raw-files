// SPDX-License-Identifier: GPL-3.0-or-later

//! The image stabilization, which keeps the camera's shake from blurring a
//! picture: [`Stabilization`], whether it was on, with its
//! [`StabilizationMode`].
//!
//! [`CameraSettings::stabilization`](crate::CameraSettings::stabilization)
//! gives it for a file.

use std::fmt;

/// The camera's image stabilization: whether it was on, and, when it was,
/// its mode, when the file records one.
///
/// It is what the camera recorded of the setting, whichever part
/// stabilized the picture: the lens, the body or both. Nikon calls it
/// vibration reduction (VR).
///
/// There is no `Default`: a file that records no stabilization gives
/// `None` for
/// [`CameraSettings::stabilization`](crate::CameraSettings::stabilization). A
/// file that records it off gives one that [`is_on`](Self::is_on) says is off,
/// with no [`mode`](Self::mode).
///
/// # Examples
///
/// Stabilization on in sport mode, on with no mode recorded, and off:
///
/// ```
/// use raw_files::{Stabilization, StabilizationMode};
///
/// let sport = Stabilization::on().with_mode(StabilizationMode::Sport);
/// assert!(sport.is_on());
/// assert_eq!(sport.mode(), Some(StabilizationMode::Sport));
///
/// let on = Stabilization::on();
/// assert_eq!(on.mode(), None);
///
/// let off = Stabilization::off();
/// assert!(!off.is_on());
/// assert_eq!(off.mode(), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Stabilization {
    pub(crate) on: bool,
    pub(crate) mode: Option<StabilizationMode>,
}

impl Stabilization {
    /// Stabilization that was on, with no mode yet;
    /// [`with_mode`](Self::with_mode) adds it.
    #[must_use]
    pub fn on() -> Self {
        Self {
            on: true,
            mode: None,
        }
    }

    /// Stabilization that was off, with no mode.
    #[must_use]
    pub fn off() -> Self {
        Self {
            on: false,
            mode: None,
        }
    }

    /// This stabilization with the mode `mode`, in place of any it had. It
    /// is stored as given, whether or not the stabilization is on: the
    /// readers give a mode only when it is.
    #[must_use]
    pub fn with_mode(self, mode: StabilizationMode) -> Self {
        Self {
            mode: Some(mode),
            ..self
        }
    }

    /// Whether the stabilization was on.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The stabilization's mode, or `None` when none is recorded: when it
    /// is off, or the file records no mode, as every Sony file does.
    pub fn mode(&self) -> Option<StabilizationMode> {
        self.mode
    }
}

/// The mode of a camera's image stabilization, in words that fit any
/// maker: Nikon's normal, active and sport vibration reduction.
///
/// A maker's code is named where it is in a list that its published
/// documentation gives and that the measured files agree with, as the
/// [decision to read the metadata from the standard tags](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr011-metadata-from-standard-tags.md)
/// says; any other code gives no mode.
///
/// `StabilizationMode` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant is
/// added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Normal",
/// "Active" and "Sport".
///
/// # Examples
///
/// ```
/// use raw_files::StabilizationMode;
///
/// assert_eq!(StabilizationMode::Active.name(), "Active");
/// assert_eq!(StabilizationMode::Sport.to_string(), "Sport");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum StabilizationMode {
    /// The mode for most pictures: Nikon's normal VR.
    Normal,
    /// The mode for pictures taken from a moving vehicle or another
    /// shaking stand: Nikon's active VR.
    Active,
    /// The mode for following moving subjects: Nikon's sport VR.
    Sport,
}

impl StabilizationMode {
    /// The mode's name, for an information panel, such as "Active"; the
    /// type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            StabilizationMode::Normal => "Normal",
            StabilizationMode::Active => "Active",
            StabilizationMode::Sport => "Sport",
        }
    }
}

impl fmt::Display for StabilizationMode {
    /// Writes [`name`](StabilizationMode::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{assert_names, assert_ordered};

    #[test]
    fn on_and_off_build_a_stabilization_that_says_so() {
        assert!(Stabilization::on().is_on());
        assert!(!Stabilization::off().is_on());
    }

    #[test]
    fn a_stabilization_starts_without_a_mode_and_takes_one() {
        for (stabilization, on) in [(Stabilization::off(), false), (Stabilization::on(), true)] {
            assert_eq!(stabilization.is_on(), on);
            assert_eq!(stabilization.mode(), None);
            // A mode, then a second that replaces it, each kept as given,
            // whether on or off.
            let normal = stabilization.with_mode(StabilizationMode::Normal);
            assert_eq!(
                (normal.is_on(), normal.mode()),
                (on, Some(StabilizationMode::Normal))
            );
            let sport = normal.with_mode(StabilizationMode::Sport);
            assert_eq!(
                (sport.is_on(), sport.mode()),
                (on, Some(StabilizationMode::Sport))
            );
        }
        assert_ne!(Stabilization::on(), Stabilization::off());
        assert_ne!(
            Stabilization::on(),
            Stabilization::on().with_mode(StabilizationMode::Normal)
        );
    }

    // Every variant of each enum, in the order of its declaration. Each
    // `match` has no wildcard arm, so a variant added later does not
    // compile until it is listed here too, and the test below then fails
    // until its name is listed there.

    fn all_stabilization_modes() -> [StabilizationMode; 3] {
        use StabilizationMode::*;
        let all = [Normal, Active, Sport];
        for mode in all {
            match mode {
                Normal | Active | Sport => {}
            }
        }
        all
    }

    #[test]
    fn every_name_is_the_one_documented_and_display_writes_it() {
        // The names are stable once released: a program may show or store
        // them, so a changed one fails here.
        assert_names(
            &all_stabilization_modes(),
            StabilizationMode::name,
            &["Normal", "Active", "Sport"],
        );
    }

    #[test]
    fn every_enum_orders_as_its_variants_are_listed() {
        // A program may key a sorted map by these enums, and the order is
        // a promise: a variant moved, or added before the others, fails.
        assert_ordered(&all_stabilization_modes());
    }
}
