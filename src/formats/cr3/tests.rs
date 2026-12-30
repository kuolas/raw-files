// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::*;
use crate::ErrorKind;
use crate::containers::boxes;
use crate::cr3_builder::{
    BoxBuilder, CANON, RATING, XMP, cr3, file, first_mut, ftyp, hevc_cr3, packet,
};
use crate::formats::BRANDS;
use crate::orientation::Orientation;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{Order, TiffBuilder};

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

/// The directories of the small CR3: those of the four boxes, then those of the
/// timed metadata.
const ALL: [Directory; 8] = [
    Directory::Ifd(0),
    Directory::Exif,
    Directory::Gps,
    Directory::MakerNote,
    Directory::TimedExif(7),
    Directory::TimedMakerNote(7),
    Directory::TimedMakerNote(8),
    Directory::TimedMakerNote(9),
];

/// Under a lower cap the first directories stay, and the previews all do.
#[test]
fn the_cap_on_directories_holds_for_every_one() {
    for cap in 0..=9 {
        let limits = Limits::default().with_max_ifds(cap);
        let parsed = parsed_under(&cr3(), &limits);
        let listed = usize::try_from(cap).unwrap().min(ALL.len());
        assert_eq!(parsed.entries.directories(), &ALL[..listed], "{cap}");
        assert_eq!(parsed.previews.len(), 3);
    }
    // One that cannot be read counts as well.
    let mut boxes = cr3();
    let canon = first_mut(&mut boxes, b"moov").child_mut(b"uuid");
    canon.child_mut(b"CMT1").before[0] = b'X';
    let parsed = parsed_under(&boxes, &Limits::default().with_max_ifds(2));
    assert_eq!(parsed.entries.directories(), [Directory::Exif]);
    let parsed = parsed_under(&boxes, &Limits::default().with_max_ifds(5));
    assert_eq!(parsed.entries.directories(), &ALL[1..5]);
}

/// A cap that one directory crosses costs that one, IFD0 included, and is no
/// error: nothing about the format is told by it.
#[test]
fn a_directory_past_the_cap_on_entries_costs_itself_alone() {
    // Exif has eight entries, IFD0 and the MakerNote three, and GPS one. Of the timed
    // ones, the Exif directory has one, that of type 7 two, and the others three.
    let all_but_exif: Vec<_> = ALL.into_iter().filter(|&d| d != Directory::Exif).collect();
    let small = [
        Directory::Gps,
        Directory::TimedExif(7),
        Directory::TimedMakerNote(7),
    ];
    for (cap, left) in [(3, &all_but_exif[..]), (2, &small)] {
        let limits = Limits::default().with_max_ifd_entries(cap);
        let parsed = parsed_under(&cr3(), &limits);
        assert_eq!(parsed.entries.directories(), left);
        assert!(parsed.entries.skipped_directories().is_empty());
        let metadata = parsed.metadata;
        assert_eq!(metadata.camera.recorded_make.is_some(), cap == 3);
        let turned = metadata.orientation != Orientation::NoTransforms;
        assert_eq!(turned, cap == 3);
        assert_eq!((metadata.image_size, metadata.raw_size), (None, None));
        assert_eq!(parsed.previews.len(), 3);
    }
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
        assert_eq!(parsed.entries.directories(), &ALL[..4]);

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

/// The payload of the box `kind` of Canon's in `boxes`, to change.
fn block_mut<'a>(boxes: &'a mut [BoxBuilder], kind: &[u8; 4]) -> &'a mut Vec<u8> {
    let canon = first_mut(boxes, b"moov").child_mut(b"uuid");
    &mut canon.child_mut(kind).before
}

/// A size of the picture with a zero is none, and with none there is no raw size
/// either, since nothing says that the raw image holds the picture.
#[test]
fn a_file_with_no_size_of_its_picture_gives_no_raw_size() {
    for tag in [0xA002, 0xA003] {
        let mut boxes = cr3();
        let block = block_mut(&mut boxes, b"CMT2");
        let entry = [u16::to_le_bytes(tag), 3_u16.to_le_bytes()].concat();
        let at = block.windows(4).position(|four| four == entry).unwrap();
        block[at + 8..at + 10].copy_from_slice(&[0, 0]);
        let parsed = parsed_under(&boxes, &Limits::default());
        assert_eq!(parsed.metadata.image_size, None, "{tag:#x}");
        assert_eq!(parsed.metadata.raw_size, None, "{tag:#x}");
        assert!(parsed.raw.unwrap().frames().is_empty(), "{tag:#x}");
        assert!(parsed.metadata.exposure.exposure_time().is_some());
    }
}

/// A cap that leaves a directory out leaves out its values, and no other's.
#[test]
fn the_cap_on_directories_holds_for_the_metadata() {
    for (cap, camera, exposure) in [(0, false, false), (1, true, false), (2, true, true)] {
        let limits = Limits::default().with_max_ifds(cap);
        let metadata = parsed_under(&cr3(), &limits).metadata;
        assert_eq!(metadata.camera.recorded_make.is_some(), camera, "{cap}");
        assert_eq!(
            metadata.exposure.exposure_time().is_some(),
            exposure,
            "{cap}"
        );
        assert_eq!(metadata.image_size.is_some(), exposure, "{cap}");
        assert!(metadata.xmp.is_some());
    }
}

/// The packet is read under the cap on one value, and a longer one is none.
#[test]
fn the_packet_is_read_up_to_the_cap_on_a_value() {
    let len = u64::try_from(packet(RATING).len()).unwrap();
    for (cap, expected) in [(len, true), (len - 1, false)] {
        let limits = Limits::default().with_max_value_bytes(cap);
        let metadata = parsed_under(&cr3(), &limits).metadata;
        assert_eq!(metadata.xmp.is_some(), expected, "{cap}");
    }
}

/// Of two boxes of XMP's type, the first is read, and one inside another box is
/// not the file's.
#[test]
fn the_packet_is_that_of_the_files_first_box_of_the_type() {
    let rating = |boxes: &[BoxBuilder]| {
        let metadata = parsed_under(boxes, &Limits::default()).metadata;
        metadata.xmp.and_then(|xmp| xmp.rating())
    };
    let expected = rating(&cr3());
    assert!(expected.is_some());
    let mut boxes = cr3();
    boxes.push(BoxBuilder::uuid(XMP).with(&packet(1)));
    assert_eq!(rating(&boxes), expected);
    let mut inside = cr3();
    inside.retain(|file_box| file_box.extended != Some(XMP));
    let moved = BoxBuilder::uuid(XMP).with(&packet(1));
    first_mut(&mut inside, b"moov").children.push(moved);
    assert_eq!(rating(&inside), None);
}

/// The reader fails at the packet, and at the raw track's box, alone.
#[test]
fn a_reader_that_fails_at_the_packet_is_an_error() {
    let mut boxes = cr3();
    let far = usize::try_from(FAR).unwrap();
    // The packet starts the second block, and nothing after it is left.
    boxes.truncate(2);
    let before = file(&boxes).len();
    let filler = far - before - 8 - 24;
    boxes.push(BoxBuilder::new(b"free").with(&vec![0; filler]));
    boxes.push(BoxBuilder::uuid(XMP).with(&packet(RATING)));
    let tables = first_mut(&mut boxes, b"moov").child_mut(b"trak");
    tables.kind = *b"free";
    let bytes = file(&boxes);
    let limits = Limits::default();
    let mut whole = Source::new(Cursor::new(bytes.clone())).unwrap();
    let read = boxes::walk(&mut whole, BRANDS, &limits).unwrap().unwrap();
    assert_eq!(read.list[3].payload_range().start, FAR);
    assert!(
        parse(&mut whole, &read, &limits)
            .unwrap()
            .metadata
            .xmp
            .is_some()
    );
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let err = parse(&mut src, &read, &limits).map(|_| ()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Io);
}

/// The MakerNote's directory lies in the first block, and its CameraSettings past
/// the end of it.
#[test]
fn a_reader_that_fails_at_the_makernotes_values_is_an_error() {
    let mut boxes = cr3();
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    let far = usize::try_from(FAR).unwrap();
    tiff.unsorted(ifd)
        .undefined(ifd, 0x4001, &vec![0; far])
        .short(ifd, 0x0001, &[8, 1, 2, 3]);
    *block_mut(&mut boxes, b"CMT3") = tiff.build().bytes;
    // Nothing else lies past the first block: the boxes after it go.
    let canon = first_mut(&mut boxes, b"moov").child_mut(b"uuid");
    let makernote = canon
        .children
        .iter()
        .position(|inner| inner.kind == *b"CMT3");
    canon.children.truncate(makernote.unwrap() + 1);
    let moov = first_mut(&mut boxes, b"moov");
    moov.children.retain(|inner| inner.kind == *b"uuid");
    boxes.retain(|file_box| [*b"ftyp", *b"moov"].contains(&file_box.kind));
    let bytes = file(&boxes);
    let limits = Limits::default();
    let mut whole = Source::new(Cursor::new(bytes.clone())).unwrap();
    let read = boxes::walk(&mut whole, BRANDS, &limits).unwrap().unwrap();
    parse(&mut whole, &read, &limits).unwrap();
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let err = parse(&mut src, &read, &limits).map(|_| ()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Io);
}
