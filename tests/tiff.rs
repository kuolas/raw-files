// SPDX-License-Identifier: GPL-3.0-or-later

//! The TIFF reader from outside the crate, on TIFF pictures built as the
//! Exif standard lays out its sample uncompressed file (CIPA DC-008-2026,
//! Annex A.1; see [`support::tiff_picture`]). No camera's TIFF picture is
//! published under an open license, so no real file is among them
//! (`docs/formats/tiff/test-data.md`).
//!
//! Each file opens as `Format::Tiff`, whatever its Make, with no raw size
//! and the picture's own size as its image size: the standard's sample as
//! it is, under Nikon's, Sony's and another Make, with the NewSubfileType 0
//! an editor writes, in YCbCr, and with a Make longer than the cap on one
//! value. Its metadata is its standard tags', with the XMP packet of its
//! first directory. Its thumbnail and its picture are previews in
//! `PreviewFormat::Rgb8`, whose bytes are the pixels as built; a picture in
//! YCbCr is none. So is an editor's export in 8-bit grayscale or CMYK, of
//! 16-bit or 32-bit samples, compressed with LZW or Deflate, with an alpha
//! channel, or in tiles with no strips, under Nikon's and Sony's Make,
//! which opens as TIFF all the same; one stored as one JPEG stream is a
//! JPEG preview. Under Nikon's Make its MakerNote is read: its small JPEG
//! is a preview too, its focus point is kept when its frame has the
//! picture's shape, and its JPEG quality and compression are not the
//! file's, which holds no JPEG the camera wrote. The entries list the tree,
//! then the MakerNote.
//!
//! Two kinds of built file are refused as of an unknown format: a tiled
//! grayscale export under Nikon's and Sony's Make, and a grayscale
//! picture behind an Olympus ORF header.

mod support;

use std::io::Cursor;

use raw_files::{
    CameraFile, Directory, ErrorKind, FocusPoints, Format, Limits, Options, Orientation, Point,
    Preview, PreviewFormat, Size, Xmp,
};
use support::nef::{PREVIEW_JPEG, Z9_FOCUS_CENTER, Z9_FOCUS_FRAME};
use support::nikon_tiff::{NIKON, nikon_tiff};
use support::size_of;
use support::tiff_picture::{self, PICTURE, PICTURE_AT, THUMBNAIL, pattern};
use support::xmp_packets;

/// The NewSubfileType tag: 0 marks the full-resolution image.
const NEW_SUBFILE_TYPE: u16 = 0x00FE;

/// The PhotometricInterpretation tag: 2 for RGB, 6 for YCbCr.
const PHOTOMETRIC_INTERPRETATION: u16 = 0x0106;

/// The XMP tag of IFD0, a packet of type BYTE.
const XMP: u16 = 0x02BC;

/// The Orientation tag: 6 to turn the image a quarter clockwise.
const ORIENTATION: u16 = 0x0112;

/// The BitsPerSample tag: one value for each sample of a pixel.
const BITS_PER_SAMPLE: u16 = 0x0102;

/// The Compression tag: 1 for none, 5 for LZW, 8 for Deflate.
const COMPRESSION: u16 = 0x0103;

/// The SamplesPerPixel tag: 3 for RGB, 4 with an alpha channel.
const SAMPLES_PER_PIXEL: u16 = 0x0115;

/// The TileWidth tag, whose presence says the image is in tiles.
const TILE_WIDTH: u16 = 0x0142;

/// The StripOffsets tag: where each strip of the image starts.
const STRIP_OFFSETS: u16 = 0x0111;

/// The StripByteCounts tag: how many bytes each strip takes.
const STRIP_BYTE_COUNTS: u16 = 0x0117;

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

/// The format and the size of each of `previews`, in order.
fn shapes(previews: &[Preview]) -> Vec<(PreviewFormat, Size)> {
    previews
        .iter()
        .map(|preview| (preview.format(), preview.size()))
        .collect()
}

/// The thumbnail's and the picture's previews, as the sample of a picture
/// of `picture` gives them.
fn pixels(picture: (u32, u32)) -> [(PreviewFormat, Size); 2] {
    [
        (PreviewFormat::Rgb8, size(THUMBNAIL)),
        (PreviewFormat::Rgb8, size(picture)),
    ]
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
        // The picture is smaller than the MakerNote's JPEG.
        let previews = file.previews();
        let [thumbnail, picture] = pixels(THREE_BY_TWO);
        assert_eq!(
            shapes(previews),
            [
                thumbnail,
                picture,
                (PreviewFormat::Jpeg, size_of(PREVIEW_JPEG))
            ]
        );
        assert_eq!(previews[2].byte_range(), jpeg);
        let focus = file
            .metadata()
            .focus_points()
            .and_then(FocusPoints::primary_focus)
            .expect("the AFInfo2's point");
        assert_eq!(focus.frame(), size(Z9_FOCUS_FRAME));
        let (x, y) = Z9_FOCUS_CENTER;
        assert_eq!(focus.center(), Point { x, y });
        assert_eq!(file.metadata().camera().recorded_model(), Some("NIKON Z 9"));
    }
}

#[test]
fn a_tiff_pictures_largest_preview_is_its_picture_in_rgb8() {
    let file = open(tiff_picture::sample("DSCompany", "Example").bytes());
    let picture = file.largest_preview().expect("the picture is a preview");
    assert_eq!(picture.format(), PreviewFormat::Rgb8);
    assert_eq!(picture.size(), size(PICTURE));
    assert_eq!(picture.byte_range().start, u64::from(PICTURE_AT));
    assert_eq!(file.read_preview(&picture).unwrap(), pattern(PICTURE));
}

#[test]
fn a_tiff_picture_gives_its_thumbnail_and_its_picture_smallest_first() {
    let mut sample = tiff_picture::sample("DSCompany", "Example");
    sample
        .builder
        .remove(sample.ifd0, ORIENTATION)
        .short(sample.ifd0, ORIENTATION, &[6]);
    let file = open(sample.bytes());
    let previews = file.previews();
    assert_eq!(shapes(previews), pixels(PICTURE));
    let mut buf = Vec::new();
    for (preview, pixels) in previews.iter().zip([THUMBNAIL, PICTURE]) {
        // IFD1 has no Orientation: IFD0's holds for every preview.
        assert_eq!(preview.orientation(), Orientation::Rotate90);
        let (width, height) = pixels;
        assert_eq!(preview.byte_len(), u64::from(width * height * 3));
        file.read_preview_into(preview, &mut buf).unwrap();
        assert_eq!(buf, pattern(pixels), "{pixels:?}");
    }
}

#[test]
fn a_nikon_pictures_makernote_jpeg_lies_between_its_thumbnail_and_its_picture() {
    let (bytes, jpeg) = nikon_tiff(PICTURE);
    let file = open(bytes);
    let previews = file.previews();
    let [thumbnail, picture] = pixels(PICTURE);
    assert_eq!(
        shapes(previews),
        [
            thumbnail,
            (PreviewFormat::Jpeg, size_of(PREVIEW_JPEG)),
            picture
        ]
    );
    assert_eq!(previews[1].byte_range(), jpeg);
    assert_eq!(file.read_preview(&previews[2]).unwrap(), pattern(PICTURE));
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
    assert_eq!(file.metadata().focus_points(), None);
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
        // No MakerNote: the thumbnail and the picture alone.
        assert_eq!(shapes(file.previews()), pixels(PICTURE), "{make}");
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
    let file = open(sample.bytes());
    assert_a_picture(&file, PICTURE, "NewSubfileType 0");
    // It is still the picture, and a preview.
    assert_eq!(shapes(file.previews()), pixels(PICTURE));
}

#[test]
fn an_editors_export_under_a_raw_makers_make_opens_as_tiff() {
    // Pictures as an editor exports them, which no camera writes, under the
    // Makes whose raw formats raw-files reads: each is a TIFF picture, not
    // a NEF or an ARW. Its pixels are no preview of pixels, so its
    // thumbnail, 8-bit RGB as the sample's, is its one preview.
    type Change = fn(&mut tiff_picture::Sample);
    let changes: [(&str, Change); 7] = [
        ("8-bit grayscale", |sample| {
            let ifd0 = sample.ifd0;
            sample
                .builder
                .remove(ifd0, BITS_PER_SAMPLE)
                .short(ifd0, BITS_PER_SAMPLE, &[8])
                .remove(ifd0, SAMPLES_PER_PIXEL)
                .short(ifd0, SAMPLES_PER_PIXEL, &[1])
                .remove(ifd0, PHOTOMETRIC_INTERPRETATION)
                .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[1]);
        }),
        ("CMYK", |sample| {
            let ifd0 = sample.ifd0;
            sample
                .builder
                .remove(ifd0, BITS_PER_SAMPLE)
                .short(ifd0, BITS_PER_SAMPLE, &[8, 8, 8, 8])
                .remove(ifd0, SAMPLES_PER_PIXEL)
                .short(ifd0, SAMPLES_PER_PIXEL, &[4])
                .remove(ifd0, PHOTOMETRIC_INTERPRETATION)
                .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[5]);
        }),
        ("32-bit samples", |sample| {
            let ifd0 = sample.ifd0;
            sample.builder.remove(ifd0, BITS_PER_SAMPLE).short(
                ifd0,
                BITS_PER_SAMPLE,
                &[32, 32, 32],
            );
        }),
        ("16-bit samples", |sample| {
            let ifd0 = sample.ifd0;
            sample.builder.remove(ifd0, BITS_PER_SAMPLE).short(
                ifd0,
                BITS_PER_SAMPLE,
                &[16, 16, 16],
            );
        }),
        ("LZW", |sample| {
            let ifd0 = sample.ifd0;
            sample
                .builder
                .remove(ifd0, COMPRESSION)
                .short(ifd0, COMPRESSION, &[5]);
        }),
        ("Deflate", |sample| {
            let ifd0 = sample.ifd0;
            sample
                .builder
                .remove(ifd0, COMPRESSION)
                .short(ifd0, COMPRESSION, &[8]);
        }),
        ("an alpha channel", |sample| {
            let ifd0 = sample.ifd0;
            sample
                .builder
                .remove(ifd0, BITS_PER_SAMPLE)
                .short(ifd0, BITS_PER_SAMPLE, &[8, 8, 8, 8])
                .remove(ifd0, SAMPLES_PER_PIXEL)
                .short(ifd0, SAMPLES_PER_PIXEL, &[4]);
        }),
    ];
    for (make, model) in [(NIKON, "NIKON D7100"), ("SONY", "ILCE-7M2")] {
        for (what, change) in changes {
            let mut sample = tiff_picture::sample(make, model);
            change(&mut sample);
            let file = open(sample.bytes());
            let what = format!("{make}, {what}");
            assert_a_picture(&file, PICTURE, &what);
            assert_eq!(shapes(file.previews()), [pixels(PICTURE)[0]], "{what}");
            assert_eq!(
                file.metadata().camera().recorded_model(),
                Some(model),
                "{what}"
            );
        }
    }
}

#[test]
fn a_tiled_rgb_export_under_a_raw_makers_make_opens_as_tiff() {
    // RGB in tiles alone, no strips: a picture, though no NEF or ARW has a
    // tiled first IFD. Its pixels are no preview; its thumbnail is.
    for (make, model) in [(NIKON, "NIKON D7100"), ("SONY", "ILCE-7M2")] {
        let mut sample = tiff_picture::sample(make, model);
        let ifd0 = sample.ifd0;
        sample
            .builder
            .remove(ifd0, STRIP_OFFSETS)
            .remove(ifd0, STRIP_BYTE_COUNTS)
            .long(ifd0, TILE_WIDTH, &[256])
            .long(ifd0, 0x0143, &[256])
            .long(ifd0, 0x0144, &[1024, 2048, 3072, 4096, 5120, 6144])
            .long(ifd0, 0x0145, &[196_608; 6]);
        let file = open(sample.bytes());
        assert_a_picture(&file, PICTURE, make);
        assert_eq!(shapes(file.previews()), [pixels(PICTURE)[0]], "{make}");
    }
}

#[test]
fn a_tiled_grayscale_export_under_a_raw_makers_make_is_refused() {
    // Grayscale in tiles is no picture, as a Leaf MOS raw file holds its
    // raw data so, and no NEF or ARW has a tiled first IFD: the file is
    // refused, not taken for a raw file by its Make.
    for (make, model) in [(NIKON, "NIKON D7100"), ("SONY", "ILCE-7M2")] {
        let mut sample = tiff_picture::sample(make, model);
        let ifd0 = sample.ifd0;
        sample
            .builder
            .remove(ifd0, BITS_PER_SAMPLE)
            .short(ifd0, BITS_PER_SAMPLE, &[16])
            .remove(ifd0, SAMPLES_PER_PIXEL)
            .short(ifd0, SAMPLES_PER_PIXEL, &[1])
            .remove(ifd0, PHOTOMETRIC_INTERPRETATION)
            .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[1])
            .long(ifd0, TILE_WIDTH, &[256]);
        let err = CameraFile::from_reader(Cursor::new(sample.bytes())).expect_err(make);
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{make}");
    }
}

#[test]
fn an_orf_shaped_picture_is_no_tiff_file() {
    // Olympus ORF files keep their raw data in their first IFD as one
    // 16-bit grayscale sample in strips, the shape of an editor's
    // grayscale picture; only their header's number, not 42, tells them
    // apart, and the TIFF container refuses it. Should it accept that
    // number one day, the picture test must ask for 42.
    for magic in [0x4F52, 0x5352] {
        let mut sample = tiff_picture::sample("OLYMPUS IMAGING CORP.", "E-M5");
        let ifd0 = sample.ifd0;
        sample
            .builder
            .magic(magic)
            .remove(ifd0, BITS_PER_SAMPLE)
            .short(ifd0, BITS_PER_SAMPLE, &[16])
            .remove(ifd0, SAMPLES_PER_PIXEL)
            .short(ifd0, SAMPLES_PER_PIXEL, &[1])
            .remove(ifd0, PHOTOMETRIC_INTERPRETATION)
            .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[1]);
        let err = CameraFile::from_reader(Cursor::new(sample.bytes())).expect_err("ORF");
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{magic:#06X}");
    }
}

#[test]
fn a_picture_stored_as_one_jpeg_stream_is_a_jpeg_preview() {
    // An editor's export compressed as JPEG, the whole picture one stream
    // in one strip: the stream is a preview of the picture, whether IFD0
    // says it is the full-resolution image or says nothing.
    for full_resolution in [false, true] {
        let mut sample = tiff_picture::sample(NIKON, "NIKON D7100");
        let ifd0 = sample.ifd0;
        let stream = sample
            .builder
            .blob(&support::jpeg_stub::jpeg_stub(640, 480, 0xC0));
        sample
            .builder
            .remove(ifd0, COMPRESSION)
            .short(ifd0, COMPRESSION, &[7])
            .remove(ifd0, STRIP_OFFSETS)
            .remove(ifd0, STRIP_BYTE_COUNTS)
            .long_blob(ifd0, STRIP_OFFSETS, stream)
            .long_blob_len(ifd0, STRIP_BYTE_COUNTS, stream);
        if full_resolution {
            sample.builder.long(ifd0, NEW_SUBFILE_TYPE, &[0]);
        }
        let file = open(sample.bytes());
        let what = format!("NewSubfileType 0: {full_resolution}");
        assert_a_picture(&file, PICTURE, &what);
        assert_eq!(
            shapes(file.previews()),
            [pixels(PICTURE)[0], (PreviewFormat::Jpeg, size(PICTURE))],
            "{what}"
        );
    }
}

#[test]
fn a_picture_in_ycbcr_opens_as_tiff() {
    let mut sample = tiff_picture::sample("DSCompany", "Example");
    sample
        .builder
        .remove(sample.ifd0, PHOTOMETRIC_INTERPRETATION)
        .short(sample.ifd0, PHOTOMETRIC_INTERPRETATION, &[6]);
    let file = open(sample.bytes());
    assert_a_picture(&file, PICTURE, "YCbCr");
    // Pixels in YCbCr are no preview; the thumbnail, in RGB, is one.
    assert_eq!(shapes(file.previews()), [pixels(PICTURE)[0]]);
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
