// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::{Rational, SignedRational};

fn shown(value: &Value) -> String {
    value.display().to_string()
}

#[test]
fn each_type_prints_its_form() {
    let cases = [
        (Value::Byte(vec![0, 2, 255]), "0 2 255"),
        (Value::SByte(vec![-128, 0, 127]), "-128 0 127"),
        (Value::Short(vec![8256, 5504]), "8256 5504"),
        (Value::SShort(vec![-1, 32767]), "-1 32767"),
        (Value::Long(vec![0, u32::MAX]), "0 4294967295"),
        (Value::SLong(vec![i32::MIN, 7]), "-2147483648 7"),
        (Value::Ifd(vec![2368]), "2368"),
        (Value::Long8(vec![u64::MAX, 0]), "18446744073709551615 0"),
        (Value::SLong8(vec![-5]), "-5"),
        (Value::Ifd8(vec![2368]), "2368"),
        (Value::Float(vec![0.5, -1.0, f32::NAN]), "0.5 -1 NaN"),
        (Value::Double(vec![2.25, f64::INFINITY]), "2.25 inf"),
        (
            Value::Rational(vec![Rational {
                numerator: 10,
                denominator: 3200,
            }]),
            "10/3200",
        ),
        (
            Value::SRational(vec![
                SignedRational {
                    numerator: -2,
                    denominator: 3,
                },
                SignedRational {
                    numerator: 2,
                    denominator: -3,
                },
            ]),
            "-2/3 2/-3",
        ),
        (Value::Undefined(vec![0x30, 0x0A, 0xFF]), "30 0a ff"),
        (Value::Ascii(b"  NIKON Z 9 \0junk".to_vec()), "NIKON Z 9"),
        (Value::Utf8("Café\0".as_bytes().to_vec()), "Café"),
    ];
    for (value, text) in cases {
        assert_eq!(shown(&value), text, "{value:?}");
    }
}

#[test]
fn a_zero_denominator_prints_as_the_fraction_prints_it() {
    let value = Value::Rational(vec![Rational {
        numerator: 0,
        denominator: 0,
    }]);
    assert_eq!(shown(&value), "0/0");
}

#[test]
fn nothing_prints_for_no_values_or_text_that_cleans_to_nothing() {
    assert_eq!(shown(&Value::Short(Vec::new())), "");
    assert_eq!(shown(&Value::Undefined(Vec::new())), "");
    assert_eq!(shown(&Value::Ascii(Vec::new())), "");
    assert_eq!(shown(&Value::Ascii(b"    \0\0".to_vec())), "");
    assert_eq!(shown(&Value::Utf8(b"\0text after the NUL".to_vec())), "");
}

#[test]
fn one_value_more_than_the_default_is_cut() {
    let value = Value::Short((1..=17).collect());
    assert_eq!(
        shown(&value),
        "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 … (17 values)"
    );
    let value = Value::Short((1..=16).collect());
    assert_eq!(shown(&value), "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16");
}

#[test]
fn a_value_of_a_mebibyte_prints_its_first_values_and_its_length() {
    let value = Value::Undefined(vec![0xAB; 1 << 20]);
    let text = shown(&value);
    assert!(text.len() < 100, "{} bytes: {text}", text.len());
    assert!(text.ends_with(" … (1048576 bytes)"), "{text}");

    let text = shown(&Value::Ascii(vec![b'a'; 1 << 20]));
    assert_eq!(text, format!("{} … (1048576 characters)", "a".repeat(80)));
}

#[test]
fn text_is_cut_at_eighty_characters_by_default() {
    let exact = "é".repeat(80);
    assert_eq!(shown(&Value::Utf8(exact.clone().into_bytes())), exact);
    let longer = Value::Utf8("é".repeat(81).into_bytes());
    assert_eq!(shown(&longer), format!("{exact} … (81 characters)"));
}

#[test]
fn a_precision_sets_how_many_values_print() {
    let value = Value::Long(vec![10, 20, 30, 40, 50]);
    assert_eq!(format!("{:.0}", value.display()), "… (5 values)");
    assert_eq!(
        format!("{:.4}", value.display()),
        "10 20 30 40 … (5 values)"
    );
    assert_eq!(format!("{:.5}", value.display()), "10 20 30 40 50");
    assert_eq!(format!("{:.99}", value.display()), "10 20 30 40 50");
    assert_eq!(
        format!("{:.0}", Value::Byte(vec![7]).display()),
        "… (1 value)"
    );
    assert_eq!(format!("{:.0}", Value::Byte(Vec::new()).display()), "");

    let text = Value::Ascii(b"Shot at dawn\0".to_vec());
    assert_eq!(format!("{:.0}", text.display()), "… (12 characters)");
    assert_eq!(format!("{:.4}", text.display()), "Shot … (12 characters)");
    assert_eq!(format!("{:.99}", text.display()), "Shot at dawn");
    let one = Value::Ascii(b"A".to_vec());
    assert_eq!(format!("{:.0}", one.display()), "… (1 character)");
}

#[test]
fn a_precision_is_not_passed_on_to_a_number() {
    let value = Value::Double(vec![1.0 / 3.0]);
    assert_eq!(
        format!("{:.1}", value.display()),
        (1.0f64 / 3.0).to_string()
    );
}

#[test]
fn width_fill_and_alignment_are_not_applied() {
    let value = Value::Short(vec![1, 2]);
    assert_eq!(format!("{:>12}", value.display()), "1 2");
    assert_eq!(format!("{:*<12.1}", value.display()), "1 … (2 values)");
}

#[test]
fn each_replacement_character_counts_as_one() {
    // As `Value::to_text` cleans it: a sequence cut short is one U+FFFD.
    let value = Value::Ascii(b"ab\xF0\x9F\x98cd\xC3".to_vec());
    assert_eq!(value.to_text().as_deref(), Some("ab\u{FFFD}cd\u{FFFD}"));
    assert_eq!(shown(&value), "ab\u{FFFD}cd\u{FFFD}");
    assert_eq!(
        format!("{:.3}", value.display()),
        "ab\u{FFFD} … (6 characters)"
    );
    assert_eq!(format!("{:.2}", value.display()), "ab … (6 characters)");
}

#[test]
fn a_control_character_prints_escaped_and_counts_as_one() {
    let value = Value::Ascii(b"Rembrandt\r\nvan Rijn\t\x1b[31m\x7f".to_vec());
    assert_eq!(
        shown(&value),
        "Rembrandt\\r\\nvan Rijn\\t\\u{1b}[31m\\u{7f}"
    );
    assert_eq!(
        format!("{:.10}", value.display()),
        "Rembrandt\\r … (26 characters)"
    );
    // A C1 control, NEXT LINE, written in UTF-8.
    let value = Value::Utf8("a\u{85}b".as_bytes().to_vec());
    assert_eq!(shown(&value), "a\\u{85}b");
    // Other characters, a non-breaking space among them, print as they are.
    let value = Value::Utf8("Café\u{a0}Monet".as_bytes().to_vec());
    assert_eq!(shown(&value), "Café\u{a0}Monet");
}

#[test]
fn a_text_cut_after_a_space_has_one_space_before_the_ellipsis() {
    let value = Value::Ascii(b"Shot at dawn\0".to_vec());
    assert_eq!(format!("{:.5}", value.display()), "Shot … (12 characters)");
    assert_eq!(format!("{:.4}", value.display()), "Shot … (12 characters)");
}

/// A writer that takes `room` bytes, then fails.
struct Failing {
    room: usize,
}

impl fmt::Write for Failing {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.room = self.room.checked_sub(s.len()).ok_or(fmt::Error)?;
        Ok(())
    }
}

#[test]
fn a_writer_that_fails_gives_its_error_back() {
    let values = [
        Value::Short((0..40).collect()),
        Value::Undefined(vec![1; 40]),
        Value::Rational(vec![
            Rational {
                numerator: 1,
                denominator: 3,
            };
            40
        ]),
        Value::Ascii(vec![b'x'; 200]),
        Value::Ascii(b"ab\xFFcd".to_vec()),
        Value::Ascii(b"a\nb\x1b".to_vec()),
    ];
    for value in &values {
        let whole = shown(value).len();
        for room in 0..whole {
            let mut out = Failing { room };
            assert_eq!(write!(out, "{}", value.display()), Err(fmt::Error));
        }
        let mut out = Failing { room: whole };
        assert_eq!(write!(out, "{}", value.display()), Ok(()));
    }
}
