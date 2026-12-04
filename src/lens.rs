// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lens a picture was taken with.
//!
//! A file describes its lens by what the lens reported to the camera: an
//! identifier that says which lens it is, its maker and model as texts,
//! its serial number, the range of focal lengths it covers with the widest
//! aperture at each end, and its firmware's version. [`Lens`] holds them as
//! the file records them, and [`Metadata::lens`](crate::Metadata::lens)
//! gives it for a file. [`LensIdentifier`] is the identifier, in one
//! variant for each maker and mount, and [`FirmwareVersion`] the version,
//! as two numbers.
//!
//! From the identifier, raw-files names the lenses its table of lenses
//! holds: [`Lens::make`] gives the lens's maker and [`Lens::model`] the
//! name its maker sells it under, such as `AF-S NIKKOR 50mm f/1.4G`.
//!
//! Every value is optional. A file may not record it, or may record it in
//! a way that cannot be read, such as a tag of the wrong type; either way
//! the value is `None`, and the others are unaffected.
//!
//! A program that uses raw-files can build a [`Lens`] for its own tests,
//! without a camera file, through its `with_…` methods. [`Lens`]'s docs
//! show how.

use crate::camera::Make;
use crate::rational::Rational;

/// The lens a picture was taken with, as the file describes it: its maker
/// and model as the file records them, the identifier that says which lens
/// it is, its serial number, its range of focal lengths with the widest
/// aperture at each end, and its firmware's version; and its maker and the
/// name it is sold under, as raw-files reads them from the identifier.
///
/// A prime lens has the same shortest and longest focal length. A camera
/// with a fixed lens may describe it by its ranges alone, with no model.
///
/// Every value is `None` when the file does not record it or records it in
/// a way that cannot be read; a file that describes no lens gives a lens
/// with every value `None`. Focal lengths are in millimeters, the lens's
/// actual ones, not their 35 mm equivalents; apertures are f-numbers. Both
/// are fractions as stored, and a zero, which a file writes for a value it
/// does not know, is read as `None`, unless the file is a Nikon one whose
/// Exif gives none of the four: they are then read from Nikon's
/// MakerNote.
///
/// `Lens::default()` is an empty one, with every value `None`. A caller's
/// tests start from it and set the values they need with the `with_…`
/// methods, such as [`with_recorded_model`](Self::with_recorded_model),
/// each named after the method that reads the value back and each replacing
/// any value set before. The empty `Lens` is the start of every chain. Two
/// lenses are equal when every getter gives the same value for both.
///
/// The `with_…` methods store each value as given. A text is not trimmed or
/// otherwise changed, and a model made only of `-` characters is kept,
/// though the readers leave such a model out of a file: they clean a file's
/// text before they store it, and a test gets back what it wrote. A text
/// may be a `&str`, which is copied, or a `String`, which is moved.
///
/// # Examples
///
/// The lens's name and its range of focal lengths, such as
/// `NIKKOR Z 14-30mm f/4 S` and `14-30 mm`, each when the file records it:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// let lens = file.metadata().lens();
/// if let Some(name) = lens.recorded_model() {
///     println!("lens: {name}");
/// }
/// if let (Some(min), Some(max)) = (lens.min_focal_length(), lens.max_focal_length()) {
///     println!("focal lengths: {}-{} mm", min.to_f64(), max.to_f64());
/// }
/// # Ok(())
/// # }
/// ```
///
/// A program's tests build a camera's fixed 9-72 mm f/2.8-4.5 lens, which
/// its files describe by the range alone, and a lens described by its name
/// alone:
///
/// ```
/// use raw_files::{Lens, Rational};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let fixed = Lens::default()
///     .with_min_focal_length(Rational::new(90, 10)?)
///     .with_max_focal_length(Rational::new(720, 10)?)
///     .with_f_number_at_min_focal_length(Rational::new(28, 10)?)
///     .with_f_number_at_max_focal_length(Rational::new(45, 10)?);
/// assert_eq!(fixed.recorded_model(), None);
/// assert_eq!(fixed.min_focal_length(), Some(Rational::new(90, 10)?));
/// assert_eq!(fixed.max_focal_length(), Some(Rational::new(720, 10)?));
/// assert_eq!(fixed.f_number_at_min_focal_length(), Some(Rational::new(28, 10)?));
/// assert_eq!(fixed.f_number_at_max_focal_length(), Some(Rational::new(45, 10)?));
///
/// let named = Lens::default().with_recorded_model("NIKKOR Z 14-30mm f/4 S");
/// assert_eq!(named.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
/// assert_eq!(named.min_focal_length(), None);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Lens {
    pub(crate) recorded_make: Option<String>,
    pub(crate) recorded_model: Option<String>,
    pub(crate) serial_number: Option<String>,
    pub(crate) min_focal_length: Option<Rational>,
    pub(crate) max_focal_length: Option<Rational>,
    pub(crate) f_number_at_min_focal_length: Option<Rational>,
    pub(crate) f_number_at_max_focal_length: Option<Rational>,
    pub(crate) firmware: Option<FirmwareVersion>,
    pub(crate) identifier: Option<LensIdentifier>,
}

impl Lens {
    /// Whether the lens has a range: whether any of its four fractions, the
    /// shortest and longest focal length and the f-number at each, is
    /// known.
    pub(crate) fn has_range(&self) -> bool {
        self.min_focal_length.is_some()
            || self.max_focal_length.is_some()
            || self.f_number_at_min_focal_length.is_some()
            || self.f_number_at_max_focal_length.is_some()
    }

    /// Replaces the lens's range with `range`: the shortest and longest
    /// focal length, then the f-number at each, the order in which the Exif
    /// LensSpecification and Nikon's Lens tag store them. Every other value
    /// is kept.
    pub(crate) fn set_range(&mut self, range: [Option<Rational>; 4]) {
        [
            self.min_focal_length,
            self.max_focal_length,
            self.f_number_at_min_focal_length,
            self.f_number_at_max_focal_length,
        ] = range;
    }

    /// The lens's maker as the file records it: the Exif LensMake, cleaned
    /// of padding by the reader as every text value is, or as given to
    /// [`with_recorded_make`](Self::with_recorded_make).
    pub fn recorded_make(&self) -> Option<&str> {
        self.recorded_make.as_deref()
    }

    /// The lens's model as the file records it, such as
    /// `NIKKOR Z 14-30mm f/4 S`: the Exif LensModel, cleaned of padding by
    /// the reader as every text value is, or as given to
    /// [`with_recorded_model`](Self::with_recorded_model). In a file, a
    /// model made only of `-` characters, which Sony writes for a manual
    /// lens, names no lens and is read as `None`.
    pub fn recorded_model(&self) -> Option<&str> {
        self.recorded_model.as_deref()
    }

    /// The lens's serial number, as the text the file records.
    pub fn serial_number(&self) -> Option<&str> {
        self.serial_number.as_deref()
    }

    /// The shortest focal length of the lens, in millimeters, as stored,
    /// such as 140/10 for 14 mm.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`, unless the file is a Nikon one whose Exif gives none of the
    /// lens's four range values: the four are then read from Nikon's
    /// MakerNote.
    pub fn min_focal_length(&self) -> Option<Rational> {
        self.min_focal_length
    }

    /// The longest focal length of the lens, in millimeters, as stored;
    /// equal to the shortest on a prime lens.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`, unless the file is a Nikon one whose Exif gives none of the
    /// lens's four range values: the four are then read from Nikon's
    /// MakerNote.
    pub fn max_focal_length(&self) -> Option<Rational> {
        self.max_focal_length
    }

    /// The widest aperture at the shortest focal length, as an f-number
    /// stored as a fraction, such as 400/100 for f/4.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`, unless the file is a Nikon one whose Exif gives none of the
    /// lens's four range values: the four are then read from Nikon's
    /// MakerNote.
    pub fn f_number_at_min_focal_length(&self) -> Option<Rational> {
        self.f_number_at_min_focal_length
    }

    /// The widest aperture at the longest focal length, as an f-number
    /// stored as a fraction; on a lens whose aperture does not change as
    /// it zooms, the same as at the shortest.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`, unless the file is a Nikon one whose Exif gives none of the
    /// lens's four range values: the four are then read from Nikon's
    /// MakerNote.
    pub fn f_number_at_max_focal_length(&self) -> Option<Rational> {
        self.f_number_at_max_focal_length
    }

    /// The version of the lens's firmware, as the lens reports it to the
    /// camera, such as 1.01.
    ///
    /// A Nikon Z lens on a Nikon body gives one, from Nikon's LensData,
    /// decrypted. So does an E-mount lens on a Sony body, from a record
    /// Sony enciphers, 0x940C. [`FirmwareVersion`] says how its two numbers
    /// are read.
    ///
    /// `None` where the file records no version that raw-files reads:
    ///
    /// - a lens of another mount, such as an F-mount or an A-mount lens,
    ///   and a file of another maker's camera, but for the Sony-built
    ///   Hasselblad Lunar's;
    /// - a Nikon file that gives no key to decrypt LensData with;
    /// - a Nikon file whose LensData records an F-mount lens too, or
    ///   another focal length than Exif's. A Z lens behind a teleconverter,
    ///   which no measured file shows, may be such a one;
    /// - a Sony file whose 0x940C records a lens number that no second
    ///   record confirms, as on every ILCE-7M5's and ILCE-1M2's measured
    ///   file;
    /// - a file that does not hold the record, as the NEX-3's, NEX-5's and
    ///   NEX-C3's;
    /// - a record that holds no lens number, as with a manual lens, and on
    ///   most of the ILCE-7RM2's measured files;
    /// - a version of 0, which no measured file holds.
    pub fn firmware(&self) -> Option<FirmwareVersion> {
        self.firmware
    }

    /// The identifier the file records for the lens, as recorded: what the
    /// lens reports to the camera to say which lens it is.
    ///
    /// Nikon's and Sony's files give one, raw files and JPEGs alike, from
    /// the MakerNote. [`LensIdentifier`] says what each maker records.
    /// Some of it is enciphered or encrypted, and is read only where the
    /// file's own values check it.
    ///
    /// `None` where the file gives no identifier that raw-files reads:
    ///
    /// - a camera with a fixed lens, such as a Coolpix or a Cyber-shot, and
    ///   another maker's camera, but for the Sony-built Hasselblad Lunar's;
    /// - a Nikon D1, D1H or D1X, which records no LensData, and a Nikon 1,
    ///   whose LensData holds no identifier raw-files reads;
    /// - a Nikon file whose LensData is of a version raw-files does not
    ///   know, or that gives no key to decrypt it with;
    /// - a Nikon file whose lens reports nothing, such as one with no CPU;
    /// - an F-mount lens with no lens type recorded, or whose range
    ///   disagrees with the one the MakerNote records in the clear;
    /// - an F-mount lens whose LensData is encrypted, where the MakerNote
    ///   records no range in the clear;
    /// - a Z lens whose LensData records an F-mount lens too, or another
    ///   focal length than Exif's. A Z lens behind a teleconverter, which
    ///   no measured file shows, may be such a one;
    /// - an E-mount lens whose number no second record confirms, as on
    ///   every ILCE-7M5's and ILCE-1M2's measured file, or whose file does
    ///   not hold the record, as the NEX-3's, NEX-5's and NEX-C3's;
    /// - an E-mount body's record that holds no lens number, as with a
    ///   manual lens, and on most of the ILCE-7RM2's measured files;
    /// - a Sony A-mount body's file that records no A-mount lens number, or
    ///   65535 for it, which no public file of such a body shows;
    /// - a file with no MakerNote that raw-files can read.
    ///
    /// # Examples
    ///
    /// Two files taken with the same lens, where both say which it was:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let a = CameraFile::open("a.nef")?;
    /// let b = CameraFile::open("b.nef")?;
    /// let lens = a.metadata().lens().identifier();
    /// if lens.is_some() && lens == b.metadata().lens().identifier() {
    ///     println!("the same lens, as far as the files say");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn identifier(&self) -> Option<LensIdentifier> {
        self.identifier
    }

    /// The lens's maker, such as [`Make::Nikon`], from raw-files' table of
    /// lenses, by the [`identifier`](Self::identifier). It comes from the
    /// same row as [`model`](Self::model), so the two are `Some` together
    /// and `None` together.
    ///
    /// It is the maker the table gives, not the text the file records,
    /// which [`recorded_make`](Self::recorded_make) gives. So a lens of a
    /// maker that makes no camera raw-files has read has its maker too,
    /// such as [`Make::Sigma`].
    ///
    /// `None` when [`model`](Self::model) is: see there.
    ///
    /// It is read each time it is asked for, from what
    /// [`with_identifier`](Self::with_identifier) sets, and has no `with_…`
    /// method of its own: a test sets the identifier of a lens the table
    /// holds, and gets the maker that a file with that identifier gives.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Lens, LensIdentifier, Make};
    ///
    /// let lens = Lens::default().with_identifier(LensIdentifier::NikonF([
    ///     0x9E, 0x38, 0x11, 0x29, 0x34, 0x3C, 0x4B, 0x06,
    /// ]));
    /// assert_eq!(lens.make(), Some(Make::Sigma));
    /// assert_eq!(lens.model(), Some("8-16mm F4.5-5.6 DC HSM"));
    ///
    /// // A recorded maker is not the table's.
    /// let recorded = Lens::default().with_recorded_make("NIKON");
    /// assert_eq!(recorded.make(), None);
    /// ```
    pub fn make(&self) -> Option<Make> {
        self.row().map(|row| row.make)
    }

    /// The name the lens's maker sells it under, such as
    /// `AF-S DX NIKKOR 35mm f/1.8G`, from raw-files' table of lenses, by
    /// the [`identifier`](Self::identifier). It comes from the same row as
    /// [`make`](Self::make), so the two are `Some` together and `None`
    /// together.
    ///
    /// The name is spelled as its maker's page writes it, with its spaces
    /// and its case, and with a brand the maker writes inside it, such as
    /// NIKKOR. The company is not part of it: [`make`](Self::make) gives
    /// it.
    ///
    /// The table holds the lenses the
    /// [notes on lens names](https://github.com/kuolas/raw-files/blob/master/docs/formats/lens-names.md)
    /// list, each with a file that shows its identifier, a statement of
    /// which lens it is and the maker's document that gives its name. A row
    /// is found by the whole identifier, exactly as recorded, on any body:
    /// an identifier one byte off a row's is another lens's, and the table
    /// may give one name for several identifiers.
    ///
    /// The name is that of the lens a file and a statement showed for the
    /// identifier. Another lens that reports the same identifier, such as a
    /// lens of another maker or a later version, gets the same name. Once a
    /// file and a statement show such a lens, the row goes, and both lenses
    /// have no name. A program that must tell two lenses apart by what the
    /// files record compares [`identifier`](Self::identifier)s.
    ///
    /// `None` when:
    ///
    /// - the file gives no identifier, as
    ///   [`identifier`](Self::identifier) lists;
    /// - the table has no row for the identifier, as for most lenses: the
    ///   notes count the identifiers the files show with no row;
    /// - the identifier is a Sony A-mount number, always: several lenses,
    ///   or an adapter, may report one number, so it names no lens.
    ///
    /// It is never the recorded model in a name's place, and the recorded
    /// model fills no row: [`recorded_model`](Self::recorded_model) gives
    /// it.
    ///
    /// It is read each time it is asked for, from what
    /// [`with_identifier`](Self::with_identifier) sets, and has no `with_…`
    /// method of its own: a test sets the identifier of a lens the table
    /// holds, and gets the name that a file with that identifier gives.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Lens, LensIdentifier, Make};
    ///
    /// let lens = Lens::default().with_identifier(LensIdentifier::NikonF([
    ///     0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06,
    /// ]));
    /// assert_eq!(lens.make(), Some(Make::Nikon));
    /// assert_eq!(lens.model(), Some("AF-S NIKKOR 50mm f/1.4G"));
    ///
    /// // The MCU version one higher: an identifier the table does not hold.
    /// let other = Lens::default().with_identifier(LensIdentifier::NikonF([
    ///     0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA3, 0x06,
    /// ]));
    /// assert_eq!(other.model(), None);
    ///
    /// // A recorded model alone gives no name.
    /// let recorded = Lens::default().with_recorded_model("AF-S NIKKOR 50mm f/1.4G");
    /// assert_eq!(recorded.model(), None);
    /// ```
    ///
    /// A file's lens, by its maker and its name:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let lens = file.metadata().lens();
    /// if let (Some(make), Some(model)) = (lens.make(), lens.model()) {
    ///     println!("lens: {make} {model}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn model(&self) -> Option<&'static str> {
        self.row().map(|row| row.name)
    }

    /// The row of [`NAMES`] for the lens's identifier, or `None` for a lens
    /// with no identifier or one the table does not hold.
    fn row(&self) -> Option<&'static Name> {
        let identifier = self.identifier?;
        NAMES.iter().find(|row| row.identifier == identifier)
    }

    /// Sets the lens's maker as the file records it, in place of any set
    /// before; [`recorded_make`](Self::recorded_make) reads it.
    #[must_use]
    pub fn with_recorded_make(mut self, make: impl Into<String>) -> Self {
        self.recorded_make = Some(make.into());
        self
    }

    /// Sets the lens's model as the file records it, such as
    /// `NIKKOR Z 14-30mm f/4 S`, in place of any set before;
    /// [`recorded_model`](Self::recorded_model) reads it.
    #[must_use]
    pub fn with_recorded_model(mut self, model: impl Into<String>) -> Self {
        self.recorded_model = Some(model.into());
        self
    }

    /// Sets the lens's serial number, in place of any set before;
    /// [`serial_number`](Self::serial_number) reads it.
    #[must_use]
    pub fn with_serial_number(mut self, serial_number: impl Into<String>) -> Self {
        self.serial_number = Some(serial_number.into());
        self
    }

    /// Sets the shortest focal length of the lens, in millimeters, in place
    /// of any set before; [`min_focal_length`](Self::min_focal_length)
    /// reads it.
    #[must_use]
    pub fn with_min_focal_length(mut self, millimeters: Rational) -> Self {
        self.min_focal_length = Some(millimeters);
        self
    }

    /// Sets the longest focal length of the lens, in millimeters, in place
    /// of any set before; [`max_focal_length`](Self::max_focal_length)
    /// reads it.
    #[must_use]
    pub fn with_max_focal_length(mut self, millimeters: Rational) -> Self {
        self.max_focal_length = Some(millimeters);
        self
    }

    /// Sets the widest aperture at the shortest focal length, as an
    /// f-number, in place of any set before;
    /// [`f_number_at_min_focal_length`](Self::f_number_at_min_focal_length)
    /// reads it.
    #[must_use]
    pub fn with_f_number_at_min_focal_length(mut self, f_number: Rational) -> Self {
        self.f_number_at_min_focal_length = Some(f_number);
        self
    }

    /// Sets the widest aperture at the longest focal length, as an
    /// f-number, in place of any set before;
    /// [`f_number_at_max_focal_length`](Self::f_number_at_max_focal_length)
    /// reads it.
    #[must_use]
    pub fn with_f_number_at_max_focal_length(mut self, f_number: Rational) -> Self {
        self.f_number_at_max_focal_length = Some(f_number);
        self
    }

    /// Sets the version of the lens's firmware, in place of any set before;
    /// [`firmware`](Self::firmware) reads it.
    #[must_use]
    pub fn with_firmware(mut self, firmware: FirmwareVersion) -> Self {
        self.firmware = Some(firmware);
        self
    }

    /// Sets the identifier the file records for the lens, in place of any
    /// set before; [`identifier`](Self::identifier) reads it. It is stored
    /// as given, so a value no file gives, such as a Z lens number of 0, is
    /// kept.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Lens, LensIdentifier};
    ///
    /// let lens = Lens::default().with_identifier(LensIdentifier::SonyE(32824));
    /// assert_eq!(lens.identifier(), Some(LensIdentifier::SonyE(32824)));
    /// assert_ne!(lens, Lens::default());
    /// ```
    #[must_use]
    pub fn with_identifier(mut self, identifier: LensIdentifier) -> Self {
        self.identifier = Some(identifier);
        self
    }
}

/// The identifier a file records for its lens: what the lens reports to the
/// camera to say which lens it is. [`Lens::identifier`] gives it.
///
/// Each variant is the identifier of one maker's bodies and one mount, as
/// the file records it. The lens reports it, so one lens can be told on
/// several bodies: a 70-300 mm lens gives the same on a D600, a D7200 and,
/// through the FTZ adapter, a Z 9. Two identifiers may differ in one byte
/// alone, and several lenses may share one.
///
/// It has no text form, since no one form is the obvious one. A program
/// matches on it, or looks a lens up by it in a table of its own.
///
/// `LensIdentifier` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm: a maker or a mount adds a variant. It orders as its variants are
/// listed, then by the value each holds. A new variant is added after the
/// existing ones, so an order once observed holds. An identifier has no
/// empty state, so there is no `default()`.
///
/// # Examples
///
/// The name a program's own table has for a lens:
///
/// ```
/// use raw_files::{Lens, LensIdentifier};
///
/// fn name(identifier: LensIdentifier) -> Option<&'static str> {
///     match identifier {
///         LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]) => {
///             Some("AF-S NIKKOR 50mm f/1.4G")
///         }
///         LensIdentifier::SonyE(32824) => Some("FE 50mm F1.8"),
///         _ => None,
///     }
/// }
///
/// let lens = Lens::default().with_identifier(LensIdentifier::SonyE(32824));
/// assert_eq!(lens.identifier().and_then(name), Some("FE 50mm F1.8"));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LensIdentifier {
    /// An F-mount lens on a Nikon body: eight bytes, the seven of
    /// LensData's identity and the lens type of MakerNote tag 0x0083.
    ///
    /// | Byte | What it holds |
    /// |---|---|
    /// | 0 | the lens number |
    /// | 1 | the f-stops |
    /// | 2 | the shortest focal length |
    /// | 3 | the longest focal length |
    /// | 4 | the widest aperture at the shortest focal length |
    /// | 5 | the widest aperture at the longest focal length |
    /// | 6 | the MCU version |
    /// | 7 | the lens type |
    ///
    /// A byte b of a focal length stands for 5 · 2^(b / 24) mm, and one of
    /// an aperture for an f-number of 2^(b / 24), both rounded.
    ///
    /// Four bits of the lens type, counted from the lowest, bit 0, stand
    /// for what a lens's name says too: bit 1 for a D lens, bit 2 a G lens,
    /// bit 3 VR and bit 6 an E lens. Files that also record the lens's
    /// model show `G`, `VR` and `E`. `D` is documented only, by ExifTool's
    /// tag documentation. raw-files describes no other bit.
    ///
    /// ExifTool's documentation makes its key of a Nikon lens from the same
    /// eight values in the same order. So a program's table keyed that way
    /// lines up with these bytes.
    NikonF([u8; 8]),
    /// A Z-mount lens on a Nikon body: its number, which LensData 08xx
    /// records.
    NikonZ(u16),
    /// An E-mount lens on a Sony body: its number, which Sony's enciphered
    /// 0x940C records and a second record confirms.
    SonyE(u16),
    /// A lens a Sony body names by an A-mount lens number, MakerNote tag
    /// 0xB027: an A-mount lens's number, or an adapter's. One public file,
    /// an ILCE-7SM2's, holds 61213, an adapter's.
    ///
    /// Several lenses may share one number: ExifTool's documentation says
    /// that a lens and its later version may.
    SonyA(u32),
}

/// The version of a piece of firmware, such as a lens's: two numbers, the
/// major and the minor, such as 1 and 1 for the version a person reads as
/// 1.01.
///
/// A file stores the version as a 16-bit number, and raw-files reads its
/// high byte as the major number and its low byte as the minor, as stored.
/// The files hold 0x0100 and 0x0101 for Nikon's lenses, and 0x0100 to
/// 0x0500 for Sony's, and no documentation says which byte is which, nor
/// whether a minor number of 10 is stored as 0x0A or as 0x10, so
/// `FirmwareVersion` has no text form of its own.
///
/// Versions order by the major number, then the minor, so 1.01 comes
/// before 1.10 and 2.00. A version has no empty state, so there is no
/// `default()`.
///
/// # Examples
///
/// A lens's firmware printed with the minor number in two digits, one form
/// a caller may choose:
///
/// ```
/// use raw_files::{FirmwareVersion, Lens};
///
/// let lens = Lens::default().with_firmware(FirmwareVersion { major: 1, minor: 1 });
/// if let Some(FirmwareVersion { major, minor }) = lens.firmware() {
///     assert_eq!(format!("{major}.{minor:02}"), "1.01");
/// }
/// assert!(FirmwareVersion { major: 1, minor: 1 } < FirmwareVersion { major: 1, minor: 10 });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FirmwareVersion {
    /// The major number, the high byte as stored.
    pub major: u8,
    /// The minor number, the low byte as stored.
    pub minor: u8,
}

/// One lens's name, as its maker sells it, by the identifier its files
/// record.
struct Name {
    /// The whole identifier, as [`Lens::identifier`] gives it.
    identifier: LensIdentifier,
    /// The lens's maker.
    make: Make,
    /// The name, as its maker's page writes it, without the company, such
    /// as `AF-S DX NIKKOR 35mm f/1.8G`.
    name: &'static str,
}

/// The name of every lens raw-files names, by its identifier, in the order
/// the notes on lens names (`docs/formats/lens-names.md`) list them: the
/// F-mount lenses on Nikon bodies, then the E-mount lenses on Sony bodies.
/// The notes record, for every row, the files that show its identifier, who
/// says which lens it is and the maker's document that gives its name, and
/// a row needs all three
/// ([the decision to take names as their makers write them](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr022-names-as-their-makers-write-them.md),
/// ADR022). Each name is copied from the notes as they write it, its spaces
/// plain U+0020 spaces; each row's comment names the maker's document.
///
/// No row is keyed by a Sony A-mount number, and no byte of an identifier
/// is left out of its key.
static NAMES: &[Name] = &[
    // Nikon's product history of the 2000s, the lens's heading; no
    // product or download page of it was found.
    Name {
        identifier: LensIdentifier::NikonF([0x68, 0x42, 0x3C, 0x60, 0x2A, 0x3C, 0x6E, 0x06]),
        make: Make::Nikon,
        name: "AF Zoom-Nikkor 28-80mm f/3.3-5.6G",
    },
    // Nikon USA's product page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0x76, 0x58, 0x50, 0x50, 0x14, 0x14, 0x7A, 0x02]),
        make: Make::Nikon,
        name: "AF Nikkor 50mm f/1.8D",
    },
    // Nikon's download center, the lens's page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0x9A, 0x40, 0x2D, 0x53, 0x2C, 0x3C, 0x9C, 0x0E]),
        make: Make::Nikon,
        name: "AF-S DX NIKKOR 18-55mm f/3.5-5.6G VR",
    },
    // Sigma's product page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0x9E, 0x38, 0x11, 0x29, 0x34, 0x3C, 0x4B, 0x06]),
        make: Make::Sigma,
        name: "8-16mm F4.5-5.6 DC HSM",
    },
    // Nikon's download center, the lens's page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0x9E, 0x40, 0x2D, 0x6A, 0x2C, 0x3C, 0xA0, 0x0E]),
        make: Make::Nikon,
        name: "AF-S DX NIKKOR 18-105mm f/3.5-5.6G ED VR",
    },
    // Nikon's product page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0x9F, 0x58, 0x44, 0x44, 0x14, 0x14, 0xA1, 0x06]),
        make: Make::Nikon,
        name: "AF-S DX NIKKOR 35mm f/1.8G",
    },
    // Nikon USA's product page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0xA0, 0x40, 0x2D, 0x53, 0x2C, 0x3C, 0xCA, 0x8E]),
        make: Make::Nikon,
        name: "AF-P DX NIKKOR 18-55mm f/3.5-5.6G VR",
    },
    // Nikon's product page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]),
        make: Make::Nikon,
        name: "AF-S NIKKOR 50mm f/1.4G",
    },
    // Nikon USA's product page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0xA1, 0x40, 0x2D, 0x53, 0x2C, 0x3C, 0xCB, 0x86]),
        make: Make::Nikon,
        name: "AF-P DX NIKKOR 18-55mm f/3.5-5.6G",
    },
    // Nikon's product page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0xAB, 0x44, 0x5C, 0x8E, 0x34, 0x3C, 0xD6, 0xCE]),
        make: Make::Nikon,
        name: "AF-P NIKKOR 70-300mm f/4.5-5.6E ED VR",
    },
    // Nikon's download center, the lens's page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0xAC, 0x38, 0x53, 0x8E, 0x34, 0x3C, 0xAE, 0x0E]),
        make: Make::Nikon,
        name: "AF-S DX NIKKOR 55-300mm f/4.5-5.6G ED VR",
    },
    // Nikon's product page, its title.
    Name {
        identifier: LensIdentifier::NikonF([0xB1, 0x48, 0x48, 0x48, 0x24, 0x24, 0xB3, 0x06]),
        make: Make::Nikon,
        name: "AF-S DX Micro NIKKOR 40mm f/2.8G",
    },
    // Sony's photo gallery, the lens's page, its title.
    Name {
        identifier: LensIdentifier::SonyE(32813),
        make: Make::Sony,
        name: "FE 28-70 mm F3.5-5.6 OSS",
    },
    // Sony's photo gallery, the lens's page, its title.
    Name {
        identifier: LensIdentifier::SonyE(32824),
        make: Make::Sony,
        name: "FE 50mm F1.8",
    },
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::hash::{Hash, Hasher};

    use super::*;
    use crate::testing::{all_makes, format_notes, fraction, z_lens};

    /// The hash of `value`, by std's default hasher.
    fn hash_of(value: &impl Hash) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    /// An F-mount identifier, as the notes on lens names give my own
    /// AF-S NIKKOR 50mm f/1.4G.
    const F_MOUNT: LensIdentifier =
        LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]);

    #[test]
    fn lenses_that_differ_in_one_value_are_unequal_and_hash_apart() {
        let lenses = [
            z_lens(),
            z_lens().with_recorded_make("x"),
            z_lens().with_recorded_model("x"),
            z_lens().with_serial_number("x"),
            z_lens().with_min_focal_length(fraction(1, 1)),
            z_lens().with_max_focal_length(fraction(1, 1)),
            z_lens().with_f_number_at_min_focal_length(fraction(1, 1)),
            z_lens().with_f_number_at_max_focal_length(fraction(1, 1)),
            z_lens().with_firmware(FirmwareVersion { major: 2, minor: 0 }),
            z_lens().with_identifier(F_MOUNT),
        ];
        for (i, a) in lenses.iter().enumerate() {
            for (j, b) in lenses.iter().enumerate() {
                assert_eq!(a == b, i == j, "{i} {j}");
                assert_eq!(hash_of(a) == hash_of(b), i == j, "the hash, {i} {j}");
            }
        }
        // A file's lens is not one built without its identifier.
        assert_ne!(Lens::default().with_identifier(F_MOUNT), Lens::default());
    }

    #[test]
    fn each_kind_of_identifier_reads_back_as_set() {
        let identifiers = [
            F_MOUNT,
            LensIdentifier::NikonZ(0xE002),
            LensIdentifier::SonyE(32824),
            LensIdentifier::SonyA(61213),
            // Stored as given, though no file gives them.
            LensIdentifier::NikonF([0; 8]),
            LensIdentifier::NikonZ(0),
            LensIdentifier::SonyE(0),
            LensIdentifier::SonyA(65535),
        ];
        for identifier in identifiers {
            let lens = Lens::default().with_identifier(identifier);
            assert_eq!(lens.identifier(), Some(identifier));
        }
        // One number is another identifier in each variant that holds it.
        assert_ne!(LensIdentifier::NikonZ(1), LensIdentifier::SonyE(1));
        assert_ne!(LensIdentifier::SonyE(1), LensIdentifier::SonyA(1));
    }

    #[test]
    fn identifiers_order_by_variant_then_by_value() {
        let ordered = [
            LensIdentifier::NikonF([0, 0, 0, 0, 0, 0, 0, 1]),
            LensIdentifier::NikonF([0, 1, 0, 0, 0, 0, 0, 0]),
            LensIdentifier::NikonF([0xFF; 8]),
            LensIdentifier::NikonZ(1),
            LensIdentifier::NikonZ(0xE002),
            LensIdentifier::SonyE(1),
            LensIdentifier::SonyE(50503),
            LensIdentifier::SonyA(0),
            LensIdentifier::SonyA(61213),
        ];
        for pair in ordered.windows(2) {
            assert!(pair[0] < pair[1], "{pair:?}");
        }
    }

    #[test]
    fn default_lens_is_empty() {
        let lens = Lens::default();
        assert_eq!(lens.recorded_make(), None);
        assert_eq!(lens.recorded_model(), None);
        assert_eq!(lens.serial_number(), None);
        assert_eq!(lens.min_focal_length(), None);
        assert_eq!(lens.max_focal_length(), None);
        assert_eq!(lens.f_number_at_min_focal_length(), None);
        assert_eq!(lens.f_number_at_max_focal_length(), None);
        assert_eq!(lens.firmware(), None);
        assert_eq!(lens.identifier(), None);
        assert!(!lens.has_range());
    }

    #[test]
    fn a_z_lens_reads_back_exactly() {
        let lens = z_lens();
        assert_eq!(lens.recorded_make(), Some("Nikon"));
        assert_eq!(lens.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
        assert_eq!(lens.serial_number(), Some("20012345"));
        assert_eq!(lens.min_focal_length(), Some(fraction(140, 10)));
        assert_eq!(lens.max_focal_length(), Some(fraction(300, 10)));
        assert_eq!(
            lens.f_number_at_min_focal_length(),
            Some(fraction(400, 100))
        );
        assert_eq!(
            lens.f_number_at_max_focal_length(),
            Some(fraction(400, 100))
        );
        assert_eq!(
            lens.firmware(),
            Some(FirmwareVersion { major: 1, minor: 1 })
        );
        assert_eq!(lens.identifier(), Some(LensIdentifier::NikonZ(2)));
        // As stored, not reduced: 140/10 is not 14/1.
        assert_ne!(lens.min_focal_length(), Some(fraction(14, 1)));
    }

    #[test]
    fn firmware_versions_order_by_major_then_minor() {
        let version = |major, minor| FirmwareVersion { major, minor };
        let ordered = [
            version(0, 255),
            version(1, 0),
            version(1, 1),
            version(1, 10),
            version(2, 0),
        ];
        for pair in ordered.windows(2) {
            assert!(pair[0] < pair[1], "{pair:?}");
        }
    }

    #[test]
    fn a_fixed_lens_described_by_its_ranges_alone() {
        let lens = Lens::default()
            .with_min_focal_length(fraction(90, 10))
            .with_max_focal_length(fraction(720, 10))
            .with_f_number_at_min_focal_length(fraction(28, 10))
            .with_f_number_at_max_focal_length(fraction(45, 10));
        assert_eq!(lens.recorded_model(), None);
        assert_eq!(lens.min_focal_length(), Some(fraction(90, 10)));
        assert_eq!(lens.max_focal_length(), Some(fraction(720, 10)));
        assert_eq!(lens.f_number_at_min_focal_length(), Some(fraction(28, 10)));
        assert_eq!(lens.f_number_at_max_focal_length(), Some(fraction(45, 10)));
    }

    #[test]
    fn a_lens_has_a_range_when_any_of_its_four_fractions_is_known() {
        let value = fraction(1, 1);
        // A lens named but with no range, as the Nikon 1 J1's Exif tags
        // describe it (public sample 2956).
        assert!(!Lens::default().with_recorded_model("x").has_range());
        let ranges = [
            Lens::default().with_min_focal_length(value),
            Lens::default().with_max_focal_length(value),
            Lens::default().with_f_number_at_min_focal_length(value),
            Lens::default().with_f_number_at_max_focal_length(value),
        ];
        for (place, lens) in ranges.into_iter().enumerate() {
            assert!(lens.has_range(), "value {place}");
        }
    }

    #[test]
    fn setting_a_range_replaces_the_four_values_in_order_and_keeps_the_texts() {
        // Four values that differ from each other, so that any two swapped
        // are caught, and from the Z lens's, so that one left unset is.
        let range = [
            Some(fraction(240, 10)),
            Some(fraction(700, 10)),
            Some(fraction(28, 10)),
            Some(fraction(40, 10)),
        ];
        let mut lens = z_lens();
        lens.set_range(range);
        assert_eq!(
            lens,
            Lens {
                min_focal_length: range[0],
                max_focal_length: range[1],
                f_number_at_min_focal_length: range[2],
                f_number_at_max_focal_length: range[3],
                ..z_lens()
            }
        );
        // A range of nothing leaves the texts alone.
        lens.set_range([None; 4]);
        assert!(!lens.has_range());
        assert_eq!(lens.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
    }

    #[test]
    fn each_lens_builder_sets_its_own_value_and_no_other() {
        let one = fraction(1, 1);
        // From the empty lens, and from a full one whose every value
        // differs from the one set, so that a builder writing another
        // value, or clearing one, is caught. The expected value is built
        // field by field, not through the builders.
        for start in [Lens::default(), z_lens()] {
            let cases = [
                (
                    start.clone().with_recorded_make("x"),
                    Lens {
                        recorded_make: Some("x".to_owned()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_recorded_model("x"),
                    Lens {
                        recorded_model: Some("x".to_owned()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_serial_number("x"),
                    Lens {
                        serial_number: Some("x".to_owned()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_min_focal_length(one),
                    Lens {
                        min_focal_length: Some(one),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_max_focal_length(one),
                    Lens {
                        max_focal_length: Some(one),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_f_number_at_min_focal_length(one),
                    Lens {
                        f_number_at_min_focal_length: Some(one),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_f_number_at_max_focal_length(one),
                    Lens {
                        f_number_at_max_focal_length: Some(one),
                        ..start.clone()
                    },
                ),
                (
                    start
                        .clone()
                        .with_firmware(FirmwareVersion { major: 2, minor: 0 }),
                    Lens {
                        firmware: Some(FirmwareVersion { major: 2, minor: 0 }),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_identifier(F_MOUNT),
                    Lens {
                        identifier: Some(F_MOUNT),
                        ..start.clone()
                    },
                ),
            ];
            for (place, (built, expected)) in cases.into_iter().enumerate() {
                assert_eq!(built, expected, "builder {place} from {start:?}");
            }
        }
    }

    #[test]
    fn a_lens_keeps_its_texts_as_given() {
        // Neither trimmed nor left out, as the readers would a file's.
        let lens = Lens::default()
            .with_recorded_make("  padded  ")
            .with_recorded_model("----")
            .with_serial_number("");
        assert_eq!(lens.recorded_make(), Some("  padded  "));
        assert_eq!(lens.recorded_model(), Some("----"));
        assert_eq!(lens.serial_number(), Some(""));
    }

    #[test]
    fn a_lens_moves_an_owned_text_rather_than_copy_it() {
        let make = String::from("Nikon");
        let model = String::from("NIKKOR Z 14-30mm f/4 S");
        let serial_number = String::from("20012345");
        let addresses = [make.as_ptr(), model.as_ptr(), serial_number.as_ptr()];
        let lens = Lens::default()
            .with_recorded_make(make)
            .with_recorded_model(model)
            .with_serial_number(serial_number);
        let texts = [
            lens.recorded_make(),
            lens.recorded_model(),
            lens.serial_number(),
        ];
        assert_eq!(
            texts,
            [
                Some("Nikon"),
                Some("NIKKOR Z 14-30mm f/4 S"),
                Some("20012345")
            ]
        );
        // The very texts given, not copies of them.
        assert_eq!(texts.map(|text| text.map(str::as_ptr)), addresses.map(Some));
    }

    #[test]
    fn a_later_lens_value_replaces_an_earlier_one() {
        let one = fraction(1, 1);
        let lens = Lens::default()
            .with_recorded_make("A")
            .with_recorded_model("A")
            .with_serial_number("A")
            .with_min_focal_length(one)
            .with_max_focal_length(one)
            .with_f_number_at_min_focal_length(one)
            .with_f_number_at_max_focal_length(one)
            .with_firmware(FirmwareVersion { major: 9, minor: 9 })
            .with_identifier(F_MOUNT);
        // The Z lens's values, each set after an earlier one.
        let lens = lens
            .with_recorded_make("Nikon")
            .with_recorded_model("NIKKOR Z 14-30mm f/4 S")
            .with_serial_number("20012345")
            .with_min_focal_length(fraction(140, 10))
            .with_max_focal_length(fraction(300, 10))
            .with_f_number_at_min_focal_length(fraction(400, 100))
            .with_f_number_at_max_focal_length(fraction(400, 100))
            .with_firmware(FirmwareVersion { major: 1, minor: 1 })
            .with_identifier(LensIdentifier::NikonZ(2));
        assert_eq!(lens, z_lens());
    }

    /// The lens of `identifier`, every other value unset.
    fn lens_of(identifier: LensIdentifier) -> Lens {
        Lens::default().with_identifier(identifier)
    }

    /// Every identifier one step from `identifier` in one of its values:
    /// each byte of an F-mount identifier one higher and one lower, and a
    /// number one higher and one lower, each wrapping.
    fn neighbors(identifier: LensIdentifier) -> Vec<LensIdentifier> {
        match identifier {
            LensIdentifier::NikonF(bytes) => (0..bytes.len())
                .flat_map(|place| {
                    [1, u8::MAX].map(|step| {
                        let mut other = bytes;
                        other[place] = other[place].wrapping_add(step);
                        LensIdentifier::NikonF(other)
                    })
                })
                .collect(),
            LensIdentifier::NikonZ(number) => vec![
                LensIdentifier::NikonZ(number.wrapping_add(1)),
                LensIdentifier::NikonZ(number.wrapping_sub(1)),
            ],
            LensIdentifier::SonyE(number) => vec![
                LensIdentifier::SonyE(number.wrapping_add(1)),
                LensIdentifier::SonyE(number.wrapping_sub(1)),
            ],
            LensIdentifier::SonyA(number) => vec![
                LensIdentifier::SonyA(number.wrapping_add(1)),
                LensIdentifier::SonyA(number.wrapping_sub(1)),
            ],
        }
    }

    #[test]
    fn every_row_gives_its_maker_and_its_name_by_its_identifier() {
        for row in NAMES {
            let lens = lens_of(row.identifier);
            assert_eq!(lens.make(), Some(row.make), "{:?}", row.identifier);
            assert_eq!(lens.model(), Some(row.name), "{:?}", row.identifier);
        }
        // Two rows, set by hand, so that a table and a lookup that agree
        // with each other but not with the notes are caught.
        assert_eq!(lens_of(F_MOUNT).make(), Some(Make::Nikon));
        assert_eq!(lens_of(F_MOUNT).model(), Some("AF-S NIKKOR 50mm f/1.4G"));
        let fe_50 = lens_of(LensIdentifier::SonyE(32824));
        assert_eq!(fe_50.make(), Some(Make::Sony));
        assert_eq!(fe_50.model(), Some("FE 50mm F1.8"));
    }

    #[test]
    fn an_identifier_one_step_off_a_rows_gives_neither() {
        // No byte is left out of the key: a lens whose identifier differs
        // from a row's in one value alone, as a second production run's
        // MCU version may, is another lens until a file shows it.
        for row in NAMES {
            for other in neighbors(row.identifier) {
                if NAMES.iter().any(|row| row.identifier == other) {
                    continue;
                }
                let lens = lens_of(other);
                assert_eq!(lens.make(), None, "{other:?}");
                assert_eq!(lens.model(), None, "{other:?}");
            }
        }
    }

    #[test]
    fn a_sony_a_mount_number_gives_neither() {
        // The numbers of the E-mount rows, the three that newer bodies pair
        // with a text, and an adapter's: each names no lens.
        assert!(
            !NAMES
                .iter()
                .any(|row| matches!(row.identifier, LensIdentifier::SonyA(_))),
            "a row is keyed by an A-mount number"
        );
        for number in [32813, 32824, 24, 55, 128, 61213] {
            let lens = lens_of(LensIdentifier::SonyA(number));
            assert_eq!(lens.make(), None, "{number}");
            assert_eq!(lens.model(), None, "{number}");
        }
    }

    #[test]
    fn the_maker_and_the_name_are_some_together() {
        // A promise of the docs, kept today because both read one row: it
        // fails if the two lookups are ever split and disagree.
        let mut lenses = vec![
            Lens::default(),
            z_lens(),
            Lens::default().with_recorded_make("NIKON"),
            Lens::default().with_recorded_model("AF-S NIKKOR 50mm f/1.4G"),
        ];
        for row in NAMES {
            lenses.push(lens_of(row.identifier));
            lenses.extend(neighbors(row.identifier).into_iter().map(lens_of));
        }
        for lens in lenses {
            assert_eq!(lens.make().is_some(), lens.model().is_some(), "{lens:?}");
        }
    }

    #[test]
    fn the_maker_and_the_name_are_read_from_the_identifier_each_time() {
        // A lens with no identifier has neither, whatever texts it records.
        let recorded = Lens::default()
            .with_recorded_make("NIKON")
            .with_recorded_model("AF-S NIKKOR 50mm f/1.4G");
        assert_eq!(recorded.make(), None);
        assert_eq!(recorded.model(), None);
        // The identifier names the lens, and the texts change nothing.
        let named = recorded.with_identifier(F_MOUNT);
        assert_eq!(named.model(), Some("AF-S NIKKOR 50mm f/1.4G"));
        // No name is kept beside the identifier: a new one gives its own,
        // and one the table does not hold gives none.
        let sigma = named.with_identifier(LensIdentifier::NikonF([
            0x9E, 0x38, 0x11, 0x29, 0x34, 0x3C, 0x4B, 0x06,
        ]));
        assert_eq!(sigma.make(), Some(Make::Sigma));
        assert_eq!(sigma.model(), Some("8-16mm F4.5-5.6 DC HSM"));
        let unnamed = sigma.with_identifier(LensIdentifier::NikonZ(2));
        assert_eq!(unnamed.make(), None);
        assert_eq!(unnamed.model(), None);
    }

    #[test]
    fn every_identifier_is_in_the_table_once() {
        // An identifier listed twice would give the first row's name and
        // hide the second's: one name per identifier.
        let mut seen = BTreeSet::new();
        for row in NAMES {
            assert!(
                seen.insert(row.identifier),
                "{:?} is listed twice",
                row.identifier
            );
        }
    }

    #[test]
    fn every_name_is_written_as_a_name_without_its_company() {
        // Not empty, with no space at either end and no two together, each
        // space a plain one, and holding no maker's name in any case: the
        // company is `make()`'s. A brand such as NIKKOR stays.
        for row in NAMES {
            let name = row.name;
            assert!(!name.is_empty(), "{:?}: an empty name", row.identifier);
            assert_eq!(name, name.trim(), "{name:?}: spaces at an end");
            assert!(!name.contains("  "), "{name:?}: two spaces together");
            assert!(
                name.chars().filter(|c| c.is_whitespace()).all(|c| c == ' '),
                "{name:?}: a space other than U+0020"
            );
            for make in all_makes() {
                assert!(
                    !name.to_lowercase().contains(&make.name().to_lowercase()),
                    "{name:?} holds the company {make}"
                );
            }
        }
    }

    /// The rows of the tables under the heading `## {heading}` of the notes
    /// on lens names whose first cell is a key, in their order: the key, as
    /// `key` reads it, and the row's sixth and seventh cells, the maker and
    /// the name. Each table of lenses has these two at the same places. A
    /// row whose first cell `is_key` says is no key, such as the header or
    /// a row of the table of documents, is skipped; one it says is a key
    /// that `key` cannot read fails, so that a mistyped row is not skipped.
    /// No cell before the name holds a `|`.
    fn rows_under(
        notes: &str,
        heading: &str,
        is_key: fn(&str) -> bool,
        key: fn(&str) -> Option<LensIdentifier>,
    ) -> Vec<(LensIdentifier, String, String)> {
        let mut rows = Vec::new();
        let mut inside = false;
        for line in notes.lines() {
            if let Some(title) = line.strip_prefix("## ") {
                inside = title == heading;
                continue;
            }
            if !inside || !line.starts_with('|') {
                continue;
            }
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let Some(&first) = cells.get(1).filter(|&&cell| is_key(cell)) else {
                continue;
            };
            let Some(identifier) = key(first) else {
                panic!("a row whose key does not read: {line}");
            };
            let (Some(make), Some(name)) = (cells.get(6), cells.get(7)) else {
                panic!("a row with fewer than seven cells: {line}");
            };
            rows.push((identifier, (*make).to_owned(), (*name).to_owned()));
        }
        assert!(!rows.is_empty(), "no rows under \"## {heading}\"");
        rows
    }

    /// Whether a first cell of section 3 is a key: a text in backticks.
    fn is_f_mount(cell: &str) -> bool {
        cell.starts_with('`')
    }

    /// An F-mount identifier as the notes write it: eight bytes, each two
    /// hexadecimal digits, separated by single spaces, in backticks.
    fn f_mount(cell: &str) -> Option<LensIdentifier> {
        let text = cell.strip_prefix('`')?.strip_suffix('`')?;
        let bytes: Vec<u8> = text
            .split(' ')
            .map(|byte| {
                let digits = byte.len() == 2 && byte.bytes().all(|b| b.is_ascii_hexdigit());
                digits.then(|| u8::from_str_radix(byte, 16).ok()).flatten()
            })
            .collect::<Option<_>>()?;
        Some(LensIdentifier::NikonF(bytes.try_into().ok()?))
    }

    /// Whether a first cell of section 4 is a key: it starts with a digit.
    fn is_e_mount(cell: &str) -> bool {
        cell.starts_with(|c: char| c.is_ascii_digit())
    }

    /// An E-mount lens's number as the notes write it: decimal digits
    /// alone.
    fn e_mount(cell: &str) -> Option<LensIdentifier> {
        if !cell.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        cell.parse().ok().map(LensIdentifier::SonyE)
    }

    #[test]
    fn the_table_holds_the_lenses_the_notes_list_in_their_order() {
        let Some(notes) = format_notes("lens-names.md") else {
            return;
        };
        let mut listed = rows_under(
            &notes,
            "3. F-mount lenses on Nikon bodies",
            is_f_mount,
            f_mount,
        );
        listed.extend(rows_under(
            &notes,
            "4. E-mount lenses on Sony bodies",
            is_e_mount,
            e_mount,
        ));
        let table: Vec<(LensIdentifier, String, String)> = NAMES
            .iter()
            .map(|row| {
                (
                    row.identifier,
                    row.make.name().to_owned(),
                    row.name.to_owned(),
                )
            })
            .collect();
        // Both ways, and in order: every row of the notes is a row of the
        // table with its maker and its name, and every row of the table a
        // row of the notes.
        assert_eq!(table, listed);
    }
}
