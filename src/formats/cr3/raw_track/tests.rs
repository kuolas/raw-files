// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::*;
use crate::ErrorKind;
use crate::containers::boxes;
use crate::cr3_builder::{
    BoxBuilder, FULL_SIZE as PICTURE_SIZE, RAW_SIZE, SMALL_RAW_SIZE, coding, coding_mut, cr3, file,
    first_mut,
};
use crate::formats::BRANDS;
use crate::limits::Limits;
use crate::testing::{FAR, FailsFar};

/// The size of the picture of the small CR3.
const PICTURE: Size = Size {
    width: PICTURE_SIZE.0 as u32,
    height: PICTURE_SIZE.1 as u32,
};

/// What the file of `boxes`, whose picture is `picture`, says of its raw image.
fn read_for(boxes: &[BoxBuilder], picture: Option<Size>) -> RawTrack {
    let mut src = Source::new(Cursor::new(file(boxes))).unwrap();
    let read = boxes::walk(&mut src, BRANDS, &Limits::default());
    let list = read.unwrap().unwrap().list;
    RawTrack::read(&mut src, &list, picture).unwrap()
}

/// The size of the raw frame of the file of `boxes`, if it has one.
fn size_of(boxes: &[BoxBuilder]) -> Option<(u32, u32)> {
    let raw = read_for(boxes, Some(PICTURE));
    let size = raw.frames().first()?.size();
    Some((size.width, size.height))
}

/// The tracks of `boxes`, to change.
fn tracks_mut(boxes: &mut [BoxBuilder]) -> &mut Vec<BoxBuilder> {
    &mut first_mut(boxes, b"moov").children
}

#[test]
fn the_raw_frame_is_that_of_the_third_track() {
    let raw = read_for(&cr3(), Some(PICTURE));
    let (width, height) = RAW_SIZE;
    assert_eq!(raw.frames(), [RawFrame::new(Size { width, height }, None)]);
}

/// The description's own width and height, 24 bytes into it, are not the raw
/// size on 47 of the measured files.
#[test]
fn the_size_of_the_description_is_not_read() {
    let mut boxes = cr3();
    for track in tracks_mut(&mut boxes) {
        if track.kind != *b"trak" {
            continue;
        }
        let tables = track.child_mut(b"mdia").child_mut(b"minf");
        let descriptions = tables.child_mut(b"stbl").child_mut(b"stsd");
        if let Some(coded) = descriptions.children.first_mut()
            && coded.kind == *b"CRAW"
        {
            coded.before[24..28].copy_from_slice(&[0x20, 0, 0x20, 0]);
        }
    }
    assert_eq!(size_of(&boxes), Some(RAW_SIZE));
}

/// The size holds the picture, in both sides, and one that is exactly as large
/// does.
#[test]
fn a_raw_image_smaller_than_the_picture_is_no_frame() {
    let (width, height) = (PICTURE.width, PICTURE.height);
    for (size, expected) in [
        ((width, height), true),
        ((width - 1, height), false),
        ((width, height - 1), false),
        ((0, 0), false),
        ((u32::MAX, u32::MAX), true),
    ] {
        let mut boxes = cr3();
        *coding_mut(&mut boxes, 2) = coding(size, 0);
        assert_eq!(size_of(&boxes), expected.then_some(size), "{size:?}");
    }
}

/// Neither the small image nor the second one of Dual Pixel RAW stands in for a
/// third track that gives no size.
#[test]
fn no_other_track_stands_in_for_the_third() {
    let mut boxes = cr3();
    let list = tracks_mut(&mut boxes);
    let third = list
        .iter()
        .rposition(|found| found.kind == *b"trak")
        .unwrap()
        - 1;
    let second_image = list[third].clone();
    list.push(second_image);
    assert_eq!(size_of(&boxes), Some(RAW_SIZE));

    // The small image, as large as the full-size one.
    *coding_mut(&mut boxes, 1) = coding(RAW_SIZE, 0);
    *coding_mut(&mut boxes, 2) = coding(SMALL_RAW_SIZE, 0);
    assert_eq!(size_of(&boxes), None);
    coding_mut(&mut boxes, 2).kind = *b"free";
    assert_eq!(size_of(&boxes), None);

    let mut two = cr3();
    tracks_mut(&mut two).truncate(4);
    assert_eq!(size_of(&two), None);
}

#[test]
fn a_track_that_is_no_picture_gives_no_frame() {
    let mut boxes = cr3();
    let tracks = tracks_mut(&mut boxes);
    let third = &mut tracks[4];
    let tables = third.child_mut(b"mdia").child_mut(b"minf");
    let descriptions = tables.child_mut(b"stbl").child_mut(b"stsd");
    // A box that holds boxes as `CRAW` does, but is another.
    let coded = descriptions.child_mut(b"CRAW");
    let inside = std::mem::take(&mut coded.children);
    *coded = BoxBuilder::new(b"CCTP").with(&[0; 12]).holding(inside);
    assert_eq!(size_of(&boxes), None);
}

#[test]
fn a_file_whose_picture_has_no_known_size_gives_no_frame() {
    let raw = read_for(&cr3(), None);
    assert!(raw.frames().is_empty());
    assert_eq!(raw.compression, None);
}

/// A box cut short gives what is whole: a size without the levels, or nothing.
#[test]
fn a_box_cut_short_gives_no_size() {
    for (len, size, compression) in [
        (27, Some(RAW_SIZE), Some(RawCompression::Lossless)),
        (26, Some(RAW_SIZE), None),
        (16, Some(RAW_SIZE), None),
        (15, None, None),
        (11, None, None),
        (0, None, None),
    ] {
        let mut boxes = cr3();
        coding_mut(&mut boxes, 2).before.truncate(len);
        assert_eq!(size_of(&boxes), size, "{len}");
        let raw = read_for(&boxes, Some(PICTURE));
        assert_eq!(raw.compression, compression, "{len}");
    }
}

/// Only the two numbers that files show are named.
#[test]
fn the_kind_of_compression_is_told_by_the_levels() {
    for (levels, name) in [
        (0x00, "lossless CRX"),
        (0x03, "lossy CRX"),
        (0x01, "CRX"),
        (0x10, "CRX"),
        (0x13, "CRX"),
    ] {
        let mut boxes = cr3();
        *coding_mut(&mut boxes, 2) = coding(RAW_SIZE, levels);
        let raw = read_for(&boxes, Some(PICTURE));
        let err = raw.undecoded();
        assert_eq!(err.kind(), ErrorKind::Unsupported);
        let expected = format!(
            "the raw data is {name}, the compression of Canon's CR3 files, which this version \
             does not decode"
        );
        assert_eq!(err.to_string(), expected, "{levels:#x}");
    }
}

#[test]
fn a_frame_of_another_file_is_told_from_one_that_is_not_decoded() {
    let raw = read_for(&cr3(), Some(PICTURE));
    let own = raw.frames()[0];
    assert_eq!(raw.undecoded_frame(&own).kind(), ErrorKind::Unsupported);
    let other = RawFrame::new(PICTURE, None);
    assert_eq!(raw.undecoded_frame(&other).kind(), ErrorKind::Malformed);
}

/// The reader fails at the width, at the height, and at the levels alone.
#[test]
fn a_reader_that_fails_at_the_coding_is_an_error() {
    let far = usize::try_from(FAR).unwrap();
    for readable in [8, 12, 26] {
        let mut boxes = cr3();
        // A box in front of `moov` moves the third track's `CMP1` to where only
        // `readable` bytes of its payload can be read.
        let bytes = file(&boxes);
        let last = |bytes: &[u8]| bytes.windows(4).rposition(|four| four == b"CMP1").unwrap();
        let filler = far - readable - (last(&bytes) + 4) - 8;
        boxes.insert(1, BoxBuilder::new(b"free").with(&vec![0; filler]));
        let bytes = file(&boxes);
        assert_eq!(last(&bytes) + 4 + readable, far);
        let mut whole = Source::new(Cursor::new(bytes.clone())).unwrap();
        let read = boxes::walk(&mut whole, BRANDS, &Limits::default());
        let list = read.unwrap().unwrap().list;
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let err = RawTrack::read(&mut src, &list, Some(PICTURE)).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Io, "{readable}");
    }
}
