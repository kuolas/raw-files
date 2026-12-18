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
//! in the table's frame whatever its JPEG's size. Then 35 real files too
//! large to commit, three of the Z 9 and 32 of 25 other bodies, when they
//! have been downloaded (see [`support::samples::path`]): the previews each
//! gives, and its metadata, every value of it, the focus point and the
//! camera settings among them.

#[path = "../support/mod.rs"]
mod support;

use std::io::Cursor;

use raw_files::{
    ActiveDLighting, AutoDistortionControl, Bracketing, Camera, CameraFile, CameraSettings,
    ColorSpace, Contrast, DateTime, DiffractionCompensation, Directory, ErrorKind, Exposure,
    ExposureProgram, FlashControl, FlashMode, FlashSource, FlashSync, Focus, FocusAreaMode,
    FocusMode, FocusOrigin, FocusPoints, Format, GainControl, HighIsoNoiseReduction, ImageArea,
    Lens, LensIdentifier, Limits, Make, MenuItem, MenuSettingOrigin, Metadata, MeteringMode,
    Options, Orientation, Point, Preview, PreviewFormat, Rational, RawCompression, RawImageSize,
    ReleaseMode, Saturation, SceneCaptureType, Sharpness, Shutter, SignedRational, Size,
    StabilizationMode, ValueError, VignetteControl, WhiteBalance, WhiteBalanceMode,
};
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
    CRD, Folder, HDR_OFF, Jpeg, LocationPart, Rgb8, Sample, SampleAngles, SampleEntries,
    SampleFineTune, SampleFlash, SampleFocus, SampleLens, SampleMenuSettings, SampleMetadata,
    SamplePictureStyle, SamplePlacedLayout, SampleSettings, SerialShape, Text, UNRATED, XMP,
    active_d_lighting, auto_distortion_control, check, check_enciphered, check_entries,
    check_every, check_fixture_tables, check_metadata, check_placed_layout, check_tables, packet,
    scene_mode, sizes, steps, vignette_control,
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
        let focus = metadata.focus().unwrap();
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
            assert_eq!(metadata.focus(), None, "{label}");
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
        assert_eq!(metadata.focus(), None, "{order:?}");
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

// Real files, committed, checked by rows of the same kinds as the
// downloaded samples', from `tests/fixtures/`, whether or not the samples
// are downloaded. Each was stripped of its pixels and personal fields with
// its structure and values kept (`tests/fixtures/README.md`): each JPEG
// was replaced by a stub of 122 bytes with the original's frame header,
// so that each keeps its size, and the serial numbers were removed.
//
// Two shots of my own Z 9, in DX and 1:1 crop modes, with a single focus
// point placed in the top-left corner of the picture. Their point lies
// far enough from the center to tell a crop the reader scales from one
// it shifts, which no public sample's point does. A shot of my own Z 9 in
// pinpoint AF, in FX, whose AFInfo2 records area-mode code 192, the one
// file shot in a known mode that names it. And frame 4 of the
// session on which the autofocus points of my own D600 were measured,
// shot through the viewfinder with the single point 38, B1 in the record,
// the top of the leftmost column: far from the center, where a wrong
// table, a wrong bit order or a wrong frame shows. Its values were read
// from the file's bytes and the record in the NEF notes, not from the
// reader.

/// The previews of each committed NEF, smallest first, each a stub JPEG
/// of 122 bytes at the offset a search of the file's bytes for the stubs
/// found.
const FIXTURES: &[Sample] = &[
    // The Z 9's DX shot: IFD0's, the MakerNote's, SubIFD2's and SubIFD0's.
    Sample {
        file: support::fixtures::Z9_DX,
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 3_776,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 3_542,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 4_084,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 5392,
                height: 3592,
                offset: 3_898,
                len: 122,
                after_eoi: 0,
            },
        ],
    },
    // The Z 9's 1:1 shot, its previews in the same places.
    Sample {
        file: support::fixtures::Z9_1X1,
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 3_776,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 3_542,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 4_084,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 5504,
                height: 5504,
                offset: 3_898,
                len: 122,
                after_eoi: 0,
            },
        ],
    },
    // The Z 9's pinpoint shot, in FX: its previews where the other two
    // shots' are.
    Sample {
        file: support::fixtures::Z9_PINPOINT,
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 3_776,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 3_542,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 4_084,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 3_898,
                len: 122,
                after_eoi: 0,
            },
        ],
    },
    // The D600's frame 4: the MakerNote's preview, SubIFD2's and
    // SubIFD0's. IFD0's thumbnail is no JPEG but 160 by 120 uncompressed
    // pixels, which the stripping replaced by 64 zero bytes, and is not a
    // preview.
    Sample {
        file: support::fixtures::D600_FRAME_4,
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 570,
                height: 375,
                offset: 1_942,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 1632,
                height: 1080,
                offset: 2_330,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 6016,
                height: 4016,
                offset: 2_144,
                len: 122,
                after_eoi: 0,
            },
        ],
    },
];

#[test]
fn every_nikon_fixture_gives_its_previews() {
    check_every(
        FIXTURES,
        |sample| sample.file,
        |sample| check(sample, Format::Nef, Folder::Fixtures),
    );
}

/// The metadata of each committed NEF. None gives a serial number, a
/// text of who made the picture or a location: the stripping removed
/// BodySerialNumber and the MakerNote's SerialNumber, and the files hold
/// no such text and no GPS IFD.
/// None gives a lens's identifier either: the stripping removed LensData.
const FIXTURE_METADATA: &[SampleMetadata] = &[
    // The Z 9's DX shot. CropHiSpeed `[2, 8280, 5520, 5408, 3608, 1436,
    // 956]` records a crop that cuts both sides, so the center (636, 572)
    // and the area 420 by 468 that AFInfo2 records in the full 8256 by
    // 5504 frame are fractions of the cropped picture, and the reader
    // scales them onto CropArea's 5392 by 3592, each rounded to the
    // nearest pixel. The frame is the picture's, so the point scales onto
    // the full-size preview as it is.
    SampleMetadata {
        file: support::fixtures::Z9_DX,
        make: Some(Make::Nikon),
        model: Some("Z 9"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 9"),
        // The firmware my Z 9 ran.
        software: Some("Ver.05.30"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2026-10-19T19:26:32.53-03:00"),
        digitized_time: Some("2026-10-19T19:26:32.53-03:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 1000)),
        f_number: Some((140, 100)),
        focal_length: Some((500, 10)),
        // The crop changes it.
        focal_length_in_35mm_film: Some(75),
        exposure_bias: Some((0, 6)),
        // The lens from the Exif IFD: a LensMake that is empty, which gives
        // no make, a model, no serial number, since the stripping removed
        // it, and the range of a 50 mm f/1.4 prime.
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("50mm f/1.4G"),
            serial_number: false,
            min_focal_length: Some((500, 10)),
            max_focal_length: Some((500, 10)),
            f_number_at_min_focal_length: Some((140, 100)),
            f_number_at_max_focal_length: Some((140, 100)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("50mm f/1.4G"),
        }),
        // The raw SubIFD's, already cropped; with no default crop in the
        // file, the image size is the MakerNote's CropArea.
        raw_size: Some((5408, 3608)),
        image_size: Some((5392, 3592)),
        focus: Some(SampleFocus {
            frame: (5392, 3592),
            center: (415, 373),
            size: Some((274, 305)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        // raw-files has no table of the Z 9's points.
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        // From the Exif IFD: aperture priority, matrix metering, a Flash of
        // 0, no flash fired and no mode recorded, and auto white balance.
        // From the MakerNote: the color temperature auto white balance
        // chose, ColorTemperatureAuto; the electronic shutter; the image
        // area of CropHiSpeed's crop; the large raw size; and, since the
        // Exif IFD records no ColorSpace, as in every Nikon raw file
        // checked, the MakerNote's color space, sRGB. The stripping removed
        // the MakerNote's WhiteBalance text and its fine-tuning, 0x003F,
        // whose values are stored outside their entries, so the white
        // balance mode is Exif's, and since the Z 9 writes no 0x000B, there
        // is no fine-tuning. It also removed DistortInfo, 0x002B, and the
        // scene text, 0x00AB, stored the same way, so the distortion
        // correction and the scene are `None`.
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(2830),
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: None,
            }),
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::ApsC),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 193, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // The Z 9's 1:1 shot, alike but for these values. CropHiSpeed `[17,
    // 8280, 5520, 5520, 5520, 1380, 0]` records a crop that keeps the
    // height, so the center (1797, 424) that AFInfo2 records in the full
    // 8256 by 5504 frame is a position in that frame, of which CropArea's
    // 5504 by 5504 is the centered window: the reader moves x back by the
    // window's origin, (8256 - 5504) / 2 = 1376, and keeps the area, 291 by
    // 323.
    SampleMetadata {
        file: support::fixtures::Z9_1X1,
        make: Some(Make::Nikon),
        model: Some("Z 9"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 9"),
        software: Some("Ver.05.30"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2026-10-19T19:26:52.73-03:00"),
        digitized_time: Some("2026-10-19T19:26:52.73-03:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 600)),
        f_number: Some((140, 100)),
        focal_length: Some((500, 10)),
        focal_length_in_35mm_film: Some(65),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("50mm f/1.4G"),
            serial_number: false,
            min_focal_length: Some((500, 10)),
            max_focal_length: Some((500, 10)),
            f_number_at_min_focal_length: Some((140, 100)),
            f_number_at_max_focal_length: Some((140, 100)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("50mm f/1.4G"),
        }),
        raw_size: Some((5520, 5520)),
        image_size: Some((5504, 5504)),
        focus: Some(SampleFocus {
            frame: (5504, 5504),
            center: (421, 424),
            size: Some((291, 323)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        // As the DX shot, stripped the same way.
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(2860),
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: None,
            }),
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::Square),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 193, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // The Z 9's pinpoint shot, in FX. CropHiSpeed `[11, 8280, 5520, 8280,
    // 5520, 0, 0]` records no crop, so the point is as AFInfo2 records it,
    // the center (5522, 1847) and the area 162 by 178 in the frame of 8256
    // by 5504, CropArea's; the area mode is 192 under detection method 1,
    // contrast detection.
    SampleMetadata {
        file: support::fixtures::Z9_PINPOINT,
        make: Some(Make::Nikon),
        model: Some("Z 9"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 9"),
        software: Some("Ver.05.30"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2026-11-19T19:45:25.75-03:00"),
        digitized_time: Some("2026-11-19T19:45:25.75-03:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(1600),
        exposure_time: Some((10, 800)),
        f_number: Some((450, 100)),
        focal_length: Some((700, 10)),
        focal_length_in_35mm_film: Some(70),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("VR 70-300mm f/4.5-5.6E"),
            serial_number: false,
            min_focal_length: Some((700, 10)),
            max_focal_length: Some((3000, 10)),
            f_number_at_min_focal_length: Some((450, 100)),
            f_number_at_max_focal_length: Some((560, 100)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("VR 70-300mm f/4.5-5.6E"),
        }),
        raw_size: Some((8280, 5520)),
        image_size: Some((8256, 5504)),
        focus: Some(SampleFocus {
            frame: (8256, 5504),
            center: (5522, 1847),
            size: Some((162, 178)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        // As the other two shots, but spot metering, Exif's MeteringMode 3,
        // and the image area of no crop.
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(5080),
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::Spot),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: None,
            }),
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 1
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::LowGainUp),
            picture_style: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // The D600's frame 4.
    SampleMetadata {
        file: support::fixtures::D600_FRAME_4,
        make: Some(Make::Nikon),
        model: Some("D600"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D600"),
        // The firmware the D600 ran, `Ver.1.04 ` with its space trimmed.
        software: Some("Ver.1.04"),
        // The D600 writes its serial number only in the MakerNote's
        // SerialNumber, which the stripping removed.
        serial_number: None,
        texts: &[],
        location: None,
        // DateTimeOriginal and SubSecTimeOriginal, with the offset from
        // WorldTime, -180 minutes with daylight saving time off, since the
        // D600 writes no OffsetTimeOriginal.
        xmp: None,
        iim: None,
        capture_time: Some("2026-10-26T13:15:08.10-03:00"),
        digitized_time: Some("2026-10-26T13:15:08.10-03:00"),
        orientation: Orientation::NoTransforms,
        // ISO 2200, 1/40 s at f/4 and 35 mm, 35 mm in 35 mm terms on the
        // full-frame body, with no compensation.
        iso: Some(2200),
        exposure_time: Some((10, 400)),
        f_number: Some((40, 10)),
        focal_length: Some((350, 10)),
        focal_length_in_35mm_film: Some(35),
        exposure_bias: Some((0, 6)),
        // The D600's Exif IFD names no lens, so the lens is the
        // MakerNote's range alone, that of a 35 mm f/1.8 prime.
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((350, 10)),
            max_focal_length: Some((350, 10)),
            f_number_at_min_focal_length: Some((18, 10)),
            f_number_at_max_focal_length: Some((18, 10)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("35mm f/1.8"),
        }),
        // The raw SubIFD's size; with no default crop and no CropArea, the
        // image size is the raw size.
        raw_size: Some((6080, 4028)),
        image_size: Some((6080, 4028)),
        // AFInfo2 names point 38 in layout 3, with bit 37 of its mask set,
        // area mode 0 under detection method 0, single point, and a zero
        // frame and area. The point is placed from the table: at (1812,
        // 1705), with a box of 164 by 164, in the 6016 by 4016 frame, as
        // the record in the NEF notes gives it, and with nothing said of
        // focus, though the in-focus byte reads 0. The list is that point
        // alone, numbered 38, the primary.
        focus: Some(SampleFocus {
            frame: (6016, 4016),
            center: (1812, 1705),
            size: Some((164, 164)),
            in_focus: None,
            origin: FocusOrigin::Table,
            points: 1,
            primary_number: Some(38),
        }),
        focus_layout: Some("NIKON D600"),
        placed_focus_layout: Some(SamplePlacedLayout {
            frame: (6016, 4016),
            points: 39,
        }),
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        // From the Exif IFD: aperture priority, matrix metering, auto white
        // balance, and a Flash of 16, the flash off by the camera's setting
        // and not fired. From the MakerNote: the fine-tuning 0x000B
        // records, no shift, whole steps; and, since the Exif IFD records
        // no ColorSpace, the MakerNote's color space, sRGB. The stripping
        // removed the WhiteBalance text, DistortInfo and the scene text,
        // whose values are stored outside their entries, so the mode is
        // Exif's and the distortion correction and the scene are `None`;
        // the D600 writes no ColorTemperatureAuto or ShutterMode.
        // CropHiSpeed's crop setting, 0, "off", names no image area, so
        // the area is the D600's sensor format from raw-files' table of
        // bodies, full frame; and the D600 writes no ImageSizeRAW, so the
        // raw size is large, the one size the table says it offers.
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 1),
                green_magenta: (0, 1),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: Some(FlashMode::Off),
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: Some((-4, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 0, detection 0
            af_fine_tune: Some((true, Some(0), None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::Lossless),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::HighGainUp),
            picture_style: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Off),
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
];

#[test]
fn every_nikon_fixture_gives_its_metadata() {
    check_fixture_tables(FIXTURES, FIXTURE_METADATA);
    check_every(
        FIXTURE_METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Nef, Folder::Fixtures),
    );
}

// Real files, committed: the frames of the session on which the
// autofocus points of my own D600 were measured, numbered from 1 in the
// order they were shot, stripped of their pixels and personal fields with
// their structure and values kept (`tests/fixtures/nikon-d600/README.md`),
// so that what the NEF notes' record of the session reads from the files'
// bytes can be checked on them (`docs/formats/nef/autofocus-points.md`,
// section 2). Every frame gives the layout of the D600's points from the
// table raw-files holds, written from that record, and every frame shot
// through the viewfinder in autofocus the points it names, placed from it.

/// What the reader gives of a D600 frame's focus.
#[derive(Clone, Copy, Debug)]
enum D600Focus {
    /// No focus point and no list: a manual-focus frame, whose AFInfo2
    /// names no point, with the AF-area mode it records still given, code
    /// 0 under phase detection, single point.
    ManualFocus,
    /// The points a viewfinder frame names, placed from the table: the
    /// frame they are measured in, the primary's number, the AF-area mode,
    /// a camera setting,
    /// and every point's number and center, in number order, each with the
    /// box of 164 by 164, from a table and with nothing said of focus.
    Placed((u32, u32), u16, FocusAreaMode, &'static [(u16, (u32, u32))]),
    /// The position a live-view frame records: the center of its area in
    /// the 6016 by 4016 frame and whether the camera confirmed focus there.
    LiveView((u32, u32), bool),
}

use D600Focus::{LiveView, ManualFocus, Placed};

/// One frame of the D600 session, as the reader gives it: its number in
/// the session; the orientation IFD0 records; the image area that the crop
/// setting of the MakerNote's CropHiSpeed names; and its focus.
type D600Frame = (u8, Orientation, Option<ImageArea>, D600Focus);

/// A D600 frame shot in landscape orientation: Orientation 1.
const D600_LANDSCAPE: Orientation = Orientation::NoTransforms;

/// A D600 frame shot with the camera turned, its picture stored as the
/// sensor saw it: Orientation 8.
const D600_PORTRAIT: Orientation = Orientation::Rotate270;

/// CropHiSpeed's crop setting 0, the crop off, which names no image area,
/// since FX and DX bodies both write it: the area is the D600's sensor
/// format, from raw-files' table of bodies.
const D600_FX: Option<ImageArea> = Some(ImageArea::FullFrame);

/// CropHiSpeed's crop setting 2, the DX crop.
const D600_DX: Option<ImageArea> = Some(ImageArea::ApsC);

/// The frame of the points placed on an FX frame: the D600's full-size
/// output, the table's frame.
const D600_FULL: (u32, u32) = (6016, 4016);

/// The frame of the points placed on a DX frame: the crop's window, the
/// size of frames 49 to 51's previews and JPEGs, centered in the table's
/// frame at CropHiSpeed's origin, (1040, 696).
const D600_WINDOW: (u32, u32) = (3936, 2624);

/// The frames of the D600 session, in order. The point numbers, the
/// layout code, the area mode, the mask's bits, FocusMode and CropHiSpeed
/// were read from each file's bytes with a script written from the notes,
/// and each point's center is the record's, from the table of the NEF
/// notes (`docs/formats/nef/autofocus-points.md`, section 2.4), less
/// CropHiSpeed's origin on a DX frame: none of it is read from the
/// reader.
const D600_SESSION: [D600Frame; 56] = [
    // Frames 1 to 39: single-point AF through the viewfinder, one frame
    // per point, in landscape and FX. AFInfo2 names the point by its
    // number, with layout code 3, one bit of the mask set, the point's,
    // and a zero frame and area: the point, placed from the table.
    (
        1,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 13, FocusAreaMode::Single, &[(13, (2768, 1503))]),
    ),
    (
        2,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 3, FocusAreaMode::Single, &[(3, (3008, 1503))]),
    ),
    (
        3,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 8, FocusAreaMode::Single, &[(8, (3247, 1503))]),
    ),
    (
        4,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 38, FocusAreaMode::Single, &[(38, (1812, 1705))]),
    ),
    (
        5,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 35, FocusAreaMode::Single, &[(35, (2050, 1705))]),
    ),
    (
        6,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 32, FocusAreaMode::Single, &[(32, (2289, 1705))]),
    ),
    (
        7,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 29, FocusAreaMode::Single, &[(29, (2529, 1705))]),
    ),
    (
        8,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 12, FocusAreaMode::Single, &[(12, (2768, 1755))]),
    ),
    (
        9,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 2, FocusAreaMode::Single, &[(2, (3008, 1755))]),
    ),
    (
        10,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 7, FocusAreaMode::Single, &[(7, (3247, 1755))]),
    ),
    (
        11,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 17, FocusAreaMode::Single, &[(17, (3486, 1705))]),
    ),
    (
        12,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 20, FocusAreaMode::Single, &[(20, (3724, 1705))]),
    ),
    (
        13,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 23, FocusAreaMode::Single, &[(23, (3963, 1705))]),
    ),
    (
        14,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 26, FocusAreaMode::Single, &[(26, (4203, 1705))]),
    ),
    (
        15,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 37, FocusAreaMode::Single, &[(37, (1812, 2007))]),
    ),
    (
        16,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 34, FocusAreaMode::Single, &[(34, (2050, 2007))]),
    ),
    (
        17,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 31, FocusAreaMode::Single, &[(31, (2289, 2007))]),
    ),
    (
        18,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 28, FocusAreaMode::Single, &[(28, (2529, 2007))]),
    ),
    (
        19,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 11, FocusAreaMode::Single, &[(11, (2768, 2007))]),
    ),
    (
        20,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 1, FocusAreaMode::Single, &[(1, (3008, 2007))]),
    ),
    (
        21,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 6, FocusAreaMode::Single, &[(6, (3247, 2007))]),
    ),
    (
        22,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 16, FocusAreaMode::Single, &[(16, (3486, 2007))]),
    ),
    (
        23,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 19, FocusAreaMode::Single, &[(19, (3724, 2007))]),
    ),
    (
        24,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 22, FocusAreaMode::Single, &[(22, (3963, 2007))]),
    ),
    (
        25,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 25, FocusAreaMode::Single, &[(25, (4203, 2007))]),
    ),
    (
        26,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 39, FocusAreaMode::Single, &[(39, (1812, 2308))]),
    ),
    (
        27,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 36, FocusAreaMode::Single, &[(36, (2050, 2308))]),
    ),
    (
        28,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 33, FocusAreaMode::Single, &[(33, (2289, 2308))]),
    ),
    (
        29,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 30, FocusAreaMode::Single, &[(30, (2529, 2308))]),
    ),
    (
        30,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 14, FocusAreaMode::Single, &[(14, (2768, 2258))]),
    ),
    (
        31,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 4, FocusAreaMode::Single, &[(4, (3008, 2258))]),
    ),
    (
        32,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 9, FocusAreaMode::Single, &[(9, (3247, 2258))]),
    ),
    (
        33,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 18, FocusAreaMode::Single, &[(18, (3486, 2308))]),
    ),
    (
        34,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 21, FocusAreaMode::Single, &[(21, (3724, 2308))]),
    ),
    (
        35,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 24, FocusAreaMode::Single, &[(24, (3963, 2308))]),
    ),
    (
        36,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 27, FocusAreaMode::Single, &[(27, (4203, 2308))]),
    ),
    (
        37,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 15, FocusAreaMode::Single, &[(15, (2768, 2510))]),
    ),
    (
        38,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 5, FocusAreaMode::Single, &[(5, (3008, 2510))]),
    ),
    (
        39,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 10, FocusAreaMode::Single, &[(10, (3247, 2510))]),
    ),
    // Frames 40 and 41: points 1 and 13 shot again, the same as the
    // single-point frames.
    (
        40,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 1, FocusAreaMode::Single, &[(1, (3008, 2007))]),
    ),
    (
        41,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 13, FocusAreaMode::Single, &[(13, (2768, 1503))]),
    ),
    // Frames 42 to 44: auto-area AF, area mode 8, whose AFInfo2 names a
    // primary point by its number and marks the points used in its mask,
    // 12, 13 and 9 of them, the primary among them: every point the mask
    // names, placed.
    (
        42,
        D600_LANDSCAPE,
        D600_FX,
        Placed(
            D600_FULL,
            22,
            FocusAreaMode::Auto,
            &[
                (6, (3247, 2007)),
                (7, (3247, 1755)),
                (17, (3486, 1705)),
                (19, (3724, 2007)),
                (20, (3724, 1705)),
                (22, (3963, 2007)),
                (23, (3963, 1705)),
                (25, (4203, 2007)),
                (29, (2529, 1705)),
                (32, (2289, 1705)),
                (35, (2050, 1705)),
                (38, (1812, 1705)),
            ],
        ),
    ),
    (
        43,
        D600_LANDSCAPE,
        D600_FX,
        Placed(
            D600_FULL,
            22,
            FocusAreaMode::Auto,
            &[
                (1, (3008, 2007)),
                (2, (3008, 1755)),
                (12, (2768, 1755)),
                (17, (3486, 1705)),
                (19, (3724, 2007)),
                (20, (3724, 1705)),
                (22, (3963, 2007)),
                (23, (3963, 1705)),
                (29, (2529, 1705)),
                (32, (2289, 1705)),
                (35, (2050, 1705)),
                (37, (1812, 2007)),
                (38, (1812, 1705)),
            ],
        ),
    ),
    (
        44,
        D600_LANDSCAPE,
        D600_FX,
        Placed(
            D600_FULL,
            4,
            FocusAreaMode::Auto,
            &[
                (4, (3008, 2258)),
                (9, (3247, 2258)),
                (14, (2768, 2258)),
                (18, (3486, 2308)),
                (21, (3724, 2308)),
                (24, (3963, 2308)),
                (27, (4203, 2308)),
                (30, (2529, 2308)),
                (39, (1812, 2308)),
            ],
        ),
    ),
    // Frames 45 and 46: manual focus. FocusMode reads `MANUAL`, and
    // AFInfo2 names no point, layout code 0 and number 0, and records a
    // zero frame: no point.
    (45, D600_LANDSCAPE, D600_FX, ManualFocus),
    (46, D600_LANDSCAPE, D600_FX, ManualFocus),
    // Frames 47 and 48: points 13 and 38 with the camera turned, which
    // IFD0 records as Orientation 8; AFInfo2 holds the same bytes as in
    // landscape, and the point is placed in the stored orientation.
    (
        47,
        D600_PORTRAIT,
        D600_FX,
        Placed(D600_FULL, 13, FocusAreaMode::Single, &[(13, (2768, 1503))]),
    ),
    (
        48,
        D600_PORTRAIT,
        D600_FX,
        Placed(D600_FULL, 38, FocusAreaMode::Single, &[(38, (1812, 1705))]),
    ),
    // Frames 49 and 50: points 38 and 27 in the DX crop, which
    // CropHiSpeed records as `[2, 6080, 4028, 3968, 2636, 1040, 696]`:
    // placed in the crop's window, 3936 by 2624, each center moved back by
    // the origin, (1040, 696).
    (
        49,
        D600_LANDSCAPE,
        D600_DX,
        Placed(D600_WINDOW, 38, FocusAreaMode::Single, &[(38, (772, 1009))]),
    ),
    (
        50,
        D600_LANDSCAPE,
        D600_DX,
        Placed(
            D600_WINDOW,
            27,
            FocusAreaMode::Single,
            &[(27, (3163, 1612))],
        ),
    ),
    // Frames 51 and 52: dynamic-area AF over 21 points, in AF-C, area mode
    // 5, whose AFInfo2 names the point chosen by its number and sets its
    // bit; 51 in the DX crop.
    (
        51,
        D600_LANDSCAPE,
        D600_DX,
        Placed(D600_WINDOW, 1, FocusAreaMode::Dynamic, &[(1, (1968, 1311))]),
    ),
    (
        52,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 1, FocusAreaMode::Dynamic, &[(1, (3008, 2007))]),
    ),
    // Frames 53 to 56: live view, the focus area moved to the four limits
    // of its travel: bottom left, top left, top right and bottom right.
    // AFInfo2 records the area as a position, which the reader gives as
    // recorded: a 6016 by 4016 frame, an area of 540 by 540 and these
    // centers, with the in-focus byte 1.
    (53, D600_LANDSCAPE, D600_FX, LiveView((343, 3673), true)),
    (54, D600_LANDSCAPE, D600_FX, LiveView((343, 343), true)),
    (55, D600_LANDSCAPE, D600_FX, LiveView((5671, 343), true)),
    (56, D600_LANDSCAPE, D600_FX, LiveView((5671, 3673), true)),
];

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
            assert_eq!(metadata.focus(), None, "{label}");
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
                .focus()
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
                .focus()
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
        .focus()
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
        assert_eq!(metadata.focus(), None, "{label}, {what}");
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

// Real files, downloaded: 35 NEF files of raw.pixls.us, all CC0, the
// three of the Z 9, one per compression mode, and 32 files of 25 other
// Nikon bodies. They are listed with their hashes in `tests/samples.tsv`;
// `scripts/fetch-samples.sh` downloads them. They are too large to commit,
// so a test whose file is absent says so and passes: the suite runs
// offline.

/// The Z 9 samples, each with its four previews, smallest first: the IFD0
/// thumbnail, the MakerNote's preview, the medium JPEG in SubIFD2 and the
/// full-size JPEG in SubIFD0. None is padded after its end-of-image marker.
const SAMPLES: &[Sample] = &[
    // Z 9, 14-bit lossless compression (raw.pixls.us 5146)
    Sample {
        file: "nikon-z9-lossless.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 222_540,
                len: 9_354,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 99_432,
                len: 122_857,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 332_288,
                len: 1_075_885,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 1_408_512,
                len: 6_492_228,
                after_eoi: 0,
            },
        ],
    },
    // Z 9, High Efficiency* (raw.pixls.us 5147)
    Sample {
        file: "nikon-z9-he-star.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 229_076,
                len: 9_823,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 99_372,
                len: 129_452,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 338_944,
                len: 927_453,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 1_266_688,
                len: 5_760_370,
                after_eoi: 0,
            },
        ],
    },
    // Z 9, High Efficiency (raw.pixls.us 5148)
    Sample {
        file: "nikon-z9-he.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 219_300,
                len: 10_165,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 99_372,
                len: 119_678,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 329_728,
                len: 1_081_068,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 1_411_072,
                len: 6_288_717,
                after_eoi: 0,
            },
        ],
    },
];

#[test]
fn every_z9_sample_opens_with_its_four_previews() {
    check_every(
        SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Nef, Folder::Samples),
    );
}

/// The samples of 25 other bodies, from the D1H of 2001 to the Z5II of
/// 2025, each with the previews the reader finds in it, smallest first.
/// They are the MakerNote's JPEG; the largest JPEG, in SubIFD0, on every
/// file but the D1H's, the D1X's, the D100's and the E5700's; a JPEG 1080
/// pixels high in SubIFD2 on the D750, D810, D850, D780, D5600, Z 6, Z f,
/// Z6III, Z5II, Z50II, D5, Z 30 and Z fc; and a 160 by 120 JPEG in IFD0 on
/// the Z f, the Z6III, the Z5II, the Z50II and the P7800. The tables were
/// made from a walk of each file's IFDs and MakerNote, by the reader's
/// rules. The one JPEG of the D1H and of the D1X is in a MakerNote of the
/// headerless layout, whose offsets count from the start of the file. One
/// file gives fewer JPEGs than it holds: the P7800's MakerNote JPEG starts
/// where the MakerNote's declared length ends, outside it, so it gives
/// two. None is padded after its end-of-image marker. Only the Z 30's
/// IFD0 asks for a rotation, of 270 degrees clockwise (Orientation 8),
/// which each of its previews reports.
const OTHER_SAMPLES: &[Sample] = &[
    // D1H, 12-bit uncompressed (raw.pixls.us 5364)
    Sample {
        file: "nikon-d1h-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 28_256,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 3_688,
                len: 24_567,
                after_eoi: 0,
            },
        ],
    },
    // D1X, 12-bit lossy (raw.pixls.us 1785)
    Sample {
        file: "nikon-d1x-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 32_418,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 4_878,
                len: 27_540,
                after_eoi: 0,
            },
        ],
    },
    // D1X, 12-bit uncompressed (raw.pixls.us 1786)
    Sample {
        file: "nikon-d1x-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 30_672,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 3_688,
                len: 26_984,
                after_eoi: 0,
            },
        ],
    },
    // D100, 12-bit uncompressed (raw.pixls.us 2996)
    Sample {
        file: "nikon-d100-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 113_950,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 6_260,
                len: 107_689,
                after_eoi: 0,
            },
        ],
    },
    // D70, 12-bit lossy (raw.pixls.us 2060)
    Sample {
        file: "nikon-d70-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 34_730,
            },
            Jpeg {
                width: 564,
                height: 372,
                offset: 8_112,
                len: 26_618,
                after_eoi: 0,
            },
            Jpeg {
                width: 3008,
                height: 2000,
                offset: 131_072,
                len: 703_881,
                after_eoi: 0,
            },
        ],
    },
    // D200, 12-bit lossy (raw.pixls.us 8079)
    Sample {
        file: "nikon-d200-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 121_708,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 9_096,
                len: 112_612,
                after_eoi: 0,
            },
            Jpeg {
                width: 3872,
                height: 2592,
                offset: 179_712,
                len: 1_107_857,
                after_eoi: 0,
            },
        ],
    },
    // D300, 12-bit lossy (raw.pixls.us 928)
    Sample {
        file: "nikon-d300-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 98_692,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 10_496,
                len: 88_176,
                after_eoi: 0,
            },
            Jpeg {
                width: 4288,
                height: 2848,
                offset: 156_672,
                len: 543_086,
                after_eoi: 0,
            },
        ],
    },
    // D700, 12-bit lossy (raw.pixls.us 2255)
    Sample {
        file: "nikon-d700-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 117_638,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 12_064,
                len: 105_573,
                after_eoi: 0,
            },
            Jpeg {
                width: 4256,
                height: 2832,
                offset: 175_616,
                len: 1_747_382,
                after_eoi: 0,
            },
        ],
    },
    // D7000, 12-bit lossy (raw.pixls.us 961)
    Sample {
        file: "nikon-d7000-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 123_516,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 17_336,
                len: 106_160,
                after_eoi: 0,
            },
            Jpeg {
                width: 4928,
                height: 3264,
                offset: 181_504,
                len: 1_175_901,
                after_eoi: 0,
            },
        ],
    },
    // D750, 12-bit lossy (raw.pixls.us 895)
    Sample {
        file: "nikon-d750-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 161_104,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 45_636,
                len: 115_449,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 219_648,
                len: 751_668,
                after_eoi: 0,
            },
            Jpeg {
                width: 6016,
                height: 4016,
                offset: 971_776,
                len: 981_911,
                after_eoi: 0,
            },
        ],
    },
    // D810, 12-bit small raw (raw.pixls.us 2036)
    Sample {
        file: "nikon-d810-12bit-small.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 206_912,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 44_964,
                len: 161_928,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 265_216,
                len: 914_381,
                after_eoi: 0,
            },
            Jpeg {
                width: 3680,
                height: 2456,
                offset: 1_179_648,
                len: 717_240,
                after_eoi: 0,
            },
        ],
    },
    // D850, 12-bit lossless small raw (raw.pixls.us 1835)
    Sample {
        file: "nikon-d850-12bit-lossless-small.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 203_304,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 54_768,
                len: 148_517,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 261_632,
                len: 1_108_506,
                after_eoi: 0,
            },
            Jpeg {
                width: 4128,
                height: 2752,
                offset: 1_370_624,
                len: 1_325_032,
                after_eoi: 0,
            },
        ],
    },
    // D780, 12-bit lossy (raw.pixls.us 3827)
    Sample {
        file: "nikon-d780-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 215_936,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 74_200,
                len: 141_716,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 274_944,
                len: 904_449,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 4024,
                offset: 1_179_648,
                len: 3_347_446,
                after_eoi: 0,
            },
        ],
    },
    // Z 6, 12-bit small raw (raw.pixls.us 3587)
    Sample {
        file: "nikon-z6-12bit-small.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 213_952,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 76_256,
                len: 137_675,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 1_428_992,
                len: 737_043,
                after_eoi: 0,
            },
            Jpeg {
                width: 3024,
                height: 2016,
                offset: 2_166_272,
                len: 432_488,
                after_eoi: 0,
            },
        ],
    },
    // Z f, 14-bit (raw.pixls.us 6887)
    Sample {
        file: "nikon-zf-14bit.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 257_992,
                len: 11_483,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 104_444,
                len: 153_528,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 370_176,
                len: 1_078_641,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 4032,
                offset: 1_448_960,
                len: 2_825_901,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit, 3:2 (raw.pixls.us 7810)
    Sample {
        file: "nikon-z6iii-14bit-3x2.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 230_632,
                len: 10_676,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 104_680,
                len: 125_933,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 367_616,
                len: 803_433,
                after_eoi: 0,
            },
            Jpeg {
                width: 3984,
                height: 2656,
                offset: 1_171_456,
                len: 1_340_854,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit, 16:9 (raw.pixls.us 7809)
    Sample {
        file: "nikon-z6iii-14bit-16x9.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 213_984,
                len: 13_103,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 104_680,
                len: 109_283,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 312_320,
                len: 989_322,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 3400,
                offset: 1_302_016,
                len: 2_546_957,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit, 1:1 (raw.pixls.us 7808)
    Sample {
        file: "nikon-z6iii-14bit-1x1.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 210_680,
                len: 12_538,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 104_680,
                len: 105_980,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 307_200,
                len: 553_902,
                after_eoi: 0,
            },
            Jpeg {
                width: 4032,
                height: 4032,
                offset: 861_184,
                len: 2_027_564,
                after_eoi: 0,
            },
        ],
    },
    // Coolpix A, 14-bit lossy (raw.pixls.us 2238)
    Sample {
        file: "nikon-coolpix-a-14bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 123_516,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 18_092,
                len: 105_404,
                after_eoi: 0,
            },
            Jpeg {
                width: 4928,
                height: 3264,
                offset: 181_504,
                len: 1_772_400,
                after_eoi: 0,
            },
        ],
    },
    // Coolpix P7800, 12-bit, an NRW file (raw.pixls.us 1425)
    Sample {
        file: "nikon-coolpix-p7800-12bit.nrw",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 30_830,
                len: 4_178,
                after_eoi: 0,
            },
            Jpeg {
                width: 4000,
                height: 3000,
                offset: 24_420_544,
                len: 2_571_557,
                after_eoi: 0,
            },
        ],
    },
    // E5700, 12-bit uncompressed (raw.pixls.us 4456)
    Sample {
        file: "nikon-e5700-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 55_369,
            },
            Jpeg {
                width: 640,
                height: 480,
                offset: 14_409,
                len: 38_758,
                after_eoi: 0,
            },
        ],
    },
    // Nikon 1 J1, 12-bit lossy (raw.pixls.us 2956)
    Sample {
        file: "nikon-1-j1-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 812_136,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 23_612,
                len: 788_523,
                after_eoi: 0,
            },
            Jpeg {
                width: 3872,
                height: 2592,
                offset: 870_144,
                len: 633_831,
                after_eoi: 0,
            },
        ],
    },
    // D5600, 12-bit lossy, live view (raw.pixls.us 1415)
    Sample {
        file: "nikon-d5600-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 167_788,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 39_528,
                len: 128_239,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 226_304,
                len: 841_313,
                after_eoi: 0,
            },
            Jpeg {
                width: 6000,
                height: 4000,
                offset: 1_068_032,
                len: 2_582_334,
                after_eoi: 0,
            },
        ],
    },
    // Z5II, 14-bit, 1:1 (raw.pixls.us 7735)
    Sample {
        file: "nikon-z5ii-14bit-1x1.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 231_396,
                len: 7_778,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 105_152,
                len: 126_225,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 323_072,
                len: 642_001,
                after_eoi: 0,
            },
            Jpeg {
                width: 4032,
                height: 4032,
                offset: 965_120,
                len: 1_777_421,
                after_eoi: 0,
            },
        ],
    },
    // Z5II, 14-bit, 16:9 (raw.pixls.us 7736)
    Sample {
        file: "nikon-z5ii-14bit-16x9.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 230_180,
                len: 7_805,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 105_152,
                len: 125_010,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 323_072,
                len: 1_095_945,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 3400,
                offset: 1_419_264,
                len: 2_127_142,
                after_eoi: 0,
            },
        ],
    },
    // Z50II, 14-bit, 1:1 (raw.pixls.us 7767)
    Sample {
        file: "nikon-z50ii-14bit-1x1.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 204_092,
                len: 12_678,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 105_092,
                len: 98_979,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 301_056,
                len: 730_293,
                after_eoi: 0,
            },
            Jpeg {
                width: 3712,
                height: 3712,
                offset: 1_031_680,
                len: 2_199_584,
                after_eoi: 0,
            },
        ],
    },
    // Z50II, 14-bit, 16:9 (raw.pixls.us 7770)
    Sample {
        file: "nikon-z50ii-14bit-16x9.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 212_828,
                len: 10_731,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 105_092,
                len: 107_717,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 308_736,
                len: 1_192_916,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3128,
                offset: 1_501_696,
                len: 2_259_600,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit High Efficiency*, 1:1 (raw.pixls.us 7812)
    Sample {
        file: "nikon-z6iii-14bit-1x1-he-star.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 210_748,
                len: 12_595,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 104_680,
                len: 106_050,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 307_712,
                len: 551_924,
                after_eoi: 0,
            },
            Jpeg {
                width: 4032,
                height: 4032,
                offset: 859_648,
                len: 2_049_047,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit High Efficiency*, 16:9 (raw.pixls.us 7813)
    Sample {
        file: "nikon-z6iii-14bit-16x9-he-star.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 214_952,
                len: 13_115,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 104_680,
                len: 110_253,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 313_344,
                len: 992_802,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 3400,
                offset: 1_306_624,
                len: 2_572_041,
                after_eoi: 0,
            },
        ],
    },
    // D5, 14-bit lossy, live view (raw.pixls.us 2218)
    Sample {
        file: "nikon-d5-14bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 216_932,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 51_968,
                len: 164_946,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 275_456,
                len: 979_610,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 1_255_424,
                len: 2_623_669,
                after_eoi: 0,
            },
        ],
    },
    // Z 30, 12-bit lossless, rotated (raw.pixls.us 5812)
    Sample {
        file: "nikon-z30-12bit-lossless.nef",
        orientation: Orientation::Rotate270,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 198_312,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 95_044,
                len: 103_247,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 257_024,
                len: 714_194,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 971_264,
                len: 1_350_653,
                after_eoi: 0,
            },
        ],
    },
    // Z fc, 12-bit lossless, manual focus (raw.pixls.us 8559)
    Sample {
        file: "nikon-zfc-12bit-lossless.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 210_864,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 96_684,
                len: 114_159,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 269_824,
                len: 1_078_447,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 1_348_608,
                len: 2_827_393,
                after_eoi: 0,
            },
        ],
    },
];

#[test]
fn every_sample_of_the_other_nikon_bodies_opens_with_its_previews() {
    check_every(
        OTHER_SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Nef, Folder::Samples),
    );
}

/// The metadata each NEF sample must give, in the order of
/// `tests/samples.tsv`, its serial numbers by their shape alone (see
/// [`SampleMetadata`]). The table was generated from a walk of each file's
/// IFDs, Exif IFD and MakerNote, by the reader's rules, which read the
/// standard tags first and the MakerNote only for what they lack
/// (ADR011): on the bodies before the D780 and the Z 6, the serial number,
/// the lens's range, the ISO or the offset from UTC can come from the
/// MakerNote, and the ISO and lens range of the D1H and the D1X come from
/// one of the headerless layout. The focus point is the one the rules of
/// ADR012 give from each file's AFInfo2, FocusMode, CropHiSpeed and
/// CropArea, on the cropped picture on a crop mode, and in the stored
/// orientation on the Z 30's rotated shot; where there is none, a comment
/// says why. The software and the focal length in 35 mm terms were
/// generated from each file's IFD0 and Exif IFD by the reader's rules too:
/// every file records its firmware in Software, and all but the D1H's, the
/// D1X's and the E5700's a FocalLengthIn35mmFilm. So were the camera
/// settings, from each file's Exif IFD and MakerNote, by the rules of
/// ADR011. The white balance mode is the MakerNote's text on every file,
/// the D1H's, the D1X's and the E5700's among them, which record no Exif
/// WhiteBalance. No file records an Exif ColorSpace, so the color space
/// is the MakerNote's, which the bodies before the D200 and the Coolpix
/// E5700 and P7800 do not record. The fine-tuning is 0x003F's, else that
/// of a 0x000B of two values, so the bodies whose 0x000B holds one value,
/// and the E5700, which writes neither, give none. The D850 and the Z fc
/// record a color temperature of 0 under daylight, which gives none. The
/// D1H and the D1X record no Flash; the Z5II and the Z6III record the
/// ExposureProgram 0, "not defined", which gives no exposure program; and
/// the D850 records the MeteringMode 255, "other". No Nikon file gives the
/// electronic front curtain setting, which only Sony records.
///
/// The lens's identifier and firmware are LensData's, decrypted where its
/// version is encrypted. The samples hold the versions 0100, 0101, 0201,
/// 0203, 0204 and 0401, an F-mount and a Z lens at 0800, an F-mount lens
/// behind the FTZ adapter at 0801, and Z lenses at 0802. The bodies before
/// the D100 and the Coolpix bodies record no LensData, and the Nikon 1
/// J1's 0401 holds no identity.
const METADATA: &[SampleMetadata] = &[
    // Z 9, 14-bit lossless compression (raw.pixls.us 5146)
    SampleMetadata {
        file: "nikon-z9-lossless.nef",
        make: Some(Make::Nikon),
        model: Some("Z 9"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 9"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Copyright],
        location: Some(&[LocationPart::Altitude, LocationPart::Time]),
        xmp: packet(21, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2022-02-05T13:45:03.04-05:00"),
        digitized_time: Some("2022-02-05T13:45:03.04-05:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(64),
        exposure_time: Some((10, 3200)),
        f_number: Some((900, 100)),
        focal_length: Some((180, 10)),
        focal_length_in_35mm_film: Some(18),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 14-30mm f/4 S"),
            serial_number: true,
            min_focal_length: Some((140, 10)),
            max_focal_length: Some((300, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((400, 100)),
            identifier: Some(LensIdentifier::NikonZ(2)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 14-30mm f/4 S"),
        }),
        raw_size: Some((8280, 5520)),
        image_size: Some((8256, 5504)),
        focus: Some(SampleFocus {
            frame: (8256, 5504),
            center: (4905, 2461),
            size: Some((291, 323)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: Some(SampleAngles {
            roll: 23_552_570,
            pitch: Some(23_454_374),
            yaw: Some(17_356_662),
        }),
        sequence_number: Some(1),
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 79,
            origin: MenuSettingOrigin::MenuBlock,
            settings: [
                (MenuItem::DiffractionCompensation, 1, Some("ON")),
                (MenuItem::FineTuneMatrixMetering, 0, None),
                (MenuItem::Fn1Button, 70, Some("Shooting menu bank")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4650),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Program),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 193, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::Lossless),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0301",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Normal),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: Some(DiffractionCompensation::On),
            scene: None,
        },
    },
    // Z 9, High Efficiency* (raw.pixls.us 5147)
    SampleMetadata {
        file: "nikon-z9-he-star.nef",
        make: Some(Make::Nikon),
        model: Some("Z 9"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 9"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Copyright],
        location: Some(&[LocationPart::Altitude, LocationPart::Time]),
        xmp: packet(21, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2022-02-05T13:46:41.85-05:00"),
        digitized_time: Some("2022-02-05T13:46:41.85-05:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(64),
        exposure_time: Some((10, 3200)),
        f_number: Some((900, 100)),
        focal_length: Some((180, 10)),
        focal_length_in_35mm_film: Some(18),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 14-30mm f/4 S"),
            serial_number: true,
            min_focal_length: Some((140, 10)),
            max_focal_length: Some((300, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((400, 100)),
            identifier: Some(LensIdentifier::NikonZ(2)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 14-30mm f/4 S"),
        }),
        raw_size: Some((8280, 5520)),
        image_size: Some((8256, 5504)),
        focus: Some(SampleFocus {
            frame: (8256, 5504),
            center: (4905, 2461),
            size: Some((291, 323)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: Some(SampleAngles {
            roll: 23_524_716,
            pitch: Some(23_465_732),
            yaw: Some(16_536_062),
        }),
        sequence_number: Some(3),
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 79,
            origin: MenuSettingOrigin::MenuBlock,
            settings: [
                (MenuItem::DiffractionCompensation, 1, Some("ON")),
                (MenuItem::FineTuneMatrixMetering, 0, None),
                (MenuItem::Fn1Button, 70, Some("Shooting menu bank")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4630),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Program),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 193, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiencyStar),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0301",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Normal),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: Some(DiffractionCompensation::On),
            scene: None,
        },
    },
    // Z 9, High Efficiency (raw.pixls.us 5148)
    SampleMetadata {
        file: "nikon-z9-he.nef",
        make: Some(Make::Nikon),
        model: Some("Z 9"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 9"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Copyright],
        location: Some(&[LocationPart::Altitude, LocationPart::Time]),
        xmp: packet(21, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2022-02-05T13:48:11.45-05:00"),
        digitized_time: Some("2022-02-05T13:48:11.45-05:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(64),
        exposure_time: Some((10, 3200)),
        f_number: Some((900, 100)),
        focal_length: Some((180, 10)),
        focal_length_in_35mm_film: Some(18),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 14-30mm f/4 S"),
            serial_number: true,
            min_focal_length: Some((140, 10)),
            max_focal_length: Some((300, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((400, 100)),
            identifier: Some(LensIdentifier::NikonZ(2)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 14-30mm f/4 S"),
        }),
        raw_size: Some((8280, 5520)),
        image_size: Some((8256, 5504)),
        focus: Some(SampleFocus {
            frame: (8256, 5504),
            center: (4905, 2461),
            size: Some((291, 323)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: Some(SampleAngles {
            roll: 23_582_558,
            pitch: Some(23_466_562),
            yaw: Some(18_214_142),
        }),
        sequence_number: Some(1),
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 79,
            origin: MenuSettingOrigin::MenuBlock,
            settings: [
                (MenuItem::DiffractionCompensation, 1, Some("ON")),
                (MenuItem::FineTuneMatrixMetering, 0, None),
                (MenuItem::Fn1Button, 70, Some("Shooting menu bank")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4630),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Program),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 193, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0301",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Normal),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: Some(DiffractionCompensation::On),
            scene: None,
        },
    },
    // D1H, 12-bit uncompressed (raw.pixls.us 5364)
    SampleMetadata {
        file: "nikon-d1h-12bit-uncompressed.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D1H"),
        software: Some("Ver.1.00"),
        serial_number: None,
        texts: &[Text::Copyright],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2022-03-24T10:09:27.01"),
        digitized_time: Some("2022-03-24T10:09:27.01"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 8000)),
        f_number: Some((45, 10)),
        focal_length: Some((600, 10)),
        focal_length_in_35mm_film: None,
        exposure_bias: Some((4, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((180, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((35, 10)),
            f_number_at_max_focal_length: Some((45, 10)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("18-70mm f/3.5-4.5"),
        }),
        raw_size: Some((2012, 1324)),
        image_size: Some((2012, 1324)),
        focus: None, // no AFInfo2: AFInfo holds a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Daylight),
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: None,
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: None,
            focus_area_mode: Some(FocusAreaMode::Dynamic), // AFInfo 1
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Uncompressed),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: None,
            saturation: None,
            sharpness: None,
            scene_capture_type: None,
            custom_rendered: None,
            gain_control: None,
            picture_style: None,
            dynamic_range_optimization: None,
            high_dynamic_range: None,
            high_iso_noise_reduction: None,
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D1X, 12-bit lossy (raw.pixls.us 1785)
    SampleMetadata {
        file: "nikon-d1x-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D1X"),
        software: Some("Ver.1.01"),
        serial_number: None,
        texts: &[Text::Copyright],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2004-07-30T12:23:24.51"),
        digitized_time: Some("2004-07-30T12:23:24.51"),
        orientation: Orientation::NoTransforms,
        iso: Some(125),
        exposure_time: Some((10, 1800)),
        f_number: Some((110, 10)),
        focal_length: Some((240, 10)),
        focal_length_in_35mm_film: None,
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((120, 10)),
            max_focal_length: Some((240, 10)),
            f_number_at_min_focal_length: Some((45, 10)),
            f_number_at_max_focal_length: Some((56, 10)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("12-24mm f/4.5-5.6"),
        }),
        raw_size: Some((4028, 1324)),
        image_size: Some((4028, 1324)),
        focus: None, // no AFInfo2: AFInfo holds a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: None,
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: None,
            focus_area_mode: Some(FocusAreaMode::Dynamic), // AFInfo 1
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Continuous),
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: None,
            saturation: None,
            sharpness: None,
            scene_capture_type: None,
            custom_rendered: None,
            gain_control: None,
            picture_style: None,
            dynamic_range_optimization: None,
            high_dynamic_range: None,
            high_iso_noise_reduction: None,
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D1X, 12-bit uncompressed (raw.pixls.us 1786)
    SampleMetadata {
        file: "nikon-d1x-12bit-uncompressed.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D1X"),
        software: Some("Ver.1.01"),
        serial_number: None,
        texts: &[Text::Copyright],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2006-07-22T20:31:52.61"),
        digitized_time: Some("2006-07-22T20:31:52.61"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 1250)),
        f_number: Some((80, 10)),
        focal_length: Some((700, 10)),
        focal_length_in_35mm_film: None,
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((180, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((35, 10)),
            f_number_at_max_focal_length: Some((45, 10)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("18-70mm f/3.5-4.5"),
        }),
        raw_size: Some((4028, 1324)),
        image_size: Some((4028, 1324)),
        focus: None, // no AFInfo2: AFInfo holds a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Flash),
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: None,
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: None,
            focus_area_mode: Some(FocusAreaMode::Single), // AFInfo 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Continuous),
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Uncompressed),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: None,
            saturation: None,
            sharpness: None,
            scene_capture_type: None,
            custom_rendered: None,
            gain_control: None,
            picture_style: None,
            dynamic_range_optimization: None,
            high_dynamic_range: None,
            high_iso_noise_reduction: None,
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D100, 12-bit uncompressed (raw.pixls.us 2996)
    SampleMetadata {
        file: "nikon-d100-12bit-uncompressed.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D100"),
        software: Some("Ver.2.00"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2013-08-02T19:12:06.20"),
        digitized_time: Some("2013-08-02T19:12:06.20"),
        orientation: Orientation::NoTransforms,
        iso: Some(400),
        exposure_time: Some((10, 1800)),
        f_number: Some((45, 10)),
        focal_length: Some((900, 10)),
        focal_length_in_35mm_film: Some(135),
        exposure_bias: Some((-6, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((700, 10)),
            max_focal_length: Some((3000, 10)),
            f_number_at_min_focal_length: Some((40, 10)),
            f_number_at_max_focal_length: Some((56, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0x69, 0x48, 0x5C, 0x8E, 0x30, 0x3C, 0x6F, 0x06,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("70-300mm f/4-5.6G"),
        }),
        raw_size: Some((3034, 2024)),
        image_size: Some((3034, 2024)),
        focus: None, // no AFInfo2: AFInfo holds a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Shade),
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::Spot),
            flash: Some(SampleFlash {
                fired: true,
                mode: None,
                red_eye_reduction: false,
                return_light: Some(true),
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((-6, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: None,
            focus_area_mode: Some(FocusAreaMode::Single), // AFInfo 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Uncompressed),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: None,
            dynamic_range_optimization: None,
            high_dynamic_range: None,
            high_iso_noise_reduction: None,
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D70, 12-bit lossy (raw.pixls.us 2060)
    SampleMetadata {
        file: "nikon-d70-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D70"),
        software: Some("Ver.2.00"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2017-09-02T16:55:01.80"),
        digitized_time: Some("2017-09-02T16:55:01.80"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 2000)),
        f_number: Some((32, 10)),
        focal_length: Some((500, 10)),
        focal_length_in_35mm_film: Some(75),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((500, 10)),
            max_focal_length: Some((500, 10)),
            f_number_at_min_focal_length: Some((18, 10)),
            f_number_at_max_focal_length: Some((18, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0x76, 0x58, 0x50, 0x50, 0x14, 0x14, 0x7A, 0x02,
            ])),
            firmware: None,
            make: Some(Make::Nikon),
            model: Some("AF Nikkor 50mm f/1.8D"),
            display_name: Some("Nikon AF Nikkor 50mm f/1.8D"),
        }),
        raw_size: Some((3040, 2014)),
        image_size: Some((3040, 2014)),
        focus: None, // no AFInfo2: AFInfo holds a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((0, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: None,
            focus_area_mode: Some(FocusAreaMode::Dynamic), // AFInfo 1
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: None,
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: None,
            dynamic_range_optimization: None,
            high_dynamic_range: None,
            high_iso_noise_reduction: None,
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D200, 12-bit lossy (raw.pixls.us 8079)
    SampleMetadata {
        file: "nikon-d200-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D200"),
        software: Some("Ver.2.00"),
        serial_number: None,
        texts: &[Text::Comment],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2007-10-13T10:27:30.16"),
        digitized_time: Some("2007-10-13T10:27:30.16"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 2000)),
        f_number: Some((80, 10)),
        focal_length: Some((700, 10)),
        focal_length_in_35mm_film: Some(105),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((180, 10)),
            max_focal_length: Some((2000, 10)),
            f_number_at_min_focal_length: Some((35, 10)),
            f_number_at_max_focal_length: Some((56, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0x8B, 0x40, 0x2D, 0x80, 0x2C, 0x3C, 0xFD, 0x0E,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("VR 18-200mm f/3.5-5.6G"),
        }),
        raw_size: Some((3904, 2616)),
        image_size: Some((3904, 2616)),
        focus: None, // no AFInfo2: AFInfo holds a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((-6, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::AdobeRgb),
            focus_area_mode: Some(FocusAreaMode::Single), // AFInfo 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Continuous),
            stabilization: None,
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: None,
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: None,
            dynamic_range_optimization: None,
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Off),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D300, 12-bit lossy (raw.pixls.us 928)
    SampleMetadata {
        file: "nikon-d300-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D300"),
        software: Some("Ver.1.10"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2017-01-17T21:27:12.34+01:00"),
        digitized_time: Some("2017-01-17T21:27:12.34+01:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 100)),
        f_number: Some((71, 10)),
        focal_length: Some((500, 10)),
        focal_length_in_35mm_film: Some(75),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((180, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((35, 10)),
            f_number_at_max_focal_length: Some((45, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0x7F, 0x40, 0x2D, 0x5C, 0x2C, 0x34, 0x84, 0x06,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("18-70mm f/3.5-4.5G"),
        }),
        raw_size: Some((4352, 2868)),
        image_size: Some((4352, 2868)),
        focus: None, // FocusMode MANUAL, and a zero frame
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 1),
                green_magenta: (0, 1),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((0, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 0, detection 0
            af_fine_tune: Some((true, Some(-2), None)),
            focus_mode: Some(FocusMode::Manual),
            stabilization: Some((false, None)),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0100",
                name: Some("STANDARD"),
                sharpening: steps(3, 1),
                contrast: steps(0, 1),
                saturation: steps(0, 1),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Off),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D700, 12-bit lossy (raw.pixls.us 2255)
    SampleMetadata {
        file: "nikon-d700-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D700"),
        software: Some("Ver.1.03"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Artist, Text::Copyright],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2018-01-17T12:31:01.00+01:00"),
        digitized_time: Some("2018-01-17T12:31:01.00+01:00"),
        orientation: Orientation::NoTransforms,
        iso: None,
        exposure_time: Some((10, 20)),
        f_number: Some((80, 10)),
        focal_length: Some((200, 10)),
        focal_length_in_35mm_film: Some(20),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((200, 10)),
            max_focal_length: Some((200, 10)),
            f_number_at_min_focal_length: Some((18, 10)),
            f_number_at_max_focal_length: Some((18, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0xA9, 0x4C, 0x31, 0x31, 0x14, 0x14, 0xC4, 0x06,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("20mm f/1.8G"),
        }),
        raw_size: Some((4288, 2844)),
        image_size: Some((4288, 2844)),
        focus: None, // a viewfinder shot that names a point: no table for this body
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 1),
                green_magenta: (0, 1),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::ShutterPriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((0, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::AdobeRgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // code 8, detection 0
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Continuous),
            stabilization: Some((false, None)),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0100",
                name: Some("STANDARD"),
                sharpening: steps(3, 1),
                contrast: steps(0, 1),
                saturation: steps(0, 1),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Off),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D7000, 12-bit lossy (raw.pixls.us 961)
    SampleMetadata {
        file: "nikon-d7000-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D7000"),
        software: Some("Ver.1.05"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Artist, Text::Copyright],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2017-01-22T14:19:23.70-07:00"),
        digitized_time: Some("2017-01-22T14:19:23.70-07:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 2000)),
        f_number: Some((18, 10)),
        focal_length: Some((500, 10)),
        focal_length_in_35mm_film: Some(75),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((500, 10)),
            max_focal_length: Some((500, 10)),
            f_number_at_min_focal_length: Some((18, 10)),
            f_number_at_max_focal_length: Some((18, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0xB0, 0x4C, 0x50, 0x50, 0x14, 0x14, 0xB2, 0x06,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("50mm f/1.8G"),
        }),
        raw_size: Some((4992, 3280)),
        image_size: Some((4992, 3280)),
        focus: Some(SampleFocus {
            frame: (4928, 3264),
            center: (2816, 2336),
            size: Some((408, 336)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 1),
                green_magenta: (0, 1),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: Some(FlashMode::Off),
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((0, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 1, detection 1
            af_fine_tune: Some((true, Some(-20), None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((false, None)),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0100",
                name: Some("STANDARD"),
                sharpening: steps(3, 1),
                contrast: steps(0, 1),
                saturation: steps(0, 1),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Normal),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D750, 12-bit lossy (raw.pixls.us 895)
    SampleMetadata {
        file: "nikon-d750-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D750"),
        software: Some("Ver.1.10"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Artist],
        location: None,
        xmp: packet(2, &[XMP], None, &[]),
        iim: None,
        capture_time: Some("2017-01-15T21:38:43.42+01:00"),
        digitized_time: Some("2017-01-15T21:38:43.42+01:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 300)),
        f_number: Some((18, 10)),
        focal_length: Some((350, 10)),
        focal_length_in_35mm_film: Some(35),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((350, 10)),
            max_focal_length: Some((350, 10)),
            f_number_at_min_focal_length: Some((18, 10)),
            f_number_at_max_focal_length: Some((18, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0xE8, 0x4C, 0x44, 0x44, 0x14, 0x14, 0xDF, 0x0E,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("VR 35mm f/1.8G"),
        }),
        raw_size: Some((6032, 4032)),
        image_size: Some((6032, 4032)),
        focus: None, // a viewfinder shot that names a point: no table for this body
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: true,
                mode: Some(FlashMode::Fill),
                red_eye_reduction: false,
                return_light: Some(true),
                source: Some(FlashSource::External),
                control: Some(FlashControl::Ttl),
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((0, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Tracking), // code 9, detection 0
            af_fine_tune: Some((true, Some(0), None)),
            focus_mode: Some(FocusMode::Continuous),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((-3, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0200",
                name: Some("STANDARD"),
                sharpening: steps(12, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::Off),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D810, 12-bit small raw (raw.pixls.us 2036)
    SampleMetadata {
        file: "nikon-d810-12bit-small.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D810"),
        software: Some("Ver.1.12"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Artist, Text::Copyright],
        location: None,
        xmp: packet(2, &[XMP], None, &[]),
        iim: None,
        capture_time: Some("2017-12-05T23:50:41.81+01:00"),
        digitized_time: Some("2017-12-05T23:50:41.81+01:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 600)),
        f_number: Some((80, 10)),
        focal_length: Some((500, 10)),
        focal_length_in_35mm_film: Some(50),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((500, 10)),
            max_focal_length: Some((500, 10)),
            f_number_at_min_focal_length: Some((14, 10)),
            f_number_at_max_focal_length: Some((14, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06,
            ])),
            firmware: None,
            make: Some(Make::Nikon),
            model: Some("AF-S NIKKOR 50mm f/1.4G"),
            display_name: Some("Nikon AF-S NIKKOR 50mm f/1.4G"),
        }),
        raw_size: Some((3680, 2456)),
        image_size: Some((3680, 2456)),
        focus: None, // a viewfinder shot that names a point: no table for this body
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: true,
                mode: Some(FlashMode::Fill),
                red_eye_reduction: false,
                return_light: Some(true),
                source: Some(FlashSource::External),
                control: Some(FlashControl::AutoAperture),
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((0, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Small),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 0, detection 0
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Continuous),
            stabilization: Some((false, None)),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(12),
            raw_compression: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0200",
                name: Some("STANDARD"),
                sharpening: steps(12, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::Off),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D850, 12-bit lossless small raw (raw.pixls.us 1835)
    SampleMetadata {
        file: "nikon-d850-12bit-lossless-small.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D850"),
        software: Some("Ver.1.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(3, &[XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2017-10-15T17:35:49.60+01:00"),
        digitized_time: Some("2017-10-15T17:35:49.60+01:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(64),
        exposure_time: Some((10, 1600)),
        f_number: Some((90, 10)),
        focal_length: Some((350, 10)),
        focal_length_in_35mm_film: Some(35),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((350, 10)),
            max_focal_length: Some((350, 10)),
            f_number_at_min_focal_length: Some((14, 10)),
            f_number_at_max_focal_length: Some((14, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0x91, 0x54, 0x44, 0x44, 0x0C, 0x0C, 0x4B, 0x06,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("35mm f/1.4G"),
        }),
        raw_size: Some((6216, 4136)),
        image_size: Some((6192, 4128)),
        focus: None, // FocusMode MANUAL, and a zero frame
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 92,
            origin: MenuSettingOrigin::SettingsRecord,
            settings: [
                (MenuItem::ShootingMenuBank, 1, Some("A")),
                (MenuItem::MaximumShotsPerBurst, 200, None),
                (MenuItem::Fn1Button, 32, None),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Daylight),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::Other),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Mechanical),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Small),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 0, detection 0
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Manual),
            stabilization: Some((false, None)),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossless),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0200",
                name: Some("STANDARD"),
                sharpening: steps(12, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Off),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Off),
            distortion_correction: auto_distortion_control(AutoDistortionControl::Off),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D780, 12-bit lossy (raw.pixls.us 3827)
    SampleMetadata {
        file: "nikon-d780-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D780"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(19, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2020-03-28T14:14:56.69+00:00"),
        digitized_time: Some("2020-03-28T14:14:56.69+00:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 4000)),
        f_number: Some((400, 100)),
        focal_length: Some((700, 10)),
        focal_length_in_35mm_film: Some(70),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("VR 24-120mm f/4G"),
            serial_number: false,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((1200, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((400, 100)),
            identifier: Some(LensIdentifier::NikonF([
                0xAA, 0x3C, 0x37, 0x6E, 0x30, 0x30, 0xAC, 0x0E,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("VR 24-120mm f/4G"),
        }),
        raw_size: Some((6064, 4040)),
        image_size: Some((6048, 4024)),
        focus: None, // a viewfinder shot that names a point: no table for this body
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 91,
            origin: MenuSettingOrigin::SettingsRecord,
            settings: [
                (MenuItem::RolePlayedByCardInSlot2, 1, Some("Overflow")),
                (MenuItem::AutoBracketingIncrement, 4, Some("1.0")),
                (MenuItem::PreviewButton, 9, None),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4420),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Mechanical),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // code 8, detection 0
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((false, None)),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0300",
                name: Some("STANDARD"),
                sharpening: steps(12, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::Off),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Z 6, 12-bit small raw (raw.pixls.us 3587)
    SampleMetadata {
        file: "nikon-z6-12bit-small.nef",
        make: Some(Make::Nikon),
        model: Some("Z 6"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 6"),
        software: Some("Ver.02.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Artist, Text::Copyright],
        location: None,
        xmp: packet(19, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2019-11-29T17:15:20.24+01:00"),
        digitized_time: Some("2019-11-29T17:15:20.24+01:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 10)),
        f_number: Some((670, 100)),
        focal_length: Some((520, 10)),
        focal_length_in_35mm_film: Some(52),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 24-70mm f/4 S"),
            serial_number: true,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((400, 100)),
            identifier: Some(LensIdentifier::NikonZ(1)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 24-70mm f/4 S"),
        }),
        raw_size: Some((4548, 3030)),
        image_size: Some((4528, 3018)),
        focus: Some(SampleFocus {
            frame: (6048, 4024),
            center: (3024, 1160),
            size: Some((285, 308)),
            in_focus: None,
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 79,
            origin: MenuSettingOrigin::SettingsRecord,
            settings: [
                (MenuItem::FocusPointsUsed, 1, Some("All points")),
                (MenuItem::MinimumShutterSpeed, 1, None),
                (MenuItem::Fn1Button, 30, Some("White balance")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(3050),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::SlowRearCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Small),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 193, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Continuous),
            stabilization: Some((false, None)),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::SelfTimer),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossless),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0300",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Low),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Z f, 14-bit (raw.pixls.us 6887)
    SampleMetadata {
        file: "nikon-zf-14bit.nef",
        make: Some(Make::Nikon),
        model: Some("Z f"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z f"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Artist, Text::Copyright],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2023-10-18T17:19:29.68-04:00"),
        digitized_time: Some("2023-10-18T17:19:29.68-04:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(250),
        exposure_time: Some((10, 600)),
        f_number: Some((630, 100)),
        focal_length: Some((1500, 10)),
        focal_length_in_35mm_film: Some(150),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("TAMRON 35-150mm F/2-2.8 Di III VXD A058Z"),
            serial_number: true,
            min_focal_length: Some((350, 10)),
            max_focal_length: Some((1500, 10)),
            f_number_at_min_focal_length: Some((200, 100)),
            f_number_at_max_focal_length: Some((280, 100)),
            identifier: Some(LensIdentifier::NikonZ(0xE002)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("TAMRON 35-150mm F/2-2.8 Di III VXD A058Z"),
        }),
        raw_size: Some((6064, 4040)),
        image_size: Some((6048, 4032)),
        focus: Some(SampleFocus {
            frame: (6048, 4032),
            center: (3023, 2016),
            size: Some((1859, 1452)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: Some(1),
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(5750),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Mechanical),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Zone), // code 196, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Continuous),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("STANDARD"),
                sharpening: steps(12, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Z6III, 14-bit, 3:2 (raw.pixls.us 7810)
    SampleMetadata {
        file: "nikon-z6iii-14bit-3x2.nef",
        make: Some(Make::Nikon),
        model: Some("Z6III"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z6_3"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2024-06-29T15:38:47.93-04:00"),
        digitized_time: Some("2024-06-29T15:38:47.93-04:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 600)),
        f_number: Some((800, 100)),
        focal_length: Some((860, 10)),
        focal_length_in_35mm_film: Some(129),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
            serial_number: true,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((2000, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((630, 100)),
            identifier: Some(LensIdentifier::NikonZ(18)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
        }),
        raw_size: Some((4000, 2672)),
        image_size: Some((3984, 2656)),
        focus: Some(SampleFocus {
            frame: (3984, 2656),
            center: (1991, 1328),
            size: Some((146, 161)),
            in_focus: Some(false),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 74,
            origin: MenuSettingOrigin::MenuBlock,
            settings: [
                (MenuItem::DiffractionCompensation, 1, Some("ON")),
                (MenuItem::FineTuneMatrixMetering, 0, None),
                (MenuItem::Fn1Button, 34, Some("White balance")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4910),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: None,
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::ApsC),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: Some(DiffractionCompensation::On),
            scene: scene_mode("AUTO"),
        },
    },
    // Z6III, 14-bit, 16:9 (raw.pixls.us 7809)
    SampleMetadata {
        file: "nikon-z6iii-14bit-16x9.nef",
        make: Some(Make::Nikon),
        model: Some("Z6III"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z6_3"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2024-06-29T15:39:01.13-04:00"),
        digitized_time: Some("2024-06-29T15:39:01.13-04:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 1000)),
        f_number: Some((900, 100)),
        focal_length: Some((860, 10)),
        focal_length_in_35mm_film: Some(86),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
            serial_number: true,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((2000, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((630, 100)),
            identifier: Some(LensIdentifier::NikonZ(18)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
        }),
        raw_size: Some((6064, 3416)),
        image_size: Some((6048, 3400)),
        focus: Some(SampleFocus {
            frame: (6048, 3400),
            center: (3023, 1700),
            size: Some((163, 174)),
            in_focus: Some(false),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 74,
            origin: MenuSettingOrigin::MenuBlock,
            settings: [
                (MenuItem::DiffractionCompensation, 1, Some("ON")),
                (MenuItem::FineTuneMatrixMetering, 0, None),
                (MenuItem::Fn1Button, 34, Some("White balance")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4830),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: None,
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::Wide),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: Some(DiffractionCompensation::On),
            scene: scene_mode("AUTO"),
        },
    },
    // Z6III, 14-bit, 1:1 (raw.pixls.us 7808)
    SampleMetadata {
        file: "nikon-z6iii-14bit-1x1.nef",
        make: Some(Make::Nikon),
        model: Some("Z6III"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z6_3"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2024-06-29T15:38:53.42-04:00"),
        digitized_time: Some("2024-06-29T15:38:53.42-04:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 1000)),
        f_number: Some((900, 100)),
        focal_length: Some((860, 10)),
        focal_length_in_35mm_film: Some(111),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
            serial_number: true,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((2000, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((630, 100)),
            identifier: Some(LensIdentifier::NikonZ(18)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
        }),
        raw_size: Some((4048, 4040)),
        image_size: Some((4032, 4032)),
        focus: Some(SampleFocus {
            frame: (4032, 4032),
            center: (2015, 2016),
            size: Some((163, 174)),
            in_focus: Some(false),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 74,
            origin: MenuSettingOrigin::MenuBlock,
            settings: [
                (MenuItem::DiffractionCompensation, 1, Some("ON")),
                (MenuItem::FineTuneMatrixMetering, 0, None),
                (MenuItem::Fn1Button, 34, Some("White balance")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4870),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: None,
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::Square),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: Some(DiffractionCompensation::On),
            scene: scene_mode("AUTO"),
        },
    },
    // Coolpix A, 14-bit lossy (raw.pixls.us 2238)
    SampleMetadata {
        file: "nikon-coolpix-a-14bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("COOLPIX A"),
        software: Some("Ver.1.12"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2015-12-23T11:41:13.50+01:00"),
        digitized_time: Some("2015-12-23T11:41:13.50+01:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 6400)),
        f_number: Some((40, 10)),
        focal_length: Some((185, 10)),
        focal_length_in_35mm_film: Some(28),
        exposure_bias: Some((0, 6)),
        lens: None,
        raw_size: Some((4992, 3280)),
        image_size: Some((4992, 3280)),
        focus: Some(SampleFocus {
            frame: (4928, 3264),
            center: (2464, 1632),
            size: Some((408, 336)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 1),
                green_magenta: (0, 1),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: Some((0, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::AdobeRgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 1, detection 1
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((false, None)),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0100",
                name: Some("STANDARD"),
                sharpening: steps(3, 1),
                contrast: steps(0, 1),
                saturation: steps(0, 1),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Normal),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Off),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: auto_distortion_control(AutoDistortionControl::Off),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Coolpix P7800, 12-bit, an NRW file (raw.pixls.us 1425)
    SampleMetadata {
        file: "nikon-coolpix-p7800-12bit.nrw",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON"),
        recorded_model: Some("COOLPIX P7800"),
        software: Some("COOLPIX P7800  V1.0"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2017-05-20T11:55:14"),
        digitized_time: Some("2017-05-20T11:55:14"),
        orientation: Orientation::NoTransforms,
        iso: Some(80),
        exposure_time: Some((10, 400)),
        f_number: Some((20, 10)),
        focal_length: Some((60, 10)),
        focal_length_in_35mm_film: Some(28),
        exposure_bias: Some((0, 10)),
        lens: None,
        raw_size: Some((4032, 3024)),
        image_size: Some((4032, 3024)),
        focus: None, // no AFInfo2: AFInfo holds a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 1),
                green_magenta: (0, 1),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Program),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: Some(FlashMode::Off),
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: None,
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: None,
            focus_area_mode: Some(FocusAreaMode::Single), // AFInfo 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: Some(false),
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Uncompressed),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0100",
                name: Some("STANDARD"),
                sharpening: steps(3, 1),
                contrast: steps(0, 1),
                saturation: steps(0, 1),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: HDR_OFF,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Low),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: auto_distortion_control(AutoDistortionControl::Off),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // E5700, 12-bit uncompressed (raw.pixls.us 4456)
    SampleMetadata {
        file: "nikon-e5700-12bit-uncompressed.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON"),
        recorded_model: Some("E5700"),
        software: Some("E5700v1.1"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2008-01-15T11:15:41"),
        digitized_time: Some("2008-01-15T11:15:41"),
        orientation: Orientation::NoTransforms,
        iso: None,
        exposure_time: Some((10, 4366)),
        f_number: Some((80, 10)),
        focal_length: Some((89, 10)),
        focal_length_in_35mm_film: None,
        exposure_bias: Some((0, 10)),
        lens: None,
        raw_size: Some((2576, 1924)),
        image_size: Some((2576, 1924)),
        focus: None, // no AFInfo2: AFInfo holds a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Program),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: Some(FlashMode::Off),
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: None,
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: None,
            focus_area_mode: Some(FocusAreaMode::Single), // AFInfo 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: Some(true),
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Uncompressed),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: None,
            saturation: None,
            sharpness: None,
            scene_capture_type: None,
            custom_rendered: None,
            gain_control: None,
            picture_style: None,
            dynamic_range_optimization: None,
            high_dynamic_range: None,
            high_iso_noise_reduction: None,
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Nikon 1 J1, 12-bit lossy (raw.pixls.us 2956)
    SampleMetadata {
        file: "nikon-1-j1-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON 1 J1"),
        software: Some("Ver.1.40"),
        serial_number: Some(SerialShape {
            len: 8,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(1, &[XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2010-01-01T00:11:05.00+02:00"),
        digitized_time: Some("2010-01-01T00:11:05.00+02:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 130)),
        f_number: Some((63, 10)),
        focal_length: Some((189, 10)),
        focal_length_in_35mm_film: Some(51),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("1 NIKKOR VR 10-30mm f/3.5-5.6"),
            serial_number: false,
            min_focal_length: Some((100, 10)),
            max_focal_length: Some((300, 10)),
            f_number_at_min_focal_length: Some((35, 10)),
            f_number_at_max_focal_length: Some((56, 10)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("1 NIKKOR VR 10-30mm f/3.5-5.6"),
        }),
        raw_size: Some((3904, 2606)),
        image_size: Some((3904, 2606)),
        focus: None, // version 0200: a point number only
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 1),
                green_magenta: (0, 1),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: Some((0, 6)),
            }),
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::AdobeRgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 128
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((false, None)),
            auto_iso: Some(false),
            exposure_fine_tune: None,
            release_mode: Some(ReleaseMode::Remote),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0100",
                name: Some("VIVID"),
                sharpening: steps(4, 1),
                contrast: steps(0, 1),
                saturation: steps(0, 1),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Off),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // D5600, 12-bit lossy, live view (raw.pixls.us 1415)
    SampleMetadata {
        file: "nikon-d5600-12bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D5600"),
        software: Some("Ver.1.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(3, &[XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2017-05-12T18:35:56.99-05:00"),
        digitized_time: Some("2017-05-12T18:35:56.99-05:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 2000)),
        f_number: Some((56, 10)),
        focal_length: Some((170, 10)),
        focal_length_in_35mm_film: Some(25),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((170, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((28, 10)),
            f_number_at_max_focal_length: Some((40, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0x8E, 0x48, 0x2B, 0x5C, 0x24, 0x30, 0x4B, 0x0E,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("VR 17-70mm f/2.8-4G"),
        }),
        raw_size: Some((6016, 4016)),
        image_size: Some((6016, 4016)),
        focus: Some(SampleFocus {
            frame: (6000, 4000),
            center: (3368, 2000),
            size: Some((984, 816)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: Some(FlashMode::Off),
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: Some((0, 6)),
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::ApsC),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Zone), // code 2, detection 1
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0200",
                name: Some("STANDARD"),
                sharpening: steps(12, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::Off),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Z5II, 14-bit, 1:1 (raw.pixls.us 7735)
    SampleMetadata {
        file: "nikon-z5ii-14bit-1x1.nef",
        make: Some(Make::Nikon),
        model: Some("Z5II"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z5_2"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2025-04-27T17:57:35.99+02:00"),
        digitized_time: Some("2025-04-27T17:57:35.99+02:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 4000)),
        f_number: Some((710, 100)),
        focal_length: Some((240, 10)),
        focal_length_in_35mm_film: Some(31),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 24-70mm f/4 S"),
            serial_number: true,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((400, 100)),
            identifier: Some(LensIdentifier::NikonZ(1)),
            firmware: Some((1, 1)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 24-70mm f/4 S"),
        }),
        raw_size: Some((4048, 4040)),
        image_size: Some((4032, 4032)),
        focus: None, // auto-area mode: a mask of points only, zero frame
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4820),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: None,
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Mechanical),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::Square),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // code 197, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: scene_mode("AUTO"),
        },
    },
    // Z5II, 14-bit, 16:9 (raw.pixls.us 7736)
    SampleMetadata {
        file: "nikon-z5ii-14bit-16x9.nef",
        make: Some(Make::Nikon),
        model: Some("Z5II"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z5_2"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2025-04-27T17:58:04.37+02:00"),
        digitized_time: Some("2025-04-27T17:58:04.37+02:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 4000)),
        f_number: Some((710, 100)),
        focal_length: Some((240, 10)),
        focal_length_in_35mm_film: Some(24),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 24-70mm f/4 S"),
            serial_number: true,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((400, 100)),
            identifier: Some(LensIdentifier::NikonZ(1)),
            firmware: Some((1, 1)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 24-70mm f/4 S"),
        }),
        raw_size: Some((6064, 3416)),
        image_size: Some((6048, 3400)),
        focus: None, // auto-area mode: a mask of points only, zero frame
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4720),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: None,
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Mechanical),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::Wide),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // code 197, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: scene_mode("AUTO"),
        },
    },
    // Z50II, 14-bit, 1:1 (raw.pixls.us 7767)
    SampleMetadata {
        file: "nikon-z50ii-14bit-1x1.nef",
        make: Some(Make::Nikon),
        model: Some("Z50II"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z50_2"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2024-12-08T16:53:48.99+07:00"),
        digitized_time: Some("2024-12-08T16:53:48.99+07:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 500)),
        f_number: Some((420, 100)),
        focal_length: Some((240, 10)),
        focal_length_in_35mm_film: Some(45),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z DX 16-50mm f/3.5-6.3 VR"),
            serial_number: true,
            min_focal_length: Some((160, 10)),
            max_focal_length: Some((500, 10)),
            f_number_at_min_focal_length: Some((350, 100)),
            f_number_at_max_focal_length: Some((630, 100)),
            identifier: Some(LensIdentifier::NikonZ(11)),
            firmware: Some((1, 1)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z DX 16-50mm f/3.5-6.3 VR"),
        }),
        raw_size: Some((3728, 3728)),
        image_size: Some((3712, 3712)),
        focus: Some(SampleFocus {
            frame: (3712, 3712),
            center: (1864, 1868),
            size: Some((278, 276)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: Some(1),
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(6590),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: Some(SampleFlash {
                fired: false,
                mode: Some(FlashMode::Off),
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::ApsCSquare),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Tracking), // code 207, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Z50II, 14-bit, 16:9 (raw.pixls.us 7770)
    SampleMetadata {
        file: "nikon-z50ii-14bit-16x9.nef",
        make: Some(Make::Nikon),
        model: Some("Z50II"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z50_2"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2024-12-08T16:54:06.82+07:00"),
        digitized_time: Some("2024-12-08T16:54:06.82+07:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 500)),
        f_number: Some((420, 100)),
        focal_length: Some((240, 10)),
        focal_length_in_35mm_film: Some(36),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z DX 16-50mm f/3.5-6.3 VR"),
            serial_number: true,
            min_focal_length: Some((160, 10)),
            max_focal_length: Some((500, 10)),
            f_number_at_min_focal_length: Some((350, 100)),
            f_number_at_max_focal_length: Some((630, 100)),
            identifier: Some(LensIdentifier::NikonZ(11)),
            firmware: Some((1, 1)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z DX 16-50mm f/3.5-6.3 VR"),
        }),
        raw_size: Some((5600, 3144)),
        image_size: Some((5568, 3128)),
        focus: Some(SampleFocus {
            frame: (5568, 3128),
            center: (2789, 1573),
            size: Some((280, 280)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: Some(1),
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(7000),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::CenterWeighted),
            flash: Some(SampleFlash {
                fired: false,
                mode: Some(FlashMode::Off),
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::ApsCWide),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Tracking), // code 207, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiency),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Z6III, 14-bit High Efficiency*, 1:1 (raw.pixls.us 7812)
    SampleMetadata {
        file: "nikon-z6iii-14bit-1x1-he-star.nef",
        make: Some(Make::Nikon),
        model: Some("Z6III"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z6_3"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2024-06-29T15:38:03.76-04:00"),
        digitized_time: Some("2024-06-29T15:38:03.76-04:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 1000)),
        f_number: Some((900, 100)),
        focal_length: Some((860, 10)),
        focal_length_in_35mm_film: Some(111),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
            serial_number: true,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((2000, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((630, 100)),
            identifier: Some(LensIdentifier::NikonZ(18)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
        }),
        raw_size: Some((4048, 4040)),
        image_size: Some((4032, 4032)),
        focus: Some(SampleFocus {
            frame: (4032, 4032),
            center: (2015, 2016),
            size: Some((163, 174)),
            in_focus: Some(false),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 74,
            origin: MenuSettingOrigin::MenuBlock,
            settings: [
                (MenuItem::DiffractionCompensation, 1, Some("ON")),
                (MenuItem::FineTuneMatrixMetering, 0, None),
                (MenuItem::Fn1Button, 34, Some("White balance")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4820),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: None,
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::Square),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiencyStar),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: Some(DiffractionCompensation::On),
            scene: scene_mode("AUTO"),
        },
    },
    // Z6III, 14-bit High Efficiency*, 16:9 (raw.pixls.us 7813)
    SampleMetadata {
        file: "nikon-z6iii-14bit-16x9-he-star.nef",
        make: Some(Make::Nikon),
        model: Some("Z6III"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z6_3"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(30, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2024-06-29T15:38:14.16-04:00"),
        digitized_time: Some("2024-06-29T15:38:14.16-04:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 1000)),
        f_number: Some((900, 100)),
        focal_length: Some((860, 10)),
        focal_length_in_35mm_film: Some(86),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
            serial_number: true,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((2000, 10)),
            f_number_at_min_focal_length: Some((400, 100)),
            f_number_at_max_focal_length: Some((630, 100)),
            identifier: Some(LensIdentifier::NikonZ(18)),
            firmware: Some((1, 0)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z 24-200mm f/4-6.3 VR"),
        }),
        raw_size: Some((6064, 3416)),
        image_size: Some((6048, 3400)),
        focus: Some(SampleFocus {
            frame: (6048, 3400),
            center: (3023, 1700),
            size: Some((163, 174)),
            in_focus: Some(false),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 74,
            origin: MenuSettingOrigin::MenuBlock,
            settings: [
                (MenuItem::DiffractionCompensation, 1, Some("ON")),
                (MenuItem::FineTuneMatrixMetering, 0, None),
                (MenuItem::Fn1Button, 34, Some("White balance")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(4740),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: None,
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::Wide),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::HighEfficiencyStar),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: Some(DiffractionCompensation::On),
            scene: scene_mode("AUTO"),
        },
    },
    // D5, 14-bit lossy, live view (raw.pixls.us 2218)
    SampleMetadata {
        file: "nikon-d5-14bit-lossy.nef",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D5"),
        software: Some("Ver.1.20"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Artist, Text::Copyright, Text::Comment],
        location: None,
        xmp: packet(3, &[XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2018-01-12T13:15:24.15+01:00"),
        digitized_time: Some("2018-01-12T13:15:24.15+01:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(400),
        exposure_time: Some((10, 1250)),
        f_number: Some((56, 10)),
        focal_length: Some((140, 10)),
        focal_length_in_35mm_film: Some(14),
        exposure_bias: Some((6, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((140, 10)),
            max_focal_length: Some((240, 10)),
            f_number_at_min_focal_length: Some((28, 10)),
            f_number_at_max_focal_length: Some((28, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0x92, 0x48, 0x24, 0x37, 0x24, 0x24, 0x94, 0x06,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("14-24mm f/2.8G"),
        }),
        raw_size: Some((5584, 3728)),
        image_size: Some((5568, 3712)),
        focus: Some(SampleFocus {
            frame: (5568, 3712),
            center: (3077, 2427),
            size: Some((588, 500)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(6020),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::AperturePriority),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::SlowRearCurtain),
                compensation: None,
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Zone), // code 2, detection 1
            af_fine_tune: Some((true, Some(0), None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((false, None)),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Exposure),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::Lossy),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0200",
                name: Some("STANDARD"),
                sharpening: steps(12, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Normal),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Z 30, 12-bit lossless, rotated (raw.pixls.us 5812)
    SampleMetadata {
        file: "nikon-z30-12bit-lossless.nef",
        make: Some(Make::Nikon),
        model: Some("Z 30"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 30"),
        software: Some("Ver.01.00"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(28, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2022-07-26T15:56:46.86+02:00"),
        digitized_time: Some("2022-07-26T15:56:46.86+02:00"),
        orientation: Orientation::Rotate270,
        iso: Some(1800),
        exposure_time: Some((10, 600)),
        f_number: Some((630, 100)),
        focal_length: Some((500, 10)),
        focal_length_in_35mm_film: Some(75),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: Some("NIKON"),
            recorded_model: Some("NIKKOR Z DX 16-50mm f/3.5-6.3 VR"),
            serial_number: true,
            min_focal_length: Some((160, 10)),
            max_focal_length: Some((500, 10)),
            f_number_at_min_focal_length: Some((350, 100)),
            f_number_at_max_focal_length: Some((630, 100)),
            identifier: Some(LensIdentifier::NikonZ(11)),
            firmware: Some((1, 1)),
            make: None,
            model: None,
            display_name: Some("NIKKOR Z DX 16-50mm f/3.5-6.3 VR"),
        }),
        raw_size: Some((5600, 3728)),
        image_size: Some((5568, 3712)),
        focus: Some(SampleFocus {
            frame: (5568, 3712),
            center: (3776, 1741),
            size: Some((552, 552)),
            in_focus: None,
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: Some(SampleAngles {
            roll: 5_800_039,
            pitch: Some(17_979_645),
            yaw: Some(22_421_182),
        }),
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 95,
            origin: MenuSettingOrigin::SettingsRecord,
            settings: [
                (MenuItem::AutoBracketingNumberOfShots, 19, Some("0F")),
                (MenuItem::FocusPointsUsed, 1, None),
                (MenuItem::LensFn2Button, 1, Some("AF-ON")),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(5240),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::ApsC),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::AdobeRgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // code 199, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(true),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossless),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::LowGainUp),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0300",
                name: Some("FLAT"),
                sharpening: steps(4, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Off),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Off),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // Z fc, 12-bit lossless, manual focus (raw.pixls.us 8559)
    SampleMetadata {
        file: "nikon-zfc-12bit-lossless.nef",
        make: Some(Make::Nikon),
        model: Some("Z fc"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z fc"),
        software: Some("Ver.01.70"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[Text::Artist],
        location: None,
        xmp: packet(19, &[CRD, XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2025-09-05T18:15:05.79+00:00"),
        digitized_time: Some("2025-09-05T18:15:05.79+00:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 10)),
        f_number: Some((900, 100)),
        focal_length: Some((460, 10)),
        focal_length_in_35mm_film: Some(69),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("18-70mm f/3.5-4.5G"),
            serial_number: false,
            min_focal_length: Some((180, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((350, 100)),
            f_number_at_max_focal_length: Some((450, 100)),
            identifier: Some(LensIdentifier::NikonF([
                0x7F, 0x40, 0x2D, 0x5C, 0x2C, 0x34, 0x84, 0x06,
            ])),
            firmware: None,
            make: None,
            model: None,
            display_name: Some("18-70mm f/3.5-4.5G"),
        }),
        raw_size: Some((5600, 3728)),
        image_size: Some((5568, 3712)),
        focus: None, // FocusMode MANUAL; AFInfo2 records a position, (2520, 1856) and 288 by 319, which the rule discards
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: Some(SampleMenuSettings {
            count: 97,
            origin: MenuSettingOrigin::SettingsRecord,
            settings: [
                (MenuItem::StorePointsByOrientation, 2, Some("Off")),
                (
                    MenuItem::FocusPeakingSensitivity,
                    3,
                    Some("1 (low sensitivity)"),
                ),
                (MenuItem::Fn1Button, 29, None),
            ],
        }),
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Daylight),
            color_temperature: None,
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Manual),
            metering_mode: Some(MeteringMode::MultiSegment),
            flash: Some(SampleFlash {
                fired: false,
                mode: None,
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::ApsC),
            aps_c_capture_setting: None,
            raw_image_size: Some(RawImageSize::Large),
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 193, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Manual),
            stabilization: Some((false, None)),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(12),
            raw_compression: Some(RawCompression::Lossless),
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0300",
                name: Some("AUTO"),
                sharpening: None,
                contrast: None,
                saturation: None,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Off),
            high_dynamic_range: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
];

#[test]
fn every_nikon_sample_gives_its_metadata() {
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Nef, Folder::Samples),
    );
}

#[test]
fn the_sample_list_and_the_tables_of_previews_metadata_and_entries_name_the_same_nikon_files() {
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
        ],
    );
}

/// The entries of every Nikon sample, each directory in the order the
/// reader finds it with its entries listed and left out, the MakerNote IFD
/// and its PreviewIFD after the standard directories. The counts were
/// checked on 9 November 2026 against a walker of my own, written from the
/// TIFF 6.0 and Exif standards and the format notes, which found the same
/// directories with the same number of entries in each, though it lists
/// some in another order.
const ENTRIES: &[SampleEntries] = &[
    SampleEntries {
        file: "nikon-z9-lossless.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 11, 0),
            ("MakerNote", 73, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z9-he-star.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 11, 0),
            ("MakerNote", 72, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z9-he.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 11, 0),
            ("MakerNote", 72, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d1h-12bit-uncompressed.nef",
        directories: &[
            ("IFD0", 26, 0),
            ("SubIFD0", 17, 0),
            ("Exif", 18, 0),
            ("GPS", 1, 0),
            ("MakerNote", 27, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-d1x-12bit-lossy.nef",
        directories: &[
            ("IFD0", 26, 0),
            ("SubIFD0", 17, 0),
            ("Exif", 18, 0),
            ("GPS", 1, 0),
            ("MakerNote", 28, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-d1x-12bit-uncompressed.nef",
        directories: &[
            ("IFD0", 26, 0),
            ("SubIFD0", 17, 0),
            ("Exif", 18, 0),
            ("GPS", 1, 0),
            ("MakerNote", 27, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-d100-12bit-uncompressed.nef",
        directories: &[
            ("IFD0", 24, 0),
            ("SubIFD0", 17, 0),
            ("Exif", 32, 0),
            ("MakerNote", 32, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-d70-12bit-lossy.nef",
        directories: &[
            ("IFD0", 24, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 18, 0),
            ("Exif", 31, 0),
            ("MakerNote", 43, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-d200-12bit-lossy.nef",
        directories: &[
            ("IFD0", 25, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("Exif", 32, 0),
            ("GPS", 1, 0),
            ("MakerNote", 54, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d300-12bit-lossy.nef",
        directories: &[
            ("IFD0", 27, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("Exif", 32, 0),
            ("GPS", 1, 0),
            ("MakerNote", 52, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d700-12bit-lossy.nef",
        directories: &[
            ("IFD0", 27, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("Exif", 31, 0),
            ("GPS", 1, 0),
            ("MakerNote", 54, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d7000-12bit-lossy.nef",
        directories: &[
            ("IFD0", 27, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("Exif", 33, 0),
            ("GPS", 1, 0),
            ("MakerNote", 57, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d750-12bit-lossy.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("SubIFD2", 8, 0),
            ("Exif", 33, 0),
            ("GPS", 1, 0),
            ("MakerNote", 65, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d810-12bit-small.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("SubIFD2", 8, 0),
            ("Exif", 33, 0),
            ("GPS", 1, 0),
            ("MakerNote", 64, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d850-12bit-lossless-small.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("SubIFD2", 8, 0),
            ("Exif", 36, 0),
            ("GPS", 1, 0),
            ("MakerNote", 76, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d780-12bit-lossy.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("Exif", 40, 0),
            ("GPS", 1, 0),
            ("MakerNote", 75, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z6-12bit-small.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 17, 0),
            ("Exif", 40, 0),
            ("GPS", 1, 0),
            ("MakerNote", 76, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-zf-14bit.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 79, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z6iii-14bit-3x2.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 81, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z6iii-14bit-16x9.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 81, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z6iii-14bit-1x1.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 81, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-coolpix-a-14bit-lossy.nef",
        directories: &[
            ("IFD0", 25, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("Exif", 33, 0),
            ("GPS", 1, 0),
            ("MakerNote", 54, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (1, 0),
    },
    SampleEntries {
        file: "nikon-coolpix-p7800-12bit.nrw",
        directories: &[
            ("IFD0", 21, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("Exif", 30, 0),
            ("GPS", 13, 0),
            ("MakerNote", 56, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-e5700-12bit-uncompressed.nef",
        directories: &[
            ("IFD0", 26, 0),
            ("SubIFD0", 18, 0),
            ("SubIFD1", 18, 0),
            ("Exif", 13, 0),
            ("MakerNote", 22, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-1-j1-12bit-lossy.nef",
        directories: &[
            ("IFD0", 25, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("Exif", 33, 0),
            ("MakerNote", 47, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (2, 0),
    },
    SampleEntries {
        file: "nikon-d5600-12bit-lossy.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("SubIFD2", 8, 0),
            ("Exif", 34, 0),
            ("GPS", 1, 0),
            ("MakerNote", 66, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z5ii-14bit-1x1.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 82, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z5ii-14bit-16x9.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 82, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z50ii-14bit-1x1.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 83, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z50ii-14bit-16x9.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 83, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z6iii-14bit-1x1-he-star.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 81, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z6iii-14bit-16x9-he-star.nef",
        directories: &[
            ("IFD0", 22, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("SubIFD3", 14, 0),
            ("SubIFD4", 14, 0),
            ("SubIFD5", 14, 0),
            ("Exif", 41, 0),
            ("GPS", 1, 0),
            ("MakerNote", 81, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d5-14bit-lossy.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 17, 0),
            ("SubIFD2", 8, 0),
            ("Exif", 36, 0),
            ("GPS", 1, 0),
            ("MakerNote", 69, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-z30-12bit-lossless.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("Exif", 40, 0),
            ("GPS", 1, 0),
            ("MakerNote", 75, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-zfc-12bit-lossless.nef",
        directories: &[
            ("IFD0", 28, 0),
            ("SubIFD0", 8, 0),
            ("SubIFD1", 19, 0),
            ("SubIFD2", 8, 0),
            ("Exif", 40, 0),
            ("GPS", 1, 0),
            ("MakerNote", 75, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (3, 0),
    },
];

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
    let packet = raw_files::Xmp::from_bytes(value.bytes().unwrap()).unwrap();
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
