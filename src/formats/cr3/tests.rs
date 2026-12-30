// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::*;
use crate::ErrorKind;
use crate::containers::boxes;
use crate::cr3_builder::{BoxBuilder, CANON, cr3, file, first_mut, ftyp, hevc_cr3};
use crate::formats::BRANDS;
use crate::testing::{FAR, FailsFar};

/// Whether the file of `boxes` is claimed as a CR3, read under `limits`.
fn claimed_under(boxes: &[BoxBuilder], limits: &Limits) -> bool {
    let mut src = Source::new(Cursor::new(file(boxes))).unwrap();
    let read = boxes::walk(&mut src, BRANDS, limits).unwrap().unwrap();
    claims(&mut src, &read).unwrap()
}

/// As [`claimed_under`], under the default limits.
fn claimed(boxes: &[BoxBuilder]) -> bool {
    claimed_under(boxes, &Limits::default())
}

/// The small CR3 with `text` as the version text in Canon's box.
fn with_version(text: &[u8]) -> Vec<BoxBuilder> {
    let mut boxes = cr3();
    let canon = first_mut(&mut boxes, b"moov").child_mut(b"uuid");
    canon.child_mut(b"CNCV").before = text.to_vec();
    boxes
}

#[test]
fn a_cr3_is_told_by_its_brand_and_its_version_text() {
    assert!(claimed(&cr3()));
    assert!(claimed(&hevc_cr3()));
    assert!(claimed(&with_version(b"CanonCR3")));
    for text in [
        &b"CanonCRM_001/00.09.00/00.00.00"[..],
        b"CanonCR",
        b"",
        b" CanonCR3",
    ] {
        assert!(!claimed(&with_version(text)), "{text:?}");
    }
    for brand in [b"isom", b"crx_", b"CRX "] {
        let mut boxes = cr3();
        boxes[0] = ftyp(brand);
        assert!(!claimed(&boxes), "{brand:?}");
    }
}

/// The container gives no boxes of another brand, so the claim's own test of it
/// is asked with boxes that say otherwise.
#[test]
fn the_claim_asks_for_the_brand_itself() {
    let mut src = Source::new(Cursor::new(file(&cr3()))).unwrap();
    let read = boxes::walk(&mut src, BRANDS, &Limits::default());
    let mut read = read.unwrap().unwrap();
    for (brand, expected) in [
        (Some(*b"crx "), true),
        (Some(*b"isom"), false),
        (None, false),
    ] {
        read.brand = brand;
        assert_eq!(claims(&mut src, &read).unwrap(), expected, "{brand:?}");
    }
}

#[test]
fn a_file_of_the_brand_without_the_text_in_its_place_is_no_cr3() {
    let mut no_movie = cr3();
    no_movie.retain(|file_box| file_box.kind != *b"moov");
    let mut no_text = cr3();
    first_mut(&mut no_text, b"moov")
        .child_mut(b"uuid")
        .children
        .retain(|file_box| file_box.kind != *b"CNCV");
    let mut another_uuid = cr3();
    first_mut(&mut another_uuid, b"moov")
        .child_mut(b"uuid")
        .extended = Some([0; 16]);
    for boxes in [no_movie, no_text, another_uuid] {
        assert!(!claimed(&boxes));
    }
}

/// Each of Canon's boxes with a version holds boxes in the version that files
/// show, and in no other.
#[test]
fn canons_boxes_of_another_version_hold_no_boxes() {
    for (kind, before, known) in [
        (b"CDI1", 4, 0),
        (b"HEVC", 4, 0),
        (b"THMB", 16, 1),
        (b"PRVW", 16, 1),
    ] {
        for version in [0, 1, 2] {
            let mut fields = vec![0; before];
            fields[0] = version;
            let inside = BoxBuilder::new(b"free");
            let tested = BoxBuilder::new(kind).with(&fields).holding([inside]);
            let bytes = file(&[ftyp(b"crx "), tested]);
            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let read = boxes::walk(&mut src, BRANDS, &Limits::default());
            let list = read.unwrap().unwrap().list;
            let children = usize::from(version == known);
            assert_eq!(list[1].children().len(), children, "{kind:?} {version}");
        }
    }
}

#[test]
fn another_companys_box_before_canons_is_passed_over() {
    let mut boxes = cr3();
    let movie = first_mut(&mut boxes, b"moov");
    movie.children.insert(0, BoxBuilder::uuid([0; 16]));
    assert!(claimed(&boxes));
}

/// A file that has a box twice is read by the first.
#[test]
fn a_second_box_of_a_kind_does_not_stand_for_the_first() {
    let second = BoxBuilder::uuid(CANON).holding([BoxBuilder::new(b"CNCV").with(b"CanonCR3")]);
    let mut boxes = with_version(b"another");
    first_mut(&mut boxes, b"moov").children.push(second.clone());
    boxes.push(BoxBuilder::new(b"moov").holding([second]));
    assert!(!claimed(&boxes));
}

#[test]
fn a_cap_that_leaves_the_text_out_leaves_no_cr3() {
    // `ftyp`, `moov`, Canon's box and `CNCV`, at depth 3.
    for (cap, expected) in [(3, false), (4, true)] {
        let limits = Limits::default().with_max_boxes(cap);
        assert_eq!(claimed_under(&cr3(), &limits), expected, "{cap}");
    }
    for (cap, expected) in [(2, false), (3, true)] {
        let limits = Limits::default().with_max_box_depth(cap);
        assert_eq!(claimed_under(&cr3(), &limits), expected, "{cap}");
    }
}

#[test]
fn a_reader_that_fails_at_the_text_fails_the_claim() {
    let mut boxes = cr3();
    let canon = first_mut(&mut boxes, b"moov").child_mut(b"uuid");
    // Its header ends the first block, and its text starts the second.
    let far = usize::try_from(FAR).unwrap();
    let before = 24 + 8 + 24;
    let filler = BoxBuilder::new(b"free").with(&vec![0; far - 8 - 8 - before]);
    canon.children.insert(0, filler);
    let bytes = file(&boxes);
    let limits = Limits::default().with_max_boxes(5);
    let mut whole = Source::new(Cursor::new(bytes.clone())).unwrap();
    let read = boxes::walk(&mut whole, BRANDS, &limits).unwrap().unwrap();
    assert!(claims(&mut whole, &read).unwrap());

    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let read = boxes::walk(&mut src, BRANDS, &limits).unwrap().unwrap();
    let err = claims(&mut src, &read).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Io);
}

/// What [`parse`] gives of the file of `boxes`, read under `limits`.
fn parsed_under(boxes: &[BoxBuilder], limits: &Limits) -> Parsed {
    let mut src = Source::new(Cursor::new(file(boxes))).unwrap();
    let read = boxes::walk(&mut src, BRANDS, limits).unwrap().unwrap();
    parse(&mut src, &read, limits).unwrap()
}

const ALL_FOUR: [Directory; 4] = [
    Directory::Ifd(0),
    Directory::Exif,
    Directory::Gps,
    Directory::MakerNote,
];

/// Under a lower cap the first directories stay, and the previews all do.
#[test]
fn the_cap_on_directories_holds_for_the_four() {
    for cap in 0..=5 {
        let limits = Limits::default().with_max_ifds(cap);
        let parsed = parsed_under(&cr3(), &limits);
        let listed = usize::try_from(cap).unwrap().min(4);
        assert_eq!(parsed.entries.directories(), &ALL_FOUR[..listed], "{cap}");
        assert_eq!(parsed.previews.len(), 3);
    }
    // One that cannot be read counts as well.
    let mut boxes = cr3();
    let canon = first_mut(&mut boxes, b"moov").child_mut(b"uuid");
    canon.child_mut(b"CMT1").before[0] = b'X';
    let parsed = parsed_under(&boxes, &Limits::default().with_max_ifds(2));
    assert_eq!(parsed.entries.directories(), [Directory::Exif]);
}

/// A cap that one directory crosses costs that one, IFD0 included, and is no
/// error: nothing about the format is told by it.
#[test]
fn a_directory_past_the_cap_on_entries_costs_itself_alone() {
    // IFD0 and the MakerNote have three entries, and the others two and one.
    let limits = Limits::default().with_max_ifd_entries(2);
    let parsed = parsed_under(&cr3(), &limits);
    let left = [Directory::Exif, Directory::Gps];
    assert_eq!(parsed.entries.directories(), left);
    assert!(parsed.entries.skipped_directories().is_empty());
    assert_eq!(parsed.metadata.orientation, Orientation::NoTransforms);
    assert_eq!(parsed.previews.len(), 3);
}

/// The reader fails at the header of the structure in `CMT1`, and then at its
/// directory alone.
#[test]
fn a_reader_that_fails_at_a_directory_is_an_error() {
    let far = usize::try_from(FAR).unwrap();
    for readable in [0, 8] {
        let mut boxes = cr3();
        let canon = first_mut(&mut boxes, b"moov").child_mut(b"uuid");
        // `CMT1` comes first, after a box that fills the first block up to
        // `readable` bytes of its payload.
        let index = canon
            .children
            .iter()
            .position(|inner| inner.kind == *b"CMT1");
        let block = canon.children.remove(index.unwrap());
        let before = 24 + 8 + 24;
        let filler = BoxBuilder::new(b"free").with(&vec![0; far - before - 8 - 8 - readable]);
        canon.children.splice(0..0, [filler, block]);
        let bytes = file(&boxes);
        let limits = Limits::default();
        let mut whole = Source::new(Cursor::new(bytes.clone())).unwrap();
        let read = boxes::walk(&mut whole, BRANDS, &limits).unwrap().unwrap();
        let parsed = parse(&mut whole, &read, &limits).unwrap();
        assert_eq!(parsed.entries.directories(), ALL_FOUR);

        // Only `CMT1` is left, so nothing else can fail.
        let mut alone = canon_box(&read.list).unwrap().clone();
        alone.set_children(alone.children()[1..2].to_vec());
        let mut movie = movie(&read.list).unwrap().clone();
        movie.set_children(vec![alone]);
        let read = Boxes {
            brand: read.brand,
            list: vec![movie],
        };
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let err = parse(&mut src, &read, &limits).map(|_| ()).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Io, "{readable}");
    }
}
