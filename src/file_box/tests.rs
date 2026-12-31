// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// A box of the type `kind` at `bytes`, with a header of eight bytes.
fn file_box(kind: &[u8; 4], bytes: Range<u64>) -> FileBox {
    let payload = bytes.start + 8;
    FileBox::new(BoxType::Compact(*kind), bytes, payload)
}

#[test]
fn a_type_prints_its_characters_and_escapes_every_other_byte() {
    for (bytes, text) in [
        (*b"moov", "moov"),
        (*b"url ", "url "),
        (*b"~\"' ", "~\"' "),
        ([0xA9, b'n', b'a', b'm'], "\\xA9nam"),
        ([0x00, 0x1F, 0x7F, 0xFF], "\\x00\\x1F\\x7F\\xFF"),
        // So that no two types print alike.
        (*b"\\x41", "\\x5Cx41"),
    ] {
        let box_type = BoxType::Compact(bytes);
        assert_eq!(box_type.to_string(), text);
        let quoted = text.replace('"', "\\\"");
        assert_eq!(format!("{box_type:?}"), format!("Compact(\"{quoted}\")"));
    }
}

#[test]
fn an_extended_type_prints_as_a_uuid() {
    let box_type = BoxType::Extended([
        0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E,
        0xFF,
    ]);
    let text = "00010203-0405-0607-0809-0a0b0c0d0eff";
    assert_eq!(box_type.to_string(), text);
    assert_eq!(format!("{box_type:?}"), format!("Extended(\"{text}\")"));
}

#[test]
fn types_are_ordered_by_their_bytes_the_compact_ones_first() {
    let ordered = [
        BoxType::Compact(*b"free"),
        BoxType::Compact(*b"moov"),
        BoxType::Extended([0x00; 16]),
        BoxType::Extended([0x01; 16]),
    ];
    assert!(ordered.is_sorted_by(|before, after| before < after));
}

#[test]
fn a_child_is_the_first_of_its_type_and_not_one_further_down() {
    let mut inner = file_box(b"mdia", 24..40);
    inner.set_children(vec![file_box(b"hdlr", 32..40)]);
    let mut parent = file_box(b"trak", 0..56);
    parent.set_children(vec![
        file_box(b"tkhd", 8..24),
        inner,
        file_box(b"tkhd", 40..56),
    ]);
    let found = parent
        .first_child(BoxType::Compact(*b"tkhd"))
        .expect("a tkhd");
    assert_eq!(found.byte_range(), 8..24);
    assert_eq!(parent.first_child(BoxType::Compact(*b"hdlr")), None);
}

#[test]
fn a_child_of_an_extended_type_is_found_by_its_16_bytes() {
    let of_company = |id: u8, bytes: Range<u64>| {
        let payload = bytes.start + 24;
        FileBox::new(BoxType::Extended([id; 16]), bytes, payload)
    };
    let mut parent = file_box(b"moov", 0..56);
    parent.set_children(vec![of_company(1, 8..32), of_company(2, 32..56)]);
    let found = parent
        .first_child(BoxType::Extended([2; 16]))
        .expect("the second");
    assert_eq!(found.byte_range(), 32..56);
    assert_eq!(parent.first_child(BoxType::Compact(*b"uuid")), None);
}

#[test]
fn counting_and_dropping_take_every_depth_and_no_stack() {
    assert_eq!(count(&[]), 0);
    let mut parent = file_box(b"trak", 0..56);
    parent.set_children(vec![file_box(b"tkhd", 8..24), file_box(b"mdia", 24..40)]);
    assert_eq!(count(&[parent, file_box(b"mdat", 56..64)]), 4);

    let mut nested = file_box(b"moov", 0..8);
    for _ in 1..200_000 {
        let mut around = file_box(b"moov", 0..8);
        around.set_children(vec![nested]);
        nested = around;
    }
    let boxes = [nested];
    assert_eq!(count(&boxes), 200_000);
}
