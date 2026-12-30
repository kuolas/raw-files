// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera focused a picture: [`FocusMode`], [`FocusAreaMode`] and
//! [`AfFineTune`], the correction of where the autofocus lands.
//!
//! [`CameraSettings::focus_mode`](crate::CameraSettings::focus_mode),
//! [`focus_area_mode`](crate::CameraSettings::focus_area_mode) and
//! [`af_fine_tune`](crate::CameraSettings::af_fine_tune) give them for a file.

use std::fmt;

/// AF fine-tune: the photographer's correction of where the autofocus
/// lands, for a lens that focuses a little in front of or behind its
/// subject. Whether it was on, and, when it was, its value.
///
/// The value is in the camera's own steps, signed: the Nikon D600's menu
/// sets it from -20 to +20. It is the value in effect for the lens on the
/// camera; which saved lens it belongs to is not given. A zoom lens can
/// be tuned at both ends of its range: then [`value`](Self::value) is the
/// one at the short end, and [`tele_value`](Self::tele_value) the one at
/// the long end. Nikon calls it AF fine-tune, and Canon AF Microadjustment, whose
/// record holds one value and does not say which end it is for.
///
/// There is no `Default`: a file that records no AF fine-tune gives `None`
/// for [`CameraSettings::af_fine_tune`](crate::CameraSettings::af_fine_tune). A
/// file that records it off gives one that [`is_on`](Self::is_on) says is off,
/// with no [`value`](Self::value).
///
/// # Examples
///
/// Fine-tune on, at -5; on for a zoom, at +2 and +4; and off:
///
/// ```
/// use raw_files::AfFineTune;
///
/// let on = AfFineTune::on().with_value(-5);
/// assert!(on.is_on());
/// assert_eq!(on.value(), Some(-5));
/// assert_eq!(on.tele_value(), None);
///
/// let zoom = AfFineTune::on().with_value(2).with_tele_value(4);
/// assert_eq!((zoom.value(), zoom.tele_value()), (Some(2), Some(4)));
///
/// let off = AfFineTune::off();
/// assert!(!off.is_on());
/// assert_eq!(off.value(), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AfFineTune {
    pub(crate) on: bool,
    pub(crate) value: Option<i32>,
    pub(crate) tele_value: Option<i32>,
}

impl AfFineTune {
    /// AF fine-tune that was on, with no value yet;
    /// [`with_value`](Self::with_value) adds it.
    #[must_use]
    pub fn on() -> Self {
        Self {
            on: true,
            value: None,
            tele_value: None,
        }
    }

    /// AF fine-tune that was off, with no value.
    #[must_use]
    pub fn off() -> Self {
        Self {
            on: false,
            value: None,
            tele_value: None,
        }
    }

    /// This AF fine-tune with the value `value`, in place of any it had.
    /// It is stored as given, whether or not the fine-tune is on: the
    /// readers give a value only when it is.
    #[must_use]
    pub fn with_value(self, value: i32) -> Self {
        Self {
            value: Some(value),
            ..self
        }
    }

    /// This AF fine-tune with the value `value` at a zoom's long end, in
    /// place of any it had. It is stored as given, whether or not the
    /// fine-tune is on: the readers give one only when the camera records
    /// a zoom tuned at both ends.
    #[must_use]
    pub fn with_tele_value(self, value: i32) -> Self {
        Self {
            tele_value: Some(value),
            ..self
        }
    }

    /// Whether AF fine-tune was on.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The fine-tune value, in the camera's steps, or `None` when none is
    /// recorded, as when the fine-tune is off. For a zoom tuned at both
    /// ends, it is the value at the short end.
    #[must_use]
    pub fn value(&self) -> Option<i32> {
        self.value
    }

    /// The fine-tune value at a zoom's long end, in the camera's steps, or
    /// `None` when none is recorded: when the fine-tune is off, or tunes
    /// the lens with one value.
    #[must_use]
    pub fn tele_value(&self) -> Option<i32> {
        self.tele_value
    }
}

/// How the camera focused, in words that fit any maker: by hand, or in
/// which autofocus mode.
///
/// Each maker's setting folds into one variant:
///
/// - Nikon's `MANUAL`, and Sony's and Canon's manual focus:
///   [`Manual`](Self::Manual);
/// - AF-S, Nikon's single-servo AF and Sony's, and Canon's One-Shot AF:
///   [`Single`](Self::Single);
/// - AF-C, Nikon's continuous-servo AF and Sony's, Sony's AF-D,
///   continuous AF with a depth map assisting, and Canon's AI Servo AF, which newer
///   bodies call Servo AF: [`Continuous`](Self::Continuous);
/// - AF-A, Nikon's auto-servo AF and Sony's, and Canon's AI Focus AF:
///   [`Automatic`](Self::Automatic);
/// - Nikon's AF-F, full-time AF, and Canon's Movie Servo AF:
///   [`FullTime`](Self::FullTime);
/// - Sony's DMF, direct manual focus: [`DirectManual`](Self::DirectManual).
///
/// `FocusMode` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "Manual focus", "Single AF", "Continuous
/// AF", "Automatic AF", "Full-time AF" and "Direct manual focus".
///
/// # Examples
///
/// ```
/// use raw_files::FocusMode;
///
/// assert_eq!(FocusMode::Continuous.name(), "Continuous AF");
/// assert_eq!(FocusMode::DirectManual.to_string(), "Direct manual focus");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FocusMode {
    /// The photographer focused by hand.
    Manual,
    /// The camera focused once, and held that focus while the shutter
    /// button stayed half-pressed: for a still subject.
    Single,
    /// The camera kept focusing while the shutter button stayed
    /// half-pressed: for a moving subject.
    Continuous,
    /// The camera chose between single and continuous autofocus, by
    /// whether the subject moved.
    Automatic,
    /// The camera kept focusing without the shutter button pressed.
    FullTime,
    /// The camera focused once, and the photographer could then correct
    /// focus by hand.
    DirectManual,
}

impl FocusMode {
    /// The mode's name, for an information panel, such as "Continuous
    /// AF"; the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            FocusMode::Manual => "Manual focus",
            FocusMode::Single => "Single AF",
            FocusMode::Continuous => "Continuous AF",
            FocusMode::Automatic => "Automatic AF",
            FocusMode::FullTime => "Full-time AF",
            FocusMode::DirectManual => "Direct manual focus",
        }
    }
}

impl fmt::Display for FocusMode {
    /// Writes [`name`](FocusMode::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// How the camera chose its autofocus points: the AF-area mode the
/// photographer set, in words that fit any maker.
///
/// A viewer labels the points of [`FocusPoints`](crate::FocusPoints) with
/// it, or shows it beside the other settings: one point the photographer
/// placed, a placed point that its neighbors stood in for while the
/// subject left it, points the camera chose itself, a subject the camera
/// followed across the frame, or an area the photographer placed in which
/// the camera chose.
///
/// Each maker's finer kinds fold into one variant, as each variant's docs
/// list. A maker's code is named where a frame shot in a known mode shows
/// what it means, or where it is in a list that the maker's or another
/// reader's published documentation gives and that the measured files
/// agree with, as the
/// [decision to read the metadata from the standard tags](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr011-metadata-from-standard-tags.md)
/// says; any other code gives `None`. The notes list the codes named, with
/// where each meaning comes from: on
/// [Nikon's focus point](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#86-focus-point),
/// on
/// [Sony's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings)
/// and on
/// [Canon's settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#10-the-settings).
///
/// `FocusAreaMode` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Single point",
/// "Dynamic area", "Auto area", "Tracking", "Pinpoint" and "Zone".
///
/// # Examples
///
/// ```
/// use raw_files::FocusAreaMode;
///
/// assert_eq!(FocusAreaMode::Single.name(), "Single point");
/// assert_eq!(FocusAreaMode::Zone.to_string(), "Zone");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FocusAreaMode {
    /// One point, which the photographer placed: Nikon's single-point AF,
    /// single area, with the normal or the wide focus frame, and, in a
    /// DSLR's live view, normal area; Sony's center, flexible spot, and on
    /// its SLT bodies local and spot; Canon's 1-point AF.
    Single,
    /// A point the photographer placed, with the points around it standing
    /// in for it when the subject briefly leaves it: Nikon's dynamic-area
    /// AF, of every size and with either focus frame; Sony's expanded
    /// flexible spot; Canon's Expand AF area, of either size.
    Dynamic,
    /// Points the camera chose itself: Nikon's auto-area AF, with people or
    /// animal detection on some bodies, and the older dynamic area with
    /// the closest subject; Sony's wide; Canon's automatic selection and whole
    /// area AF, and its face and tracking, which chooses in the whole area where it
    /// finds no face.
    Auto,
    /// A subject the camera followed from the point where focus started:
    /// Nikon's 3D-tracking and, in a DSLR's live view, subject tracking.
    Tracking,
    /// One point, which the photographer placed, smaller than a single
    /// point, for a precise spot: Nikon's pinpoint AF, Canon's Spot AF.
    Pinpoint,
    /// An area the photographer placed, larger than a single point,
    /// inside which the camera chose the points: Nikon's wide-area AF,
    /// group-area AF and the older group dynamic, and, in a DSLR's live
    /// view, wide area; Sony's zone and custom AF area; Canon's Zone AF, Large
    /// Zone AF and Flexible Zone AF.
    Zone,
}

impl FocusAreaMode {
    /// The mode's name, for an information panel, such as "Auto area"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            FocusAreaMode::Single => "Single point",
            FocusAreaMode::Dynamic => "Dynamic area",
            FocusAreaMode::Auto => "Auto area",
            FocusAreaMode::Tracking => "Tracking",
            FocusAreaMode::Pinpoint => "Pinpoint",
            FocusAreaMode::Zone => "Zone",
        }
    }
}

impl fmt::Display for FocusAreaMode {
    /// Writes [`name`](FocusAreaMode::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
