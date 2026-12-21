// SPDX-License-Identifier: GPL-3.0-or-later

//! Fractions exactly as a file stores them.
//!
//! Exif records most exposure values as fractions: an exposure time of
//! 10/3200 s, an f-number of 900/100 for f/9, an exposure bias of -2/3 EV.
//! Cameras do not reduce them, and the numbers they write say something a
//! decimal would lose, so the library returns each fraction with the
//! numerator and denominator the file recorded. [`Rational`] holds an
//! unsigned one and [`SignedRational`] a signed one; a caller reduces them
//! with `reduced` to compare or show them in lowest terms, or turns them
//! into a decimal with `to_f64`. An exposure time prints as a person reads
//! it through `display_exposure_time`, and a number of EV through either
//! type's `display_ev`. Each type's `new` refuses a fraction with
//! a zero denominator, which is no number, so that a caller can build its
//! own for its tests. The readers build every signed fraction of the
//! metadata through `new` too, and every unsigned one of the exposure and
//! the lens through a stricter check of their own, which also refuses a
//! zero numerator: Exif writes a zero for such a value the camera did not
//! know. The fractions of a location, its degrees, minutes, seconds and
//! meters, are the exception: a zero is a real value there, and the
//! location's own types check them. A fraction in a
//! [`Value`](crate::Value) is checked by nothing: it is as the file
//! records it, a zero denominator included.

mod display;

use std::fmt;

pub use display::{EvDisplay, ExposureTimeDisplay};

use crate::value_error::ValueError;

/// A fraction of two unsigned numbers, exactly as the file stored it, such
/// as an exposure time of 10/3200 s.
///
/// Its fields are public.
///
/// The values of [`Metadata`](crate::Metadata) never have a zero
/// denominator, nor do the ones [`new`](Self::new) builds. A fraction in
/// a [`Value`](crate::Value) is as the file records it and may have one,
/// as may a struct literal. Every method then still gives a result rather
/// than a panic.
///
/// # Equality
///
/// Two values are equal when they were stored the same way, so 10/3200 is
/// not equal to 1/320, although they are the same number. Compare their
/// [`reduced`](Self::reduced) forms to compare the numbers.
///
/// There is no `Ord`. Sort by [`to_f64`](Self::to_f64) to order by value
/// ([the decision on the shape of the API](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr009-public-api-shape.md)).
///
/// # Examples
///
/// An exposure time as a Nikon Z 9 stores it, shown as stored, in lowest
/// terms and as a decimal:
///
/// ```
/// use raw_files::Rational;
///
/// let time = Rational { numerator: 10, denominator: 3200 };
/// assert_eq!(time.to_string(), "10/3200");
/// assert_eq!(time.reduced(), Rational { numerator: 1, denominator: 320 });
/// assert_eq!(time.reduced().to_string(), "1/320");
/// assert_eq!(time.to_f64(), 0.003125);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    /// The number above the line, as stored.
    pub numerator: u32,
    /// The number below the line, as stored.
    pub denominator: u32,
}

impl Rational {
    /// The fraction `numerator`/`denominator`, kept as given, not reduced.
    ///
    /// This is how a caller builds a fraction for its tests. A zero
    /// denominator is refused because the fraction would be no number. A
    /// zero numerator is kept: for a fraction a caller builds, zero is a
    /// real value, such as an angle of 0° or a distance of 0. The readers
    /// return no zero unsigned fraction for the exposure or the lens, since
    /// Exif writes a zero for such a value the camera did not know, and
    /// they read it as `None`; in a [`Location`](crate::Location), whose
    /// degrees, minutes, seconds and meters may be zero, they keep it.
    ///
    /// A struct literal can still hold any two numbers, unchecked, and a
    /// [`Value`](crate::Value) keeps a zero denominator the file records.
    /// That is why every method still gives a result for a zero
    /// denominator, never a panic.
    ///
    /// # Errors
    ///
    /// [`ZeroDenominator`](ValueError::ZeroDenominator) when `denominator`
    /// is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Rational, ValueError};
    ///
    /// # fn main() -> Result<(), ValueError> {
    /// let time = Rational::new(10, 3200)?;
    /// assert_eq!((time.numerator, time.denominator), (10, 3200));
    /// // A fraction that is no number.
    /// assert_eq!(Rational::new(1, 0), Err(ValueError::ZeroDenominator));
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(numerator: u32, denominator: u32) -> Result<Self, ValueError> {
        if denominator == 0 {
            return Err(ValueError::ZeroDenominator);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    /// This fraction, kept as it is, when it is a number: the rule of
    /// [`new`](Self::new) for a fraction already held, such as one a file
    /// stored or a caller's struct literal.
    ///
    /// # Errors
    ///
    /// `ZeroDenominator` when the denominator is zero.
    pub(crate) fn checked(self) -> Result<Self, ValueError> {
        Self::new(self.numerator, self.denominator)
    }

    /// This fraction, kept as a file stored it, when it gives a value.
    /// `None` when [`checked`](Self::checked) refuses it or the numerator
    /// is zero.
    ///
    /// This is how the readers check every unsigned fraction of the
    /// exposure and the lens. Exif writes a zero for a value the camera did
    /// not know: an f-number
    /// of 0/10 from a lens that does not report its aperture, as on the
    /// public ILCE-7S sample 1582, or a lens range of 0/0. That suits every
    /// unsigned fraction of the exposure and the lens, such as an exposure
    /// time, an f-number or a focal length: none of them can be zero when
    /// known.
    pub(crate) fn known(self) -> Option<Self> {
        if self.numerator == 0 {
            return None;
        }
        self.checked().ok()
    }

    /// The fraction as a decimal: the numerator divided by the denominator,
    /// so 10/3200 gives 0.003125.
    ///
    /// A zero denominator, which only a [`Value`](crate::Value) or a struct
    /// literal holds, gives what floating-point division gives: infinity,
    /// or NaN for 0/0.
    #[must_use]
    pub fn to_f64(self) -> f64 {
        f64::from(self.numerator) / f64::from(self.denominator)
    }

    /// The same fraction in lowest terms, with the numerator and the
    /// denominator divided by their greatest common divisor: 10/3200 gives
    /// 1/320, 900/100 gives 9/1, and a zero numerator gives 0/1.
    ///
    /// A fraction with a zero denominator is returned unchanged.
    #[must_use]
    pub fn reduced(self) -> Self {
        if self.denominator == 0 {
            return self;
        }
        // At least 1, since the denominator is not zero.
        let divisor = gcd(self.numerator, self.denominator);
        Self {
            numerator: self.numerator / divisor,
            denominator: self.denominator / divisor,
        }
    }

    /// The fraction as an exposure time for people to read, which `{}`
    /// prints: `1/N s` below a second and seconds from one second, such as
    /// `1/320 s` for 10/3200 and `8 s` for 8/1. [`ExposureTimeDisplay`]
    /// gives every form.
    ///
    /// The fraction is taken to be a time in seconds, and nothing checks
    /// that it is one. [`Exposure::exposure_time`](crate::Exposure::exposure_time)
    /// gives such a fraction.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Rational;
    ///
    /// let time = Rational { numerator: 10, denominator: 13 };
    /// assert_eq!(time.display_exposure_time().to_string(), "1/1.3 s");
    /// ```
    #[must_use = "this does not print the time, it returns an object that `{}` prints"]
    pub fn display_exposure_time(self) -> ExposureTimeDisplay {
        ExposureTimeDisplay::new(self)
    }

    /// The fraction as a number of EV for people to read, which `{}`
    /// prints: the number to a tenth and ` EV`, with no sign, such as
    /// `3 EV` for 3/1, `2.5 EV` for 5/2 and `0 EV` for 0/1. [`EvDisplay`]
    /// gives every form.
    ///
    /// The fraction is taken to be a number of EV, and nothing checks that
    /// it is one. Two getters give such a fraction in an `Ev` variant, a
    /// difference in exposure between the shots of a high dynamic range
    /// picture:
    /// [`Hdr::exposure_differential`](crate::Hdr::exposure_differential)
    /// and
    /// [`AutoHdr::exposure_difference`](crate::AutoHdr::exposure_difference).
    /// Such a difference has no sign, so none is written, while
    /// [`SignedRational::display_ev`] writes one: 1/3 is `0.3 EV` here and
    /// `+0.3 EV` there.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Rational;
    ///
    /// let difference = Rational { numerator: 5, denominator: 2 };
    /// assert_eq!(difference.display_ev().to_string(), "2.5 EV");
    /// ```
    #[must_use = "this does not print the number, it returns an object that `{}` prints"]
    pub fn display_ev(self) -> EvDisplay {
        EvDisplay::unsigned(self)
    }
}

impl fmt::Display for Rational {
    /// Writes the fraction as stored, numerator first: `10/3200`, not
    /// `1/320`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.numerator, self.denominator)
    }
}

/// A fraction of two signed numbers, exactly as the file stored it, such
/// as an exposure bias of -2/3 EV.
///
/// Its fields are public. The sign may be on either number, or on both, as
/// the file stored it.
///
/// The values of [`Metadata`](crate::Metadata) never have a zero
/// denominator, nor do the ones [`new`](Self::new) builds. A fraction in
/// a [`Value`](crate::Value) is as the file records it and may have one,
/// as may a struct literal. Every method then still gives a result rather
/// than a panic.
///
/// # Equality
///
/// Two values are equal when they were stored the same way, so -2/6 is not
/// equal to -1/3, nor 2/-3 to -2/3, although they are the same number.
/// Compare their [`reduced`](Self::reduced) forms to compare the numbers.
///
/// There is no `Ord`. Sort by [`to_f64`](Self::to_f64) to order by value.
///
/// # Examples
///
/// An exposure bias of two thirds of a stop under, as a camera stores it in
/// sixths:
///
/// ```
/// use raw_files::SignedRational;
///
/// let bias = SignedRational { numerator: -4, denominator: 6 };
/// assert_eq!(bias.to_string(), "-4/6");
/// assert_eq!(bias.reduced(), SignedRational { numerator: -2, denominator: 3 });
/// assert!((bias.to_f64() + 2.0 / 3.0).abs() < 1e-9);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SignedRational {
    /// The number above the line, as stored.
    pub numerator: i32,
    /// The number below the line, as stored.
    pub denominator: i32,
}

impl SignedRational {
    /// The fraction `numerator`/`denominator`, kept as given, not reduced,
    /// with each sign where it is given.
    ///
    /// This is how the readers build every signed fraction of the
    /// metadata, and how a caller builds one for its tests. A zero
    /// denominator is refused because the fraction would be no number. A
    /// zero numerator is kept: an exposure bias is zero when no
    /// compensation was chosen, which cameras write as 0/6 or 0/10.
    ///
    /// A struct literal can still hold any two numbers, unchecked, and a
    /// [`Value`](crate::Value) keeps a zero denominator the file records.
    /// That is why every method still gives a result for a zero
    /// denominator, never a panic.
    ///
    /// # Errors
    ///
    /// [`ZeroDenominator`](ValueError::ZeroDenominator) when `denominator`
    /// is zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{SignedRational, ValueError};
    ///
    /// # fn main() -> Result<(), ValueError> {
    /// // No exposure compensation, as a camera writes it in sixths.
    /// let bias = SignedRational::new(0, 6)?;
    /// assert_eq!((bias.numerator, bias.denominator), (0, 6));
    /// assert_eq!(SignedRational::new(-2, 0), Err(ValueError::ZeroDenominator));
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(numerator: i32, denominator: i32) -> Result<Self, ValueError> {
        if denominator == 0 {
            return Err(ValueError::ZeroDenominator);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    /// This fraction, kept as it is, when it is a number: the rule of
    /// [`new`](Self::new) for a fraction already held, such as one a file
    /// stored. A zero numerator is kept, for it is a real value.
    ///
    /// # Errors
    ///
    /// `ZeroDenominator` when the denominator is zero.
    pub(crate) fn checked(self) -> Result<Self, ValueError> {
        Self::new(self.numerator, self.denominator)
    }

    /// The fraction as a decimal: the numerator divided by the denominator,
    /// so -2/3 gives about -0.667.
    ///
    /// A zero denominator, which only a [`Value`](crate::Value) or a struct
    /// literal holds, gives what floating-point division gives: an
    /// infinity, or NaN for 0/0.
    #[must_use]
    pub fn to_f64(self) -> f64 {
        f64::from(self.numerator) / f64::from(self.denominator)
    }

    /// The same fraction in lowest terms, with the sign on the numerator:
    /// the numerator and the denominator are divided by their greatest
    /// common divisor, and the denominator is made positive. So -6/6 gives
    /// -1/1, 3/-10 gives -3/10, -3/-10 gives 3/10, and a zero numerator
    /// gives 0/1.
    ///
    /// The fraction is returned unchanged when its denominator is zero, or
    /// when the result does not fit in an `i32`: -2147483648/-1 would be
    /// 2147483648/1, and 1/-2147483648 would have a denominator of
    /// 2147483648.
    #[must_use]
    pub fn reduced(self) -> Self {
        if self.denominator == 0 {
            return self;
        }
        // The magnitudes, as unsigned numbers, so that `i32::MIN` has one.
        let numerator = self.numerator.unsigned_abs();
        let denominator = self.denominator.unsigned_abs();
        // At least 1, since the denominator is not zero.
        let divisor = gcd(numerator, denominator);
        let magnitude = i64::from(numerator / divisor);
        let negative = (self.numerator < 0) != (self.denominator < 0);
        let numerator = if negative { -magnitude } else { magnitude };
        match (
            i32::try_from(numerator),
            i32::try_from(denominator / divisor),
        ) {
            (Ok(numerator), Ok(denominator)) => Self {
                numerator,
                denominator,
            },
            _ => self,
        }
    }

    /// The fraction as a number of EV for people to read, which `{}`
    /// prints: a sign, the number to a tenth and ` EV`, such as `+0.3 EV`
    /// for 1/3 and `0 EV` for 0/6. [`EvDisplay`] gives every form.
    ///
    /// The fraction is taken to be a number of EV, and nothing checks that
    /// it is one. Three getters give such a fraction:
    /// [`Exposure::exposure_bias`](crate::Exposure::exposure_bias),
    /// [`CameraSettings::exposure_fine_tune`](crate::CameraSettings::exposure_fine_tune)
    /// and [`Flash::compensation`](crate::Flash::compensation).
    /// [`Rational::display_ev`] writes a number of EV held in an unsigned
    /// fraction, with no sign.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::SignedRational;
    ///
    /// let bias = SignedRational { numerator: 33, denominator: 100 };
    /// assert_eq!(bias.display_ev().to_string(), "+0.3 EV");
    /// ```
    #[must_use = "this does not print the number, it returns an object that `{}` prints"]
    pub fn display_ev(self) -> EvDisplay {
        EvDisplay::signed(self)
    }
}

impl fmt::Display for SignedRational {
    /// Writes the fraction as stored, numerator first, with each sign
    /// where it was stored: `-2/3`, `0/6`, `2/-3`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.numerator, self.denominator)
    }
}

/// The greatest common divisor of `a` and `b`, by Euclid's algorithm; `a`
/// when `b` is zero, so 0 only when both are.
fn gcd(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests;
