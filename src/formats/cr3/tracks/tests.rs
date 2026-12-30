// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::*;
use crate::ErrorKind;
use crate::box_types::canon;
use crate::containers::boxes;
use crate::cr3_builder::{
    BoxBuilder, FULL_SIZE, SizeForm, cr3, file, first_mut, payload_at, tables_mut, words,
};
use crate::formats::BRANDS;
use crate::jpeg_stub::stub;
use crate::limits::Limits;
use crate::testing::{FAR, FailsFar};

/// Where the first sample of the first track of the file of `boxes` lies.
fn sample(boxes: &[BoxBuilder]) -> Option<Range<u64>> {
    let mut src = Source::new(Cursor::new(file(boxes))).unwrap();
    let read = boxes::walk(&mut src, BRANDS, &Limits::default());
    let list = read.unwrap().unwrap().list;
    let track = tracks(&list).next().unwrap();
    first_sample(&mut src, track).unwrap()
}

/// The small CR3 with its table `kind` in place of the one of type `old`.
fn with_table(old: &[u8; 4], kind: &[u8; 4], payload: &[u8]) -> Vec<BoxBuilder> {
    let mut boxes = cr3();
    *tables_mut(&mut boxes).child_mut(old) = BoxBuilder::new(kind).with(payload);
    boxes
}

/// The length of the first sample when its size is in a table `kind` that holds
/// `payload`.
fn size_by(kind: &[u8; 4], payload: &[u8]) -> Option<u64> {
    sample(&with_table(b"stsz", kind, payload)).map(|sample| sample.end - sample.start)
}

/// Where the first sample starts when its offset is in a table `kind` that holds
/// `payload`.
fn offset_by(kind: &[u8; 4], payload: &[u8]) -> Option<u64> {
    sample(&with_table(b"co64", kind, payload)).map(|sample| sample.start)
}

#[test]
fn the_tracks_are_those_of_moov_with_how_each_is_coded() {
    let mut boxes = cr3();
    boxes.push(BoxBuilder::new(b"trak"));
    let mut src = Source::new(Cursor::new(file(&boxes))).unwrap();
    let read = boxes::walk(&mut src, BRANDS, &Limits::default());
    let list = read.unwrap().unwrap().list;
    let coded: Vec<_> = tracks(&list)
        .map(|track| description(track).unwrap().box_type().to_bytes())
        .collect();
    assert_eq!(coded, [*b"CRAW", *b"CRAW", *b"CRAW", *b"CTMD"]);
    let first = tracks(&list).next().and_then(description).unwrap();
    assert!(first.child(canon::JPEG).is_some());
}

#[test]
fn a_track_is_its_first_sample() {
    let boxes = cr3();
    let start = payload_at(&boxes, b"mdat");
    let len = u64::try_from(stub(FULL_SIZE).len()).unwrap();
    assert_eq!(sample(&boxes), Some(start..start + len));
}

#[test]
fn a_size_is_read_in_each_form_of_its_table() {
    // One size for all samples has no list after the count.
    assert_eq!(size_by(b"stsz", &words(&[0, 7, 1])), Some(7));
    assert_eq!(size_by(b"stsz", &words(&[0, 0, 2, 9, 5])), Some(9));
    assert_eq!(size_by(b"stsz", &words(&[0, 0, 1, 0])), Some(0));
    let small = |bits: u32, list: &[u8]| {
        let payload = [words(&[0, bits, 2]), list.to_vec()].concat();
        size_by(b"stz2", &payload)
    };
    assert_eq!(small(4, &[0x95]), Some(9));
    assert_eq!(small(8, &[0x59, 5]), Some(0x59));
    assert_eq!(small(16, &[0, 0x55, 0, 5]), Some(0x55));
    // The three bytes before the bits are reserved.
    assert_eq!(small(0x0100_0008, &[9, 5]), Some(9));
    for bits in [0, 1, 12, 32] {
        assert_eq!(small(bits, &[0; 8]), None, "{bits}");
    }
}

#[test]
fn an_offset_is_read_in_each_form_of_its_table() {
    let start = payload_at(&cr3(), b"mdat");
    let wide = [words(&[0, 1]), start.to_be_bytes().to_vec()].concat();
    assert_eq!(offset_by(b"co64", &wide), Some(start));
    // A table of 32 bits is four bytes shorter, and `mdat` starts as much
    // earlier. The sample still lies inside the file.
    let start = u32::try_from(start).unwrap() - 4;
    assert_eq!(
        offset_by(b"stco", &words(&[0, 1, start])),
        Some(start.into())
    );
}

#[test]
fn a_table_that_is_damaged_gives_no_sample() {
    let version = 0x0100_0000;
    for (kind, payload) in [
        (b"stsz", words(&[version, 7, 1])),
        (b"stsz", words(&[0, 7, 0])),
        (b"stsz", words(&[0, 7])),
        (b"stsz", words(&[0, 0, 1])),
        (b"stsz", Vec::new()),
        (b"stz2", words(&[version, 8, 1, 0])),
        (b"stz2", words(&[0, 8, 0, 0])),
        (b"stz2", words(&[0, 8, 1])),
        (b"stz2", words(&[0, 16, 1])),
        (b"free", words(&[0, 7, 1])),
    ] {
        assert_eq!(size_by(kind, &payload), None, "{kind:?} {payload:?}");
    }
    for (kind, payload) in [
        (b"co64", words(&[version, 1, 0, 8])),
        (b"co64", words(&[0, 0, 0, 8])),
        (b"co64", words(&[0, 1, 0])),
        (b"co64", Vec::new()),
        (b"stco", words(&[version, 1, 8])),
        (b"stco", words(&[0, 0, 8])),
        (b"stco", words(&[0, 1])),
        (b"free", words(&[0, 1, 0, 8])),
    ] {
        assert_eq!(offset_by(kind, &payload), None, "{kind:?} {payload:?}");
    }
}

/// The offset counts from the start of the file, and the sample ends inside it.
#[test]
fn a_sample_lies_inside_the_file() {
    let len = u64::try_from(file(&cr3()).len()).unwrap();
    let size = u64::try_from(stub(FULL_SIZE).len()).unwrap();
    for (offset, inside) in [
        (len - size, true),
        (len - size + 1, false),
        (len, false),
        (u64::MAX, false),
    ] {
        let payload = [words(&[0, 1]), offset.to_be_bytes().to_vec()].concat();
        assert_eq!(offset_by(b"co64", &payload).is_some(), inside, "{offset}");
    }
}

/// An offset is one of the file, whatever box is there.
#[test]
fn a_sample_can_lie_outside_mdat() {
    let mut boxes = cr3();
    boxes.push(BoxBuilder::new(b"free").with(&[0; 200]));
    let start = payload_at(&boxes, b"free");
    let payload = [words(&[0, 1]), start.to_be_bytes().to_vec()].concat();
    *tables_mut(&mut boxes).child_mut(b"co64") = BoxBuilder::new(b"co64").with(&payload);
    let size = u64::try_from(stub(FULL_SIZE).len()).unwrap();
    assert_eq!(sample(&boxes), Some(start..start + size));
}

#[test]
fn a_track_whose_data_is_in_another_file_gives_no_sample() {
    let with = |index: u8, entries: &[u32]| {
        let mut boxes = cr3();
        let media = first_mut(&mut boxes, b"moov")
            .child_mut(b"trak")
            .child_mut(b"mdia")
            .child_mut(b"minf");
        media.child_mut(b"dinf").child_mut(b"dref").children = entries
            .iter()
            .map(|flags| BoxBuilder::new(b"url ").with(&flags.to_be_bytes()))
            .collect();
        let coded = tables_mut(&mut boxes).child_mut(b"stsd");
        coded.child_mut(b"CRAW").before[7] = index;
        sample_is_there(&boxes)
    };
    assert!(with(1, &[1]));
    assert!(with(2, &[0, 1]));
    assert!(!with(1, &[0, 1]));
    assert!(!with(1, &[0]));
    // The flag is the lowest bit alone, in version 0.
    assert!(with(1, &[3]));
    assert!(!with(1, &[2]));
    assert!(!with(1, &[0x0100_0001]));
    // The entries are numbered from 1.
    assert!(!with(0, &[1]));
    assert!(!with(2, &[1]));
}

/// Whether the first track of `boxes` has a sample. The box around its table may
/// have changed its length, so where it lies is not asked.
fn sample_is_there(boxes: &[BoxBuilder]) -> bool {
    sample(boxes).is_some()
}

#[test]
fn a_track_without_one_of_its_boxes_gives_no_sample() {
    for path in [
        &[b"mdia"][..],
        &[b"mdia", b"minf"],
        &[b"mdia", b"minf", b"dinf"],
        &[b"mdia", b"minf", b"dinf", b"dref"],
        &[b"mdia", b"minf", b"stbl"],
        &[b"mdia", b"minf", b"stbl", b"stsd"],
        &[b"mdia", b"minf", b"stbl", b"stsd", b"CRAW"],
    ] {
        let mut boxes = cr3();
        let mut found = first_mut(&mut boxes, b"moov").child_mut(b"trak");
        for kind in path {
            found = found.child_mut(kind);
        }
        found.kind = *b"free";
        // A description of another type is still the first one.
        let expected = path.last() == Some(&b"CRAW");
        assert_eq!(sample_is_there(&boxes), expected, "{path:?}");
    }
    let mut boxes = cr3();
    let coded = tables_mut(&mut boxes).child_mut(b"stsd");
    coded.children.clear();
    assert!(!sample_is_there(&boxes));
}

/// Each table is the only one past the first block, in its turn.
#[test]
fn a_reader_that_fails_at_a_table_is_an_error() {
    for kind in [b"stsz", b"co64"] {
        let mut boxes = cr3();
        let tables = &mut tables_mut(&mut boxes).children;
        let index = tables.iter().position(|table| table.kind == *kind);
        let last = tables.remove(index.unwrap());
        let far = usize::try_from(FAR).unwrap();
        tables.push(BoxBuilder::new(b"free").with(&vec![0; far]));
        tables.push(last);
        fails_at_the_first_sample(&file(&boxes));
    }
}

/// Checks that the first sample of the file `bytes` is read, and that a reader
/// that fails past the first block fails there.
fn fails_at_the_first_sample(bytes: &[u8]) {
    let mut whole = Source::new(Cursor::new(bytes.to_vec())).unwrap();
    let read = boxes::walk(&mut whole, BRANDS, &Limits::default());
    let list = read.unwrap().unwrap().list;
    let track = tracks(&list).next().unwrap();
    assert!(first_sample(&mut whole, track).unwrap().is_some());

    let mut src = Source::new(FailsFar(Cursor::new(bytes.to_vec()))).unwrap();
    let err = first_sample(&mut src, track).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Io);
}

/// A box whose stated size runs past its parent is not listed, so its track has
/// no table.
#[test]
fn a_table_with_a_wrong_size_gives_no_sample() {
    let mut boxes = cr3();
    tables_mut(&mut boxes).child_mut(b"stsz").size = SizeForm::Stated32(u32::MAX);
    assert_eq!(sample(&boxes), None);
}
