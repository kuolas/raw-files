// SPDX-License-Identifier: GPL-3.0-or-later

//! The flash, which adds light to a picture: [`Flash`], whether it fired
//! and how, with its [`FlashMode`], [`FlashSource`], [`FlashControl`] and
//! [`FlashSync`].
//!
//! [`CameraSettings::flash`](crate::CameraSettings::flash) gives it for a
//! file.

use std::fmt;

use crate::rational::SignedRational;

/// The flash: whether it fired and, when the file records them, its
/// mode, whether red-eye reduction was on, whether the flash's return
/// light was detected, which flash it was, how its output was
/// controlled, when in the exposure it fired and its compensation.
///
/// There is no `Default`: a file that records no flash gives `None` for
/// [`CameraSettings::flash`](crate::CameraSettings::flash).
///
/// # Examples
///
/// A flash unit that fired in fill mode, under TTL control, in slow sync,
/// with red-eye reduction and a compensation of -1/3 EV, its return light
/// detected, and one that did not fire, with nothing else recorded:
///
/// ```
/// use raw_files::{Flash, FlashControl, FlashMode, FlashSource, FlashSync, SignedRational};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let minus_a_third = SignedRational::new(-2, 6)?;
/// let fill = Flash::fired()
///     .with_mode(FlashMode::Fill)
///     .with_red_eye_reduction(true)
///     .with_return_light(true)
///     .with_source(FlashSource::External)
///     .with_control(FlashControl::Ttl)
///     .with_sync(FlashSync::Slow)
///     .with_compensation(minus_a_third);
/// assert!(fill.has_fired());
/// assert_eq!(fill.mode(), Some(FlashMode::Fill));
/// assert!(fill.red_eye_reduction());
/// assert_eq!(fill.return_light(), Some(true));
/// assert_eq!(fill.source(), Some(FlashSource::External));
/// assert_eq!(fill.control(), Some(FlashControl::Ttl));
/// assert_eq!(fill.sync(), Some(FlashSync::Slow));
/// assert_eq!(fill.compensation(), Some(minus_a_third));
///
/// let off = Flash::not_fired();
/// assert!(!off.has_fired());
/// assert_eq!(off.mode(), None);
/// assert!(!off.red_eye_reduction());
/// assert_eq!(off.return_light(), None);
/// assert_eq!(off.source(), None);
/// assert_eq!(off.compensation(), None);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Flash {
    pub(crate) fired: bool,
    pub(crate) mode: Option<FlashMode>,
    pub(crate) red_eye_reduction: bool,
    pub(crate) return_light: Option<bool>,
    pub(crate) source: Option<FlashSource>,
    pub(crate) control: Option<FlashControl>,
    pub(crate) sync: Option<FlashSync>,
    pub(crate) compensation: Option<SignedRational>,
}

impl Flash {
    /// A flash that fired, with nothing else yet: red-eye reduction off,
    /// and no mode, return light, source, control, sync or compensation.
    /// The `with_…` methods add them.
    #[must_use]
    pub fn fired() -> Self {
        Self {
            fired: true,
            ..Self::not_fired()
        }
    }

    /// A flash that did not fire, with nothing else yet: red-eye reduction
    /// off, and no mode, return light, source, control, sync or
    /// compensation. The `with_…` methods add them.
    #[must_use]
    pub fn not_fired() -> Self {
        Self {
            fired: false,
            mode: None,
            red_eye_reduction: false,
            return_light: None,
            source: None,
            control: None,
            sync: None,
            compensation: None,
        }
    }

    /// This flash with the mode `mode`, in place of any it had.
    #[must_use]
    pub fn with_mode(self, mode: FlashMode) -> Self {
        Self {
            mode: Some(mode),
            ..self
        }
    }

    /// This flash with red-eye reduction on or off, as `on` says, in place
    /// of what it had.
    #[must_use]
    pub fn with_red_eye_reduction(self, on: bool) -> Self {
        Self {
            red_eye_reduction: on,
            ..self
        }
    }

    /// This flash with its return light detected or not, as `detected`
    /// says, in place of what it had. It is stored as given, whether or not
    /// the flash fired: the readers give one only for a flash that fired.
    #[must_use]
    pub fn with_return_light(self, detected: bool) -> Self {
        Self {
            return_light: Some(detected),
            ..self
        }
    }

    /// This flash with the source `source`, in place of any it had.
    #[must_use]
    pub fn with_source(self, source: FlashSource) -> Self {
        Self {
            source: Some(source),
            ..self
        }
    }

    /// This flash with the control `control`, in place of any it had.
    #[must_use]
    pub fn with_control(self, control: FlashControl) -> Self {
        Self {
            control: Some(control),
            ..self
        }
    }

    /// This flash with the sync `sync`, in place of any it had.
    #[must_use]
    pub fn with_sync(self, sync: FlashSync) -> Self {
        Self {
            sync: Some(sync),
            ..self
        }
    }

    /// This flash with the compensation `compensation`, in EV, kept as
    /// given, in place of any it had.
    #[must_use]
    pub fn with_compensation(self, compensation: SignedRational) -> Self {
        Self {
            compensation: Some(compensation),
            ..self
        }
    }

    /// Whether the flash fired, from bit 0 of Exif's Flash.
    #[must_use]
    pub fn has_fired(&self) -> bool {
        self.fired
    }

    /// The flash mode, from bits 3 and 4 of Exif's Flash: 1
    /// [`Fill`](FlashMode::Fill), 2 [`Off`](FlashMode::Off) and 3
    /// [`Auto`](FlashMode::Auto). `None` for their 0, "unknown", and where
    /// Exif's Flash says the camera has no flash function, whose mode is
    /// not read.
    #[must_use]
    pub fn mode(&self) -> Option<FlashMode> {
        self.mode
    }

    /// Whether red-eye reduction was on: a light before the flash fires,
    /// from a lamp or weak flashes, so that the subject's pupils narrow.
    ///
    /// Read from bit 6 of Exif's Flash, whatever the maker. Nikon's
    /// MakerNote turns it on too, where its FlashSetting text is
    /// `RED-EYE`, as [`sync`](Self::sync) says.
    ///
    /// `false` also when the file does not say: Exif's bit reads "no
    /// red-eye reduction mode or unknown" when clear, and it is not read
    /// where Exif's Flash says the camera has no flash function.
    #[must_use]
    pub fn red_eye_reduction(&self) -> bool {
        self.red_eye_reduction
    }

    /// Whether the camera detected the light the flash sent back, which
    /// tells whether the flash reached the subject: `Some(true)` detected,
    /// `Some(false)` not detected.
    ///
    /// Read from bits 1 and 2 of Exif's Flash, whatever the maker: 2 not
    /// detected and 3 detected.
    ///
    /// `None` when:
    ///
    /// - the flash did not fire, since it sent no light back;
    /// - the two bits hold 0, a flash that cannot detect its return light;
    /// - they hold 1, which Exif reserves.
    #[must_use]
    pub fn return_light(&self) -> Option<bool> {
        self.return_light
    }

    /// Which flash it was: the camera's own or a flash unit.
    ///
    /// Read from the MakerNote:
    ///
    /// - Nikon's FlashType text, the part before its comma: `Built-in`,
    ///   or `Optional`, a flash unit;
    /// - Sony's FlashAction code: 2, an external flash fired, and 3, a
    ///   wirelessly controlled flash fired, both
    ///   [`External`](FlashSource::External);
    /// - Canon's flash bits, in its CameraSettings: bit 13 the camera's own and bit
    ///   14 a flash unit.
    ///
    /// `None` when:
    ///
    /// - the file records neither tag, as Sony's DSLRs, its NEX bodies and
    ///   its SLT bodies up to the SLT-A77V do;
    /// - Nikon's text is blank, as when no flash fired, or is one the table
    ///   of texts lacks, such as the D100's `NEW_TTL`. The text is looked
    ///   up whole, so it gives the source and the
    ///   [`control`](Self::control) together or neither;
    /// - Sony's code is 0, did not fire, or 1, fired, which name no flash,
    ///   or a code the documentation does not give;
    /// - Canon sets neither bit, as where no flash fired;
    /// - the tag has another type or count than the maker writes.
    ///
    /// What each maker's files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings),
    /// [Sony's](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings)
    /// and
    /// [Canon's](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#10-the-settings).
    #[must_use]
    pub fn source(&self) -> Option<FlashSource> {
        self.source
    }

    /// How the flash's output was controlled, such as by the camera's
    /// metering through the lens.
    ///
    /// Read from Nikon's MakerNote, the part after the comma in its
    /// FlashType text: `TTL` and `TTL-BL`, `AA` and `M`, as
    /// [`FlashControl`] lists them, and in commander mode `TTL&Comdr.` and
    /// `RPT&Comdr.`, a repeating flash. Commander mode itself, in which
    /// the camera fires other units, is not given.
    ///
    /// Read from Canon's flash bits too, where they name the flash's
    /// [`source`](Self::source): TTL for its TTL, A-TTL and E-TTL, and manual.
    ///
    /// `None` when:
    ///
    /// - the file records neither, as a Sony file;
    /// - the text is blank, as when no flash fired, or is one the table of
    ///   texts lacks, such as the D100's `NEW_TTL`. The text is looked up
    ///   whole, so it gives the [`source`](Self::source) and the control
    ///   together or neither;
    /// - the tag has another type than Nikon writes.
    ///
    /// What the files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings).
    #[must_use]
    pub fn control(&self) -> Option<FlashControl> {
        self.control
    }

    /// When in the exposure the flash was set to fire, such as at its end.
    /// On a Nikon file it is the setting, which a camera records whether or not the
    /// flash fired. On a Canon file it is what the flash did.
    ///
    /// Read from Nikon's MakerNote, its FlashSetting text: `NORMAL`,
    /// `REAR`, `SLOW` and `REAR SLOW`, as [`FlashSync`] lists them, and
    /// `RED-EYE`, Nikon's red-eye reduction, which fires the flash as the
    /// exposure begins: it gives
    /// [`FrontCurtain`](FlashSync::FrontCurtain) and turns
    /// [`red_eye_reduction`](Self::red_eye_reduction) on.
    ///
    /// Read from Canon's flash bits too, which say when the second curtain was used:
    /// [`RearCurtain`](FlashSync::RearCurtain). They say nothing of the first, and
    /// high-speed sync has no variant, so both give `None`.
    ///
    /// `None` when:
    ///
    /// - the file records neither, as a Sony file;
    /// - the text is blank, or is one the table of texts lacks;
    /// - the tag has another type than Nikon writes.
    ///
    /// What the files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings).
    #[must_use]
    pub fn sync(&self) -> Option<FlashSync> {
        self.sync
    }

    /// The flash compensation the photographer set, in EV, as the file
    /// records it: a fraction such as `-2/6`, which
    /// [`display_ev`](SignedRational::display_ev) prints as a person reads
    /// it, `-0.3 EV`. A recorded zero, such as `0/10`, is a compensation of
    /// zero. A camera may record it whether or not the flash fired.
    ///
    /// Read from the MakerNote:
    ///
    /// - Nikon's FlashExposureComp, four bytes, a signed count, a factor,
    ///   a divisor and a zero, read as the count times the factor over the
    ///   divisor: `fa 01 06 00` is `-6/6`. It is the camera's setting for
    ///   whichever flash fires. A flash unit's own setting, which Nikon
    ///   records beside it, is not given;
    /// - Sony's FlashExposureComp, one SRATIONAL, such as `-7/10`;
    /// - Canon's ShotInfo, which counts 32 steps to an EV and rounds thirds. A third
    ///   is given as one, such as `-5/3`, as in Canon's Exif tags, and any other
    ///   number over 32.
    ///
    /// `None` when:
    ///
    /// - the file records none, as the Nikon bodies with no built-in
    ///   flash, the Z 9 among them, and Sony's DSLR-A100 and its SR2 and
    ///   SRF files do;
    /// - the denominator is zero, as the Z 50 and the Z50II write Nikon's
    ///   divisor;
    /// - Nikon's factor is zero or its fourth byte is not, which no file
    ///   holds;
    /// - the tag has another type or count than the maker writes.
    ///
    /// What each maker's files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings)
    /// and
    /// [Sony's](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings).
    #[must_use]
    pub fn compensation(&self) -> Option<SignedRational> {
        self.compensation
    }
}

/// How the flash was set to fire, in Exif's three modes.
///
/// `FlashMode` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "Fill flash", "Flash off" and "Auto flash".
///
/// # Examples
///
/// ```
/// use raw_files::FlashMode;
///
/// assert_eq!(FlashMode::Fill.name(), "Fill flash");
/// assert_eq!(FlashMode::Off.to_string(), "Flash off");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FlashMode {
    /// The flash fires for every picture: Exif's "compulsory flash
    /// firing".
    Fill,
    /// The flash never fires: Exif's "compulsory flash suppression".
    Off,
    /// The camera decides whether the flash fires: Exif's "auto mode".
    Auto,
}

impl FlashMode {
    /// The mode's name, for an information panel: "Fill flash", "Flash
    /// off" or "Auto flash".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            FlashMode::Fill => "Fill flash",
            FlashMode::Off => "Flash off",
            FlashMode::Auto => "Auto flash",
        }
    }
}

impl fmt::Display for FlashMode {
    /// Writes [`name`](FlashMode::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Which flash lit the picture: the camera's own, or a flash unit.
///
/// `FlashSource` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Built-in" and
/// "External".
///
/// # Examples
///
/// ```
/// use raw_files::FlashSource;
///
/// assert_eq!(FlashSource::BuiltIn.name(), "Built-in");
/// assert_eq!(FlashSource::External.to_string(), "External");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FlashSource {
    /// The camera's own flash. Nikon's `Built-in`.
    BuiltIn,
    /// A flash unit, on the camera or fired by it from a distance.
    /// Nikon's `Optional`, and Sony's external and wirelessly controlled
    /// flash.
    External,
}

impl FlashSource {
    /// The source's name, for an information panel: "Built-in" or
    /// "External".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            FlashSource::BuiltIn => "Built-in",
            FlashSource::External => "External",
        }
    }
}

impl fmt::Display for FlashSource {
    /// Writes [`name`](FlashSource::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// How the flash's output was controlled.
///
/// `FlashControl` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "TTL", "Auto
/// aperture", "Manual" and "Repeating".
///
/// # Examples
///
/// ```
/// use raw_files::FlashControl;
///
/// assert_eq!(FlashControl::Ttl.name(), "TTL");
/// assert_eq!(FlashControl::AutoAperture.to_string(), "Auto aperture");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FlashControl {
    /// The camera metered the flash through the lens and set its output:
    /// TTL. Nikon's i-TTL and i-TTL balanced fill-flash (`TTL`,
    /// `TTL-BL`), and Canon's TTL, A-TTL and E-TTL.
    Ttl,
    /// The flash unit metered the light itself and set its output for the
    /// aperture: Nikon's auto aperture (`AA`).
    AutoAperture,
    /// The photographer set the flash's output: Nikon's `M`, and Canon's manual.
    Manual,
    /// The flash fired several times during one exposure, as the
    /// photographer set it: Nikon's repeating flash (`RPT`).
    Repeating,
}

impl FlashControl {
    /// The control's name, for an information panel: "TTL", "Auto
    /// aperture", "Manual" or "Repeating".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            FlashControl::Ttl => "TTL",
            FlashControl::AutoAperture => "Auto aperture",
            FlashControl::Manual => "Manual",
            FlashControl::Repeating => "Repeating",
        }
    }
}

impl fmt::Display for FlashControl {
    /// Writes [`name`](FlashControl::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// When in the exposure the flash fired, and whether the shutter stayed
/// open longer for the background: the flash sync mode.
///
/// `FlashSync` is `#[non_exhaustive]`, so match on it with a wildcard arm.
/// It orders as its variants are listed, and a new variant is added after
/// the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Front curtain",
/// "Rear curtain", "Slow sync" and "Slow rear-curtain sync".
///
/// # Examples
///
/// ```
/// use raw_files::FlashSync;
///
/// assert_eq!(FlashSync::FrontCurtain.name(), "Front curtain");
/// assert_eq!(FlashSync::SlowRearCurtain.to_string(), "Slow rear-curtain sync");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FlashSync {
    /// The flash fires as the exposure begins: front-curtain sync, the
    /// usual setting. Nikon's `NORMAL`, and its red-eye reduction
    /// (`RED-EYE`), which also gives
    /// [`red_eye_reduction`](Flash::red_eye_reduction).
    FrontCurtain,
    /// The flash fires as the exposure ends: rear-curtain sync. Nikon's
    /// `REAR`, and Canon's second-curtain sync.
    RearCurtain,
    /// The flash fires as the exposure begins, with a slow shutter speed
    /// for the background: slow sync. Nikon's `SLOW`.
    Slow,
    /// The flash fires as the exposure ends, with a slow shutter speed for
    /// the background. Nikon's `REAR SLOW`.
    SlowRearCurtain,
}

impl FlashSync {
    /// The sync's name, for an information panel: "Front curtain", "Rear
    /// curtain", "Slow sync" or "Slow rear-curtain sync".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            FlashSync::FrontCurtain => "Front curtain",
            FlashSync::RearCurtain => "Rear curtain",
            FlashSync::Slow => "Slow sync",
            FlashSync::SlowRearCurtain => "Slow rear-curtain sync",
        }
    }
}

impl fmt::Display for FlashSync {
    /// Writes [`name`](FlashSync::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
