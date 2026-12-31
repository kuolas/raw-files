// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::canon_builder::{CAMERA_SETTINGS, SERIAL, older, rf};
use crate::containers::tiff::tags::{MAKE, MAKER_NOTE};
use crate::containers::tiff::{Tree, walk_file};
use crate::error::ErrorKind;
use crate::formats::makernote::{lookup, lookup_by_make};
use crate::formats::testing::Src;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{IfdId, Order, TiffBuilder};
use std::io::Cursor;

/// The bytes of a TIFF file whose Make is `make` and whose MakerNote `makernote`
/// adds to the Exif IFD it is given.
fn file(make: &str, makernote: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
    tiff.ascii(ifd0, MAKE, make).exif(ifd0, exif);
    makernote(&mut tiff, exif);
    tiff.build().bytes
}

/// The same with the directory that `note` writes as the MakerNote.
fn file_of(make: &str, note: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
    file(make, |tiff, exif| {
        let ifd = tiff.ifd();
        note(tiff, ifd);
        tiff.undefined_ifd(exif, MAKER_NOTE, ifd);
    })
}

/// The file `bytes`, as a source and its directories.
fn opened(bytes: Vec<u8>) -> (Src, Tree) {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let tree = walk_file(&mut src, &Limits::default()).unwrap();
    (src, tree)
}

/// The MakerNote of the file `bytes`, read by this reader within `limits`.
fn read(bytes: Vec<u8>, limits: &Limits) -> (Src, Lookup<MakerNote>) {
    let (mut src, tree) = opened(bytes);
    let found = lookup::<MakerNote, _>(&mut src, &tree, limits).unwrap();
    (src, found)
}

/// The values the MakerNote of the file `bytes` gives, whatever the picture.
fn values(bytes: Vec<u8>) -> Metadata {
    let (mut src, found) = read(bytes, &Limits::default());
    let makernote = found.found().expect("a MakerNote");
    let mut read = |picture| {
        makernote
            .metadata(&mut src, Standard::default(), picture, Cipher::None)
            .unwrap()
    };
    let metadata = read(Picture::Raw);
    assert_eq!(read(Picture::Rendered), metadata);
    assert_eq!(read(Picture::Converted), metadata);
    metadata
}

#[test]
fn a_makernote_gives_its_values_and_lists_its_entries_as_the_file_has_them() {
    let (mut src, found) = read(file_of("Canon", rf), &Limits::default());
    let makernote = found.found().expect("a MakerNote");
    let mut entries = Entries::new();
    makernote.add_entries(&mut entries);
    assert_eq!(entries.directories(), [Directory::MakerNote]);
    // Not in the order of their tags.
    let listed = entries.in_directory(Directory::MakerNote).iter();
    let tags: Vec<u16> = listed.map(crate::Entry::tag).collect();
    assert_eq!(
        tags,
        [
            0x0093, 0x0004, 0x00A0, 0x4008, 0x0026, 0x00B4, 0x0035, 0x4013, 0x4018, 0x4016, 0x4021,
            0x4025, 0x4053, 0x4059, 0x009A, 0x0009, 0x0001, 0x0095
        ]
    );
    assert_eq!(entries.skipped_entries(Directory::MakerNote), 0);
    let entry = entries.entry(Directory::MakerNote, CAMERA_SETTINGS);
    let value = entry.unwrap().read(&mut src, 1024).unwrap();
    assert!(matches!(value, crate::Value::Short(numbers) if numbers[0] == 146));
    let cipher = makernote.cipher(&mut src, &Metadata::default()).unwrap();
    assert_eq!(cipher, Cipher::None);
    assert!(makernote.preview_candidate().is_none());

    let metadata = values(file_of("Canon", older));
    let serial = SERIAL.to_string();
    assert_eq!(metadata.camera().serial_number(), Some(serial.as_str()));
}

#[test]
fn the_next_directorys_offset_is_never_followed() {
    let bytes = file_of("Canon", |tiff, ifd| {
        older(tiff, ifd);
        let next = tiff.ifd();
        tiff.short(next, 0x0101, &[1]).next(ifd, Some(next));
    });
    let (_, found) = read(bytes, &Limits::default());
    let mut entries = Entries::new();
    found.found().unwrap().add_entries(&mut entries);
    assert_eq!(entries.directories(), [Directory::MakerNote]);
}

#[test]
fn the_make_chooses_this_reader() {
    for (make, read) in [
        ("Canon", true),
        ("CANON", true),
        ("Canon Inc.", true),
        ("FUJIFILM", false),
        ("Cano", false),
    ] {
        let (mut src, tree) = opened(file_of(make, older));
        let find = |_: &mut Src| Ok(MakerNoteBlock::find(&tree));
        let found = lookup_by_make(&mut src, &tree, &Limits::default(), find).unwrap();
        assert_eq!(found.found().is_some(), read, "{make}");
    }
}

#[test]
fn another_makers_makernote_gives_nothing_and_no_error() {
    // Nikon's header, whose first two letters are a count of 26,958 entries.
    let nikon = file("Canon", |tiff, exif| {
        let mut block = b"Nikon\0\x02\x11\0\0II\x2A\0\x08\0\0\0".to_vec();
        block.resize(400_000, 0);
        tiff.undefined(exif, MAKER_NOTE, &block);
    });
    let (_, found) = read(nikon, &Limits::default());
    let Lookup::Skipped(skipped) = found else {
        panic!("no directory is there");
    };
    assert_eq!(skipped.parent(), Directory::Exif);
    assert_eq!(skipped.tag(), Some(MAKER_NOTE));
    assert_eq!(skipped.kind(), ErrorKind::LimitExceeded);

    // A directory with no header of another maker's, as Sony's raw files have: its
    // tags with the numbers of Canon's hold something else.
    let sony = file_of("Canon", |tiff, ifd| {
        tiff.short(ifd, CAMERA_SETTINGS, &[1, 2, 3, 4])
            .ascii(ifd, 0x0009, "not an owner's name")
            .long(ifd, 0x000C, &[7])
            .ascii(ifd, 0x0095, "not a lens");
    });
    assert_eq!(values(sony), Metadata::default());
}

#[test]
fn a_directory_that_does_not_hold_together_is_skipped() {
    // One entry that does not fit the block, and a block of one byte more than
    // an entry holds.
    for block in [&[1, 0, 1, 0, 3, 0][..], &[0; 5]] {
        let bytes = file("Canon", |tiff, exif| {
            tiff.undefined(exif, MAKER_NOTE, block);
        });
        let (_, found) = read(bytes, &Limits::default());
        let Lookup::Skipped(skipped) = found else {
            panic!("{block:?}");
        };
        assert_eq!(skipped.kind(), ErrorKind::Malformed, "{block:?}");
    }
    let limits = Limits::default().with_max_ifd_entries(3);
    let (_, found) = read(file_of("Canon", rf), &limits);
    let Lookup::Skipped(skipped) = found else {
        panic!("four entries");
    };
    assert_eq!(skipped.kind(), ErrorKind::LimitExceeded);
}

#[test]
fn a_reader_that_fails_at_the_directory_is_an_error() {
    let mut tiff = TiffBuilder::new(Order::Little);
    let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
    tiff.exif(ifd0, exif);
    let far = tiff.blob_at(FAR, &[1, 0, 1, 0, 3, 0, 1, 0, 0, 0, 2, 0, 0, 0]);
    tiff.undefined_blob(exif, MAKER_NOTE, far);
    let bytes = tiff.build().bytes;
    let (_, found) = read(bytes.clone(), &Limits::default());
    assert!(found.found().is_some());
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let limits = Limits::default();
    let tree = walk_file(&mut src, &limits).unwrap();
    let err = lookup::<MakerNote, _>(&mut src, &tree, &limits).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Io);
}
