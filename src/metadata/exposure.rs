// SPDX-License-Identifier: GPL-3.0-or-later

//! The exposure of a picture: [`Exposure`], and [`SubjectDistance`], how far
//! away its subject was.
//!
//! [`Metadata::exposure`](crate::Metadata::exposure) gives the `Exposure`
//! for a file, and [`Exposure::subject_distance`] the distance.

use crate::rational::{Rational, SignedRational};

/// The exposure of a picture: its sensitivity, how long and how wide the
/// lens was open, at what focal length, also in 35 mm terms, the
/// compensation chosen, and how far away the subject was.
///
/// Every value is `None` when the file does not record it or records it in
/// a way that cannot be read. A zero ISO, exposure time, f-number, focal
/// length, focal length in 35 mm terms or subject distance means the camera
/// did not know it, and the readers never return one: the value is `None`,
/// unless, for the ISO, another of the file's sensitivity tags gives it. A
/// zero exposure bias is a real value.
///
/// `Exposure::default()` is an empty one, with every value `None`. A
/// caller's tests start from it and set the values they need with the
/// `with_…` methods, such as [`with_iso`](Self::with_iso), each named after
/// the method that reads the value back and each replacing any value set
/// before. The empty `Exposure` is the start of every chain.
///
/// The `with_…` methods store each value as given: none refuses or changes
/// one, so a test reads back even a zero it wrote, such as an ISO of 0 or
/// an f-number of 0/10, though the readers never return a zero ISO,
/// exposure time, f-number, focal length, focal length in 35 mm terms or
/// subject distance. `Exposure` is `Clone` and not `Copy`.
///
/// # Examples
///
/// Print the exposure as a person reads it. A fraction prints as the file
/// stores it, such as `10/3200` or `0/6`, so each is put into words first.
/// Each value is optional, so each is handled on its own:
///
/// ```
/// use raw_files::{Exposure, Rational, SignedRational};
///
/// /// A number rounded to a tenth.
/// fn tenth(number: f64) -> f64 {
///     (number * 10.0).round() / 10.0
/// }
///
/// /// A time of a second or more in seconds, and a shorter one as `1/N`.
/// fn time_text(time: Rational) -> String {
///     let seconds = time.to_f64();
///     let n = 1.0 / seconds;
///     let n = if n < 10.0 { tenth(n) } else { n.round() };
///     if n > 1.0 {
///         format!("1/{n} s")
///     } else {
///         format!("{} s", tenth(seconds))
///     }
/// }
///
/// /// A bias with its sign, and `0 EV` for none.
/// fn bias_text(bias: SignedRational) -> String {
///     let ev = tenth(bias.to_f64());
///     if ev == 0.0 {
///         "0 EV".to_owned()
///     } else {
///         format!("{ev:+} EV")
///     }
/// }
///
/// /// The values a file records, such as `1/320 s, f/9, ISO 64, 0 EV`.
/// fn exposure_text(exposure: &Exposure) -> String {
///     let mut values = Vec::new();
///     if let Some(time) = exposure.exposure_time() {
///         values.push(time_text(time));
///     }
///     if let Some(f_number) = exposure.f_number() {
///         // To a hundredth, since some lenses open to f/0.95.
///         let f_number = (f_number.to_f64() * 100.0).round() / 100.0;
///         values.push(format!("f/{f_number}"));
///     }
///     if let Some(iso) = exposure.iso() {
///         values.push(format!("ISO {iso}"));
///     }
///     if let Some(bias) = exposure.exposure_bias() {
///         values.push(bias_text(bias));
///     }
///     values.join(", ")
/// }
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// // A file's exposure: exposure_text(file.metadata().exposure())
/// let exposure = Exposure::default()
///     .with_exposure_time(Rational::new(10, 3200)?)
///     .with_f_number(Rational::new(900, 100)?)
///     .with_iso(64)
///     .with_exposure_bias(SignedRational::new(0, 6)?);
/// assert_eq!(exposure_text(&exposure), "1/320 s, f/9, ISO 64, 0 EV");
/// // A manual lens gives no f-number, and the other values still print.
/// let manual = Exposure::default()
///     .with_exposure_time(Rational::new(8, 1)?)
///     .with_iso(100);
/// assert_eq!(exposure_text(&manual), "8 s, ISO 100");
/// let fast = Exposure::default().with_f_number(Rational::new(95, 100)?);
/// assert_eq!(exposure_text(&fast), "f/0.95");
///
/// assert_eq!(time_text(Rational::new(10, 10)?), "1 s");
/// assert_eq!(time_text(Rational::new(10, 13)?), "1/1.3 s");
/// assert_eq!(time_text(Rational::new(1, 250)?), "1/250 s");
/// assert_eq!(time_text(Rational::new(5, 2183)?), "1/437 s");
///
/// assert_eq!(bias_text(SignedRational::new(1, 3)?), "+0.3 EV");
/// assert_eq!(bias_text(SignedRational::new(-2, 3)?), "-0.7 EV");
/// assert_eq!(bias_text(SignedRational::new(6, 6)?), "+1 EV");
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Exposure {
    pub(crate) iso: Option<u32>,
    pub(crate) exposure_time: Option<Rational>,
    pub(crate) f_number: Option<Rational>,
    pub(crate) focal_length: Option<Rational>,
    pub(crate) focal_length_in_35mm_film: Option<u32>,
    pub(crate) exposure_bias: Option<SignedRational>,
    pub(crate) subject_distance: Option<SubjectDistance>,
}

impl Exposure {
    /// The ISO sensitivity, such as 64.
    ///
    /// For a file, 65535 means 65535 or more: Exif records that value for
    /// any higher sensitivity, and it is kept when the file records no
    /// exact one. A recorded 0 means the camera did not know it, and the
    /// readers give `None`, unless another of the file's sensitivity tags
    /// gives the ISO.
    #[must_use]
    pub fn iso(&self) -> Option<u32> {
        self.iso
    }

    /// How long the shutter was open, in seconds, as stored, such as
    /// 10/3200 for 1/320 s.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`.
    #[must_use]
    pub fn exposure_time(&self) -> Option<Rational> {
        self.exposure_time
    }

    /// The f-number the picture was taken at, as stored, such as 900/100
    /// for f/9.
    ///
    /// A recorded 0 means the camera did not know it, as with the manual
    /// lens of the public ILCE-7S sample 1582, and the readers give `None`.
    #[must_use]
    pub fn f_number(&self) -> Option<Rational> {
        self.f_number
    }

    /// The focal length the picture was taken at, in millimeters, as
    /// stored: the lens's actual focal length, not its 35 mm equivalent,
    /// which [`focal_length_in_35mm_film`](Self::focal_length_in_35mm_film)
    /// gives.
    ///
    /// A recorded 0 means the camera did not know it, as with the manual
    /// lens of the public ILCE-7S sample 1582, and the readers give `None`.
    #[must_use]
    pub fn focal_length(&self) -> Option<Rational> {
        self.focal_length
    }

    /// The focal length in 35 mm terms the camera recorded, in whole
    /// millimeters: the focal length that would give the same field of
    /// view on a 35 mm film (full-frame) camera, so that pictures from
    /// bodies with different sensor sizes compare, such as 75 for a 50 mm
    /// lens on a Nikon DX body. It is Exif's FocalLengthIn35mmFilm.
    ///
    /// A recorded 0 means the camera did not know it, as with the manual
    /// lens of the public ILCE-7S sample 1582, and the readers give `None`.
    #[must_use]
    pub fn focal_length_in_35mm_film(&self) -> Option<u32> {
        self.focal_length_in_35mm_film
    }

    /// The exposure compensation chosen, in EV, as stored, such as -2/3.
    /// A zero, such as 0/6, means no compensation, not an unknown one.
    ///
    /// `None` when the file does not record it, or records it in a way
    /// that cannot be read, such as with a denominator of 0.
    #[must_use]
    pub fn exposure_bias(&self) -> Option<SignedRational> {
        self.exposure_bias
    }

    /// How far away the subject was: Exif's SubjectDistance, a distance
    /// in meters as stored, such as 25/10 for 2.5 m, or infinity.
    ///
    /// A numerator of 0xFFFFFFFF is infinity, whatever the denominator, as
    /// Exif defines it. Only the Exif tag is read: no documentation gives
    /// the scale of the focus distance that Nikon's LensData holds.
    ///
    /// `None` when:
    ///
    /// - the file does not record the tag, as no Nikon or Sony file
    ///   measured does, or not as a RATIONAL;
    /// - the numerator is 0, which Exif writes for a distance the camera
    ///   did not know;
    /// - the denominator is 0.
    #[must_use]
    pub fn subject_distance(&self) -> Option<SubjectDistance> {
        self.subject_distance
    }

    /// Sets the ISO sensitivity, in place of any set before;
    /// [`iso`](Self::iso) reads it.
    #[must_use]
    pub fn with_iso(mut self, iso: u32) -> Self {
        self.iso = Some(iso);
        self
    }

    /// Sets how long the shutter was open, in seconds, in place of any time
    /// set before; [`exposure_time`](Self::exposure_time) reads it.
    #[must_use]
    pub fn with_exposure_time(mut self, seconds: Rational) -> Self {
        self.exposure_time = Some(seconds);
        self
    }

    /// Sets the f-number, in place of any set before;
    /// [`f_number`](Self::f_number) reads it.
    #[must_use]
    pub fn with_f_number(mut self, f_number: Rational) -> Self {
        self.f_number = Some(f_number);
        self
    }

    /// Sets the focal length, in millimeters, in place of any set before;
    /// [`focal_length`](Self::focal_length) reads it.
    #[must_use]
    pub fn with_focal_length(mut self, millimeters: Rational) -> Self {
        self.focal_length = Some(millimeters);
        self
    }

    /// Sets the focal length in 35 mm terms, in whole millimeters, in place
    /// of any set before;
    /// [`focal_length_in_35mm_film`](Self::focal_length_in_35mm_film) reads
    /// it.
    #[must_use]
    pub fn with_focal_length_in_35mm_film(mut self, millimeters: u32) -> Self {
        self.focal_length_in_35mm_film = Some(millimeters);
        self
    }

    /// Sets the exposure compensation, in EV, in place of any set before;
    /// [`exposure_bias`](Self::exposure_bias) reads it.
    #[must_use]
    pub fn with_exposure_bias(mut self, ev: SignedRational) -> Self {
        self.exposure_bias = Some(ev);
        self
    }

    /// Sets how far away the subject was, in place of any distance set
    /// before; [`subject_distance`](Self::subject_distance) reads it.
    #[must_use]
    pub fn with_subject_distance(mut self, distance: SubjectDistance) -> Self {
        self.subject_distance = Some(distance);
        self
    }
}

/// How far away the subject of a picture was, as Exif's SubjectDistance
/// records it: a distance in meters, or infinity.
///
/// A distance the camera did not know is no `SubjectDistance`: the
/// readers give `None` for it. Exif defines these two cases and no other,
/// so the enum is exhaustive.
///
/// [`Meters`](Self::Meters) holds the fraction as stored, so `25/10` and
/// `5/2` are not equal, as for every [`Rational`], and the enum has no
/// order. A caller sorts by [`to_meters`](Self::to_meters). It has no
/// `Display` either: a caller writes the distance in the unit and the
/// language it needs. A value built in a test may hold any fraction in
/// `Meters`. The readers never give one with a zero numerator or
/// denominator, nor with a numerator of 0xFFFFFFFF, which they give as
/// [`Infinity`](Self::Infinity), as Exif defines it.
///
/// # Examples
///
/// ```
/// use raw_files::{Rational, SubjectDistance};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let near = SubjectDistance::Meters(Rational::new(25, 10)?);
/// let text = match near {
///     SubjectDistance::Meters(meters) => format!("{} m", meters.to_f64()),
///     SubjectDistance::Infinity => "infinity".to_string(),
/// };
/// assert_eq!(text, "2.5 m");
/// assert!(near.to_meters() < SubjectDistance::Infinity.to_meters());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SubjectDistance {
    /// A distance in meters, as stored, such as `25/10` for 2.5 m.
    Meters(Rational),
    /// Infinity: Exif's numerator of 0xFFFFFFFF.
    Infinity,
}

impl SubjectDistance {
    /// The distance in meters, as a floating-point number to sort or
    /// compare by: [`f64::INFINITY`] for [`Infinity`](Self::Infinity).
    /// The fraction of a value built with a zero denominator gives what
    /// [`Rational::to_f64`] gives for it.
    #[must_use]
    pub fn to_meters(self) -> f64 {
        match self {
            Self::Meters(meters) => meters.to_f64(),
            Self::Infinity => f64::INFINITY,
        }
    }

    /// The distance Exif's SubjectDistance `recorded` gives: infinity
    /// for a numerator of 0xFFFFFFFF, whatever the denominator, then
    /// `None` for a numerator or a denominator of 0, then the distance
    /// in meters (CIPA DC-008-2026, 4.6.6.7.18, p. 60). The standard tests
    /// the numerator alone, so infinity comes first.
    pub(crate) fn from_exif(recorded: Rational) -> Option<Self> {
        if recorded.numerator == u32::MAX {
            return Some(Self::Infinity);
        }
        recorded.known().map(Self::Meters)
    }
}
