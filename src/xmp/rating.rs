// SPDX-License-Identifier: GPL-3.0-or-later

//! The rating a photographer gives a picture, as XMP records it.

use crate::rational::Rational;
use crate::text::XML_WHITE_SPACE;
use crate::value_error::ValueError;

/// The rating a photographer gave a picture: rejected, unrated, or a
/// number of stars, as XMP's `xmp:Rating` records it.
///
/// XMP Part 1 (§8.4) makes the rating a closed choice of real numbers:
/// -1 for a rejected picture, 0 for one not rated, and a number above 0
/// and at most 5 for its stars. These three cases are all the standard
/// allows, so the enum is not marked `#[non_exhaustive]`: a match on it
/// needs no wildcard arm.
///
/// [`Xmp::rating`](crate::Xmp::rating) gives it from a packet or a
/// sidecar.
///
/// `Rating::default()` is [`Unrated`](Self::Unrated), what XMP Part 1
/// says to read a missing rating as. `Xmp::rating` still gives `None`
/// when the packet holds none, and a caller that reads it as the
/// standard does writes `rating().unwrap_or_default()`.
///
/// # Equality and order
///
/// The stars are kept as the packet writes them, as every number of
/// raw-files is: `2.5` is 25/10, `3` is 3/1 and `3.0` is 30/10. So
/// `Stars(3/1)` and `Stars(30/10)` are two values, though the same
/// number of stars. For the same reason `Rating` has no `Ord`: compare
/// and sort ratings by [`to_f64`](Self::to_f64), which gives -1.0, 0.0
/// or the stars
/// ([the decision on the shape of the API](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr009-public-api-shape.md)).
/// It has no `Display` either: how stars are shown, as a number or as
/// symbols, is the program's choice.
///
/// # Building one
///
/// [`stars`](Self::stars) builds a number of stars and refuses one out of
/// range. The variant itself can hold any [`Rational`], as a struct
/// literal can; the reader gives `Stars` only above 0 and at most 5.
///
/// # Examples
///
/// Sort pictures by rating, the rejected ones last:
///
/// ```
/// use raw_files::{Rating, Rational, ValueError};
///
/// # fn main() -> Result<(), ValueError> {
/// let mut ratings = [
///     Rating::Rejected,
///     Rating::stars(Rational::new(25, 10)?)?,
///     Rating::Unrated,
///     Rating::stars(Rational::new(5, 1)?)?,
/// ];
/// ratings.sort_by(|a, b| b.to_f64().total_cmp(&a.to_f64()));
/// assert_eq!(ratings[0], Rating::Stars(Rational::new(5, 1)?));
/// assert_eq!(ratings[3], Rating::Rejected);
///
/// // 3 and 3.0 are the same number of stars, written two ways.
/// let three = Rating::stars(Rational::new(3, 1)?)?;
/// let three_point_zero = Rating::stars(Rational::new(30, 10)?)?;
/// assert_ne!(three, three_point_zero);
/// assert_eq!(three.to_f64(), three_point_zero.to_f64());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Rating {
    /// The picture is rejected: XMP's -1.
    Rejected,
    /// The picture is not rated: XMP's 0, and the default.
    #[default]
    Unrated,
    /// The number of stars, above 0 and at most 5, as the packet writes
    /// it: `2.5` is 25/10.
    Stars(Rational),
}

/// The most stars XMP allows.
const MAX_STARS: u64 = 5;

/// The most digits after the point a rating keeps: a denominator of
/// 10^9 is the largest power of ten a [`Rational`] holds.
const MAX_FRACTION_DIGITS: usize = 9;

impl Rating {
    /// A rating of `value` stars, which must be above 0 and at most 5.
    ///
    /// The stars are kept as given, not reduced, so that a test builds
    /// what a packet writes: `Rational::new(25, 10)` for `2.5`.
    ///
    /// # Errors
    ///
    /// In the order they are checked:
    ///
    /// - [`ZeroDenominator`](ValueError::ZeroDenominator) when the
    ///   denominator of `value` is zero, as only a struct literal can
    ///   build;
    /// - [`StarsOutOfRange`](ValueError::StarsOutOfRange) when `value` is
    ///   0, or above 5. A rejected or unrated picture is
    ///   [`Rejected`](Self::Rejected) or [`Unrated`](Self::Unrated).
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Rating, Rational, ValueError};
    ///
    /// # fn main() -> Result<(), ValueError> {
    /// let rating = Rating::stars(Rational::new(25, 10)?)?;
    /// assert_eq!(rating.to_f64(), 2.5);
    /// assert_eq!(
    ///     Rating::stars(Rational::new(51, 10)?),
    ///     Err(ValueError::StarsOutOfRange)
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn stars(value: Rational) -> Result<Rating, ValueError> {
        if value.denominator == 0 {
            return Err(ValueError::ZeroDenominator);
        }
        let above_zero = value.numerator > 0;
        let at_most_five = u64::from(value.numerator) <= MAX_STARS * u64::from(value.denominator);
        if !(above_zero && at_most_five) {
            return Err(ValueError::StarsOutOfRange);
        }
        Ok(Rating::Stars(value))
    }

    /// The rating as a number, to compare and sort by: -1.0 for
    /// [`Rejected`](Self::Rejected), 0.0 for [`Unrated`](Self::Unrated),
    /// and the stars as a decimal, so 25/10 gives 2.5.
    pub fn to_f64(self) -> f64 {
        match self {
            Rating::Rejected => -1.0,
            Rating::Unrated => 0.0,
            Rating::Stars(stars) => stars.to_f64(),
        }
    }

    /// The rating an `xmp:Rating` text gives, or `None` when it gives
    /// none.
    ///
    /// The text, with XML's white space at either end dropped (spaces,
    /// tabs and line breaks, which XML Schema ignores around a number),
    /// must be a plain
    /// decimal: digits, then a point and digits or nothing. Its number is
    /// kept as written, at most nine digits after the point. A minus sign
    /// is allowed on -1 alone, `-1` or `-1.0`, which is
    /// [`Rejected`](Self::Rejected); 0, written `0` or `0.0`, is
    /// [`Unrated`](Self::Unrated); a number above 0 and at most 5 is
    /// [`Stars`](Self::Stars). Anything else is `None`: a number out of
    /// range, an exponent, a plus sign, a point with no digit on one side,
    /// a space inside, or a number too long to keep as a [`Rational`].
    pub(crate) fn from_xmp(text: &str) -> Option<Rating> {
        let text = text.trim_matches(XML_WHITE_SPACE);
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let number = decimal(digits)?;
        if negative {
            // -1, with or without zeros after the point.
            return (number.numerator == number.denominator).then_some(Rating::Rejected);
        }
        if number.numerator == 0 {
            return Some(Rating::Unrated);
        }
        Rating::stars(number).ok()
    }
}

/// The number a plain decimal writes, as written: `2.5` is 25/10, `3` is
/// 3/1 and `3.0` is 30/10. `None` when `text` is not digits, optionally
/// followed by a point and digits, or when its number does not fit a
/// [`Rational`] with a power of ten below the line.
fn decimal(text: &str) -> Option<Rational> {
    let (whole, fraction) = match text.split_once('.') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (text, ""),
    };
    if whole.is_empty() || fraction.len() > MAX_FRACTION_DIGITS {
        return None;
    }
    let mut numerator: u32 = 0;
    for byte in whole.bytes().chain(fraction.bytes()) {
        if !byte.is_ascii_digit() {
            return None;
        }
        numerator = numerator
            .checked_mul(10)?
            .checked_add(u32::from(byte - b'0'))?;
    }
    // At most nine digits after the point, so the power fits.
    let denominator = 10_u32.checked_pow(u32::try_from(fraction.len()).ok()?)?;
    Rational::new(numerator, denominator).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(numerator: u32, denominator: u32) -> Rational {
        Rational::new(numerator, denominator).expect("a fraction")
    }

    #[test]
    fn the_default_is_unrated_as_xmp_reads_a_missing_rating() {
        assert_eq!(Rating::default(), Rating::Unrated);
        assert_eq!(Rating::default().to_f64(), 0.0);
    }

    #[test]
    fn each_form_of_xmp_rating_gives_its_rating() {
        let cases: [(&str, Option<Rating>); 12] = [
            ("-1", Some(Rating::Rejected)),
            ("0", Some(Rating::Unrated)),
            ("1", Some(Rating::Stars(r(1, 1)))),
            ("5", Some(Rating::Stars(r(5, 1)))),
            ("2.5", Some(Rating::Stars(r(25, 10)))),
            ("5.0", Some(Rating::Stars(r(50, 10)))),
            ("6", None),
            ("-2", None),
            ("0.5", Some(Rating::Stars(r(5, 10)))),
            ("abc", None),
            ("1e0", None),
            ("", None),
        ];
        for (text, rating) in cases {
            assert_eq!(Rating::from_xmp(text), rating, "{text:?}");
        }
    }

    #[test]
    fn the_rejected_and_unrated_values_may_carry_a_fraction_of_zeros() {
        assert_eq!(Rating::from_xmp("-1.0"), Some(Rating::Rejected));
        assert_eq!(Rating::from_xmp("-1.00"), Some(Rating::Rejected));
        assert_eq!(Rating::from_xmp("0.0"), Some(Rating::Unrated));
        assert_eq!(Rating::from_xmp("00"), Some(Rating::Unrated));
        assert_eq!(Rating::from_xmp("-1.5"), None);
        assert_eq!(Rating::from_xmp("-0"), None);
        assert_eq!(Rating::from_xmp("-3"), None);
    }

    #[test]
    fn a_rating_that_is_not_a_plain_decimal_gives_none() {
        for text in [
            "+3",
            "3.",
            ".5",
            "3 .5",
            "3,5",
            "1E0",
            "-",
            "--1",
            "3a",
            "inf",
            "NaN",
            " ",
            "5.0000000001",
            "0.0000000001",
        ] {
            assert_eq!(Rating::from_xmp(text), None, "{text:?}");
        }
    }

    #[test]
    fn spaces_at_either_end_are_dropped_and_digits_kept_as_written() {
        assert_eq!(Rating::from_xmp(" 3 "), Some(Rating::Stars(r(3, 1))));
        assert_eq!(Rating::from_xmp("\n\t 3\r\n"), Some(Rating::Stars(r(3, 1))));
        assert_eq!(Rating::from_xmp("3\n.5"), None);
        assert_eq!(Rating::from_xmp("005"), Some(Rating::Stars(r(5, 1))));
        // 4,999,999,999 is past what a u32 numerator holds.
        assert_eq!(Rating::from_xmp("4.999999999"), None);
        assert_eq!(
            Rating::from_xmp("4.99999999"),
            Some(Rating::Stars(r(499_999_999, 100_000_000)))
        );
        assert_eq!(Rating::from_xmp("4.25"), Some(Rating::Stars(r(425, 100))));
        assert_eq!(
            Rating::from_xmp("0.000000001"),
            Some(Rating::Stars(r(1, 1_000_000_000)))
        );
        assert_eq!(Rating::from_xmp("99999999999999999999"), None);
    }

    #[test]
    fn stars_refuses_zero_above_five_and_a_zero_denominator() {
        assert_eq!(Rating::stars(r(0, 1)), Err(ValueError::StarsOutOfRange));
        assert_eq!(Rating::stars(r(51, 10)), Err(ValueError::StarsOutOfRange));
        let no_number = Rational {
            numerator: 3,
            denominator: 0,
        };
        assert_eq!(Rating::stars(no_number), Err(ValueError::ZeroDenominator));
        assert_eq!(Rating::stars(r(5, 1)), Ok(Rating::Stars(r(5, 1))));
        assert_eq!(Rating::stars(r(50, 10)), Ok(Rating::Stars(r(50, 10))));
        assert_eq!(Rating::stars(r(1, 10)), Ok(Rating::Stars(r(1, 10))));
    }

    #[test]
    fn to_f64_gives_each_variant_its_number() {
        assert_eq!(Rating::Rejected.to_f64(), -1.0);
        assert_eq!(Rating::Unrated.to_f64(), 0.0);
        assert_eq!(Rating::Stars(r(25, 10)).to_f64(), 2.5);
        assert_eq!(Rating::Stars(r(5, 1)).to_f64(), 5.0);
    }

    #[test]
    fn three_and_three_point_zero_differ_and_compare_alike_by_number() {
        let three = Rating::from_xmp("3").expect("three");
        let three_point_zero = Rating::from_xmp("3.0").expect("three");
        assert_ne!(three, three_point_zero);
        assert_eq!(three.to_f64(), three_point_zero.to_f64());
    }
}
