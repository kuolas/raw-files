// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::ErrorKind;
use crate::containers::tiff::{Block, Form, parse_ifd, walk, walk_file};
use crate::limits::Limits;
use crate::testing::assert_ordered;
use crate::testing::{fraction, signed_fraction};
use crate::tiff_builder::{Built, IfdId, ORDERS, Order, RawValue, TiffBuilder};
use std::io::Cursor;

#[test]
fn directories_are_named_and_ordered() {
    let all = [
        Directory::Ifd(0),
        Directory::Ifd(1),
        Directory::Ifd(12),
        Directory::SubIfd(0),
        Directory::SubIfd(3),
        Directory::Exif,
        Directory::Gps,
        Directory::Interop,
        Directory::MakerNote,
        Directory::MakerNoteSub(0x0011),
        Directory::MakerNoteSub(0x00B7),
        Directory::Private,
        Directory::MpIndex,
        Directory::TimedExif(7),
        Directory::TimedMakerNote(7),
        Directory::TimedMakerNote(12),
    ];
    let names: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert_eq!(
        names,
        [
            "IFD0",
            "IFD1",
            "IFD12",
            "SubIFD0",
            "SubIFD3",
            "Exif",
            "GPS",
            "Interop",
            "MakerNote",
            "MakerNote 0x0011",
            "MakerNote 0x00B7",
            "Private",
            "MP Index",
            "Timed Exif 7",
            "Timed MakerNote 7",
            "Timed MakerNote 12"
        ]
    );
    assert_ordered(&all);
}

/// The bytes of `value` in byte order `order`, as a file stores them,
/// written here apart from [`Value::decode`], so that the two check each
/// other.
fn encode(value: &Value, order: Order) -> Vec<u8> {
    let little = order == Order::Little;
    let u16s = |v: u16| {
        if little {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        }
    };
    let u32s = |v: u32| {
        if little {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        }
    };
    let u64s = |v: u64| {
        if little {
            v.to_le_bytes()
        } else {
            v.to_be_bytes()
        }
    };
    match value {
        Value::Byte(v) | Value::Ascii(v) | Value::Undefined(v) | Value::Utf8(v) => v.clone(),
        Value::SByte(v) => v.iter().map(|b| b.cast_unsigned()).collect(),
        Value::Short(v) => v.iter().flat_map(|&n| u16s(n)).collect(),
        Value::SShort(v) => v.iter().flat_map(|&n| u16s(n.cast_unsigned())).collect(),
        Value::Long(v) | Value::Ifd(v) => v.iter().flat_map(|&n| u32s(n)).collect(),
        Value::SLong(v) => v.iter().flat_map(|&n| u32s(n.cast_unsigned())).collect(),
        Value::Rational(v) => v
            .iter()
            .flat_map(|r| [u32s(r.numerator), u32s(r.denominator)])
            .flatten()
            .collect(),
        Value::SRational(v) => v
            .iter()
            .flat_map(|r| {
                [
                    u32s(r.numerator.cast_unsigned()),
                    u32s(r.denominator.cast_unsigned()),
                ]
            })
            .flatten()
            .collect(),
        Value::Float(v) => v.iter().flat_map(|&n| u32s(n.to_bits())).collect(),
        Value::Double(v) => v.iter().flat_map(|&n| u64s(n.to_bits())).collect(),
        Value::Long8(v) | Value::Ifd8(v) => v.iter().flat_map(|&n| u64s(n)).collect(),
        Value::SLong8(v) => v.iter().flat_map(|&n| u64s(n.cast_unsigned())).collect(),
    }
}

/// A value of every type held in the entry, where the type allows one
/// of four bytes or fewer, and one stored out of line.
fn values() -> Vec<Value> {
    vec![
        Value::Byte(vec![1, 0xFE]),
        Value::Byte((1..=9).collect()),
        Value::Ascii(b"ab\0".to_vec()),
        Value::Ascii(b"a longer text\0".to_vec()),
        Value::Short(vec![0x0102, 0xFFFE]),
        Value::Short(vec![1, 2, 0x0304]),
        Value::Long(vec![0x0102_0304]),
        Value::Long(vec![1, u32::MAX]),
        Value::Rational(vec![fraction(1, 3), fraction(5, 0)]),
        Value::SByte(vec![-1, 2, i8::MIN]),
        Value::SByte(vec![-128, -1, 0, 1, 127]),
        Value::Undefined(vec![0, 1, 2]),
        Value::Undefined((10..19).collect()),
        Value::SShort(vec![-2, 3]),
        Value::SShort(vec![-1, -2, i16::MIN]),
        Value::SLong(vec![-5]),
        Value::SLong(vec![-1, i32::MIN]),
        Value::SRational(vec![signed_fraction(-1, 3), signed_fraction(2, -5)]),
        Value::Float(vec![1.5]),
        Value::Float(vec![-0.25, f32::MAX]),
        Value::Double(vec![3.25]),
        Value::Double(vec![-1e300, 0.5]),
        Value::Ifd(vec![8]),
        Value::Ifd(vec![8, 0x0001_0000]),
        Value::Utf8("é\0".as_bytes().to_vec()),
        Value::Utf8("Zoë Lüthi\0".as_bytes().to_vec()),
    ]
}

/// A file in byte order `order` whose one IFD holds `values`, tagged
/// from 1 in order, each in its entry when it fits there and otherwise
/// at a place of its own.
fn file_of(values: &[Value], order: Order) -> (Built, IfdId) {
    let mut builder = TiffBuilder::new(order);
    let ifd = builder.ifd();
    for (i, value) in (1..).zip(values) {
        let bytes = encode(value, order);
        let count = u32::try_from(value.len()).unwrap();
        let code = value.field_type().to_code();
        if bytes.len() <= 4 {
            // Left-justified, as TIFF holds a value in its entry.
            let mut field = [0; 4];
            field[..bytes.len()].copy_from_slice(&bytes);
            builder.raw(ifd, i, code, count, RawValue::Inline(field));
        } else {
            let at = 1024 + 64 * u32::from(i);
            builder.raw(ifd, i, code, count, RawValue::Offset(at));
            builder.blob_at(u64::from(at), &bytes);
        }
    }
    (builder.build(), ifd)
}

/// Values of the types that only the 64-bit form has, one held in the entry and
/// one stored out of line.
fn values_of_64_bits() -> Vec<Value> {
    vec![
        Value::Long8(vec![0x0102_0304_0506_0708]),
        Value::Long8(vec![1, u64::MAX]),
        Value::SLong8(vec![-5]),
        Value::SLong8(vec![-1, i64::MIN]),
        Value::Ifd8(vec![0x0102_0304_0506_0708]),
        Value::Ifd8(vec![16, u64::MAX]),
    ]
}

/// [`file_of`] in the 64-bit form.
fn big_file_of(values: &[Value], order: Order) -> Vec<u8> {
    let mut builder = TiffBuilder::big(order);
    let ifd = builder.ifd();
    for (i, value) in (1..).zip(values) {
        let bytes = encode(value, order);
        let count = value.len() as u64;
        let code = value.field_type().to_code();
        let field = if bytes.len() <= 8 {
            let mut field = [0; 8];
            field[..bytes.len()].copy_from_slice(&bytes);
            RawValue::Inline8(field)
        } else {
            let at = 1024 + 64 * u64::from(i);
            builder.blob_at(at, &bytes);
            RawValue::Offset8(at)
        };
        builder.raw8(ifd, i, code, count, field);
    }
    builder.build().bytes
}

fn source(bytes: &[u8]) -> Source<Cursor<Vec<u8>>> {
    Source::new(Cursor::new(bytes.to_vec())).unwrap()
}

/// The entries of the IFD `ifd` of `built`, listed as `directory`.
fn entries_of(built: &Built, ifd: IfdId, directory: Directory, order: Order) -> Entries {
    let mut src = source(&built.bytes);
    let order = match order {
        Order::Little => ByteOrder::Little,
        Order::Big => ByteOrder::Big,
    };
    let block = Block::file(src.len());
    let at = built.ifd_offset(ifd);
    let (parsed, _) = parse_ifd(
        &mut src,
        &block,
        at,
        order,
        Form::Bits32,
        &Limits::default(),
    )
    .unwrap();
    let mut entries = Entries::new();
    entries.push(directory, &parsed);
    entries
}

#[test]
fn values_of_every_type_in_both_byte_orders_in_and_out_of_the_entry() {
    let expected = values();
    for order in ORDERS {
        let (built, ifd) = file_of(&expected, order);
        let entries = entries_of(&built, ifd, Directory::Ifd(0), order);
        assert_eq!(entries.len(), expected.len(), "{order:?}");
        let mut src = source(&built.bytes);
        for (entry, value) in entries.iter().zip(&expected) {
            let what = format!("{value:?} ({order:?})");
            assert_eq!(entry.field_type(), value.field_type(), "{what}");
            assert_eq!(entry.count(), value.len() as u64, "{what}");
            let len = encode(value, order).len() as u64;
            assert_eq!(entry.value_len(), len, "{what}");
            assert_eq!(entry.byte_range().is_none(), len <= 4, "{what}");
            assert_eq!(&entry.read(&mut src, 1024).unwrap(), value, "{what}");
        }
    }
}

#[test]
fn values_of_every_type_in_the_64_bit_form() {
    let mut expected = values();
    expected.extend(values_of_64_bits());
    for order in ORDERS {
        let mut src = source(&big_file_of(&expected, order));
        let entries = Entries::of_tree(&walk_file(&mut src, &Limits::default()).unwrap());
        assert_eq!(entries.len(), expected.len(), "{order:?}");
        assert_eq!(entries.skipped_entries(Directory::Ifd(0)), 0, "{order:?}");
        for (entry, value) in entries.iter().zip(&expected) {
            let what = format!("{value:?} ({order:?})");
            let len = encode(value, order).len() as u64;
            assert_eq!(entry.field_type(), value.field_type(), "{what}");
            assert_eq!(entry.count(), value.len() as u64, "{what}");
            assert_eq!(entry.value_len(), len, "{what}");
            // An entry holds a value of up to eight bytes.
            assert_eq!(entry.byte_range().is_none(), len <= 8, "{what}");
            let held = (len <= 8).then_some(value);
            assert_eq!(entry.held_value().as_ref(), held, "{what}");
            assert_eq!(&entry.read(&mut src, 1024).unwrap(), value, "{what}");
        }
    }
}

#[test]
fn a_type_of_the_64_bit_form_is_unknown_in_the_32_bit_form() {
    for order in ORDERS {
        let mut values = values_of_64_bits();
        values.push(Value::Double(vec![3.25]));
        let (built, ifd) = file_of(&values, order);
        let entries = entries_of(&built, ifd, Directory::Ifd(0), order);
        assert_eq!(entries.len(), 1, "{order:?}");
        assert_eq!(
            entries.iter().next().unwrap().field_type(),
            FieldType::Double
        );
        assert_eq!(entries.skipped_entries(Directory::Ifd(0)), 6, "{order:?}");
    }
}

#[test]
fn a_rational_keeps_a_zero_numerator_and_denominator_as_recorded() {
    // 0/0, 5/0 and 0/7, written by hand in each byte order.
    let little = [
        0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0,
    ];
    let big = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7,
    ];
    let expected = Value::Rational(vec![fraction(0, 0), fraction(5, 0), fraction(0, 7)]);
    for (order, bytes) in [(ByteOrder::Little, little), (ByteOrder::Big, big)] {
        let value = Value::decode(FieldType::Rational, order, bytes.to_vec());
        assert_eq!(value, expected, "{order:?}");
    }
}

#[test]
fn a_signed_rational_keeps_each_sign_where_it_is_recorded() {
    // -1/3 and 2/-5, written by hand in each byte order.
    let little = [
        0xFF, 0xFF, 0xFF, 0xFF, 3, 0, 0, 0, 2, 0, 0, 0, 0xFB, 0xFF, 0xFF, 0xFF,
    ];
    let big = [
        0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 3, 0, 0, 0, 2, 0xFF, 0xFF, 0xFF, 0xFB,
    ];
    // Not normalized: 2/-5 keeps its sign below the line, where
    // `reduced` would give -2/5.
    let expected = Value::SRational(vec![signed_fraction(-1, 3), signed_fraction(2, -5)]);
    for (order, bytes) in [(ByteOrder::Little, little), (ByteOrder::Big, big)] {
        let value = Value::decode(FieldType::SRational, order, bytes.to_vec());
        assert_eq!(value, expected, "{order:?}");
    }
}

#[test]
fn an_inline_value_is_read_without_the_file() {
    let expected = Value::SShort(vec![-2, 3]);
    let (built, ifd) = file_of(std::slice::from_ref(&expected), Order::Big);
    let entries = entries_of(&built, ifd, Directory::Exif, Order::Big);
    let entry = entries.entry(Directory::Exif, 1).unwrap();
    assert_eq!(entry.read(&mut source(&[]), 0).unwrap(), expected);
}

#[test]
fn a_value_is_read_up_to_the_cap_and_refused_past_it() {
    let value = Value::Long(vec![1, 2, 3]);
    let (built, ifd) = file_of(std::slice::from_ref(&value), Order::Little);
    let entry = entries_of(&built, ifd, Directory::Ifd(0), Order::Little)
        .entry(Directory::Ifd(0), 1)
        .unwrap();
    let mut src = source(&built.bytes);
    assert_eq!(entry.read(&mut src, 12).unwrap(), value);
    let err = entry.read(&mut src, 11).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{err:?}");
    let start = entry.byte_range().unwrap().start;
    assert_eq!(err.offset(), Some(start), "{err:?}");
    // A shorter file, as an entry of another file may meet: its value
    // lies past the end.
    let shrunk = &built.bytes[..usize::try_from(start).unwrap() + 4];
    let err = entry.read(&mut source(shrunk), 12).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Malformed, "{err:?}");
}

#[test]
fn a_byte_range_is_where_any_out_of_line_value_lies() {
    let (built, ifd) = file_of(&[Value::Short(vec![1, 2, 3])], Order::Little);
    let entry = entries_of(&built, ifd, Directory::Ifd(0), Order::Little)
        .entry(Directory::Ifd(0), 1)
        .unwrap();
    let start = 1024 + 64;
    assert_eq!(entry.byte_range(), Some(start..start + 6));
    assert_eq!(entry.directory(), Directory::Ifd(0));
    assert_eq!(entry.tag(), 1);
}

#[test]
fn text_is_cut_at_the_nul_trimmed_of_spaces_and_lossy() {
    let text = |bytes: &[u8]| {
        let value = Value::Ascii(bytes.to_vec());
        value.to_text().map(Cow::into_owned)
    };
    assert_eq!(text(b"NIKON\0garbage").as_deref(), Some("NIKON"));
    assert_eq!(text(b"SONY       \0").as_deref(), Some("SONY"));
    assert_eq!(text(b"  a b  ").as_deref(), Some("a b"));
    assert_eq!(text(b"\ttab\t\0").as_deref(), Some("\ttab\t"));
    assert_eq!(text(b"caf\xE9\0").as_deref(), Some("caf\u{FFFD}"));
    assert_eq!(text(b"   \0"), None);
    assert_eq!(text(b"\0NIKON"), None);
    assert_eq!(text(b""), None);
    let utf8 = Value::Utf8("  Zoë\0".as_bytes().to_vec());
    assert_eq!(utf8.to_text().as_deref(), Some("Zoë"));
    // Text of any length, unlike the metadata's 255 bytes.
    let long = vec![b'a'; 1000];
    assert_eq!(text(&long).map(|t| t.len()), Some(1000));
    assert_eq!(Value::Byte(b"abc".to_vec()).to_text(), None);
    assert_eq!(Value::Undefined(b"abc".to_vec()).to_text(), None);
}

#[test]
fn a_text_is_copied_only_when_a_byte_is_replaced() {
    let ascii = Value::Ascii(b"SONY       \0".to_vec());
    assert!(matches!(ascii.to_text(), Some(Cow::Borrowed("SONY"))));
    let utf8 = Value::Utf8("  Zoë\0".as_bytes().to_vec());
    assert!(matches!(utf8.to_text(), Some(Cow::Borrowed("Zoë"))));
    // An ASCII value may hold UTF-8 bytes all the same.
    let ascii = Value::Ascii("Zoë\0".as_bytes().to_vec());
    assert!(matches!(ascii.to_text(), Some(Cow::Borrowed("Zoë"))));
    // What cleaning cuts off is not replaced: garbage after the NUL.
    let garbage = Value::Ascii(b"NIKON\0\xFF".to_vec());
    assert!(matches!(garbage.to_text(), Some(Cow::Borrowed("NIKON"))));
    let latin1 = Value::Ascii(b"caf\xE9\0".to_vec());
    let text = latin1.to_text();
    assert!(matches!(text, Some(Cow::Owned(_))), "{text:?}");
    assert_eq!(text.as_deref(), Some("caf\u{FFFD}"));
}

#[test]
fn bytes_are_given_for_the_types_made_of_bytes() {
    for value in values() {
        let made_of_bytes = matches!(
            value.field_type(),
            FieldType::Byte | FieldType::Undefined | FieldType::Ascii | FieldType::Utf8
        );
        assert_eq!(value.as_bytes().is_some(), made_of_bytes, "{value:?}");
        if let Some(bytes) = value.as_bytes() {
            assert_eq!(bytes.len(), value.len(), "{value:?}");
        }
        assert!(!value.is_empty(), "{value:?}");
    }
    assert_eq!(
        Value::Ascii(b"ab\0".to_vec()).as_bytes(),
        Some(&b"ab\0"[..])
    );
    assert!(Value::Short(Vec::new()).is_empty());
    assert_eq!(
        Value::Rational(vec![fraction(1, 2), fraction(3, 4)]).len(),
        2
    );
}

#[test]
fn every_value_has_its_type() {
    let types: Vec<FieldType> = values()
        .iter()
        .chain(&values_of_64_bits())
        .map(Value::field_type)
        .collect();
    for field_type in (0..=u16::MAX).filter_map(FieldType::from_code) {
        assert!(types.contains(&field_type), "{field_type:?}");
    }
}

#[test]
fn entries_keep_the_directories_in_order_with_their_skipped_counts() {
    for order in ORDERS {
        // A first IFD of two good entries beside three that cannot be
        // read: a type no standard defines, a length that overflows,
        // and a value past the end of the file; a second IFD whose
        // every entry is bad; a third with a tag repeated.
        let mut builder = TiffBuilder::new(order);
        let first = builder.ifd();
        builder
            .short(first, 0x0001, &[1])
            .raw(first, 0x0002, 99, 1, RawValue::Inline([0; 4]))
            .raw(first, 0x0003, 4, 0x4000_0000, RawValue::Offset(8))
            .raw(first, 0x0004, 1, 16, RawValue::Offset(0xFFFF_0000))
            .short(first, 0x0005, &[5]);
        let second = builder.ifd();
        builder.raw(second, 0x0001, 0, 1, RawValue::Inline([0; 4]));
        let third = builder.ifd();
        builder
            .short(third, 0x0007, &[1])
            .short(third, 0x0007, &[2])
            .short(third, 0x0006, &[3]);
        builder.unsorted(third);
        let built = builder.build();

        let mut entries = entries_of(&built, first, Directory::Exif, order);
        let mut src = source(&built.bytes);
        let block = Block::file(src.len());
        let byte_order = match order {
            Order::Little => ByteOrder::Little,
            Order::Big => ByteOrder::Big,
        };
        for (ifd, directory) in [(second, Directory::Gps), (third, Directory::SubIfd(0))] {
            let at = built.ifd_offset(ifd);
            let (parsed, _) = parse_ifd(
                &mut src,
                &block,
                at,
                byte_order,
                Form::Bits32,
                &Limits::default(),
            )
            .unwrap();
            entries.push(directory, &parsed);
        }

        let what = format!("{order:?}");
        let found: Vec<Directory> = entries.directories().to_vec();
        assert_eq!(
            found,
            [Directory::Exif, Directory::Gps, Directory::SubIfd(0)],
            "{what}"
        );
        assert_eq!(entries.skipped_entries(Directory::Exif), 3, "{what}");
        assert_eq!(entries.skipped_entries(Directory::Gps), 1, "{what}");
        assert_eq!(entries.skipped_entries(Directory::SubIfd(0)), 0, "{what}");
        assert_eq!(entries.skipped_entries(Directory::Interop), 0, "{what}");
        let tags = |directory| -> Vec<u16> {
            entries
                .in_directory(directory)
                .iter()
                .map(Entry::tag)
                .collect()
        };
        assert_eq!(tags(Directory::Exif), [1, 5], "{what}");
        assert!(tags(Directory::Gps).is_empty(), "{what}");
        assert_eq!(tags(Directory::SubIfd(0)), [7, 7, 6], "{what}");
        assert!(tags(Directory::Interop).is_empty(), "{what}");
        assert_eq!(entries.len(), 5, "{what}");
        assert!(!entries.is_empty());
        let all: Vec<(Directory, u16)> = entries
            .iter()
            .map(|entry| (entry.directory(), entry.tag()))
            .collect();
        let by_ref: Vec<(Directory, u16)> = (&entries)
            .into_iter()
            .map(|entry| (entry.directory(), entry.tag()))
            .collect();
        assert_eq!(all, by_ref, "{what}");
        assert_eq!(all.first(), Some(&(Directory::Exif, 1)), "{what}");

        // The first of a repeated tag, in the order the IFD lists them.
        let repeated = entries.entry(Directory::SubIfd(0), 7).unwrap();
        assert_eq!(repeated.read(&mut src, 64).unwrap(), Value::Short(vec![1]));
        assert_eq!(entries.entry(Directory::Exif, 2), None, "{what}");
        assert_eq!(entries.entry(Directory::Interop, 1), None, "{what}");
    }
}

/// The entries of the TIFF file `built`, walked as a file is opened.
fn walked(built: &Built) -> Entries {
    let mut src = source(&built.bytes);
    let block = Block::file(src.len());
    Entries::of_tree(&walk(&mut src, &block, &Limits::default()).unwrap())
}

/// The directories of `entries`, in order, each with the first value of
/// its tag 0x0100, which tells the test's IFDs apart.
fn directories_and_ids(entries: &Entries, built: &Built) -> Vec<(Directory, u16)> {
    let mut src = source(&built.bytes);
    entries
        .directories()
        .iter()
        .map(|&directory| {
            let id = match entries
                .entry(directory, 0x0100)
                .map(|e| e.read(&mut src, 64))
            {
                Some(Ok(Value::Short(v))) => v.first().copied().unwrap_or(u16::MAX),
                _ => u16::MAX,
            };
            (directory, id)
        })
        .collect()
}

#[test]
fn a_tree_is_listed_in_walk_order_its_subifds_numbered_depth_first() {
    for order in ORDERS {
        // IFD0 with SubIFDs a and b, a with its own SubIFD c; its Exif
        // and GPS IFDs; IFD1 with a SubIFD d; the Exif IFD's
        // Interoperability IFD.
        let mut builder = TiffBuilder::new(order);
        let [ifd0, a, b, c, exif, gps, ifd1, d, interop] = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|id| {
            let ifd = builder.ifd();
            builder.short(ifd, 0x0100, &[id]);
            ifd
        });
        builder.subifds(ifd0, &[a, b]).subifds(a, &[c]);
        builder
            .exif(ifd0, exif)
            .gps(ifd0, gps)
            .interop(exif, interop);
        builder.next(ifd0, Some(ifd1)).subifds(ifd1, &[d]);
        let built = builder.build();
        let entries = walked(&built);
        assert_lists_agree(&entries);
        assert_eq!(
            directories_and_ids(&entries, &built),
            [
                (Directory::Ifd(0), 0),
                (Directory::SubIfd(0), 1),
                (Directory::SubIfd(1), 3),
                (Directory::SubIfd(2), 2),
                (Directory::Exif, 4),
                (Directory::Ifd(1), 6),
                (Directory::SubIfd(3), 7),
                (Directory::Interop, 8),
                (Directory::Gps, 5),
            ],
            "{order:?}"
        );
    }
}

#[test]
fn a_gps_ifd_shared_with_the_chain_is_listed_once_in_the_chain() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let [ifd0, ifd1] = [0, 1].map(|id| {
            let ifd = builder.ifd();
            builder.short(ifd, 0x0100, &[id]);
            ifd
        });
        builder.next(ifd0, Some(ifd1)).gps(ifd0, ifd1);
        let built = builder.build();
        let entries = walked(&built);
        assert_eq!(
            directories_and_ids(&entries, &built),
            [(Directory::Ifd(0), 0), (Directory::Ifd(1), 1)],
            "{order:?}"
        );
        assert_eq!(entries.in_directory(Directory::Gps).len(), 0);
    }
}

#[test]
fn a_tree_lists_each_directorys_skipped_entries() {
    let mut builder = TiffBuilder::new(Order::Little);
    let (ifd0, exif) = (builder.ifd(), builder.ifd());
    builder.exif(ifd0, exif).short(exif, 0x9207, &[5]);
    builder
        .raw(exif, 0x0001, 99, 1, RawValue::Inline([0; 4]))
        .raw(exif, 0x0002, 3, 8, RawValue::Offset(0xFFFF_0000));
    let entries = walked(&builder.build());
    assert_eq!(entries.skipped_entries(Directory::Ifd(0)), 0);
    assert_eq!(entries.skipped_entries(Directory::Exif), 2);
    let tags: Vec<u16> = entries
        .in_directory(Directory::Exif)
        .iter()
        .map(Entry::tag)
        .collect();
    assert_eq!(tags, [0x9207]);
}

#[test]
fn a_directory_at_a_position_already_listed_is_not_listed_again() {
    // The same IFD reached as the Exif IFD and as a MakerNote IFD: kept
    // under the first; another IFD after it is still added.
    let (built, ifd) = file_of(&[Value::Short(vec![1])], Order::Little);
    let mut entries = entries_of(&built, ifd, Directory::Exif, Order::Little);
    let mut src = source(&built.bytes);
    let block = Block::file(src.len());
    let at = built.ifd_offset(ifd);
    let (same, _) = parse_ifd(
        &mut src,
        &block,
        at,
        ByteOrder::Little,
        Form::Bits32,
        &Limits::default(),
    )
    .unwrap();
    assert!(!entries.push(Directory::MakerNote, &same));
    assert_eq!(entries.directories(), [Directory::Exif]);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries.in_directory(Directory::MakerNote).len(), 0);

    let mut builder = TiffBuilder::new(Order::Little);
    let (first, second) = (builder.ifd(), builder.ifd());
    builder.short(first, 1, &[1]).short(second, 2, &[2]);
    let built = builder.build();
    let mut entries = entries_of(&built, first, Directory::Exif, Order::Little);
    let mut src = source(&built.bytes);
    let block = Block::file(src.len());
    let at = built.ifd_offset(second);
    let (other, _) = parse_ifd(
        &mut src,
        &block,
        at,
        ByteOrder::Little,
        Form::Bits32,
        &Limits::default(),
    )
    .unwrap();
    assert!(entries.push(Directory::MakerNote, &other));
    assert_eq!(
        entries.directories(),
        [Directory::Exif, Directory::MakerNote]
    );
}

/// Checks that the two lists `entries` keeps of its directories agree:
/// as many items in each, and each directory's entries, by the range
/// kept for it, are entries of the directory named at its position.
fn assert_lists_agree(entries: &Entries) {
    assert_eq!(entries.directories.len(), entries.found.len());
    for (&directory, found) in entries.directories.iter().zip(&entries.found) {
        let listed = entries.entries.get(found.entries.clone()).unwrap();
        assert!(
            listed.iter().all(|entry| entry.directory() == directory),
            "{directory}: {listed:?}"
        );
    }
}

#[test]
fn the_directories_and_their_entries_are_slices_in_the_files_order() {
    for order in ORDERS {
        // An Exif IFD of two entries, a GPS IFD whose one entry is
        // left out, a SubIFD of three; then the Exif IFD again, as a
        // MakerNote, which is refused.
        let mut builder = TiffBuilder::new(order);
        let first = builder.ifd();
        builder
            .short(first, 0x0001, &[1])
            .short(first, 0x0002, &[2]);
        let second = builder.ifd();
        builder.raw(second, 0x0001, 99, 1, RawValue::Inline([0; 4]));
        let third = builder.ifd();
        builder
            .short(third, 0x0003, &[3])
            .short(third, 0x0004, &[4])
            .short(third, 0x0005, &[5]);
        let built = builder.build();
        let mut entries = entries_of(&built, first, Directory::Exif, order);
        let mut src = source(&built.bytes);
        let block = Block::file(src.len());
        let byte_order = match order {
            Order::Little => ByteOrder::Little,
            Order::Big => ByteOrder::Big,
        };
        let parsed = |src: &mut Source<Cursor<Vec<u8>>>, ifd| {
            let at = built.ifd_offset(ifd);
            parse_ifd(
                src,
                &block,
                at,
                byte_order,
                Form::Bits32,
                &Limits::default(),
            )
            .unwrap()
            .0
        };
        assert!(entries.push(Directory::Gps, &parsed(&mut src, second)));
        assert!(entries.push(Directory::SubIfd(0), &parsed(&mut src, third)));
        assert!(!entries.push(Directory::MakerNote, &parsed(&mut src, first)));

        let what = format!("{order:?}");
        assert_lists_agree(&entries);
        // Every directory found, in the order found, the GPS IFD among
        // them though none of its entries could be listed.
        assert_eq!(
            entries.directories(),
            [Directory::Exif, Directory::Gps, Directory::SubIfd(0)],
            "{what}"
        );
        let tags = |directory| -> Vec<u16> {
            entries
                .in_directory(directory)
                .iter()
                .map(Entry::tag)
                .collect()
        };
        assert_eq!(tags(Directory::Exif), [1, 2], "{what}");
        assert!(entries.in_directory(Directory::Gps).is_empty(), "{what}");
        assert_eq!(tags(Directory::SubIfd(0)), [3, 4, 5], "{what}");
        // A directory the file lacks, or that was refused, is empty.
        assert!(
            entries.in_directory(Directory::MakerNote).is_empty(),
            "{what}"
        );
        assert!(
            entries.in_directory(Directory::Interop).is_empty(),
            "{what}"
        );
        // The directories' entries, joined in the directories' order,
        // are every entry, in the file's order.
        let joined: Vec<&Entry> = entries
            .directories()
            .iter()
            .flat_map(|&directory| entries.in_directory(directory))
            .collect();
        assert_eq!(joined, entries.iter().collect::<Vec<_>>(), "{what}");
        assert_eq!(entries.len(), 5, "{what}");
    }
}

#[test]
fn no_entries_from_no_directory() {
    let entries = Entries::new();
    assert!(entries.is_empty());
    assert_eq!(entries.len(), 0);
    assert_eq!(entries.directories().len(), 0);
    assert_eq!(entries.in_directory(Directory::Ifd(0)).len(), 0);
    assert_eq!(entries.iter().len(), 0);
    assert_eq!(entries.skipped_entries(Directory::Ifd(0)), 0);
}
