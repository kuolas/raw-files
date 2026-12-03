// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lens a picture was taken with.
//!
//! A file describes its lens by what the lens reported to the camera: its
//! maker and model as texts, its serial number, the range of focal lengths
//! it covers with the widest aperture at each end, and its firmware's
//! version. [`Lens`] holds them as the file records them, and
//! [`Metadata::lens`](crate::Metadata::lens) gives it for a file;
//! [`FirmwareVersion`] is the version, as two numbers.
//!
//! A file may also record an identifier that says which lens it was. The
//! crate-internal `LensIdentifier` holds it, and no public item gives it.
//!
//! Every value is optional. A file may not record it, or may record it in
//! a way that cannot be read, such as a tag of the wrong type; either way
//! the value is `None`, and the others are unaffected.
//!
//! A program that uses raw-files can build a [`Lens`] for its own tests,
//! without a camera file, through its `with_…` methods. [`Lens`]'s docs
//! show how.

use std::hash::{Hash, Hasher};

use crate::rational::Rational;

/// The lens a picture was taken with, as the file describes it: its maker
/// and model as the file records them, its serial number, its range of
/// focal lengths with the widest aperture at each end, and its firmware's
/// version.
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
#[derive(Clone, Debug, Default)]
pub struct Lens {
    pub(crate) recorded_make: Option<String>,
    pub(crate) recorded_model: Option<String>,
    pub(crate) serial_number: Option<String>,
    pub(crate) min_focal_length: Option<Rational>,
    pub(crate) max_focal_length: Option<Rational>,
    pub(crate) f_number_at_min_focal_length: Option<Rational>,
    pub(crate) f_number_at_max_focal_length: Option<Rational>,
    pub(crate) firmware: Option<FirmwareVersion>,
    /// The identifier the file records for the lens, which the lens's
    /// name will be looked up by. No getter gives it yet, so equality and
    /// the hash leave it out: a caller can build every lens it compares
    /// with.
    pub(crate) identifier: Option<LensIdentifier>,
}

impl PartialEq for Lens {
    fn eq(&self, other: &Self) -> bool {
        self.public_values() == other.public_values()
    }
}

impl Eq for Lens {}

impl Hash for Lens {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.public_values().hash(state);
    }
}

/// The values of a [`Lens`] that its getters give, in the order of its
/// fields: what equality and the hash compare.
type PublicLensValues<'a> = (
    &'a Option<String>,
    &'a Option<String>,
    &'a Option<String>,
    [Option<Rational>; 4],
    Option<FirmwareVersion>,
);

/// The identifier a file records for its lens: the bytes the maker's
/// MakerNote uses to say which lens it was, which a table of lenses is
/// keyed by. Each variant is one maker's and mount's identifier, as the
/// NEF and ARW notes describe it (`docs/formats/nef/makernote-and-metadata.md`,
/// section 7; `docs/formats/arw/makernote-and-metadata.md`, section 4).
///
/// Crate-internal: the lens's name read from it waits for a table of
/// raw-files' own, and until then nothing public gives the identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LensIdentifier {
    /// An F-mount lens on a Nikon body: LensData's seven identity bytes,
    /// the lens number, the f-stops, the shortest and longest focal
    /// length, the f-number at each and the MCU version, then the lens
    /// type byte of MakerNote tag 0x0083.
    NikonF([u8; 8]),
    /// A Z-mount lens on a Nikon body: the lens number LensData 08xx
    /// records at its bytes 48 and 49.
    NikonZ(u16),
    /// An E-mount lens on a Sony body: the lens number Sony's enciphered
    /// 0x940C records at its bytes 9 and 10, where a second record,
    /// 0x9050 or 0x9416, names the same number for an E-mount lens.
    SonyE(u16),
    /// A lens a Sony body names by MakerNote tag 0xB027, LensType: an
    /// A-mount lens, or one behind an adapter that reports such a number.
    /// 65535, which E-mount bodies record for every E-mount lens, gives
    /// none.
    SonyA(u32),
}

impl Lens {
    /// The values its getters give, which equality and the hash compare.
    /// It destructures the lens whole, so that a field added later must
    /// be named here, as compared or as left out.
    fn public_values(&self) -> PublicLensValues<'_> {
        let Self {
            recorded_make,
            recorded_model,
            serial_number,
            min_focal_length,
            max_focal_length,
            f_number_at_min_focal_length,
            f_number_at_max_focal_length,
            firmware,
            identifier: _,
        } = self;
        (
            recorded_make,
            recorded_model,
            serial_number,
            [
                *min_focal_length,
                *max_focal_length,
                *f_number_at_min_focal_length,
                *f_number_at_max_focal_length,
            ],
            *firmware,
        )
    }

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
    /// LensSpecification and Nikon's Lens tag store them. The recorded make
    /// and model and the serial number are kept.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{fraction, z_lens};

    /// The hash of `value`, by std's default hasher.
    fn hash_of(value: &impl Hash) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn a_lens_is_compared_by_its_getters_alone() {
        // The identifier, which no getter gives, plays no part.
        let identified = Lens {
            identifier: Some(LensIdentifier::NikonZ(0x0123)),
            ..z_lens()
        };
        assert_eq!(identified, z_lens());
        assert_eq!(hash_of(&identified), hash_of(&z_lens()));
        let other = Lens {
            identifier: Some(LensIdentifier::NikonF([1, 2, 3, 4, 5, 6, 7, 8])),
            ..Lens::default()
        };
        assert_eq!(other, Lens::default());
        assert_eq!(hash_of(&other), hash_of(&Lens::default()));
        // Every value a getter gives does.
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
        ];
        for (i, a) in lenses.iter().enumerate() {
            for (j, b) in lenses.iter().enumerate() {
                assert_eq!(a == b, i == j, "{i} {j}");
            }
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
            .with_firmware(FirmwareVersion { major: 9, minor: 9 });
        // The Z lens's values, each set after an earlier one.
        let lens = lens
            .with_recorded_make("Nikon")
            .with_recorded_model("NIKKOR Z 14-30mm f/4 S")
            .with_serial_number("20012345")
            .with_min_focal_length(fraction(140, 10))
            .with_max_focal_length(fraction(300, 10))
            .with_f_number_at_min_focal_length(fraction(400, 100))
            .with_f_number_at_max_focal_length(fraction(400, 100))
            .with_firmware(FirmwareVersion { major: 1, minor: 1 });
        assert_eq!(lens, z_lens());
    }
}
