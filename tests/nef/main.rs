// SPDX-License-Identifier: GPL-3.0-or-later

//! The NEF reader from outside the crate, on a file laid out like a Nikon Z
//! 9's: what it opens as, which previews it lists, what reading one
//! returns, and what metadata it gives, the focus point among it. Then the
//! previews and the metadata of a file laid out like a Z6III's on a 1:1
//! crop, whose focus point the reader moves from the full frame AFInfo2
//! records into the cropped picture. Then the previews and the metadata of
//! a file laid out like a D300's, an older body that records its serial
//! number and its lens's range only in its MakerNote, and no focus point,
//! shot through the viewfinder in manual focus. Then the one preview and
//! the metadata of a file laid out like a D1H's, whose MakerNote, of the
//! headerless layout, with its offsets counted from the start of the file,
//! holds the file's only JPEG and the ISO and the lens's range that its
//! Exif tags lack; and the damage and the limits that cost that MakerNote
//! what it gives, but not the file. Then three real files of my own Z 9, in
//! DX and 1:1 crop modes and in pinpoint AF, committed with their pixels
//! and personal fields removed (see [`support::fixtures`]), and frame 4 of
//! the D600 session below, shot through the viewfinder with one point:
//! their previews, every value of their metadata, the camera settings among
//! them, and their focus points, which the reader scales onto the DX crop
//! and moves into the 1:1 window, and places from the D600's table on
//! frame 4. Then the real files of the session on which my own D600's autofocus
//! points were measured, committed stripped the same way: what the reader
//! gives each frame, the layout of the D600's points from its table, its
//! orientation, its image area and its focus points among it: the points a
//! frame shot through the viewfinder names, placed from the table, in the
//! crop's window on a DX frame, and the position a live-view frame records;
//! and, on frame 4, its point 38 in the layout, and the layout it gives
//! with its MakerNote missing or unreadable; and the NEF of a frame I shot
//! with my D600 later, RAW + JPEG at the Medium size, whose point is placed
//! in the table's frame whatever its JPEG's size. Then 50 real files too
//! large to commit, three of the Z 9 and 47 of 36 other bodies, when they
//! have been downloaded (see [`support::samples::path`]): the previews each
//! gives, and its metadata, every value of it, the focus point and the
//! camera settings among them.
//!
//! The expected values of the real files are in files of their own:
//!
//! - `fixtures.rs`: the previews and the metadata of the committed files;
//! - `d600_session.rs`: what the reader gives of each frame of the D600
//!   session;
//! - `samples.rs`: the previews of the downloaded samples;
//! - `metadata.rs`: the metadata of the downloaded samples;
//! - `entries.rs`: the directories of the downloaded samples and the counts
//!   of their entries;
//! - `raw.rs`: the raw data of the downloaded samples, as the image it
//!   decodes to or the layout it is refused as.

mod d600_session;
mod entries;
mod fixtures;
mod metadata;
mod raw;
mod samples;
#[path = "../support/mod.rs"]
mod support;

use std::io::Cursor;

use d600_session::D600Focus::{self, LiveView, ManualFocus, Placed};
use d600_session::{D600_DX, D600_FULL, D600_FX, D600_LANDSCAPE, D600_SESSION, D600_WINDOW};
use entries::ENTRIES;
use fixtures::{FIXTURE_METADATA, FIXTURES};
use metadata::METADATA;
use raw::RAW;
use raw_files::{
    Camera, CameraFile, CameraSettings, DateTime, Directory, ErrorKind, Exposure, Focus,
    FocusAreaMode, FocusMode, FocusOrigin, FocusPoints, Format, ImageArea, Lens, Limits, Make,
    Metadata, Options, Orientation, Point, Preview, PreviewFormat, Rational, RawCompression,
    SignedRational, Size, ValueError, WhiteBalance, WhiteBalanceMode,
};
use samples::{OTHER_SAMPLES, SAMPLES};
use support::jpeg_stub::{stub, stub_len};
use support::nef::{
    D1H_ISO, D1H_LENS, D1H_PREVIEW_JPEG, D1H_RAW, D1hBlobs, d1h_file, d1h_file_with,
    d1h_file_with_blobs,
};
use support::nef::{
    D300_FULL_SIZE_JPEG, D300_LENS, D300_PREVIEW_JPEG, D300_RAW, D300_SERIAL_NUMBER,
    D300_THUMBNAIL, FULL_SIZE_JPEG, IFD0_JPEG, LENS_MODEL_Z14_30, LENS_MODEL_Z24_200, MAKER_NOTE,
    MEDIUM_JPEG, PREVIEW_IFD, PREVIEW_IFD_SHAPES, PREVIEW_JPEG, RAW_STRIP_START, Z6III_FOCUS_AREA,
    Z6III_FOCUS_CENTER, Z6III_FOCUS_FRAME, Z6III_FULL_SIZE_JPEG, Z6III_IMAGE, Z6III_IN_FOCUS,
    Z6III_MEDIUM_JPEG, Z6III_PREVIEW_JPEG, Z6III_RAW, Z9_FOCUS_AREA, Z9_FOCUS_CENTER,
    Z9_FOCUS_FRAME, Z9Blobs, d300_file, d300_file_with_blobs, d300_thumbnail, nikon_makernote_with,
    thumbnail_only_file, z6iii_file, z6iii_file_with_blobs, z9_file, z9_file_with,
    z9_file_with_blobs,
};
use support::samples::{
    CRD, Folder, XMP, check, check_enciphered, check_entries, check_every, check_fixture_tables,
    check_metadata, check_placed_layout, check_raw, check_tables, hash_balanced, mosaic, sizes,
};
use support::tiff_builder::{
    Built, EXIF_IFD, ORDERS, Order, RawValue, SHORT, SUB_IFDS, TiffBuilder,
};
use support::{fraction, size_of};

/// The sizes of the four JPEGs of a file laid out like the Z 9's: IFD0's,
/// the MakerNote's, SubIFD2's medium one and SubIFD0's full-size one,
/// smallest first.
type FourJpegs = [(u16, u16); 4];

/// The sizes of the Z 9 file's four JPEGs.
const Z9_JPEGS: FourJpegs = [IFD0_JPEG, PREVIEW_JPEG, MEDIUM_JPEG, FULL_SIZE_JPEG];

/// The sizes of the Z6III file's four JPEGs.
const Z6III_JPEGS: FourJpegs = [
    IFD0_JPEG,
    Z6III_PREVIEW_JPEG,
    Z6III_MEDIUM_JPEG,
    Z6III_FULL_SIZE_JPEG,
];

/// Checks that the file `built`, laid out like the Z 9's, whose blobs are
/// `blobs`, opens as a NEF with its four JPEGs of sizes `jpegs`, smallest
/// first, each where the fixture put it; `label` names the file in a
/// failure.
fn assert_the_four_jpegs(built: &Built, blobs: Z9Blobs, jpegs: FourJpegs, label: &str) {
    let from_bytes = CameraFile::from_bytes(&built.bytes).unwrap();
    let from_reader = CameraFile::from_reader(Cursor::new(built.bytes.clone())).unwrap();
    for (how, format, previews) in [
        ("bytes", from_bytes.format(), from_bytes.previews()),
        ("reader", from_reader.format(), from_reader.previews()),
    ] {
        assert_eq!(format, Format::Nef, "{label}, from {how}");
        assert_eq!(sizes(previews), jpegs.map(size_of), "{label}, from {how}");
        let offsets = [
            built.blob_offset(blobs.ifd0_jpeg),
            built.blob_offset(blobs.makernote) + blobs.preview_in_makernote,
            built.blob_offset(blobs.medium_jpeg),
            built.blob_offset(blobs.full_size_jpeg),
        ];
        for (preview, offset) in previews.iter().zip(offsets) {
            assert_eq!(preview.format(), PreviewFormat::Jpeg, "{label}, from {how}");
            assert_eq!(preview.byte_range().start, offset, "{label}, from {how}");
            assert_eq!(preview.byte_len(), stub_len(), "{label}, from {how}");
        }
    }
}

#[test]
fn the_z9_file_opens_as_nef_with_its_four_jpegs_smallest_first() {
    for order in ORDERS {
        let (built, blobs) = z9_file_with_blobs(order, 1);
        assert_the_four_jpegs(&built, blobs, Z9_JPEGS, &format!("{order:?}"));
    }
}

#[test]
fn a_makernote_in_the_other_byte_order_from_the_files_gives_the_same_four_jpegs() {
    for (order, makernote_order) in [(Order::Little, Order::Big), (Order::Big, Order::Little)] {
        let (built, blobs) = z9_file_with(order, 1, makernote_order);
        assert_the_four_jpegs(
            &built,
            blobs,
            Z9_JPEGS,
            &format!("{order:?}, MakerNote {makernote_order:?}"),
        );
    }
}

#[test]
fn reading_the_makernote_preview_returns_exactly_the_stubs_bytes() {
    let built = z9_file(Order::Big, 1);
    let file = CameraFile::from_reader(Cursor::new(built.bytes)).unwrap();
    let preview = file.previews()[1];
    assert_eq!(preview.size(), size_of(PREVIEW_JPEG));
    assert_eq!(file.read_preview(&preview).unwrap(), stub(PREVIEW_JPEG));
}

#[test]
fn the_largest_preview_is_the_full_size_jpeg_and_at_least_picks_the_smallest_that_fits() {
    let built = z9_file(Order::Little, 1);
    let file = CameraFile::from_bytes(&built.bytes).unwrap();
    let size = |preview: Option<Preview>| preview.map(|p| p.size());
    let at_least = |width, height| size(file.preview_at_least(Size { width, height }));
    assert_eq!(size(file.largest_preview()), Some(size_of(FULL_SIZE_JPEG)));
    assert_eq!(at_least(1000, 600), Some(size_of(MEDIUM_JPEG)));
    assert_eq!(at_least(600, 400), Some(size_of(PREVIEW_JPEG)));
    assert_eq!(at_least(100, 100), Some(size_of(IFD0_JPEG)));
    // Wider than any preview: none fits, so the largest is given.
    assert_eq!(at_least(9000, 100), Some(size_of(FULL_SIZE_JPEG)));
}

#[test]
fn every_preview_takes_ifd0s_orientation() {
    for order in ORDERS {
        for (value, orientation) in [(8, Orientation::Rotate270), (1, Orientation::NoTransforms)] {
            let built = z9_file(order, value);
            let from_bytes = CameraFile::from_bytes(&built.bytes).unwrap();
            let from_reader = CameraFile::from_reader(Cursor::new(built.bytes.clone())).unwrap();
            for (how, previews) in [
                ("bytes", from_bytes.previews()),
                ("reader", from_reader.previews()),
            ] {
                let label = format!("{order:?}, Orientation {value}, from {how}");
                assert_eq!(previews.len(), 4, "{label}");
                for preview in previews {
                    assert_eq!(preview.orientation(), orientation, "{label}");
                }
            }
        }
    }
}

/// `(width, height)` as a [`Size`].
fn as_size((width, height): (u32, u32)) -> Size {
    Size { width, height }
}

/// The metadata of the Z 9 file that [`z9_file`] builds, every value
/// the fixture records and no camera settings, since it records none,
/// built as a caller's test would, through the public constructors and
/// the `with_…` methods alone, with the orientation `orientation`; the
/// error of the first constructor that refuses a value.
fn the_z9_metadata_by_hand(orientation: Orientation) -> Result<Metadata, ValueError> {
    let time = DateTime::new(2022, 2, 5, 13, 46, 41)?
        .with_subseconds(850_000_000, 2)?
        .with_offset_minutes(-300)?;
    let exposure = Exposure::default()
        .with_iso(64)
        .with_exposure_time(Rational::new(10, 3200)?)
        .with_f_number(Rational::new(900, 100)?)
        .with_focal_length(Rational::new(180, 10)?)
        .with_focal_length_in_35mm_film(18)
        .with_exposure_bias(SignedRational::new(0, 6)?);
    let lens = Lens::default()
        .with_recorded_make("NIKON")
        .with_recorded_model(LENS_MODEL_Z14_30)
        .with_serial_number("12345678")
        .with_min_focal_length(Rational::new(140, 10)?)
        .with_max_focal_length(Rational::new(300, 10)?)
        .with_f_number_at_min_focal_length(Rational::new(400, 100)?)
        .with_f_number_at_max_focal_length(Rational::new(400, 100)?);
    let (x, y) = Z9_FOCUS_CENTER;
    let focus = Focus::new(
        as_size(Z9_FOCUS_FRAME),
        Point { x, y },
        FocusOrigin::Recorded,
    )?
    .with_size(as_size(Z9_FOCUS_AREA))?
    .with_in_focus(true);
    let camera = Camera::default()
        .with_recorded_make("NIKON CORPORATION")
        .with_recorded_model("NIKON Z 9")
        .with_serial_number("1234567");
    let metadata = Metadata::default()
        .with_camera(camera)
        .with_software("Ver.01.00")
        .with_capture_time(time)
        .with_orientation(orientation)
        .with_exposure(exposure)
        .with_lens(lens)
        .with_raw_size(Size {
            width: 8280,
            height: 5520,
        })
        .with_image_size(Size {
            width: 8256,
            height: 5504,
        })
        .with_focus_points(FocusPoints::from(focus))
        // Its FocusMode, `AF-S`, its AFInfo2's area mode 193 under hybrid
        // detection, single point, and its raw SubIFD's 14 bits.
        .with_camera_settings(
            CameraSettings::default()
                .with_focus_mode(FocusMode::Single)
                .with_focus_area_mode(FocusAreaMode::Single)
                .with_raw_bit_depth(14),
        );
    Ok(metadata)
}

#[test]
fn the_z9_metadata_built_by_hand_equals_what_open_reads() {
    // The builders tied to the reader, here and for a MakerNote in the
    // other byte order below: a builder that wrote the wrong value, or a
    // reader that read one, makes the two differ.
    for order in ORDERS {
        for (value, orientation) in [(8, Orientation::Rotate270), (1, Orientation::NoTransforms)] {
            let label = format!("{order:?}, Orientation {value}");
            let expected = the_z9_metadata_by_hand(orientation)
                .expect("every value of the Z 9 fixture is one the constructors accept");
            let built = z9_file(order, value);
            let from_bytes = CameraFile::from_bytes(&built.bytes).unwrap();
            let from_reader = CameraFile::from_reader(Cursor::new(built.bytes.clone())).unwrap();
            assert_eq!(from_bytes.metadata(), &expected, "{label}, from bytes");
            assert_eq!(from_reader.metadata(), &expected, "{label}, from reader");
        }
    }
}

#[test]
fn a_makernote_in_the_other_byte_order_from_the_files_gives_the_same_metadata() {
    for (order, makernote_order) in [(Order::Little, Order::Big), (Order::Big, Order::Little)] {
        let label = format!("{order:?}, MakerNote {makernote_order:?}");
        let (built, _) = z9_file_with(order, 8, makernote_order);
        let expected = the_z9_metadata_by_hand(Orientation::Rotate270)
            .expect("every value of the Z 9 fixture is one the constructors accept");
        let from_bytes = CameraFile::from_bytes(&built.bytes).unwrap();
        let from_reader = CameraFile::from_reader(Cursor::new(built.bytes.clone())).unwrap();
        assert_eq!(from_bytes.metadata(), &expected, "{label}, from bytes");
        assert_eq!(from_reader.metadata(), &expected, "{label}, from reader");
    }
}

#[test]
fn reading_the_largest_preview_returns_exactly_the_stubs_bytes() {
    let built = z9_file(Order::Little, 1);
    let file = CameraFile::from_reader(Cursor::new(built.bytes)).unwrap();
    let largest = file.largest_preview().unwrap();
    let bytes = file.read_preview(&largest).unwrap();
    assert_eq!(bytes[..3], [0xFF, 0xD8, 0xFF]);
    assert_eq!(bytes[bytes.len() - 2..], [0xFF, 0xD9]);
    assert_eq!(u64::try_from(bytes.len()).unwrap(), largest.byte_len());
    assert_eq!(bytes, stub(FULL_SIZE_JPEG));
}

#[test]
fn the_raw_strip_the_gray_image_and_the_empty_subifds_are_not_previews() {
    for order in ORDERS {
        let (built, blobs) = z9_file_with_blobs(order, 1);
        // The raw strip is where the fixture says, so that the check below
        // looks at the right offset.
        let raw = usize::try_from(built.blob_offset(blobs.raw)).unwrap();
        assert_eq!(built.bytes[raw..raw + 4], RAW_STRIP_START, "{order:?}");

        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        let starts: Vec<u64> = file
            .previews()
            .iter()
            .map(|p| p.byte_range().start)
            .collect();
        assert!(
            !starts.contains(&built.blob_offset(blobs.raw)),
            "{order:?}: {starts:?}"
        );
        assert!(
            !starts.contains(&built.blob_offset(blobs.gray)),
            "{order:?}: {starts:?}"
        );
        // The empty SubIFDs declare a strip at offset 0.
        assert!(!starts.contains(&0), "{order:?}: {starts:?}");
        assert_eq!(starts.len(), 4, "{order:?}");
    }
}

#[test]
fn the_z6iii_file_opens_as_nef_with_its_four_jpegs_smallest_first() {
    for order in ORDERS {
        let (built, blobs) = z6iii_file_with_blobs(order, 1);
        assert_the_four_jpegs(&built, blobs, Z6III_JPEGS, &format!("{order:?}"));
    }
}

#[test]
fn the_z6iii_file_gives_its_focus_point_on_the_cropped_picture() {
    // A 1:1 crop: AFInfo2 records the point in the camera's full 6048 by
    // 4032 frame, and the reader moves it into the 4032 by 4032 window
    // that CropArea is, keeping the area, as on the public sample 7808.
    for order in ORDERS {
        let built = z6iii_file(order, 1);
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        let metadata = file.metadata();
        assert_eq!(
            metadata.camera().recorded_make(),
            Some("NIKON CORPORATION"),
            "{order:?}"
        );
        assert_eq!(
            metadata.camera().recorded_model(),
            Some("NIKON Z6_3"),
            "{order:?}"
        );
        assert_eq!(metadata.raw_size(), Some(as_size(Z6III_RAW)), "{order:?}");
        assert_eq!(
            metadata.image_size(),
            Some(as_size(Z6III_IMAGE)),
            "{order:?}"
        );
        let focus = metadata
            .focus_points()
            .and_then(FocusPoints::primary_focus)
            .unwrap();
        assert_eq!(focus.frame(), as_size(Z6III_FOCUS_FRAME), "{order:?}");
        let (x, y) = Z6III_FOCUS_CENTER;
        assert_eq!(focus.center(), Point { x, y }, "{order:?}");
        assert_eq!(focus.size(), Some(as_size(Z6III_FOCUS_AREA)), "{order:?}");
        assert_eq!(focus.in_focus(), Some(Z6III_IN_FOCUS), "{order:?}");
        // The frame is the picture's, so the point scales onto the square
        // previews as it is.
        assert_eq!(focus.frame(), size_of(Z6III_FULL_SIZE_JPEG), "{order:?}");
        // No layout: raw-files has no table of the Z6III's points.
        assert_eq!(metadata.focus_layout(), None, "{order:?}");
    }
}

/// The metadata of the Z6III file, with the orientation `orientation`,
/// built as a caller's test would, through the public constructors and
/// the `with_…` methods alone; the error of the first constructor that
/// refuses a value.
fn the_z6iii_metadata_by_hand(orientation: Orientation) -> Result<Metadata, ValueError> {
    let time = DateTime::new(2024, 6, 29, 15, 38, 53)?
        .with_subseconds(420_000_000, 2)?
        .with_offset_minutes(-240)?;
    let exposure = Exposure::default()
        .with_iso(200)
        .with_exposure_time(Rational::new(10, 1000)?)
        .with_f_number(Rational::new(900, 100)?)
        .with_focal_length(Rational::new(860, 10)?)
        .with_focal_length_in_35mm_film(111)
        .with_exposure_bias(SignedRational::new(0, 6)?);
    let lens = Lens::default()
        .with_recorded_make("NIKON")
        .with_recorded_model(LENS_MODEL_Z24_200)
        .with_serial_number("23456789")
        .with_min_focal_length(Rational::new(240, 10)?)
        .with_max_focal_length(Rational::new(2000, 10)?)
        .with_f_number_at_min_focal_length(Rational::new(400, 100)?)
        .with_f_number_at_max_focal_length(Rational::new(630, 100)?);
    let (x, y) = Z6III_FOCUS_CENTER;
    let focus = Focus::new(
        as_size(Z6III_FOCUS_FRAME),
        Point { x, y },
        FocusOrigin::Recorded,
    )?
    .with_size(as_size(Z6III_FOCUS_AREA))?
    .with_in_focus(Z6III_IN_FOCUS);
    // Its MakerNote's settings tags are CropHiSpeed, whose crop setting,
    // 17, FX 1:1, gives the image area, and FocusMode, `AF-S`.
    let camera = Camera::default()
        .with_recorded_make("NIKON CORPORATION")
        .with_recorded_model("NIKON Z6_3")
        .with_serial_number("2345678");
    let metadata = Metadata::default()
        .with_camera(camera)
        .with_software("Ver.01.00")
        .with_capture_time(time)
        .with_orientation(orientation)
        .with_exposure(exposure)
        .with_lens(lens)
        .with_raw_size(as_size(Z6III_RAW))
        .with_image_size(as_size(Z6III_IMAGE))
        .with_focus_points(FocusPoints::from(focus))
        // The built file's AFInfo2 records the area mode 192, pinpoint,
        // and its raw SubIFD 14 bits.
        .with_camera_settings(
            CameraSettings::default()
                .with_image_area(ImageArea::Square)
                .with_focus_area_mode(FocusAreaMode::Pinpoint)
                .with_focus_mode(FocusMode::Single)
                .with_raw_bit_depth(14),
        );
    Ok(metadata)
}

#[test]
fn the_z6iii_metadata_built_by_hand_equals_what_open_reads() {
    for order in ORDERS {
        for (value, orientation) in [(8, Orientation::Rotate270), (1, Orientation::NoTransforms)] {
            let label = format!("{order:?}, Orientation {value}");
            let expected = the_z6iii_metadata_by_hand(orientation)
                .expect("every value of the Z6III fixture is one the constructors accept");
            let built = z6iii_file(order, value);
            let from_bytes = CameraFile::from_bytes(&built.bytes).unwrap();
            let from_reader = CameraFile::from_reader(Cursor::new(built.bytes.clone())).unwrap();
            assert_eq!(from_bytes.metadata(), &expected, "{label}, from bytes");
            assert_eq!(from_reader.metadata(), &expected, "{label}, from reader");
        }
    }
}

#[test]
fn the_d300_file_lists_its_thumbnail_as_an_rgb8_preview_of_160_by_120() {
    // IFD0's uncompressed thumbnail, then the MakerNote's small JPEG and
    // SubIFD0's full-size one, smallest first, as on the public D300
    // sample 928. The raw strip is not a preview.
    for order in ORDERS {
        let (built, blobs) = d300_file_with_blobs(order, 8);
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        assert_eq!(file.format(), Format::Nef, "{order:?}");
        let previews = file.previews();
        assert_eq!(
            sizes(previews),
            [
                size_of(D300_THUMBNAIL),
                size_of(D300_PREVIEW_JPEG),
                size_of(D300_FULL_SIZE_JPEG)
            ],
            "{order:?}"
        );
        let thumbnail = previews[0];
        assert_eq!(thumbnail.format(), PreviewFormat::Rgb8, "{order:?}");
        assert_eq!(
            thumbnail.byte_range().start,
            built.blob_offset(blobs.thumbnail),
            "{order:?}"
        );
        assert_eq!(thumbnail.byte_len(), 160 * 120 * 3, "{order:?}");
        assert_eq!(thumbnail.orientation(), Orientation::Rotate270, "{order:?}");
        assert_eq!(
            file.read_preview(&thumbnail).unwrap(),
            d300_thumbnail(),
            "{order:?}"
        );
        let offsets = [
            built.blob_offset(blobs.makernote) + blobs.preview_in_makernote,
            built.blob_offset(blobs.full_size_jpeg),
        ];
        for (preview, offset) in previews[1..].iter().zip(offsets) {
            assert_eq!(preview.format(), PreviewFormat::Jpeg, "{order:?}");
            assert_eq!(preview.byte_range().start, offset, "{order:?}");
            assert_eq!(preview.byte_len(), stub_len(), "{order:?}");
        }
        // The largest is still the full-size JPEG, and a small box takes
        // the thumbnail.
        assert_eq!(file.largest_preview(), previews.last().copied());
        assert_eq!(file.preview_at_least(size_of((100, 100))), Some(thumbnail));
        let starts: Vec<u64> = previews.iter().map(|p| p.byte_range().start).collect();
        assert!(
            !starts.contains(&built.blob_offset(blobs.raw)),
            "{order:?}: {starts:?}"
        );
    }
}

#[test]
fn a_nef_without_a_jpeg_gives_its_thumbnail_as_its_largest_preview() {
    // As a D1's file is laid out: IFD0's 160 × 120 thumbnail, then the raw
    // data in a SubIFD, and no JPEG anywhere.
    for order in ORDERS {
        let built = thumbnail_only_file(order);
        let pixels = d300_thumbnail();
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        assert_eq!(file.format(), Format::Nef, "{order:?}");
        let largest = file.largest_preview().expect("the thumbnail");
        assert_eq!(file.previews(), [largest], "{order:?}");
        assert_eq!(largest.format(), PreviewFormat::Rgb8, "{order:?}");
        assert_eq!(largest.size(), size_of((160, 120)), "{order:?}");
        assert_eq!(file.read_preview(&largest).unwrap(), pixels, "{order:?}");
    }
}

#[test]
fn the_d300_file_gives_what_its_exif_tags_lack_from_the_makernote() {
    for order in ORDERS {
        for (value, orientation) in [(8, Orientation::Rotate270), (1, Orientation::NoTransforms)] {
            let label = format!("{order:?}, Orientation {value}");
            let built = d300_file(order, value);
            let file = CameraFile::from_bytes(&built.bytes).unwrap();
            let metadata = file.metadata();
            assert_eq!(
                metadata.camera().recorded_make(),
                Some("NIKON CORPORATION"),
                "{label}"
            );
            assert_eq!(
                metadata.camera().recorded_model(),
                Some("NIKON D300"),
                "{label}"
            );
            // Trimmed of the trailing space the D300 writes.
            assert_eq!(metadata.software(), Some("Ver.1.10"), "{label}");
            // No BodySerialNumber in the Exif IFD: the MakerNote's.
            assert_eq!(
                metadata.camera().serial_number(),
                Some(D300_SERIAL_NUMBER),
                "{label}"
            );
            // No OffsetTimeOriginal: the offset from UTC is the MakerNote's
            // WorldTime, a zone of 60 minutes without daylight saving time.
            let time = metadata.capture_time().unwrap();
            assert_eq!(time.to_string(), "2008-05-17T10:22:31.34+01:00", "{label}");
            assert_eq!(time.offset_minutes(), Some(60), "{label}");
            assert_eq!(metadata.orientation(), orientation, "{label}");
            // The exposure as stored: 1/10 s at f/7.1, 50 mm, 75 mm in 35 mm
            // terms, and ISO 200, with no compensation. The ISO is the Exif
            // one, which the MakerNote's `[0, 200]` agrees with.
            let exposure = metadata.exposure();
            assert_eq!(exposure.iso(), Some(200), "{label}");
            assert_eq!(exposure.exposure_time(), Some(fraction(10, 100)), "{label}");
            assert_eq!(exposure.f_number(), Some(fraction(71, 10)), "{label}");
            assert_eq!(exposure.focal_length(), Some(fraction(500, 10)), "{label}");
            assert_eq!(exposure.focal_length_in_35mm_film(), Some(75), "{label}");
            assert_eq!(
                exposure.exposure_bias(),
                Some(SignedRational {
                    numerator: 0,
                    denominator: 6,
                }),
                "{label}"
            );
            // No lens tag in the Exif IFD: a lens of the MakerNote's range
            // alone, with no name and no serial number.
            let lens = metadata.lens();
            assert_eq!(
                (
                    lens.recorded_make(),
                    lens.recorded_model(),
                    lens.serial_number()
                ),
                (None, None, None),
                "{label}"
            );
            let [min_focal, max_focal, f_at_min, f_at_max] =
                D300_LENS.map(|(n, d)| Some(fraction(n, d)));
            assert_eq!(lens.min_focal_length(), min_focal, "{label}");
            assert_eq!(lens.max_focal_length(), max_focal, "{label}");
            assert_eq!(lens.f_number_at_min_focal_length(), f_at_min, "{label}");
            assert_eq!(lens.f_number_at_max_focal_length(), f_at_max, "{label}");
            // No CropArea and no default crop: the image size is the raw
            // size, border pixels included.
            let raw = Size {
                width: D300_RAW.0,
                height: D300_RAW.1,
            };
            assert_eq!(metadata.raw_size(), Some(raw), "{label}");
            assert_eq!(metadata.image_size(), Some(raw), "{label}");
            // A shot through the viewfinder in manual focus, as on the
            // sample: AFInfo2 records a zero frame, and FocusMode `MANUAL`,
            // so no focus point.
            assert_eq!(metadata.focus_points(), None, "{label}");
            // No layout: raw-files has no table of the D300's points.
            assert_eq!(metadata.focus_layout(), None, "{label}");
            // The fixture writes no settings tag but FocusMode, `MANUAL`,
            // AFInfo2, zero past its version: code 0 under phase detection,
            // single point, which manual focus does not hide; WorldTime,
            // with daylight saving time off; and the raw SubIFD's 12 bits.
            assert_eq!(
                metadata.camera_settings(),
                &CameraSettings::default()
                    .with_focus_mode(FocusMode::Manual)
                    .with_focus_area_mode(FocusAreaMode::Single)
                    .with_daylight_saving_time(false)
                    .with_raw_bit_depth(12),
                "{label}"
            );
        }
    }
}

/// The metadata of the D1H file, built as a caller's test would, through
/// the public constructors and the `with_…` methods alone: what its
/// standard tags give, with the ISO, the lens's range, the white balance
/// setting, `SUNNY`, daylight, the focus mode, `AF-S`, and the AF-area
/// mode of AFInfo's first byte, 1, dynamic area, that its MakerNote alone
/// records when `with_makernote`; the error of the first constructor that
/// refuses
/// a value. It records no serial number, no offset from UTC, no
/// orientation, no focal length in 35 mm terms, no focus point and no
/// other camera setting either way.
fn the_d1h_metadata_by_hand(with_makernote: bool) -> Result<Metadata, ValueError> {
    let time = DateTime::new(2022, 3, 24, 10, 9, 27)?.with_subseconds(10_000_000, 2)?;
    let mut exposure = Exposure::default()
        .with_exposure_time(Rational::new(10, 8000)?)
        .with_f_number(Rational::new(45, 10)?)
        .with_focal_length(Rational::new(600, 10)?)
        .with_exposure_bias(SignedRational::new(4, 6)?);
    let camera = Camera::default()
        .with_recorded_make("NIKON CORPORATION")
        .with_recorded_model("NIKON D1H");
    let mut metadata = Metadata::default()
        .with_camera(camera)
        .with_software("Ver.1.00")
        .with_capture_time(time)
        .with_raw_size(as_size(D1H_RAW))
        .with_image_size(as_size(D1H_RAW))
        // The raw SubIFD's 12 bits, uncompressed, with or without the
        // MakerNote.
        .with_camera_settings(
            CameraSettings::default()
                .with_raw_bit_depth(12)
                .with_raw_compression(RawCompression::Uncompressed),
        );
    if with_makernote {
        exposure = exposure.with_iso(u32::from(D1H_ISO));
        let [
            (min, min_d),
            (max, max_d),
            (at_min, at_min_d),
            (at_max, at_max_d),
        ] = D1H_LENS;
        let lens = Lens::default()
            .with_min_focal_length(Rational::new(min, min_d)?)
            .with_max_focal_length(Rational::new(max, max_d)?)
            .with_f_number_at_min_focal_length(Rational::new(at_min, at_min_d)?)
            .with_f_number_at_max_focal_length(Rational::new(at_max, at_max_d)?);
        metadata = metadata.with_lens(lens).with_camera_settings(
            CameraSettings::default()
                .with_white_balance(WhiteBalance::default().with_mode(WhiteBalanceMode::Daylight))
                .with_focus_mode(FocusMode::Single)
                .with_focus_area_mode(FocusAreaMode::Dynamic)
                .with_raw_bit_depth(12)
                .with_raw_compression(RawCompression::Uncompressed),
        );
    }
    Ok(metadata.with_exposure(exposure))
}

/// Checks that the D1H file `built`, whose parts are where `blobs` says,
/// opens with `options` as a NEF, from bytes and from a reader, with the
/// MakerNote's JPEG as its one preview when `preview`, and with no preview
/// otherwise, and with the metadata [`the_d1h_metadata_by_hand`] gives
/// with or without what the MakerNote records, as `with_makernote` says;
/// `label` names the file in a failure.
fn assert_the_d1h_file(
    options: &Options,
    built: &Built,
    blobs: &D1hBlobs,
    preview: bool,
    with_makernote: bool,
    label: &str,
) {
    let expected_metadata = the_d1h_metadata_by_hand(with_makernote)
        .expect("every value of the D1H fixture is one the constructors accept");
    let start = built.blob_offset(blobs.preview_jpeg);
    let len = stub_len();
    let expected_previews: Vec<_> = [(start..start + len, size_of(D1H_PREVIEW_JPEG))]
        .into_iter()
        .filter(|_| preview)
        .collect();
    let from_bytes = options.from_bytes(&built.bytes).unwrap();
    let from_reader = options
        .from_reader(Cursor::new(built.bytes.clone()))
        .unwrap();
    for (how, format, previews, metadata) in [
        (
            "bytes",
            from_bytes.format(),
            from_bytes.previews(),
            from_bytes.metadata(),
        ),
        (
            "reader",
            from_reader.format(),
            from_reader.previews(),
            from_reader.metadata(),
        ),
    ] {
        assert_eq!(format, Format::Nef, "{label}, from {how}");
        let found: Vec<_> = previews
            .iter()
            .map(|p| (p.byte_range(), p.size()))
            .collect();
        assert_eq!(found, expected_previews, "{label}, from {how}");
        for preview in previews {
            assert_eq!(preview.format(), PreviewFormat::Jpeg, "{label}, from {how}");
            assert_eq!(
                preview.orientation(),
                Orientation::NoTransforms,
                "{label}, from {how}"
            );
        }
        assert_eq!(metadata, &expected_metadata, "{label}, from {how}");
    }
}

#[test]
fn the_d1h_file_opens_as_nef_with_its_makernotes_jpeg_alone() {
    // The one JPEG, in the PreviewIFD of the headerless MakerNote, whose
    // offsets count from the start of the file, as on the public D1H
    // sample 5364. IFD0's uncompressed thumbnail is no preview: its strip
    // stands for the sample's and is shorter than its image. The raw strip
    // is not a preview either.
    for order in ORDERS {
        let (built, blobs) = d1h_file_with_blobs(order);
        // The MakerNote's block holds the PreviewIFD and the whole JPEG, as
        // the sample's does.
        let jpeg = built.blob_offset(blobs.preview_jpeg);
        assert!(blobs.makernote.contains(&blobs.preview_ifd), "{order:?}");
        assert_eq!(blobs.makernote.end, jpeg + stub_len(), "{order:?}");
        assert_the_d1h_file(
            &Options::new(),
            &built,
            &blobs,
            true,
            true,
            &format!("{order:?}"),
        );
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        let starts: Vec<u64> = file
            .previews()
            .iter()
            .map(|p| p.byte_range().start)
            .collect();
        for strip in [blobs.thumbnail, blobs.raw] {
            assert!(
                !starts.contains(&built.blob_offset(strip)),
                "{order:?}: {starts:?}"
            );
        }
    }
}

#[test]
fn reading_the_d1h_files_preview_returns_exactly_the_stubs_bytes() {
    for order in ORDERS {
        let built = d1h_file(order);
        let file = CameraFile::from_reader(Cursor::new(built.bytes)).unwrap();
        let preview = file.largest_preview().unwrap();
        assert_eq!(
            file.read_preview(&preview).unwrap(),
            stub(D1H_PREVIEW_JPEG),
            "{order:?}"
        );
    }
}

#[test]
fn the_d1h_file_gives_what_its_exif_tags_lack_from_its_headerless_makernote() {
    for order in ORDERS {
        let built = d1h_file(order);
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        let metadata = file.metadata();
        // No PhotographicSensitivity in the Exif IFD: the MakerNote's
        // second value.
        assert_eq!(
            metadata.exposure().iso(),
            Some(u32::from(D1H_ISO)),
            "{order:?}"
        );
        // No lens tag in the Exif IFD: a lens of the MakerNote's range
        // alone, with no name and no serial number.
        let lens = metadata.lens();
        assert_eq!(
            (
                lens.recorded_make(),
                lens.recorded_model(),
                lens.serial_number()
            ),
            (None, None, None),
            "{order:?}"
        );
        let [min_focal, max_focal, f_at_min, f_at_max] =
            D1H_LENS.map(|(n, d)| Some(fraction(n, d)));
        assert_eq!(lens.min_focal_length(), min_focal, "{order:?}");
        assert_eq!(lens.max_focal_length(), max_focal, "{order:?}");
        assert_eq!(lens.f_number_at_min_focal_length(), f_at_min, "{order:?}");
        assert_eq!(lens.f_number_at_max_focal_length(), f_at_max, "{order:?}");
        // No serial number in either, no WorldTime, and AFInfo's point
        // number alone, no AFInfo2.
        assert_eq!(metadata.camera().serial_number(), None, "{order:?}");
        assert_eq!(
            metadata.capture_time().unwrap().offset_minutes(),
            None,
            "{order:?}"
        );
        assert_eq!(metadata.focus_points(), None, "{order:?}");
        // No layout: raw-files has no table of the D1H's points.
        assert_eq!(metadata.focus_layout(), None, "{order:?}");
    }
}

#[test]
fn a_d1h_makernote_declared_too_short_for_its_ifd_costs_what_it_gives() {
    // The MakerNote IFD's count and its 15 entries take 182 bytes: one
    // byte short of them, the IFD is not read, and neither is anything in
    // it. The file opens with its standard tags' values.
    for order in ORDERS {
        let (built, blobs) = d1h_file_with(order, &[], Some(2 + 12 * 15 - 1));
        assert_the_d1h_file(
            &Options::new(),
            &built,
            &blobs,
            false,
            false,
            &format!("{order:?}"),
        );
    }
}

#[test]
fn a_d1h_preview_ifd_outside_the_declared_block_is_not_read() {
    // Declared up to where the PreviewIFD starts: the PreviewIFD lies
    // inside the file, outside the MakerNote, and gives no preview. The
    // MakerNote IFD and its values, the ISO and the lens's range among
    // them, lie inside, and are read.
    for order in ORDERS {
        let (_, sound) = d1h_file_with_blobs(order);
        let declared = sound.preview_ifd - sound.makernote.start;
        let (built, blobs) = d1h_file_with(order, &[], Some(declared));
        assert_the_d1h_file(
            &Options::new(),
            &built,
            &blobs,
            false,
            true,
            &format!("{order:?}"),
        );
    }
}

#[test]
fn a_d1h_preview_running_past_the_declared_block_is_not_a_preview() {
    // Declared one byte short of the JPEG's end, which lies inside the
    // file: the JPEG is not a preview. The rest of the MakerNote is read.
    for order in ORDERS {
        let (_, sound) = d1h_file_with_blobs(order);
        let declared = sound.makernote.end - sound.makernote.start - 1;
        let (built, blobs) = d1h_file_with(order, &[], Some(declared));
        let jpeg_end = built.blob_offset(blobs.preview_jpeg) + stub_len();
        assert!(
            jpeg_end <= u64::try_from(built.bytes.len()).unwrap(),
            "{order:?}"
        );
        assert_the_d1h_file(
            &Options::new(),
            &built,
            &blobs,
            false,
            true,
            &format!("{order:?}"),
        );
    }
}

#[test]
fn a_short_header_makernote_is_listed_alone_in_a_little_endian_file() {
    // The D1H file's MakerNote IFD after the 8 bytes `Nikon\0\1\0`, with
    // its offsets counted from the start of the file, as the Coolpix E700
    // to E950 write the short-header layout. Its tags are numbered in a
    // scheme of their own, so none of the headerless layout's rules reads
    // them: no preview from tag 0x0011, no ISO from 0x0002, no lens range
    // and no PreviewIFD listed. In a little-endian file its entries are
    // listed, the same as the headerless MakerNote's; in a big-endian one
    // the layout is not read at all.
    for order in ORDERS {
        let (built, blobs) = d1h_file_with(order, b"Nikon\0\x01\0", None);
        let label = format!("{order:?}");
        assert_the_d1h_file(&Options::new(), &built, &blobs, false, false, &label);

        let headerless = d1h_file(order).bytes;
        let headerless = CameraFile::from_bytes(&headerless).unwrap();
        let tags = |file: &CameraFile<_>| -> Vec<u16> {
            let entries = file.entries();
            let listed = entries.in_directory(Directory::MakerNote);
            listed.iter().map(raw_files::Entry::tag).collect()
        };
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        let entries = file.entries();
        let headerless = tags(&headerless);
        assert_eq!(headerless.len(), 15, "{label}: the headerless control");
        let expected = match order {
            Order::Little => headerless,
            Order::Big => vec![],
        };
        assert_eq!(tags(&file), expected, "{label}");
        let preview_ifd = Directory::MakerNoteSub(PREVIEW_IFD);
        assert!(!entries.directories().contains(&preview_ifd), "{label}");
        assert_eq!(entries.skipped_directories(), [], "{label}");
    }
}

#[test]
fn a_makernote_of_text_under_a_nikon_make_gives_nothing() {
    // A block that starts with text, read as a bare IFD: its first two
    // bytes count thousands of entries, and the IFD after the text is
    // never reached. The file opens with its standard tags' values.
    for order in ORDERS {
        let (built, blobs) = d1h_file_with(order, b"Not a MakerNote IFD\0", None);
        assert_the_d1h_file(
            &Options::new(),
            &built,
            &blobs,
            false,
            false,
            &format!("{order:?}"),
        );
    }
}

#[test]
fn a_limit_crossed_inside_the_d1h_makernote_costs_the_makernote_only() {
    // The MakerNote IFD holds 15 entries, IFD0 14, the most of any IFD
    // outside the MakerNote: with a limit of 15 the MakerNote gives its
    // preview, ISO and lens's range; with 14, none of them, and the rest
    // of the file is as without it.
    for order in ORDERS {
        let (built, blobs) = d1h_file_with_blobs(order);
        for (entries, read) in [(15, true), (14, false)] {
            assert_the_d1h_file(
                &Options::new().with_limits(Limits::default().with_max_ifd_entries(entries)),
                &built,
                &blobs,
                read,
                read,
                &format!("{entries} entries, {order:?}"),
            );
        }
    }
}

#[test]
fn a_nef_opens_under_a_jpeg_marker_cap_of_zero_without_its_previews() {
    // Each preview's frame header is found by a walk over its markers,
    // which a cap of 0 stops before the first: every preview is left
    // out, and the file still opens.
    for order in ORDERS {
        let (built, _) = d1h_file_with_blobs(order);
        let default = CameraFile::from_bytes(&built.bytes).unwrap();
        assert!(!default.previews().is_empty(), "{order:?}");
        let options = Options::new().with_limits(Limits::default().with_max_jpeg_markers(0));
        let capped = options.from_bytes(&built.bytes).unwrap();
        assert_eq!(capped.format(), Format::Nef, "{order:?}");
        assert_eq!(capped.previews(), [], "{order:?}");
        assert_eq!(capped.metadata(), default.metadata(), "{order:?}");
    }
}

#[test]
fn every_nikon_fixture_gives_its_previews() {
    check_every(
        FIXTURES,
        |sample| sample.file,
        |sample| check(sample, Format::Nef, Folder::Fixtures),
    );
}

#[test]
fn every_nikon_fixture_gives_its_metadata() {
    check_fixture_tables(FIXTURES, FIXTURE_METADATA);
    check_every(
        FIXTURE_METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Nef, Folder::Fixtures),
    );
}

#[test]
fn every_frame_of_the_d600_session_gives_what_its_bytes_record() {
    // The table lists every frame once, in order, and the folder holds
    // those frames and no other.
    let numbers: Vec<u8> = D600_SESSION.iter().map(|row| row.0).collect();
    assert_eq!(numbers, (1..=56).collect::<Vec<u8>>());
    let dir = support::fixtures::fixture("nikon-d600");
    let mut committed: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".nef"))
        .map(|name| format!("nikon-d600/{name}"))
        .collect();
    committed.sort();
    let listed: Vec<String> = numbers
        .iter()
        .map(|&frame| support::fixtures::d600_frame(frame))
        .collect();
    assert_eq!(committed, listed);

    for &(frame, orientation, image_area, focus) in &D600_SESSION {
        let name = support::fixtures::d600_frame(frame);
        let label = name.as_str();
        let file = CameraFile::open(support::fixtures::fixture(label))
            .unwrap_or_else(|error| panic!("{label}: {error}"));
        assert_eq!(file.format(), Format::Nef, "{label}");
        let metadata = file.metadata();
        assert_eq!(
            metadata.camera().recorded_model(),
            Some("NIKON D600"),
            "{label}"
        );
        assert_eq!(metadata.camera().make(), Some(Make::Nikon), "{label}");
        assert_eq!(metadata.camera().model(), Some("D600"), "{label}");
        assert_eq!(metadata.orientation(), orientation, "{label}");
        assert_eq!(
            metadata.camera_settings().image_area(),
            image_area,
            "{label}"
        );
        // The D600's layout, from its table, by the Model, whatever the
        // shot: through the viewfinder, in live view, in manual focus, in
        // portrait orientation or in the DX crop.
        let layout = metadata
            .focus_layout()
            .unwrap_or_else(|| panic!("{label}: no layout"));
        assert_eq!(layout.recorded_model(), "NIKON D600", "{label}");
        assert_eq!(layout.frame(), as_size((6016, 4016)), "{label}");
        assert_eq!(layout.points().len(), 39, "{label}");
        // The layout placed on the picture, whatever the shot: on an FX
        // frame in the table's frame, where it is the layout itself, and on
        // a DX frame in the crop's window, at CropHiSpeed's origin. Both
        // hold every point of the D600.
        let (window, origin) = if image_area == D600_DX {
            (D600_WINDOW, Point { x: 1040, y: 696 })
        } else {
            (D600_FULL, Point { x: 0, y: 0 })
        };
        let held = check_placed_layout(label, metadata, as_size(window), origin);
        assert_eq!(held, 39, "{label}");
        if image_area == D600_FX {
            assert_eq!(
                metadata.placed_focus_layout().map(|placed| placed.points()),
                Some(layout.points()),
                "{label}"
            );
        }
        check_d600_focus(label, metadata, focus);
    }
}

/// Checks that the focus point and the focus points `metadata` gives are
/// `focus`, for the D600 frame `label`.
fn check_d600_focus(label: &str, metadata: &Metadata, focus: D600Focus) {
    match focus {
        ManualFocus => {
            assert_eq!(metadata.focus_points(), None, "{label}");
            assert_eq!(metadata.focus_points(), None, "{label}");
            assert_eq!(
                metadata.camera_settings().focus_area_mode(),
                Some(FocusAreaMode::Single),
                "{label}"
            );
        }
        Placed(frame, primary_number, mode, points) => {
            // The primary, as a focus point: the table's center, moved on a
            // DX frame, with its box, from a table, and nothing said of
            // focus, though the in-focus byte reads 0.
            let &(_, (x, y)) = points
                .iter()
                .find(|(number, _)| *number == primary_number)
                .unwrap_or_else(|| panic!("{label}: the primary is not among the points"));
            let focus = metadata
                .focus_points()
                .and_then(FocusPoints::primary_focus)
                .unwrap_or_else(|| panic!("{label}: no focus point"));
            assert_eq!(focus.frame(), as_size(frame), "{label}");
            assert_eq!(focus.center(), Point { x, y }, "{label}");
            assert_eq!(focus.size(), Some(as_size((164, 164))), "{label}");
            assert_eq!(focus.in_focus(), None, "{label}");
            assert_eq!(focus.origin(), FocusOrigin::Table, "{label}");
            // Every point the mask names, and the primary, in number order,
            // each numbered, with its box and nothing said of focus.
            let list = metadata
                .focus_points()
                .unwrap_or_else(|| panic!("{label}: no focus points"));
            assert_eq!(list.frame(), as_size(frame), "{label}");
            assert_eq!(list.origin(), FocusOrigin::Table, "{label}");
            assert_eq!(
                metadata.camera_settings().focus_area_mode(),
                Some(mode),
                "{label}"
            );
            let placed: Vec<(u16, (u32, u32))> = list
                .points()
                .iter()
                .map(|point| {
                    let number = point
                        .number()
                        .unwrap_or_else(|| panic!("{label}: a point without a number"));
                    assert_eq!(point.size(), Some(as_size((164, 164))), "{label}");
                    assert_eq!(point.in_focus(), None, "{label}");
                    (number, (point.center().x, point.center().y))
                })
                .collect();
            assert_eq!(placed, points, "{label}");
            let primary = list
                .primary()
                .unwrap_or_else(|| panic!("{label}: no primary"));
            assert_eq!(primary.number(), Some(primary_number), "{label}");
        }
        LiveView((x, y), in_focus) => {
            let focus = metadata
                .focus_points()
                .and_then(FocusPoints::primary_focus)
                .unwrap_or_else(|| panic!("{label}: no focus point"));
            assert_eq!(focus.frame(), as_size((6016, 4016)), "{label}");
            assert_eq!(focus.center(), Point { x, y }, "{label}");
            assert_eq!(focus.size(), Some(as_size((540, 540))), "{label}");
            assert_eq!(focus.in_focus(), Some(in_focus), "{label}");
            assert_eq!(focus.origin(), FocusOrigin::Recorded, "{label}");
            // The focus points: that point alone, the primary, with no
            // number. AFInfo2 records detection method 1, live view, with
            // area mode 4, subject tracking under contrast detection.
            let points = metadata
                .focus_points()
                .unwrap_or_else(|| panic!("{label}: no focus points"));
            assert_eq!(points.frame(), focus.frame(), "{label}");
            assert_eq!(points.origin(), FocusOrigin::Recorded, "{label}");
            assert_eq!(
                metadata.camera_settings().focus_area_mode(),
                Some(FocusAreaMode::Tracking),
                "{label}"
            );
            assert_eq!(points.points().len(), 1, "{label}");
            let primary = points
                .primary()
                .unwrap_or_else(|| panic!("{label}: no primary"));
            assert_eq!(Some(&primary), points.points().first(), "{label}");
            assert_eq!(primary.number(), None, "{label}");
            assert_eq!(primary.center(), focus.center(), "{label}");
            assert_eq!(primary.size(), focus.size(), "{label}");
            assert_eq!(primary.in_focus(), focus.in_focus(), "{label}");
        }
    }
}

/// Checks that the NEF of frame 7856, which I shot with my own D600 on
/// 2026-11-03 through the viewfinder in 3D-tracking with point 1, RAW +
/// JPEG at the Medium size, gives that point placed from the table in the
/// table's 6016 by 4016 frame, as every NEF does whatever size its JPEG
/// is shot at, the layout of the D600's points, and the area mode
/// `Tracking`: AFInfo2 records area mode 9 under detection method 0,
/// layout code 3, primary point 1 and bit 0 of the mask, and CropHiSpeed
/// records no crop. Its values were read from the file's bytes and the
/// record in the NEF notes, not from the reader.
#[test]
fn the_d600_frame_7856_gives_point_1_placed_in_the_tables_frame_in_3d_tracking() {
    let label = support::fixtures::D600_7856_NEF;
    let file = CameraFile::open(support::fixtures::fixture(label))
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    assert_eq!(file.format(), Format::Nef, "{label}");
    let metadata = file.metadata();
    assert_eq!(
        metadata.camera().recorded_model(),
        Some("NIKON D600"),
        "{label}"
    );
    assert_eq!(metadata.orientation(), D600_LANDSCAPE, "{label}");
    assert_eq!(metadata.camera_settings().image_area(), D600_FX, "{label}");
    let layout = metadata
        .focus_layout()
        .unwrap_or_else(|| panic!("{label}: no layout"));
    assert_eq!(layout.frame(), as_size(D600_FULL), "{label}");
    assert_eq!(layout.points().len(), 39, "{label}");
    let held = check_placed_layout(label, metadata, as_size(D600_FULL), Point { x: 0, y: 0 });
    assert_eq!(held, 39, "{label}");
    check_d600_focus(
        label,
        metadata,
        Placed(D600_FULL, 1, FocusAreaMode::Tracking, &[(1, (3008, 2007))]),
    );
}

/// Checks that frame 49 of the D600 session, shot in the DX crop with
/// point 38, gives the layout of the D600's points placed on its picture,
/// the crop's 3936 by 2624 window: point 38, at (1812, 1705) in the
/// table's frame, lies at (772, 1009), less the window's origin,
/// (1040, 696), where the frame's focus point lies. The window holds the
/// box of every point, so the layout leaves none out.
#[test]
fn the_d600_dx_frame_49_gives_the_layout_placed_in_the_crop_window() {
    let name = support::fixtures::d600_frame(49);
    let label = name.as_str();
    let file = CameraFile::open(support::fixtures::fixture(label)).unwrap();
    let metadata = file.metadata();
    assert_eq!(metadata.camera_settings().image_area(), D600_DX, "{label}");
    let window = as_size(D600_WINDOW);
    let held = check_placed_layout(label, metadata, window, Point { x: 1040, y: 696 });
    assert_eq!(held, 39, "{label}");
    let placed = metadata.placed_focus_layout().unwrap();
    let point_38 = placed
        .point(38)
        .unwrap_or_else(|| panic!("{label}: no point 38"));
    assert_eq!(point_38.center(), Point { x: 772, y: 1009 }, "{label}");
    assert_eq!(point_38.size(), as_size((164, 164)), "{label}");
    let focus = metadata
        .focus_points()
        .and_then(FocusPoints::primary_focus)
        .unwrap_or_else(|| panic!("{label}: no focus point"));
    assert_eq!(focus.frame(), window, "{label}");
    assert_eq!(focus.center(), point_38.center(), "{label}");
}

/// Checks that point 38 of the D600's layout, which frame 4 of the D600
/// session gives from the Model, lies where the frame's focus point does,
/// with its box of 164 by 164: the table that places the focus point and
/// the layout agree. The frame's row in [`FIXTURE_METADATA`] checks the
/// focus point and the layout's name.
#[test]
fn the_d600_frame_4s_point_38_in_the_layout_lies_at_its_focus_point() {
    let label = support::fixtures::D600_FRAME_4;
    assert_eq!(label, support::fixtures::d600_frame(4));
    let file = CameraFile::open(support::fixtures::fixture(label)).unwrap();
    let metadata = file.metadata();
    let layout = metadata
        .focus_layout()
        .unwrap_or_else(|| panic!("{label}: no layout"));
    let layout_38 = layout
        .point(38)
        .unwrap_or_else(|| panic!("{label}: no point 38"));
    assert_eq!(layout_38.center(), Point { x: 1812, y: 1705 }, "{label}");
    assert_eq!(layout_38.size(), as_size((164, 164)), "{label}");
}

/// Checks that frame 4 of the D600 session gives the layout of the D600's
/// points when its MakerNote is missing, as after an editor drops it on a
/// re-save, and when it cannot be read, its inner TIFF header zeroed: the
/// layout depends on the Model alone. Neither file gives a focus point,
/// which only the MakerNote records, nor the layout placed on the picture,
/// since only the MakerNote says whether the shot is a crop.
#[test]
fn the_d600_frame_4_gives_the_layout_without_a_readable_makernote() {
    let name = support::fixtures::d600_frame(4);
    let label = name.as_str();
    let bytes = support::fixtures::read_fixture(label);
    // The one place each pattern starts in the file.
    let only = |pattern: &[u8]| {
        let mut starts = bytes
            .windows(pattern.len())
            .enumerate()
            .filter(|(_, window)| *window == pattern)
            .map(|(start, _)| start);
        let start = starts.next().expect("the pattern is in the file");
        assert_eq!(
            starts.next(),
            None,
            "{label}: the pattern is in the file twice"
        );
        start
    };
    // The MakerNote's block: Nikon's signature, the version 2.10, then the
    // inner TIFF header, big-endian, as the D600 writes it.
    let block = only(b"Nikon\0\x02\x10\0\0MM\0\x2A");
    // The MakerNote's entry in the Exif IFD: tag 0x927C, of type UNDEFINED,
    // big-endian.
    let entry = only(&[0x92, 0x7C, 0x00, 0x07]);
    let mut unreadable = bytes.clone();
    unreadable[block + 10..block + 14].fill(0);
    let mut missing = bytes;
    // Another tag, which no reader reads, still in tag order.
    missing[entry + 1] = 0x7D;
    for (what, bytes) in [("unreadable", unreadable), ("missing", missing)] {
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let metadata = file.metadata();
        assert_eq!(
            metadata.camera().recorded_model(),
            Some("NIKON D600"),
            "{label}, {what}"
        );
        assert_eq!(metadata.focus_points(), None, "{label}, {what}");
        assert_eq!(metadata.focus_points(), None, "{label}, {what}");
        assert_eq!(metadata.placed_focus_layout(), None, "{label}, {what}");
        let layout = metadata
            .focus_layout()
            .unwrap_or_else(|| panic!("{label}, {what}: no layout"));
        assert_eq!(layout.recorded_model(), "NIKON D600", "{label}, {what}");
        assert_eq!(layout.frame(), as_size((6016, 4016)), "{label}, {what}");
        assert_eq!(layout.points().len(), 39, "{label}, {what}");
        let point_38 = layout
            .point(38)
            .unwrap_or_else(|| panic!("{label}, {what}: no point 38"));
        assert_eq!(
            point_38.center(),
            Point { x: 1812, y: 1705 },
            "{label}, {what}"
        );
        assert_eq!(point_38.size(), as_size((164, 164)), "{label}, {what}");
    }
}

#[test]
fn every_z9_sample_opens_with_its_four_previews() {
    check_every(
        SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Nef, Folder::Samples),
    );
}

#[test]
fn every_sample_of_the_other_nikon_bodies_opens_with_its_previews() {
    check_every(
        OTHER_SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Nef, Folder::Samples),
    );
}

#[test]
fn every_nikon_sample_gives_its_metadata() {
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Nef, Folder::Samples),
    );
}

#[test]
fn the_sample_list_and_every_table_name_the_same_nikon_files() {
    // The list is compiled in, so this runs without any download.
    let normal = |file| (file, "normal");
    check_tables(
        "nef",
        &[
            (
                "previews",
                SAMPLES
                    .iter()
                    .chain(OTHER_SAMPLES)
                    .map(|sample| normal(sample.file))
                    .collect(),
            ),
            (
                "metadata",
                METADATA
                    .iter()
                    .map(|expected| normal(expected.file))
                    .collect(),
            ),
            (
                "entries",
                ENTRIES
                    .iter()
                    .map(|expected| normal(expected.file))
                    .collect(),
            ),
            (
                "raw data",
                RAW.iter().map(|expected| normal(expected.file)).collect(),
            ),
        ],
    );
}

#[test]
fn every_nikon_samples_raw_data_reads_or_is_refused() {
    check_every(RAW, |expected| expected.file, check_raw);
}

#[test]
fn a_file_is_balanced_with_its_measured_white_level_or_the_callers() {
    let Some(mut mosaic) = mosaic("nikon-z9-lossless.nef") else {
        return;
    };
    let white = mosaic.white_balance_gains().unwrap();
    // Each hash was worked out apart from raw-files, from the samples that
    // LibRaw 0.22.3's `unprocessed_raw` writes for the file.
    let balanced = mosaic.balanced(&white, &Limits::default()).unwrap();
    let hash = hash_balanced(balanced.samples());
    assert_eq!(hash, 0xa51b_2e92_fe83_27fa, "{hash:#018x}");
    // The caller's own wins: here the top of 14 bits.
    mosaic.set_white_level(16383.0).unwrap();
    let balanced = mosaic.balanced(&white, &Limits::default()).unwrap();
    let hash = hash_balanced(balanced.samples());
    assert_eq!(hash, 0xba7c_ec1f_b021_ff41, "{hash:#018x}");
}

#[test]
fn a_file_no_level_is_known_for_is_not_balanced() {
    let Some(mosaic) = mosaic("nikon-d750-12bit-lossy.nef") else {
        return;
    };
    let white = mosaic.white_balance_gains().unwrap();
    let refused = mosaic.balanced(&white, &Limits::default()).err();
    assert_eq!(refused, Some(ValueError::NoWhiteLevel));
}

#[test]
fn every_samples_entries_are_its_directories_with_their_counts() {
    check_every(ENTRIES, |expected| expected.file, check_entries);
}

#[test]
fn an_enciphered_record_is_given_byte_for_byte() {
    // ShotInfo (0x0091), which Nikon encrypts past its four-digit version
    // on versions 02xx and 08xx; the Z 9 writes 0805, and the version stays
    // as stored.
    if let Some(bytes) = check_enciphered("nikon-z9-lossless.nef", 0x0091) {
        assert_eq!(bytes.get(..4), Some(&b"0805"[..]));
        assert_eq!(bytes.len(), 62_151);
    }
}

#[test]
fn the_z9_samples_packet_is_the_whole_of_its_entry() {
    // A Z 9's packet is IFD0's 0x02BC, 32,768 BYTEs padded with spaces:
    // a rating of 0, the creator tool and the creation time, and the
    // public files' 18 properties of Adobe Camera Raw's defaults.
    let Some(path) = support::samples::path("nikon-z9-lossless.nef") else {
        return;
    };
    let file = CameraFile::open(&path).unwrap();
    let entry = file.entries().entry(Directory::Ifd(0), 0x02BC).unwrap();
    assert_eq!(entry.field_type(), raw_files::FieldType::Byte);
    assert_eq!(entry.value_len(), 32_768);
    let value = file.read_value(&entry).unwrap();
    let packet = raw_files::Xmp::from_bytes(value.as_bytes().unwrap()).unwrap();
    let xmp = file.metadata().xmp().expect("the Z 9's packet");
    assert_eq!(xmp, &packet);
    let rating = xmp.property(XMP, "Rating");
    assert_eq!(rating.and_then(raw_files::XmpValue::text), Some("0"));
    assert_eq!(xmp.in_namespace(XMP).count(), 3);
    assert_eq!(xmp.in_namespace(CRD).count(), 18);
}

#[test]
fn an_exif_pointer_of_two_values_is_listed_as_skipped() {
    // A Nikon file whose Exif IFD tag holds two SHORTs, the first of them
    // the Exif IFD's offset. The tag takes one value, so the Exif IFD is
    // not read, and the link is listed with no position.
    for order in ORDERS {
        // Built once with one LONG to learn the offset. An entry is 12
        // bytes whatever its type, so the IFDs keep their places.
        let build = |pointer: Option<[u8; 4]>| {
            let mut builder = TiffBuilder::new(order);
            let (ifd0, exif) = (builder.ifd(), builder.ifd());
            builder.ascii(ifd0, 0x010F, "NIKON CORPORATION");
            builder.short(exif, 0x8827, &[100]);
            match pointer {
                Some(value) => builder.raw(ifd0, EXIF_IFD, SHORT, 2, RawValue::Inline(value)),
                None => builder.exif(ifd0, exif),
            };
            let built = builder.build();
            let at = built.ifd_offset(exif);
            (built, at)
        };
        let (_, at) = build(None);
        let [a, b] = order.u16(u16::try_from(at).unwrap());
        let (built, moved) = build(Some([a, b, 0, 0]));
        assert_eq!(moved, at, "{order:?}");
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        assert_eq!(file.format(), Format::Nef, "{order:?}");
        assert_eq!(file.metadata().exposure().iso(), None, "{order:?}");
        let entries = file.entries();
        assert_eq!(entries.directories(), [Directory::Ifd(0)], "{order:?}");
        let [skipped] = entries.skipped_directories() else {
            panic!("{order:?}: {:?}", entries.skipped_directories());
        };
        assert_eq!(skipped.parent(), Directory::Ifd(0), "{order:?}");
        assert_eq!(skipped.tag(), Some(EXIF_IFD), "{order:?}");
        assert_eq!(skipped.offset(), None, "{order:?}");
        assert_eq!(skipped.kind(), ErrorKind::Malformed, "{order:?}");
    }
}

#[test]
fn a_makernote_preview_ifd_tag_of_another_shape_is_listed_as_skipped() {
    // A Nikon file whose MakerNote's PreviewIFD tag is not the one LONG
    // Nikon writes: the PreviewIFD is not read, and the link is listed
    // with no position. Without the tag, nothing is left out.
    let shapes =
        PREVIEW_IFD_SHAPES.map(|(typ, count, value, shape)| (Some((typ, count, value)), shape));
    for order in ORDERS {
        for (tag, shape) in shapes.into_iter().chain([(None, "no tag")]) {
            let (block, _) = nikon_makernote_with(order, [0x02, 0x11], None, |inner, ifd| {
                if let Some((typ, count, value)) = tag {
                    inner.raw(ifd, PREVIEW_IFD, typ, count, value);
                }
            });
            let mut builder = TiffBuilder::new(order);
            let (ifd0, exif) = (builder.ifd(), builder.ifd());
            builder.ascii(ifd0, 0x010F, "NIKON CORPORATION");
            builder.exif(ifd0, exif);
            let makernote = builder.blob(&block);
            builder.undefined_blob(exif, MAKER_NOTE, makernote);
            let bytes = builder.build().bytes;
            let file = CameraFile::from_bytes(&bytes).unwrap();
            let what = format!("{order:?}, {shape}");
            assert_eq!(file.format(), Format::Nef, "{what}");
            let entries = file.entries();
            assert_eq!(
                entries.directories(),
                [Directory::Ifd(0), Directory::Exif, Directory::MakerNote],
                "{what}"
            );
            let skipped = entries.skipped_directories();
            if tag.is_none() {
                assert_eq!(skipped, [], "{what}");
                continue;
            }
            let [skipped] = skipped else {
                panic!("{what}: {skipped:?}");
            };
            assert_eq!(skipped.parent(), Directory::MakerNote, "{what}");
            assert_eq!(skipped.tag(), Some(PREVIEW_IFD), "{what}");
            assert_eq!(skipped.offset(), None, "{what}");
            assert_eq!(skipped.kind(), ErrorKind::Malformed, "{what}");
        }
    }
}

#[test]
fn a_subifd_with_an_entry_that_cannot_be_checked_is_listed_as_skipped() {
    // A Nikon file whose IFD0 links to two SubIFDs: the first holds an
    // entry of type 99, which TIFF does not define, the second is sound.
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let (ifd0, damaged, sound) = (builder.ifd(), builder.ifd(), builder.ifd());
        builder.ascii(ifd0, 0x010F, "NIKON CORPORATION");
        builder.raw(damaged, 0x0100, 99, 1, RawValue::Inline([0; 4]));
        builder.short(sound, 0x0100, &[160]);
        builder.subifds(ifd0, &[damaged, sound]);
        let built = builder.build();
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        assert_eq!(file.format(), Format::Nef, "{order:?}");
        let entries = file.entries();
        // The sound one is the first SubIFD listed.
        assert_eq!(
            entries.directories(),
            [Directory::Ifd(0), Directory::SubIfd(0)],
            "{order:?}"
        );
        let [skipped] = entries.skipped_directories() else {
            panic!("{order:?}: {:?}", entries.skipped_directories());
        };
        assert_eq!(skipped.parent(), Directory::Ifd(0), "{order:?}");
        assert_eq!(skipped.tag(), Some(SUB_IFDS), "{order:?}");
        assert_eq!(
            skipped.offset(),
            Some(built.ifd_offset(damaged)),
            "{order:?}"
        );
        assert_eq!(skipped.kind(), ErrorKind::Malformed, "{order:?}");
    }
}
