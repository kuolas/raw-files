// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

// The checks, evaluated at compile time as a rule's are: if one gives
// the wrong answer, the tests do not build.
const _: () = {
    assert!(decodes_to(&[FieldType::Short], u32::TYPES));
    assert!(decodes_to(&[FieldType::Short, FieldType::Long], u32::TYPES));
    assert!(!decodes_to(&[FieldType::Rational], u32::TYPES));
    assert!(!decodes_to(
        &[FieldType::Short, FieldType::SShort],
        u32::TYPES
    ));
    assert!(!decodes_to(&[], u32::TYPES));
    assert!(decodes_to(&[FieldType::Utf8], Text::TYPES));
    assert!(!decodes_to(&[FieldType::Undefined], Text::TYPES));
    assert!(fits_in_entry(&[FieldType::Short, FieldType::Long], Some(1)));
    assert!(fits_in_entry(&[FieldType::Short], Some(2)));
    assert!(fits_in_entry(&[FieldType::Byte], Some(4)));
    assert!(!fits_in_entry(&[FieldType::Short], Some(3)));
    assert!(!fits_in_entry(
        &[FieldType::Short, FieldType::Long],
        Some(2)
    ));
    assert!(!fits_in_entry(&[FieldType::Rational], Some(1)));
    assert!(!fits_in_entry(&[FieldType::Byte], None));
    assert!(!fits_in_entry(&[FieldType::Byte], Some(u32::MAX)));
};

/// Every field type there is.
const ALL: [FieldType; 14] = [
    FieldType::Byte,
    FieldType::Ascii,
    FieldType::Short,
    FieldType::Long,
    FieldType::Rational,
    FieldType::SByte,
    FieldType::Undefined,
    FieldType::SShort,
    FieldType::SLong,
    FieldType::SRational,
    FieldType::Float,
    FieldType::Double,
    FieldType::Ifd,
    FieldType::Utf8,
];

#[test]
fn each_shape_is_read_from_its_elements_types_alone() {
    // Each family, and the types of each, as the module's table gives
    // them; every other type is outside it.
    let families: [(&str, &[FieldType], &[FieldType]); 7] = [
        ("u8", u8::TYPES, &[FieldType::Byte, FieldType::Undefined]),
        (
            "u32",
            u32::TYPES,
            &[FieldType::Short, FieldType::Long, FieldType::Ifd],
        ),
        ("i16", i16::TYPES, &[FieldType::SShort]),
        ("i32", i32::TYPES, &[FieldType::SLong]),
        ("Rational", Rational::TYPES, &[FieldType::Rational]),
        (
            "SignedRational",
            SignedRational::TYPES,
            &[FieldType::SRational],
        ),
        ("Text", Text::TYPES, &[FieldType::Ascii, FieldType::Utf8]),
    ];
    for (name, family, expected) in families {
        for field_type in ALL {
            let inside = expected.contains(&field_type);
            assert_eq!(
                decodes_to(&[field_type], family),
                inside,
                "{name} {field_type}"
            );
        }
    }
    assert_eq!(<[u32; 2]>::TYPES, u32::TYPES);
    assert_eq!(<Vec<i16>>::TYPES, i16::TYPES);
    assert_eq!(<First<Rational>>::TYPES, Rational::TYPES);
}

#[test]
fn a_held_rule_fits_four_bytes_whatever_type_it_names() {
    // A shape of exactly `count` values fits when `count` values of its
    // largest type do.
    for field_type in ALL {
        for count in 0..=5 {
            let fits = count * field_type.size() <= 4;
            assert_eq!(
                fits_in_entry(&[field_type], Some(count)),
                fits,
                "{count} {field_type}"
            );
        }
    }
    assert_eq!(<[u8; 4]>::MAX_COUNT, Some(4));
    for max in [
        <Vec<u8>>::MAX_COUNT,
        <First<u8>>::MAX_COUNT,
        Text::MAX_COUNT,
    ] {
        assert_eq!(max, None);
    }
}

#[test]
#[should_panic(expected = "a rule names a type its shape is not read from")]
fn a_rule_of_another_family_is_refused() {
    let _ = Rule::<[u32; 4]>::new(0x0001, &[FieldType::Rational]);
}

#[test]
#[should_panic(expected = "a rule names a type its shape is not read from")]
fn a_rule_of_no_type_is_refused() {
    let _ = Rule::<Vec<u8>>::new(0x0001, &[]);
}

#[test]
#[should_panic(expected = "a rule names a type its shape is not read from")]
fn a_held_rule_of_another_family_is_refused() {
    let _ = Held::<[u8; 4]>::new(0x0001, &[FieldType::Ascii]);
}

#[test]
#[should_panic(expected = "a held rule's value may not fit in its entry")]
fn a_held_rule_longer_than_four_bytes_is_refused() {
    let _ = Held::<[u32; 2]>::new(0x0001, &[FieldType::Short, FieldType::Long]);
}

#[test]
#[should_panic(expected = "a held rule's value may not fit in its entry")]
fn a_held_rule_of_any_count_is_refused() {
    let _ = Held::<First<u32>>::new(0x0001, &[FieldType::Short]);
}

#[test]
fn a_rule_keeps_its_tag_and_types() {
    const RULE: Rule<Text> = Rule::new(0x010F, &[FieldType::Ascii, FieldType::Utf8]);
    const HELD: Held<[u32; 1]> = Held::new(0x0112, &[FieldType::Short]);
    assert_eq!((RULE.tag(), RULE.types()), (0x010F, Text::TYPES));
    assert_eq!(
        (HELD.tag(), HELD.types()),
        (0x0112, &[FieldType::Short][..])
    );
}

#[test]
fn values_decode_in_both_byte_orders() {
    use ByteOrder::{Big, Little};
    let short = u32::decode(FieldType::Short, &[0x01, 0x02], Little);
    assert_eq!(short, Some(0x0201));
    assert_eq!(
        u32::decode(FieldType::Short, &[0x01, 0x02], Big),
        Some(0x0102)
    );
    let long = [0x01, 0x02, 0x03, 0x04];
    assert_eq!(u32::decode(FieldType::Long, &long, Big), Some(0x0102_0304));
    assert_eq!(
        u32::decode(FieldType::Ifd, &long, Little),
        Some(0x0403_0201)
    );
    assert_eq!(i16::decode(FieldType::SShort, &[0xFF, 0xFE], Big), Some(-2));
    assert_eq!(
        i32::decode(FieldType::SLong, &[0xFE, 0xFF, 0xFF, 0xFF], Little),
        Some(-2)
    );
    let fraction = [0, 0, 0, 1, 0, 0, 0, 0];
    assert_eq!(
        Rational::decode(FieldType::Rational, &fraction, Big),
        Some(Rational {
            numerator: 1,
            denominator: 0
        }),
        "a zero denominator is kept"
    );
    let signed = [0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 3];
    assert_eq!(
        SignedRational::decode(FieldType::SRational, &signed, Big),
        Some(SignedRational {
            numerator: -1,
            denominator: 3
        })
    );
    // Bytes that are not one value give none.
    assert_eq!(u32::decode(FieldType::Short, &[1], Little), None);
    assert_eq!(u8::decode(FieldType::Byte, &[1, 2], Little), None);
    assert_eq!(
        <[u32; 2]>::decode(FieldType::Short, vec![1, 0, 2], Little),
        None
    );
    assert_eq!(
        <Vec<u32>>::decode(FieldType::Long, vec![1, 0, 0, 0, 2], Little),
        None
    );
    assert_eq!(
        <First<u32>>::decode(FieldType::Long, vec![1, 0], Little),
        None
    );
    // Bytes, kept as they are, of any count.
    let bytes = <Vec<u8>>::decode(FieldType::Undefined, vec![0, 0xFF, 7], Little);
    assert_eq!(bytes, Some(vec![0, 0xFF, 7]));
    assert_eq!(
        <[u8; 2]>::decode(FieldType::Byte, vec![1, 2], Big),
        Some([1, 2])
    );
    // Text: the bytes before the first NUL, or all of them.
    assert_eq!(
        Text::decode(FieldType::Ascii, b"ab\0c".to_vec(), Little),
        Some(b"ab".to_vec())
    );
    assert_eq!(
        Text::decode(FieldType::Utf8, b"\xC3\xA9".to_vec(), Big),
        Some(b"\xC3\xA9".to_vec())
    );
    assert_eq!(
        Text::decode(FieldType::Ascii, Vec::new(), Big),
        Some(Vec::new())
    );
}
