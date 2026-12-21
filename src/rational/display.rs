// SPDX-License-Identifier: GPL-3.0-or-later

//! The texts of an exposure time and of a compensation, for people to
//! read: [`ExposureTimeDisplay`], which [`Rational::display_exposure_time`]
//! gives, and [`EvDisplay`], which [`Rational::display_ev`] and
//! [`SignedRational::display_ev`] give.
//!
//! Cameras store an exposure time of 1/320 s as 10/3200 and a third of a
//! stop as 1/3, 33/100 or 3/10, so each adapter writes the number the
//! fraction stands for, rounded to a form a person reads at a glance. The
//! rounding is done on the fraction's two numbers, in integers, so a half
//! is always a half and the text is the same on every platform. Each
//! adapter writes straight to the formatter and never builds a string.

use std::fmt::{self, Write as _};

use super::{Rational, SignedRational};

/// An exposure time for people to read, such as `1/320 s` or `8 s`, which
/// `{}` prints; [`Rational::display_exposure_time`] gives one.
///
/// The fraction is taken to be a time in seconds:
///
/// | Time | Form | Examples |
/// |---|---|---|
/// | a second or more | the seconds to a tenth, with no trailing zero | `8/1` is `8 s`, `13/10` is `1.3 s`, `10/10` is `1 s` |
/// | shorter, 1/10 s or less | `1/N s`, N a whole number | `10/3200` is `1/320 s`, `5/2183` is `1/437 s` |
/// | shorter, more than 1/10 s | `1/N s`, N to a tenth | `10/13` is `1/1.3 s`, `1/3` is `1/3 s` |
/// | so close to a second that N rounds to 1 | `1 s` | `96/100` is `1 s` |
/// | no time: a zero numerator or denominator | the fraction as its own `Display` writes it, with no unit | `0/10`, `1/0` |
///
/// Each number is rounded a half up. The unit is always written, since
/// `8` alone reads as 1/8 s on a camera's display. Width, fill, alignment
/// and precision are not applied.
///
/// The form is for people to read, as `Debug`'s is, and may change in any
/// release. A program that needs the number takes
/// [`Rational::to_f64`].
///
/// # Examples
///
/// ```
/// use raw_files::Rational;
///
/// let time = Rational { numerator: 10, denominator: 3200 };
/// assert_eq!(time.display_exposure_time().to_string(), "1/320 s");
///
/// let long = Rational { numerator: 8, denominator: 1 };
/// assert_eq!(format!("{}", long.display_exposure_time()), "8 s");
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ExposureTimeDisplay {
    time: Rational,
}

impl ExposureTimeDisplay {
    /// The text of `time`, a time in seconds.
    pub(super) fn new(time: Rational) -> Self {
        Self { time }
    }
}

impl fmt::Display for ExposureTimeDisplay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Rational {
            numerator,
            denominator,
        } = self.time;
        // Checked before any division: neither is a time.
        if numerator == 0 || denominator == 0 {
            return write!(f, "{}", self.time);
        }
        let (numerator, denominator) = (u64::from(numerator), u64::from(denominator));
        if numerator < denominator {
            // Shorter than a second: N = denominator / numerator, more
            // than 1.
            if denominator >= 10 * numerator {
                // N is 10 or more: a whole number.
                return write!(f, "1/{} s", rounded(denominator, numerator));
            }
            let n = rounded(10 * denominator, numerator);
            if n > 10 {
                f.write_str("1/")?;
                tenths(f, n)?;
                return f.write_str(" s");
            }
            // N rounds to 1: as a second, which the seconds round to too.
        }
        tenths(f, rounded(10 * numerator, denominator))?;
        f.write_str(" s")
    }
}

/// A number of EV for people to read, such as `+0.3 EV`, `-0.7 EV`,
/// `3 EV` or `0 EV`, which `{}` prints; [`Rational::display_ev`] and
/// [`SignedRational::display_ev`] give one.
///
/// The fraction is taken to be a number of EV, or stops. A
/// [`SignedRational`] writes its sign, as a compensation has one; a
/// [`Rational`] has none to write, as a difference between the shots of
/// a high dynamic range picture has none:
///
/// | Number | Form | Examples |
/// |---|---|---|
/// | zero, once rounded to a tenth | `0 EV`, with no sign | `0/6`, `4/100` and `-4/100` are `0 EV` |
/// | any other, from a `SignedRational` | its sign, the number to a tenth with no trailing zero, then ` EV` | `1/3`, `33/100` and `3/10` are `+0.3 EV`, `-2/3` is `-0.7 EV`, `6/6` is `+1 EV` |
/// | any other, from a `Rational` | the number to a tenth with no trailing zero, then ` EV`, with no sign | `3/1` is `3 EV`, `5/2` is `2.5 EV`, `1/3` is `0.3 EV` |
/// | no number: a zero denominator | the fraction as its own `Display` writes it, with no unit | `1/0` |
///
/// The number is rounded a half away from zero, so `1/4` is `+0.3 EV` and
/// `-1/4` is `-0.3 EV`. A setting a camera records in sixths, tenths or
/// hundredths gives one text however it is stored. The minus is ASCII, as
/// Rust prints a number. Width, fill, alignment and precision are not
/// applied, nor is `+`.
///
/// The form is for people to read, as `Debug`'s is, and may change in any
/// release. A program that needs the number takes
/// [`SignedRational::to_f64`] or [`Rational::to_f64`].
///
/// # Examples
///
/// ```
/// use raw_files::{Rational, SignedRational};
///
/// let bias = SignedRational { numerator: -4, denominator: 6 };
/// assert_eq!(bias.display_ev().to_string(), "-0.7 EV");
///
/// let none = SignedRational { numerator: 0, denominator: 6 };
/// assert_eq!(format!("{}", none.display_ev()), "0 EV");
///
/// let difference = Rational { numerator: 5, denominator: 2 };
/// assert_eq!(difference.display_ev().to_string(), "2.5 EV");
/// ```
#[derive(Clone, Copy, Debug)]
pub struct EvDisplay {
    ev: Ev,
}

/// The fraction an [`EvDisplay`] writes, kept as stored: a signed one
/// writes its sign, an unsigned one has none to write.
#[derive(Clone, Copy, Debug)]
enum Ev {
    Signed(SignedRational),
    Unsigned(Rational),
}

impl EvDisplay {
    /// The text of `ev`, a number of EV, with its sign.
    pub(super) fn signed(ev: SignedRational) -> Self {
        Self { ev: Ev::Signed(ev) }
    }

    /// The text of `ev`, a number of EV, with no sign.
    pub(super) fn unsigned(ev: Rational) -> Self {
        Self {
            ev: Ev::Unsigned(ev),
        }
    }
}

impl fmt::Display for EvDisplay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The tenths of EV, rounded, and the sign to write before them.
        let (n, sign) = match self.ev {
            Ev::Signed(ev) => {
                // Checked before any division: no number.
                if ev.denominator == 0 {
                    return write!(f, "{ev}");
                }
                // The magnitudes, as unsigned numbers, so that `i32::MIN`
                // has one; rounding the magnitude a half up rounds the
                // number a half away from zero.
                let n = rounded(
                    10 * u64::from(ev.numerator.unsigned_abs()),
                    u64::from(ev.denominator.unsigned_abs()),
                );
                let negative = (ev.numerator < 0) != (ev.denominator < 0);
                (n, Some(if negative { '-' } else { '+' }))
            }
            Ev::Unsigned(ev) => {
                // Checked before any division: no number.
                if ev.denominator == 0 {
                    return write!(f, "{ev}");
                }
                let n = rounded(10 * u64::from(ev.numerator), u64::from(ev.denominator));
                (n, None)
            }
        };
        if n == 0 {
            return f.write_str("0 EV");
        }
        if let Some(sign) = sign {
            f.write_char(sign)?;
        }
        tenths(f, n)?;
        f.write_str(" EV")
    }
}

/// `dividend` / `divisor` rounded to the nearest whole number, a half up.
///
/// Both are at most ten times `u32::MAX`, so twice either fits in a
/// `u64`; `divisor` is not zero.
fn rounded(dividend: u64, divisor: u64) -> u64 {
    (2 * dividend + divisor) / (2 * divisor)
}

/// Writes `tenths` tenths as a decimal with no trailing zero: 13 as `1.3`,
/// 80 as `8`.
///
/// Each number is written with `write!`, which formats it afresh, so a
/// width or precision the caller gave is never applied to it.
fn tenths(f: &mut fmt::Formatter<'_>, tenths: u64) -> fmt::Result {
    write!(f, "{}", tenths / 10)?;
    match tenths % 10 {
        0 => Ok(()),
        digit => write!(f, ".{digit}"),
    }
}

#[cfg(test)]
mod tests;
