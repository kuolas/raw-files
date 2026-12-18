// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{fraction, signed_fraction};

#[test]
fn unsigned_new_refuses_only_a_zero_denominator() {
    // Kept as given, not reduced.
    assert_eq!(Rational::new(10, 3200), Ok(fraction(10, 3200)));
    assert_eq!(Rational::new(u32::MAX, 1), Ok(fraction(u32::MAX, 1)));
    // A real zero, such as an angle of 0°, kept as given.
    assert_eq!(Rational::new(0, 1), Ok(fraction(0, 1)));
    assert_eq!(Rational::new(0, 10), Ok(fraction(0, 10)));
    // Fractions that are no number.
    assert_eq!(Rational::new(1, 0), Err(ValueError::ZeroDenominator));
    assert_eq!(Rational::new(7, 0), Err(ValueError::ZeroDenominator));
    assert_eq!(Rational::new(0, 0), Err(ValueError::ZeroDenominator));
}

#[test]
fn known_refuses_a_zero_numerator_or_denominator() {
    // Kept as given, not reduced.
    assert_eq!(fraction(10, 3200).known(), Some(fraction(10, 3200)));
    assert_eq!(fraction(u32::MAX, 1).known(), Some(fraction(u32::MAX, 1)));
    // An unknown f-number, as Sony writes it, then an unknown lens
    // range and fractions that are no number.
    assert_eq!(fraction(0, 10).known(), None);
    assert_eq!(fraction(0, 1).known(), None);
    assert_eq!(fraction(0, 0).known(), None);
    assert_eq!(fraction(1, 0).known(), None);
    assert_eq!(fraction(7, 0).known(), None);
}

#[test]
fn signed_new_refuses_only_a_zero_denominator() {
    // Kept as given, not reduced, each sign where it is given.
    assert_eq!(SignedRational::new(-4, 6), Ok(signed_fraction(-4, 6)));
    assert_eq!(SignedRational::new(-3, 10), Ok(signed_fraction(-3, 10)));
    assert_eq!(SignedRational::new(2, -3), Ok(signed_fraction(2, -3)));
    // No compensation: a real zero, kept as stored.
    assert_eq!(SignedRational::new(0, 6), Ok(signed_fraction(0, 6)));
    assert_eq!(
        SignedRational::new(i32::MIN, -1),
        Ok(signed_fraction(i32::MIN, -1))
    );
    let refused = Err(ValueError::ZeroDenominator);
    assert_eq!(SignedRational::new(0, 0), refused);
    assert_eq!(SignedRational::new(-4, 0), refused);
    assert_eq!(SignedRational::new(-7, 0), refused);
}

#[test]
fn checked_refuses_only_a_zero_denominator() {
    // Kept as held, not reduced, a zero numerator among them.
    for kept in [fraction(10, 3200), fraction(u32::MAX, 1), fraction(0, 10)] {
        assert_eq!(kept.checked(), Ok(kept));
    }
    for kept in [
        signed_fraction(-4, 6),
        signed_fraction(2, -3),
        signed_fraction(0, 6),
        signed_fraction(i32::MIN, -1),
    ] {
        assert_eq!(kept.checked(), Ok(kept));
    }
    // No number, as a file may record it.
    for refused in [fraction(0, 0), fraction(7, 0)] {
        assert_eq!(refused.checked(), Err(ValueError::ZeroDenominator));
    }
    for refused in [signed_fraction(0, 0), signed_fraction(-7, 0)] {
        assert_eq!(refused.checked(), Err(ValueError::ZeroDenominator));
    }
}

#[test]
fn unsigned_reduced_to_lowest_terms() {
    let cases = [
        ((10, 3200), (1, 320)),
        ((900, 100), (9, 1)),
        ((0, 6), (0, 1)),
        ((1, 320), (1, 320)),
        ((u32::MAX, u32::MAX), (1, 1)),
    ];
    for ((n, d), (rn, rd)) in cases {
        assert_eq!(fraction(n, d).reduced(), fraction(rn, rd), "{n}/{d}");
    }
}

#[test]
fn unsigned_with_a_zero_denominator_stays_unchanged() {
    for n in [0, 7, u32::MAX] {
        assert_eq!(fraction(n, 0).reduced(), fraction(n, 0), "{n}/0");
    }
}

#[test]
fn signed_reduced_to_lowest_terms_with_the_sign_on_the_numerator() {
    let cases = [
        ((-3, 10), (-3, 10)),
        ((-6, 6), (-1, 1)),
        ((3, -10), (-3, 10)),
        ((-3, -10), (3, 10)),
        ((-2, 6), (-1, 3)),
        ((0, 6), (0, 1)),
        ((0, -6), (0, 1)),
        ((i32::MIN, 1), (i32::MIN, 1)),
        ((i32::MIN, 2), (-1_073_741_824, 1)),
        ((i32::MIN, i32::MIN), (1, 1)),
    ];
    for ((n, d), (rn, rd)) in cases {
        assert_eq!(
            signed_fraction(n, d).reduced(),
            signed_fraction(rn, rd),
            "{n}/{d}"
        );
    }
}

#[test]
fn signed_that_would_not_fit_stays_unchanged() {
    // In lowest terms with the sign on the numerator, these would need
    // 2147483648 above or below the line.
    for (n, d) in [
        (i32::MIN, -1),
        (1, i32::MIN),
        (-1, i32::MIN),
        (i32::MAX, i32::MIN),
    ] {
        assert_eq!(
            signed_fraction(n, d).reduced(),
            signed_fraction(n, d),
            "{n}/{d}"
        );
    }
}

#[test]
fn signed_with_a_zero_denominator_stays_unchanged() {
    for n in [0, 7, -7, i32::MIN, i32::MAX] {
        assert_eq!(
            signed_fraction(n, 0).reduced(),
            signed_fraction(n, 0),
            "{n}/0"
        );
    }
}

#[test]
fn to_f64_divides() {
    assert_eq!(fraction(10, 3200).to_f64(), 0.003125);
    assert_eq!(fraction(0, 6).to_f64(), 0.0);
    assert!((signed_fraction(-2, 3).to_f64() + 2.0 / 3.0).abs() < 1e-12);
    assert_eq!(signed_fraction(0, 6).to_f64(), 0.0);
    assert_eq!(signed_fraction(3, -10).to_f64(), -0.3);
}

#[test]
fn to_f64_with_a_zero_denominator_follows_floating_point() {
    assert_eq!(fraction(7, 0).to_f64(), f64::INFINITY);
    assert!(fraction(0, 0).to_f64().is_nan());
    assert_eq!(signed_fraction(-7, 0).to_f64(), f64::NEG_INFINITY);
    assert!(signed_fraction(0, 0).to_f64().is_nan());
}

#[test]
fn display_as_stored() {
    assert_eq!(fraction(10, 3200).to_string(), "10/3200");
    assert_eq!(fraction(0, 6).to_string(), "0/6");
    assert_eq!(signed_fraction(-2, 3).to_string(), "-2/3");
    assert_eq!(signed_fraction(0, 6).to_string(), "0/6");
    assert_eq!(signed_fraction(2, -3).to_string(), "2/-3");
}

#[test]
fn equality_as_stored() {
    assert_ne!(fraction(10, 3200), fraction(1, 320));
    assert_eq!(fraction(10, 3200).reduced(), fraction(1, 320).reduced());
    assert_ne!(signed_fraction(2, -3), signed_fraction(-2, 3));
    assert_eq!(
        signed_fraction(2, -3).reduced(),
        signed_fraction(-2, 3).reduced()
    );
}
