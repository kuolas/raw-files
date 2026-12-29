// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

/// Every field type, in declaration order.
const TYPES: [FieldType; 17] = [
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
    FieldType::Long8,
    FieldType::SLong8,
    FieldType::Ifd8,
    FieldType::Utf8,
];

#[test]
fn field_types_have_their_codes_sizes_and_names() {
    let codes = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16, 17, 18, 129];
    let sizes = [1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8, 4, 8, 8, 8, 1];
    let names = [
        "BYTE",
        "ASCII",
        "SHORT",
        "LONG",
        "RATIONAL",
        "SBYTE",
        "UNDEFINED",
        "SSHORT",
        "SLONG",
        "SRATIONAL",
        "FLOAT",
        "DOUBLE",
        "IFD",
        "LONG8",
        "SLONG8",
        "IFD8",
        "UTF-8",
    ];
    for (i, field_type) in TYPES.into_iter().enumerate() {
        assert_eq!(field_type.to_code(), codes[i], "{field_type:?}");
        assert_eq!(field_type.size(), sizes[i], "{field_type:?}");
        assert_eq!(FieldType::from_code(codes[i]), Some(field_type));
    }
    assert_names(&TYPES, FieldType::name, &names);
    assert_ordered(&TYPES);
}

#[test]
fn only_the_known_codes_name_a_type() {
    let known = (0..=u16::MAX)
        .filter_map(FieldType::from_code)
        .map(FieldType::to_code);
    assert!(known.eq([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 16, 17, 18, 129]));
}
