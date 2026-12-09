// SPDX-License-Identifier: GPL-3.0-or-later

//! The TIFF reader from outside the crate, on TIFF pictures built as the
//! Exif standard lays out its sample uncompressed file (CIPA DC-008-2026,
//! Annex A.1; see [`support::tiff_picture`]). No camera's TIFF picture is
//! published under an open license, so no real file is among them
//! (`docs/formats/tiff/test-data.md`).
//!
//! Each file opens as `Format::Tiff`, whatever its Make, with no raw size
//! and the picture's own size as its image size: the standard's sample
//! as it is, under Nikon's, Sony's and another Make, with the
//! NewSubfileType 0 an editor writes, in YCbCr, and with a Make longer
//! than the cap on one value. Its metadata is its standard tags', with
//! the XMP packet of its first directory. Under Nikon's Make its
//! MakerNote is read: its small JPEG is the file's one preview, its focus
//! point is kept when its frame has the picture's shape, and its JPEG
//! quality and compression are not the file's, which holds no JPEG the
//! camera wrote. The entries list the tree, then the MakerNote.

mod support;

use std::io::Cursor;

use raw_files::{CameraFile, Directory, Format, Limits, Options, Point, PreviewFormat, Size, Xmp};
use support::nef::{PREVIEW_JPEG, Z9_FOCUS_CENTER, Z9_FOCUS_FRAME};
use support::nikon_tiff::{NIKON, nikon_tiff};
use support::size_of;
use support::tiff_picture::{self, PICTURE};
use support::xmp_packets;

/// The NewSubfileType tag: 0 marks the full-resolution image.
const NEW_SUBFILE_TYPE: u16 = 0x00FE;

/// The PhotometricInterpretation tag: 2 for RGB, 6 for YCbCr.
const PHOTOMETRIC_INTERPRETATION: u16 = 0x0106;

/// The XMP tag of IFD0, a packet of type BYTE.
const XMP: u16 = 0x02BC;

/// A picture of the shape of the Z 9's focus frame, 3:2, small enough to
/// build quickly.
const THREE_BY_TWO: (u32, u32) = (96, 64);

/// `(width, height)` as a [`Size`].
fn size((width, height): (u32, u32)) -> Size {
    Size { width, height }
}

/// The file `bytes` opened from a reader.
fn open(bytes: Vec<u8>) -> CameraFile<Cursor<Vec<u8>>> {
    CameraFile::from_reader(Cursor::new(bytes)).expect("a TIFF picture opens")
}

/// Checks what every TIFF picture gives, whatever it holds: its format,
/// that it holds no raw data, and that its image size is `picture`, the
/// size its first directory gives, with no raw size.
fn assert_a_picture<R: std::io::Read + std::io::Seek>(
    file: &CameraFile<R>,
    picture: (u32, u32),
    what: &str,
) {
    assert_eq!(file.format(), Format::Tiff, "{what}");
    assert!(!file.format().is_raw(), "{what}");
    assert_eq!(file.metadata().image_size(), Some(size(picture)), "{what}");
    assert_eq!(file.metadata().raw_size(), None, "{what}");
}

#[test]
fn a_nikon_picture_gives_its_makernotes_jpeg_and_focus_point() {
    let (bytes, jpeg) = nikon_tiff(THREE_BY_TWO);
    for file in [
        open(bytes.clone()),
        Options::new().from_reader(Cursor::new(bytes)).unwrap(),
    ] {
        assert_a_picture(&file, THREE_BY_TWO, "Nikon");
        let previews = file.previews();
        assert_eq!(previews.len(), 1, "{previews:?}");
        assert_eq!(previews[0].format(), PreviewFormat::Jpeg);
        assert_eq!(previews[0].size(), size_of(PREVIEW_JPEG));
        assert_eq!(previews[0].byte_range(), jpeg);
        let focus = file.metadata().focus().expect("the AFInfo2's point");
        assert_eq!(focus.frame(), size(Z9_FOCUS_FRAME));
        let (x, y) = Z9_FOCUS_CENTER;
        assert_eq!(focus.center(), Point { x, y });
        assert_eq!(file.metadata().camera().recorded_model(), Some("NIKON Z 9"));
    }
}

#[test]
fn a_tiff_picture_has_no_jpeg_quality_or_compression() {
    // The MakerNote records FINE and optimal quality, as a Nikon JPEG's
    // does: a TIFF picture holds no JPEG the camera wrote.
    let (bytes, _) = nikon_tiff(THREE_BY_TWO);
    let settings = open(bytes).metadata().camera_settings().clone();
    assert_eq!(settings.jpeg_quality(), None);
    assert_eq!(settings.jpeg_compression(), None);
}

#[test]
fn a_picture_of_another_shape_than_the_makernotes_frame_gives_no_focus_point() {
    // 4:3, as an export cut from the camera's 3:2 picture.
    let (bytes, _) = nikon_tiff(PICTURE);
    let file = open(bytes);
    assert_a_picture(&file, PICTURE, "4:3");
    assert_eq!(file.metadata().focus(), None);
    assert_eq!(file.previews().len(), 1);
}

#[test]
fn a_nikon_pictures_entries_are_the_trees_then_the_makernotes() {
    let (bytes, _) = nikon_tiff(THREE_BY_TWO);
    assert_eq!(
        open(bytes).entries().directories(),
        &[
            Directory::Ifd(0),
            Directory::Exif,
            Directory::Ifd(1),
            Directory::MakerNote,
            Directory::MakerNoteSub(0x0011),
        ]
    );
}

#[test]
fn a_picture_of_each_make_opens_as_tiff_with_its_standard_tags() {
    for (make, model) in [
        (NIKON, "NIKON D810"),
        ("SONY", "ILCE-7M4"),
        ("DSCompany", "Example"),
    ] {
        let file = open(tiff_picture::sample(make, model).bytes());
        assert_a_picture(&file, PICTURE, make);
        // No MakerNote, and a picture and a thumbnail of plain pixels: no
        // preview.
        assert!(file.previews().is_empty(), "{make}");
        let camera = file.metadata().camera();
        assert_eq!(camera.recorded_make(), Some(make));
        assert_eq!(camera.recorded_model(), Some(model));
        let time = file.metadata().capture_time().expect("DateTimeOriginal");
        assert_eq!(
            (time.year(), time.month(), time.day(), time.hour()),
            (2023, 9, 1, 12),
            "{make}"
        );
        assert_eq!(
            file.entries().directories(),
            &[Directory::Ifd(0), Directory::Exif, Directory::Ifd(1)],
            "{make}"
        );
    }
}

#[test]
fn a_picture_marked_as_the_full_resolution_image_has_no_raw_size() {
    // An editor writes NewSubfileType 0, which a raw file's raw data
    // carries too.
    let mut sample = tiff_picture::sample(NIKON, "NIKON D810");
    sample.builder.long(sample.ifd0, NEW_SUBFILE_TYPE, &[0]);
    assert_a_picture(&open(sample.bytes()), PICTURE, "NewSubfileType 0");
}

#[test]
fn a_picture_in_ycbcr_opens_as_tiff() {
    let mut sample = tiff_picture::sample("DSCompany", "Example");
    sample
        .builder
        .remove(sample.ifd0, PHOTOMETRIC_INTERPRETATION)
        .short(sample.ifd0, PHOTOMETRIC_INTERPRETATION, &[6]);
    assert_a_picture(&open(sample.bytes()), PICTURE, "YCbCr");
}

#[test]
fn a_picture_gives_the_xmp_packet_of_its_first_directory() {
    let packet = xmp_packets::simple();
    let mut sample = tiff_picture::sample(NIKON, "NIKON D810");
    sample.builder.byte(sample.ifd0, XMP, packet.as_bytes());
    let file = open(sample.bytes());
    assert_a_picture(&file, PICTURE, "XMP");
    assert_eq!(
        file.metadata().xmp(),
        Some(&Xmp::from_bytes(packet.as_bytes()).unwrap())
    );
}

#[test]
fn a_picture_whose_make_is_over_the_cap_on_one_value_opens_as_tiff() {
    // The Make of 18 bytes, its NUL included, against a cap of 8: no claim
    // reads it, since a picture is told by its first directory first.
    let bytes = tiff_picture::sample(NIKON, "NIKON D810").bytes();
    let file = Options::new()
        .with_limits(Limits::default().with_max_value_bytes(8))
        .from_reader(Cursor::new(bytes))
        .expect("a TIFF picture opens whatever its Make");
    assert_a_picture(&file, PICTURE, "a long Make");
    assert_eq!(file.metadata().camera().recorded_make(), None);
}
