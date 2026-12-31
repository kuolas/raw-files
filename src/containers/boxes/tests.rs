// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::ErrorKind;
use crate::cr3_builder::{BoxBuilder, SizeForm, file, ftyp};
use crate::testing::{FAR, FailsFar};
use std::io::Cursor;

/// The 16 bytes of the `uuid` box that the tests' maker has boxes in.
const MAKER: [u8; 16] = *b"a maker's own id";

/// The characters of [`MAKER`], as a type prints them.
const MAKER_TEXT: &str = "61206d61-6b65-7227-7320-6f776e206964";

/// A made-up brand, whose maker has two types of box that hold boxes: a `uuid`
/// box, and `VERS` in version 1 after 16 bytes.
const TEST_BRANDS: &[Brand] = &[Brand {
    code: *b"test",
    holders: &[
        Holder::of(BoxType::Extended(MAKER)).after(8),
        Holder::of(BoxType::Compact(*b"VERS"))
            .after(16)
            .in_versions(&[1]),
    ],
}];

/// A box of the type `kind` with nothing in it.
fn empty(kind: &[u8; 4]) -> BoxBuilder {
    BoxBuilder::new(kind)
}

/// The boxes of the file `bytes` under `limits`.
fn boxes_under(bytes: &[u8], limits: &Limits) -> Boxes {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    walk(&mut src, TEST_BRANDS, limits)
        .unwrap()
        .expect("a file built from boxes")
}

/// The boxes of a file of the tests' brand: its `ftyp`, then `boxes`, written
/// by the builder, then `tail`.
fn read_with_tail(boxes: &[BoxBuilder], tail: &[u8]) -> Vec<FileBox> {
    let mut bytes = ftyp(b"test").bytes();
    bytes.extend(file(boxes));
    bytes.extend(tail);
    let mut list = boxes_under(&bytes, &Limits::default()).list;
    assert_eq!(list.remove(0).byte_range(), 0..FTYP);
    list
}

/// As [`read_with_tail`], with nothing after the boxes.
fn read(boxes: &[BoxBuilder]) -> Vec<FileBox> {
    read_with_tail(boxes, &[])
}

/// The length of the `ftyp` box, after which the tests' own boxes start.
const FTYP: u64 = 24;

/// `boxes` as text: the type of each, and in parentheses those inside it.
fn names(boxes: &[FileBox]) -> String {
    let each: Vec<String> = boxes
        .iter()
        .map(|file_box| match file_box.children() {
            [] => file_box.box_type().to_string(),
            children => format!("{}({})", file_box.box_type(), names(children)),
        })
        .collect();
    each.join(" ")
}

#[test]
fn a_box_is_read_with_its_size_in_each_of_the_three_forms() {
    let list = read(&[
        empty(b"aaaa").with(&[1; 5]),
        empty(b"bbbb").sized(SizeForm::Bits64).with(&[1; 5]),
        empty(b"cccc").sized(SizeForm::Stated32(0)).with(&[1; 5]),
    ]);
    let places: Vec<_> = list
        .iter()
        .map(|found| (found.byte_range(), found.payload_range()))
        .collect();
    assert_eq!(
        places,
        [
            (FTYP..37, 32..37),
            (37..58, 53..58),
            // Size 0: to the end of the file.
            (58..71, 66..71),
        ]
    );
    assert_eq!(names(&list), "aaaa bbbb cccc");
}

#[test]
fn a_uuid_box_has_its_16_bytes_before_its_payload() {
    let id = *b"0123456789abcdef";
    let list = read(&[
        BoxBuilder::uuid(id).with(&[1; 5]),
        BoxBuilder::uuid(id).sized(SizeForm::Bits64),
        empty(b"free"),
    ]);
    assert_eq!(list[0].box_type(), BoxType::Extended(id));
    assert_eq!(list[0].byte_range(), FTYP..53);
    assert_eq!(list[0].payload_range(), 48..53);
    assert_eq!(list[1].box_type(), BoxType::Extended(id));
    assert_eq!(list[1].payload_range(), 85..85);
    assert_eq!(list[2].box_type(), BoxType::Compact(*b"free"));
}

/// Sizes that no box can have: smaller than its own header, or past the end.
/// The box and what follows are not listed, and what came before is.
#[test]
fn a_size_that_cannot_be_right_ends_the_walk_of_the_file() {
    let bad = |size| empty(b"baad").sized(size).with(&[0; 24]);
    let bad_uuid = |size| BoxBuilder::uuid(MAKER).sized(size).with(&[0; 24]);
    for broken in [
        bad(SizeForm::Stated32(2)),
        bad(SizeForm::Stated32(7)),
        bad(SizeForm::Stated32(8 + 24 + 8 + 1)),
        bad(SizeForm::Stated32(u32::MAX)),
        bad(SizeForm::Stated64(0)),
        bad(SizeForm::Stated64(1)),
        bad(SizeForm::Stated64(15)),
        bad(SizeForm::Stated64(16 + 24 + 8 + 1)),
        bad(SizeForm::Stated64(u64::MAX)),
        // The addition of this size to the box's place would wrap to 0.
        bad(SizeForm::Stated64(u64::MAX - FTYP - 8 + 1)),
        bad_uuid(SizeForm::Stated32(23)),
        bad_uuid(SizeForm::Stated64(31)),
    ] {
        let size = broken.size;
        let list = read(&[empty(b"good"), broken, empty(b"lost")]);
        assert_eq!(names(&list), "good", "{size:?}");
    }
    // The smallest and the largest size that are right.
    for (size, expected) in [
        (SizeForm::Stated32(8 + 24), "good fine last"),
        (SizeForm::Stated32(8 + 24 + 8), "good fine"),
        (SizeForm::Stated64(16 + 24), "good fine last"),
        (SizeForm::Stated64(16 + 24 + 8), "good fine"),
    ] {
        let fine = empty(b"fine").sized(size).with(&[0; 24]);
        let list = read(&[empty(b"good"), fine, empty(b"last")]);
        assert_eq!(names(&list), expected, "{size:?}");
    }
}

#[test]
fn a_header_cut_off_by_the_end_of_the_file_is_no_box() {
    let whole = |form| BoxBuilder::uuid(MAKER).sized(form).bytes();
    for tail in [
        whole(SizeForm::Bits32),
        whole(SizeForm::Bits64),
        empty(b"cutt").sized(SizeForm::Bits64).bytes(),
    ] {
        for len in 0..tail.len() {
            // A size that fits, so that only the header is at fault.
            let list = read_with_tail(&[empty(b"good")], &tail[..len]);
            assert_eq!(names(&list), "good", "{len} of {} bytes", tail.len());
        }
        assert_eq!(read_with_tail(&[empty(b"good")], &tail).len(), 2);
    }
}

#[test]
fn damage_inside_a_box_costs_what_follows_it_in_that_box_alone() {
    for damaged in [
        // To the end of the file, which only a box of the file may say.
        SizeForm::Stated32(0),
        SizeForm::Stated32(7),
        // Past the parent, and inside the file.
        SizeForm::Stated32(8 + 8 + 1),
        SizeForm::Stated64(u64::MAX),
    ] {
        let list = read(&[
            empty(b"moov").holding([
                empty(b"trak").holding([
                    empty(b"tkhd"),
                    empty(b"baad").sized(damaged),
                    empty(b"lost"),
                ]),
                empty(b"trak"),
            ]),
            empty(b"mdat").with(&[0; 64]),
        ]);
        assert_eq!(names(&list), "moov(trak(tkhd) trak) mdat", "{damaged:?}");
        // The gap that is a sign of it.
        let track = &list[0].children()[0];
        let last = track.children().last().unwrap();
        assert!(last.byte_range().end < track.payload_range().end);
    }
}

#[test]
fn the_standards_boxes_hold_boxes_and_an_unknown_one_none() {
    let counted = [0, 0, 0, 0, 0, 0, 0, 1];
    let list = read(&[
        empty(b"moov").holding([empty(b"trak").holding([empty(b"mdia").holding([empty(
            b"minf",
        )
        .holding([
            empty(b"dinf").holding([empty(b"dref").with(&counted).holding([empty(b"url ")])]),
            empty(b"stbl").holding([empty(b"stsd").with(&counted).holding([empty(b"avc1")])]),
        ])])])]),
        empty(b"what").holding([empty(b"free")]),
    ]);
    assert_eq!(
        names(&list),
        "moov(trak(mdia(minf(dinf(dref(url )) stbl(stsd(avc1)))))) what"
    );
}

#[test]
fn a_box_of_a_version_not_known_has_no_children() {
    let of_version = |kind: &[u8; 4], version: u8, before: usize| {
        let mut bytes = vec![0; before];
        bytes[0] = version;
        empty(kind).with(&bytes).holding([empty(b"free")])
    };
    for (kind, before, known) in [
        (b"stsd", 8, &[0, 1][..]),
        (b"dref", 8, &[0]),
        (b"VERS", 16, &[1]),
    ] {
        for version in [0, 1, 2, 255] {
            let list = read(&[of_version(kind, version, before), empty(b"last")]);
            assert_eq!(list.len(), 2);
            let children = usize::from(known.contains(&version));
            assert_eq!(list[0].children().len(), children, "{kind:?} {version}");
        }
    }
}

#[test]
fn a_makers_uuid_box_holds_boxes_after_its_fields_and_another_none() {
    let inside = || [empty(b"PICT")];
    let list = read(&[
        BoxBuilder::uuid(MAKER).with(&[0; 8]).holding(inside()),
        BoxBuilder::uuid(*b"another maker id")
            .with(&[0; 8])
            .holding(inside()),
    ]);
    let other = "616e6f74-6865-7220-6d61-6b6572206964";
    assert_eq!(names(&list), format!("{MAKER_TEXT}(PICT) {other}"));
    assert_eq!(list[0].children()[0].byte_range(), 56..64);
}

/// The payload ends inside the fields, or right after them.
#[test]
fn a_box_too_short_for_its_fields_has_no_children() {
    for len in 0..=16 {
        let fields = vec![1; len];
        let list = read(&[
            empty(b"VERS").with(&fields),
            BoxBuilder::uuid(MAKER).with(&fields[..len.min(8)]),
            empty(b"last"),
        ]);
        assert_eq!(names(&list), format!("VERS {MAKER_TEXT} last"), "{len}");
    }
    // With no byte after it, so none to take for its version.
    assert_eq!(names(&read(&[empty(b"VERS")])), "VERS");
}

#[test]
fn the_cap_on_boxes_counts_every_depth_and_ends_the_whole_walk() {
    let bytes = file(&[
        ftyp(b"test"),
        empty(b"moov").holding([
            empty(b"trak").holding([empty(b"tkhd"), empty(b"edts")]),
            empty(b"udta"),
        ]),
        empty(b"mdat"),
    ]);
    for (cap, expected) in [
        (0, ""),
        (1, "ftyp"),
        (2, "ftyp moov"),
        (3, "ftyp moov(trak)"),
        (4, "ftyp moov(trak(tkhd))"),
        (5, "ftyp moov(trak(tkhd edts))"),
        (6, "ftyp moov(trak(tkhd edts) udta)"),
        (7, "ftyp moov(trak(tkhd edts) udta) mdat"),
        (8, "ftyp moov(trak(tkhd edts) udta) mdat"),
    ] {
        let read = boxes_under(&bytes, &Limits::default().with_max_boxes(cap));
        assert_eq!(names(&read.list), expected, "{cap}");
        // The brand is no box of the list, and is read all the same.
        assert_eq!(read.brand, Some(*b"test"), "{cap}");
    }
}

#[test]
fn a_box_at_the_cap_on_depth_is_listed_without_its_children() {
    let bytes = file(&[
        ftyp(b"test"),
        empty(b"moov").holding([
            empty(b"trak").holding([empty(b"mdia").holding([empty(b"hdlr")])]),
            empty(b"udta"),
        ]),
        empty(b"mdat"),
    ]);
    for (cap, expected) in [
        (0, ""),
        (1, "ftyp moov mdat"),
        (2, "ftyp moov(trak udta) mdat"),
        (3, "ftyp moov(trak(mdia) udta) mdat"),
        (4, "ftyp moov(trak(mdia(hdlr)) udta) mdat"),
        (5, "ftyp moov(trak(mdia(hdlr)) udta) mdat"),
    ] {
        let read = boxes_under(&bytes, &Limits::default().with_max_box_depth(cap));
        assert_eq!(names(&read.list), expected, "{cap}");
    }
}

/// Boxes of eight bytes, each around the next: the deepest nesting a file of its
/// length can have.
#[test]
fn boxes_nested_without_a_cap_do_not_use_up_the_stack_of_the_walk() {
    const DEPTH: u32 = 100_000;
    let mut bytes = ftyp(b"test").bytes();
    for level in (1..=DEPTH).rev() {
        bytes.extend((level * 8).to_be_bytes());
        bytes.extend(b"moov");
    }
    let under_the_default = boxes_under(&bytes, &Limits::default());
    assert_eq!(crate::file_box::count(&under_the_default.list), 1 + 16);
    let read = boxes_under(&bytes, &Limits::unlimited());
    assert_eq!(
        crate::file_box::count(&read.list),
        usize::try_from(DEPTH).unwrap() + 1
    );
}

#[test]
fn a_file_of_another_brand_gives_its_brand_and_no_boxes() {
    for brand in [b"isom", b"heic", b"tesT"] {
        let bytes = file(&[ftyp(brand), empty(b"moov")]);
        let read = boxes_under(&bytes, &Limits::default());
        assert_eq!((read.brand, read.list.len()), (Some(*brand), 0));
    }
}

/// The reader fails at the second block, where the box after `ftyp` starts.
#[test]
fn no_box_after_the_first_is_read_of_another_brand() {
    let start = usize::try_from(FAR).unwrap();
    let of_brand = |brand: &[u8; 4]| {
        let mut first = ftyp(brand);
        first.before.resize(start - 8, 0);
        file(&[first, empty(b"moov")])
    };
    let read = |bytes| {
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        walk(&mut src, TEST_BRANDS, &Limits::default())
    };
    let other = read(of_brand(b"isom")).unwrap().unwrap();
    assert_eq!(other.brand, Some(*b"isom"));
    // A failure of the reader is no damage.
    let err = read(of_brand(b"test")).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Io);
}

#[test]
fn a_damaged_first_box_gives_no_brand() {
    let cut = |size| {
        let mut bytes = ftyp(b"test").sized(size).bytes();
        bytes.extend(empty(b"moov").bytes());
        bytes
    };
    for bytes in [
        cut(SizeForm::Stated32(7)),
        cut(SizeForm::Stated32(u32::MAX)),
        // A payload shorter than a brand.
        cut(SizeForm::Stated32(11)),
        b"\0\0\0\x08ftyp".to_vec(),
    ] {
        let read = boxes_under(&bytes, &Limits::default());
        assert_eq!((read.brand, read.list.len()), (None, 0));
    }
}

#[test]
fn a_file_whose_first_box_is_not_ftyp_is_not_built_from_boxes() {
    let mut moov_first = empty(b"moov").bytes();
    moov_first.extend(ftyp(b"test").bytes());
    for bytes in [
        &b""[..],
        b"\0\0\0\x08fty",
        b"ftypftyp"[4..].as_ref(),
        &moov_first,
    ] {
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let read = walk(&mut src, TEST_BRANDS, &Limits::default()).unwrap();
        assert!(read.is_none(), "{bytes:02X?}");
    }
}
