// SPDX-License-Identifier: GPL-3.0-or-later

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
