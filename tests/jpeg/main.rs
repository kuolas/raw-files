// SPDX-License-Identifier: GPL-3.0-or-later

//! The JPEG reader from outside the crate, on JPEG files built in code:
//! what they open as, which previews they list (the file itself, the
//! thumbnail of the Exif segment and the images of the MPF list), what
//! reading one returns, and the metadata it gives: every value the Exif
//! segment records, read as in a raw file, and the image size of the
//! picture, whatever size the tags give. Then the files it refuses, and the
//! damage that costs a file some of its previews or of its metadata but
//! never the file itself. Last, the Nikon MakerNote of a Nikon camera's
//! JPEG, read by IFD0's Make: the values it adds where the Exif segment has
//! none, its preview, and its focus point, placed on the JPEG's pixels on a
//! crop mode and kept only when its frame has the picture's shape; the
//! MakerNote of the headerless layout of the D1 family, with its offsets
//! counted from the Exif segment's TIFF header, its preview and its values;
//! and the damage and the limits that cost the MakerNote but not the file.
//! Then the Sony MakerNote of a Sony camera's JPEG, read by IFD0's Make
//! too, with its offsets counted from the Exif segment's TIFF header: the
//! camera settings it records, its focus point, as recorded and kept only
//! when its frame has the picture's shape, none where it records none, and
//! the damage and the limits that cost the point but not the file. Then
//! four real JPEGs of my own Z 9, in FX, in DX and 16:9 crop modes and in
//! pinpoint AF, committed with their images replaced by stubs and their
//! personal fields zeroed (see [`support::fixtures`]), read whole from a
//! path and from bytes: their previews, every value of their metadata, the
//! camera settings among them, and their focus points, as recorded in FX,
//! scaled onto the DX picture and moved into the 16:9 window; and the JPEG
//! of frame 4 of the session on which my own D600's autofocus points were
//! measured, committed stripped the same way: its previews, every value of
//! its metadata, and the point it names by number, placed from the D600's
//! table where its NEF places it; and a Medium and a Small JPEG of my D600,
//! whose point is placed in the window of the frame the Medium JPEG shows,
//! and in the whole frame on the Small one. Then eight camera JPEGs of
//! Wikimedia Commons, too large to commit, when they have been downloaded
//! (see [`support::samples::path`]): the previews each gives, and its
//! metadata, every value of it, the focus point and the camera settings
//! among them.

#[path = "../support/mod.rs"]
mod support;

use std::io::Cursor;
use std::ops::Range;

use raw_files::{
    ActiveDLighting, AutoDistortionControl, Bracketing, Camera, CameraFile, CameraSettings,
    ColorSpace, Contrast, DRangeOptimizer, DateTime, Directory, ErrorKind, Exposure,
    ExposureProgram, FlashMode, FlashSync, Focus, FocusAreaMode, FocusMode, FocusOrigin,
    FocusPoint, FocusPoints, Format, GainControl, HighIsoNoiseReduction, ImageArea,
    JpegCompression, JpegQuality, Lens, LensCompensation, LensIdentifier, Limits, Make, Metadata,
    MeteringMode, Options, Orientation, Point, Preview, PreviewFormat, Rational, ReleaseMode,
    Saturation, SceneCaptureType, SceneSelection, Sharpness, Shutter, SignedRational, Size,
    Stabilization, StabilizationMode, Value, VignetteControl, WhiteBalance, WhiteBalanceFineTune,
    WhiteBalanceMode,
};
use support::arw::{
    ARW4_FOCUS_CENTER, ARW4_FOCUS_FRAME, ARW4_FOCUS_SIZE, ARW4_FULL_SIZE_JPEG,
    COLOR_TEMPERATURE as SONY_COLOR_TEMPERATURE,
    ELECTRONIC_FRONT_CURTAIN as SONY_ELECTRONIC_FRONT_CURTAIN, FINE_TUNE as SONY_FINE_TUNE,
    FOCUS_LOCATION as SONY_FOCUS_LOCATION, WHITE_BALANCE as SONY_WHITE_BALANCE,
};
use support::jpeg_builder::{
    Built, JpegBuilder, LONG, MP_ENTRY, MP_ENTRY_AT, MP_ENTRY_LEN, MP_INDEX_AT, MPF_ID,
    MPF_VERSION, NUMBER_OF_IMAGES, UNDEFINED,
};
use support::jpeg_files::{
    A100_MAIN, A100_MODEL, ILCE7M3_FOCUS_LOCATION, ILCE7M3_MAIN, ILCE7M3_MODEL, ILCE7M4_MODEL,
    ILCE6000_MAIN, ILCE6000_MODEL, RX100M4_MAIN, RX100M4_MODEL, SONY_LOST, SONY_MAKE,
    SONY_MPF_IMAGE, SONY_PADDING, SonyJpeg, a100_jpeg, ilce7m3_jpeg, ilce7m3_jpeg_with,
    ilce7m4_jpeg, ilce6000_jpeg, rx100m4_jpeg,
};
use support::jpeg_files::{
    APERTURE, BODY_SERIAL_NUMBER, CAMERA_MAKE, CAMERA_MODEL, CAMERA_SERIAL_NUMBER, CAMERA_SOFTWARE,
    DATE_TIME_DIGITIZED, DATE_TIME_ORIGINAL, EXIF_IFD_TAGS, EXPOSURE_BIAS, EXPOSURE_BIAS_VALUE,
    EXPOSURE_SECONDS, EXPOSURE_TIME, F_NUMBER, FOCAL_LENGTH, FOCAL_LENGTH_IN_35MM_FILM,
    FOCAL_MILLIMETERS, FOCAL_MILLIMETERS_IN_35MM_FILM, ISO, LENS, LENS_MAKE, LENS_MODEL,
    LENS_RANGE, LENS_SERIAL_NUMBER, LENS_SPECIFICATION, MAIN, MAKE, MODEL, MPF_IMAGES,
    PHOTOGRAPHIC_SENSITIVITY, ROTATE_90, SOFTWARE, SUB_SEC_TIME_DIGITIZED, SUB_SEC_TIME_ORIGINAL,
    THUMBNAIL, camera_exif, camera_file, camera_jpeg, camera_jpeg_with_metadata, exif, exif_jpeg,
    exif_with, padded_jpeg, plain_jpeg,
};
use support::jpeg_files::{
    D1H_LOST, D1H_MAIN, D1H_MODEL, D70_ISO, D70_LOST, D70_MAIN, D70_MODEL, D70_PREVIEW, D5300_ISO,
    D5300_LENS, D5300_LOST, D5300_MAIN, D5300_MODEL, D5300_SERIAL_NUMBER, D5300_TIME_ZONE,
    NikonJpeg, Z9Mode, d1h_jpeg, d70_jpeg, d5300_jpeg, nikon_jpeg, z9_jpeg,
};
use support::jpeg_stub::{jpeg_stub, segment};
use support::nef::{
    AF_INFO2, CROP_HI_SPEED, D1H_ISO, D1H_LENS, D1H_PREVIEW_JPEG, D300_LENS, FOCUS_MODE,
    ISO as MAKER_NOTE_ISO, LENS as MAKER_NOTE_LENS, PREVIEW_IFD, PREVIEW_IFD_SHAPES, PREVIEW_JPEG,
    SERIAL_NUMBER, WORLD_TIME, nikon_makernote_with, z9_af_info2,
};
use support::samples::{
    AUTO, AUTO_HDR_OFF, Folder, HDR_OFF, Jpeg, Sample, SampleEntries, SampleFineTune, SampleFlash,
    SampleFocus, SampleLens, SampleMetadata, SamplePictureStyle, SamplePlacedLayout,
    SampleSettings, SerialShape, Text, UNRATED, XMP, active_d_lighting, auto_distortion_control,
    check, check_entries, check_every, check_fixture_tables, check_metadata, check_placed_layout,
    check_placeholder_description, check_tables, d_range_optimizer, distortion_compensation,
    packet, scene_mode, scene_selection, shading_compensation, steps, vignette_control,
};
use support::tiff_builder::{EXIF_IFD, IfdId, ORDERS, Order, TiffBuilder};
use support::{fraction, size_of};

/// The width of the image an IFD describes (ImageWidth).
const IMAGE_WIDTH: u16 = 0x0100;

/// The height of the image an IFD describes (ImageLength).
const IMAGE_LENGTH: u16 = 0x0101;

/// What the samples of the image an IFD describes mean
/// (PhotometricInterpretation).
const PHOTOMETRIC_INTERPRETATION: u16 = 0x0106;

/// The PhotometricInterpretation of raw data: a color filter array.
const CFA: u16 = 32803;

/// The sizes of the samples of a pixel, in bits (BitsPerSample).
const BITS_PER_SAMPLE: u16 = 0x0102;

/// How the image an IFD describes is compressed (Compression).
const COMPRESSION: u16 = 0x0103;

/// Where each strip of the image an IFD describes starts (StripOffsets).
const STRIP_OFFSETS: u16 = 0x0111;

/// How the picture is turned (Orientation).
const ORIENTATION: u16 = 0x0112;

/// How many samples a pixel has (SamplesPerPixel).
const SAMPLES_PER_PIXEL: u16 = 0x0115;

/// How many bytes each strip of the image an IFD describes holds
/// (StripByteCounts).
const STRIP_BYTE_COUNTS: u16 = 0x0117;

/// Where the visible image starts in raw data, column then row
/// (DefaultCropOrigin).
const DEFAULT_CROP_ORIGIN: u16 = 0xC61F;

/// The size of the visible image in raw data (DefaultCropSize).
const DEFAULT_CROP_SIZE: u16 = 0xC620;

/// The width of the picture, as the Exif IFD records it
/// (PixelXDimension).
const PIXEL_X_DIMENSION: u16 = 0xA002;

/// The height of the picture, as the Exif IFD records it
/// (PixelYDimension).
const PIXEL_Y_DIMENSION: u16 = 0xA003;

/// `n` as a `u64`.
fn to_u64(n: usize) -> u64 {
    u64::try_from(n).unwrap()
}

/// A preview as the tests compare it: where its bytes are, its size, its
/// format and its orientation.
type Seen = (Range<u64>, Size, PreviewFormat, Orientation);

/// `preview` as the tests compare it.
fn seen(preview: &Preview) -> Seen {
    (
        preview.byte_range(),
        preview.size(),
        preview.format(),
        preview.orientation(),
    )
}

/// The previews a test expects: each JPEG's range and size, smallest first,
/// all with `orientation`.
fn expected(jpegs: &[(Range<u64>, (u16, u16))], orientation: Orientation) -> Vec<Seen> {
    jpegs
        .iter()
        .map(|(range, size)| {
            (
                range.clone(),
                size_of(*size),
                PreviewFormat::Jpeg,
                orientation,
            )
        })
        .collect()
}

/// The whole of the file `built`, as its own preview gives it.
fn whole(built: &Built) -> Range<u64> {
    0..to_u64(built.bytes.len())
}

/// Opens `bytes` from bytes and from a reader, and checks that each opens
/// as a JPEG with the previews `previews`, smallest first, and the metadata
/// `metadata`; `label` names the file in a failure.
fn assert_opens(bytes: &[u8], previews: &[Seen], metadata: &Metadata, label: &str) {
    assert_opens_with(&Options::new(), bytes, previews, metadata, label);
}

/// [`assert_opens`], with the options `options`.
fn assert_opens_with(
    options: &Options,
    bytes: &[u8],
    previews: &[Seen],
    metadata: &Metadata,
    label: &str,
) {
    let from_bytes = options.from_bytes(bytes).unwrap();
    let from_reader = options.from_reader(Cursor::new(bytes.to_vec())).unwrap();
    for (how, format, found, read) in [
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
        assert_eq!(format, Format::Jpeg, "{label}, from {how}");
        let found: Vec<Seen> = found.iter().map(seen).collect();
        assert_eq!(found, previews, "{label}, from {how}");
        assert_eq!(read, metadata, "{label}, from {how}");
    }
}

/// The metadata of a JPEG whose main image is of size [`MAIN`], shown
/// upright by `orientation`: that and the image size, and nothing else.
fn main_metadata(orientation: Orientation) -> Metadata {
    Metadata::default()
        .with_orientation(orientation)
        .with_image_size(size_of(MAIN))
}

/// Where the thumbnail of the Exif segment of `built` lies in the file:
/// `in_tiff`, where it lies in the segment's TIFF structure, from that
/// structure's header.
fn in_file(built: &Built, in_tiff: &Range<u64>) -> Range<u64> {
    let base = built.exif_tiff(0).start;
    base + in_tiff.start..base + in_tiff.end
}

/// The capture time that `CAPTURE_TIME`, in [`camera_exif`]'s TIFF
/// structure, records: 15 June 2024 at 09:30:12,
/// a quarter of a second, two digits, and two hours ahead of UTC.
fn capture_time() -> DateTime {
    DateTime::new(2024, 6, 15, 9, 30, 12)
        .and_then(|time| time.with_subseconds(250_000_000, 2))
        .and_then(|time| time.with_offset_minutes(120))
        .unwrap()
}

/// The metadata of a JPEG whose main image is of size [`MAIN`] and whose
/// Exif segment holds [`camera_exif`]'s values, but the values of the
/// tags in `lost`: the image size, no raw size and no focus point, and
/// every value the segment records but those. The capture time goes with
/// its DateTimeOriginal, which no test loses apart from its fraction and
/// its offset.
fn camera_metadata_without(lost: &[u16]) -> Metadata {
    let kept = |tag: u16| !lost.contains(&tag);
    let mut camera = Camera::default();
    if kept(MAKE) {
        camera = camera.with_recorded_make(CAMERA_MAKE);
    }
    if kept(MODEL) {
        camera = camera.with_recorded_model(CAMERA_MODEL);
    }
    if kept(BODY_SERIAL_NUMBER) {
        camera = camera.with_serial_number(CAMERA_SERIAL_NUMBER);
    }
    let mut metadata = main_metadata(Orientation::Rotate90).with_camera(camera);
    if kept(SOFTWARE) {
        metadata = metadata.with_software(CAMERA_SOFTWARE);
    }
    if kept(DATE_TIME_ORIGINAL) {
        metadata = metadata.with_capture_time(capture_time());
    }
    let mut exposure = Exposure::default();
    if kept(EXPOSURE_TIME) {
        exposure = exposure.with_exposure_time(fraction(EXPOSURE_SECONDS.0, EXPOSURE_SECONDS.1));
    }
    if kept(F_NUMBER) {
        exposure = exposure.with_f_number(fraction(APERTURE.0, APERTURE.1));
    }
    if kept(PHOTOGRAPHIC_SENSITIVITY) {
        exposure = exposure.with_iso(u32::from(ISO));
    }
    if kept(EXPOSURE_BIAS_VALUE) {
        let (numerator, denominator) = EXPOSURE_BIAS;
        exposure =
            exposure.with_exposure_bias(SignedRational::new(numerator, denominator).unwrap());
    }
    if kept(FOCAL_LENGTH) {
        exposure = exposure.with_focal_length(fraction(FOCAL_MILLIMETERS.0, FOCAL_MILLIMETERS.1));
    }
    if kept(FOCAL_LENGTH_IN_35MM_FILM) {
        exposure =
            exposure.with_focal_length_in_35mm_film(u32::from(FOCAL_MILLIMETERS_IN_35MM_FILM));
    }
    let [lens_recorded_make, lens_recorded_model, lens_serial_number] = LENS;
    let mut lens = Lens::default();
    if kept(LENS_MAKE) {
        lens = lens.with_recorded_make(lens_recorded_make);
    }
    if kept(LENS_MODEL) {
        lens = lens.with_recorded_model(lens_recorded_model);
    }
    if kept(LENS_SERIAL_NUMBER) {
        lens = lens.with_serial_number(lens_serial_number);
    }
    if kept(LENS_SPECIFICATION) {
        let [shortest, longest, at_shortest, at_longest] =
            LENS_RANGE.map(|(numerator, denominator)| fraction(numerator, denominator));
        lens = lens
            .with_min_focal_length(shortest)
            .with_max_focal_length(longest)
            .with_f_number_at_min_focal_length(at_shortest)
            .with_f_number_at_max_focal_length(at_longest);
    }
    metadata.with_exposure(exposure).with_lens(lens)
}

/// The little-endian 16-bit number at `at` in `bytes`.
fn le_u16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// The little-endian 32-bit number at `at` in `bytes`.
fn le_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// Where the IFD at offset `ifd` of the little-endian TIFF structure
/// `tiff` lies: its count of entries, its entries and its next-IFD
/// pointer. The values stored after it are not part of it.
fn ifd_range(tiff: &[u8], ifd: usize) -> Range<usize> {
    ifd..ifd + 2 + 12 * usize::from(le_u16(tiff, ifd)) + 4
}

/// Where the value field, the last four bytes, of the entry of tag `tag`
/// lies in the IFD at offset `ifd` of the little-endian TIFF structure
/// `tiff`.
fn field_of(tiff: &[u8], ifd: usize, tag: u16) -> Range<usize> {
    let entry = (0..usize::from(le_u16(tiff, ifd)))
        .map(|n| ifd + 2 + 12 * n)
        .find(|&entry| le_u16(tiff, entry) == tag)
        .expect("the tag is in the IFD");
    entry + 8..entry + 12
}

/// Where the ASCII value of the entry of tag `tag` lies in the IFD at
/// offset `ifd` of the little-endian TIFF structure `tiff`, a value longer
/// than its field, at the offset the field holds over the count the entry
/// gives.
fn ascii_of(tiff: &[u8], ifd: usize, tag: u16) -> Range<usize> {
    let field = field_of(tiff, ifd, tag);
    let count = usize::try_from(le_u32(tiff, field.start - 4)).unwrap();
    assert!(count > 4, "the value lies outside its entry");
    let at = usize::try_from(le_u32(tiff, field.start)).unwrap();
    at..at + count
}

/// The offsets of IFD0 and of the Exif IFD in the little-endian TIFF
/// structure `tiff`: as its header and IFD0's Exif IFD entry give them.
fn ifd0_and_exif(tiff: &[u8]) -> (usize, usize) {
    let ifd0 = usize::try_from(le_u32(tiff, 4)).unwrap();
    let exif = usize::try_from(le_u32(tiff, field_of(tiff, ifd0, EXIF_IFD).start)).unwrap();
    (ifd0, exif)
}

/// A file laid out as [`camera_file`]'s, whose Exif segment holds `tiff`,
/// a little-endian TIFF structure, but for the offset in its four bytes at
/// `pointer`, which points at a copy of `tiff[moved]` laid after the main
/// image's EOI: inside the file, outside the segment. The copy is the
/// bytes as they are, so any offset it holds still points inside the
/// segment, and reading it would give what reading the original gives.
/// The file is built once to learn where the copy lands, then with the
/// pointer: the segment's length does not depend on it.
fn moved_outside(tiff: &[u8], moved: Range<usize>, pointer: Range<usize>) -> Built {
    let copy = &tiff[moved];
    let first = camera_file(Order::Little, false, tiff, copy);
    let at = u32::try_from(first.after_eoi(0) - first.exif_tiff(0).start).unwrap();
    let mut changed = tiff.to_vec();
    changed[pointer].copy_from_slice(&at.to_le_bytes());
    let built = camera_file(Order::Little, false, &changed, copy);
    assert_eq!(built.after_eoi(0), first.after_eoi(0));
    assert!(built.after_eoi(0) >= built.exif_tiff(0).end);
    built
}

/// The four previews of [`camera_jpeg`], smallest first: the thumbnail,
/// the two MPF images and the file.
fn camera_jpeg_previews(built: &Built, thumbnail: &Range<u64>) -> Vec<Seen> {
    expected(
        &[
            (in_file(built, thumbnail), THUMBNAIL),
            (built.mpf_image(0), MPF_IMAGES[0]),
            (built.mpf_image(1), MPF_IMAGES[1]),
            (whole(built), MAIN),
        ],
        Orientation::Rotate90,
    )
}

#[test]
fn a_jpeg_without_exif_opens_with_the_file_as_its_one_preview() {
    let built = plain_jpeg();
    let previews = expected(&[(whole(&built), MAIN)], Orientation::NoTransforms);
    // The image size and nothing else: no raw size, no camera, no capture
    // time, exposure, lens or focus point.
    let metadata = main_metadata(Orientation::NoTransforms);
    assert_opens(&built.bytes, &previews, &metadata, "no Exif");

    let file = CameraFile::from_bytes(&built.bytes).unwrap();
    let read = file.metadata();
    assert_eq!(read.image_size(), Some(size_of(MAIN)));
    assert_eq!(read.raw_size(), None);
    assert_eq!(read.orientation(), Orientation::NoTransforms);
    assert_eq!(read.camera().recorded_make(), None);
    assert_eq!(read.camera().recorded_model(), None);
    assert_eq!(read.capture_time(), None);
    assert_eq!(read.exposure().exposure_time(), None);
    assert_eq!(read.lens(), &Lens::default());
    assert_eq!(read.focus(), None);
}

#[test]
fn the_thumbnail_in_ifd1_is_a_preview_and_ifd0s_orientation_turns_every_one() {
    let (built, thumbnail) = exif_jpeg(Order::Little);
    let previews = expected(
        &[
            (in_file(&built, &thumbnail), THUMBNAIL),
            (whole(&built), MAIN),
        ],
        Orientation::Rotate90,
    );
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::Rotate90),
        "Exif",
    );
}

#[test]
fn a_camera_jpeg_lists_the_file_the_thumbnail_and_the_mpf_images() {
    let (built, thumbnail) = camera_jpeg(Order::Little, false);
    let previews = camera_jpeg_previews(&built, &thumbnail);
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::Rotate90),
        "camera JPEG",
    );

    let file = CameraFile::from_bytes(&built.bytes).unwrap();
    for preview in file.previews() {
        let bytes = file.read_preview(preview).unwrap();
        let range = preview.byte_range();
        let (start, end) = (
            usize::try_from(range.start).unwrap(),
            usize::try_from(range.end).unwrap(),
        );
        assert_eq!(bytes[..2], [0xFF, 0xD8], "{range:?}");
        assert_eq!(bytes, built.bytes[start..end], "{range:?}");
    }
    let at_least = file.preview_at_least(size_of((1000, 700))).unwrap();
    assert_eq!(at_least.byte_range(), built.mpf_image(1));
    assert_eq!(at_least.size(), size_of(MPF_IMAGES[1]));
}

#[test]
fn a_jfif_segment_before_the_exif_segment_changes_nothing() {
    let (built, thumbnail) = camera_jpeg(Order::Little, true);
    let previews = camera_jpeg_previews(&built, &thumbnail);
    // The JFIF segment moved everything after it.
    let (without, _) = camera_jpeg(Order::Little, false);
    assert!(built.exif_tiff(0).start > without.exif_tiff(0).start);
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::Rotate90),
        "JFIF first",
    );
}

/// `fraction` as the numerator and the denominator it stores.
fn stored(fraction: Option<Rational>) -> Option<(u32, u32)> {
    fraction.map(|fraction| (fraction.numerator, fraction.denominator))
}

#[test]
fn a_camera_jpeg_gives_every_value_its_exif_segment_records() {
    let (built, thumbnail) = camera_jpeg_with_metadata(Order::Little);
    let previews = camera_jpeg_previews(&built, &thumbnail);
    assert_opens(
        &built.bytes,
        &previews,
        &camera_metadata_without(&[]),
        "camera JPEG with metadata",
    );

    // Each value, as the tags give it; the sizes, as the frame header
    // gives them; and no focus point, which no standard tag records.
    let file = CameraFile::from_bytes(&built.bytes).unwrap();
    let read = file.metadata();
    assert_eq!(read.camera().recorded_make(), Some(CAMERA_MAKE));
    assert_eq!(read.camera().recorded_model(), Some(CAMERA_MODEL));
    assert_eq!(read.camera().serial_number(), Some(CAMERA_SERIAL_NUMBER));
    assert_eq!(read.capture_time(), Some(capture_time()));
    assert_eq!(
        read.capture_time().map(|time| time.to_string()).as_deref(),
        Some("2024-06-15T09:30:12.25+02:00")
    );
    assert_eq!(read.orientation(), Orientation::Rotate90);
    let exposure = read.exposure();
    assert_eq!(stored(exposure.exposure_time()), Some(EXPOSURE_SECONDS));
    assert_eq!(stored(exposure.f_number()), Some(APERTURE));
    assert_eq!(exposure.iso(), Some(u32::from(ISO)));
    assert_eq!(
        exposure
            .exposure_bias()
            .map(|bias| (bias.numerator, bias.denominator)),
        Some(EXPOSURE_BIAS)
    );
    assert_eq!(stored(exposure.focal_length()), Some(FOCAL_MILLIMETERS));
    let lens = read.lens();
    assert_eq!(
        [
            lens.recorded_make(),
            lens.recorded_model(),
            lens.serial_number()
        ],
        LENS.map(Some)
    );
    assert_eq!(
        [
            lens.min_focal_length(),
            lens.max_focal_length(),
            lens.f_number_at_min_focal_length(),
            lens.f_number_at_max_focal_length(),
        ]
        .map(stored),
        LENS_RANGE.map(Some)
    );
    assert_eq!(read.raw_size(), None);
    assert_eq!(read.image_size(), Some(size_of(MAIN)));
    assert_eq!(read.focus(), None);
    // The file writes no settings tag, so the settings are the empty
    // record.
    assert_eq!(read.camera_settings(), &CameraSettings::default());
}

#[test]
fn a_jpeg_stored_later_gives_its_digitized_time_beside_the_capture_time() {
    // As the JPEGs my D7200 made days later from raw files it held: the
    // digitized time is later, with sub-seconds of its own, and neither
    // time has an offset. The capture time stays DateTimeOriginal.
    let (tiff, _) = exif_with(Order::Big, ROTATE_90, None, |builder, ifd0| {
        let exif = builder.ifd();
        builder
            .exif(ifd0, exif)
            .ascii(exif, DATE_TIME_ORIGINAL, "2020:07:28 16:57:07")
            .ascii(exif, SUB_SEC_TIME_ORIGINAL, "70")
            .ascii(exif, DATE_TIME_DIGITIZED, "2020:08:07 16:27:04")
            .ascii(exif, SUB_SEC_TIME_DIGITIZED, "87");
    });
    let mut builder = JpegBuilder::new();
    builder.exif(&tiff).frame(MAIN.0, MAIN.1, 0xC0);
    let bytes = builder.build().bytes;
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let shown = |time: Option<DateTime>| time.map(|time| time.to_string());
    assert_eq!(
        shown(file.metadata().capture_time()).as_deref(),
        Some("2020-07-28T16:57:07.70")
    );
    assert_eq!(
        shown(file.metadata().digitized_time()).as_deref(),
        Some("2020-08-07T16:27:04.87")
    );
}

#[test]
fn the_image_size_is_the_pictures_whatever_the_tags_say() {
    // Every size the tags give is another than the picture's: IFD0
    // describes raw data, as a raw file's IFD does, with a size and a
    // default crop inside it, which in a raw file would give the raw size
    // and the image size; and the Exif pixel dimensions, which an editor
    // may leave unchanged, give a third.
    const RAW: [u32; 2] = [6064, 4040];
    const CROP_ORIGIN: [u32; 2] = [8, 4];
    const CROP: [u32; 2] = [6048, 4032];
    const PIXELS: [u32; 2] = [4000, 3000];
    let (tiff, thumbnail) = camera_exif(Order::Little, |tiff, ifd0, exif| {
        tiff.short(ifd0, PHOTOMETRIC_INTERPRETATION, &[CFA])
            .long(ifd0, IMAGE_WIDTH, &[RAW[0]])
            .long(ifd0, IMAGE_LENGTH, &[RAW[1]])
            .long(ifd0, DEFAULT_CROP_ORIGIN, &CROP_ORIGIN)
            .long(ifd0, DEFAULT_CROP_SIZE, &CROP)
            .long(exif, PIXEL_X_DIMENSION, &[PIXELS[0]])
            .long(exif, PIXEL_Y_DIMENSION, &[PIXELS[1]]);
    });
    let built = camera_file(Order::Little, false, &tiff, &[]);
    let previews = camera_jpeg_previews(&built, &thumbnail);
    assert_opens(
        &built.bytes,
        &previews,
        &camera_metadata_without(&[]),
        "sizes in the tags",
    );

    let file = CameraFile::from_bytes(&built.bytes).unwrap();
    assert_eq!(file.metadata().image_size(), Some(size_of(MAIN)));
    assert_eq!(file.metadata().raw_size(), None);
}

#[test]
fn the_files_own_preview_runs_through_the_padding_after_its_end() {
    // As some Sony bodies write it: zeros after the last image's EOI.
    let built = padded_jpeg();
    assert!(built.image_end() < to_u64(built.bytes.len()));
    let previews = expected(&[(whole(&built), MAIN)], Orientation::NoTransforms);
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::NoTransforms),
        "padded",
    );

    let file = CameraFile::from_bytes(&built.bytes).unwrap();
    let preview = file.largest_preview().unwrap();
    assert_eq!(file.read_preview(&preview).unwrap(), built.bytes);
}

#[test]
fn a_thumbnail_outside_the_exif_segment_is_not_a_preview() {
    // IFD1 points at a whole JPEG that lies after the main image's EOI:
    // inside the file, outside the Exif segment. The TIFF structure's
    // length does not depend on the offset, so the file is built once to
    // learn where things land, then again with the offset that points
    // there.
    let build = |thumbnail_at: u32| {
        let (tiff, _) = exif(Order::Little, ROTATE_90, Some(thumbnail_at));
        let mut builder = JpegBuilder::new();
        builder
            .exif(&tiff)
            .frame(MAIN.0, MAIN.1, 0xC0)
            .after_eoi(&jpeg_stub(THUMBNAIL.0, THUMBNAIL.1, 0xC0));
        builder.build()
    };
    let first = build(0);
    let at = first.after_eoi(0) - first.exif_tiff(0).start;
    let built = build(u32::try_from(at).unwrap());
    assert_eq!(built.after_eoi(0), first.after_eoi(0));
    assert_eq!(built.exif_tiff(0), first.exif_tiff(0));
    assert!(built.after_eoi(0) >= built.exif_tiff(0).end);

    let previews = expected(&[(whole(&built), MAIN)], Orientation::Rotate90);
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::Rotate90),
        "thumbnail outside the segment",
    );
}

/// The size of the uncompressed thumbnail of [`pixels_exif`]: small, as
/// the whole Exif segment holds at most 64 KB.
const PIXELS_THUMBNAIL: (u32, u32) = (80, 60);

/// The bytes of [`PIXELS_THUMBNAIL`]'s pixels, three to a pixel, each its
/// position modulo 251.
fn thumbnail_pixels() -> Vec<u8> {
    let (width, height) = PIXELS_THUMBNAIL;
    let len = usize::try_from(width * height * 3).unwrap();
    (0..len).map(|i| u8::try_from(i % 251).unwrap()).collect()
}

/// The TIFF structure of an Exif segment, little-endian: IFD0 with
/// Orientation 6, and IFD1 an uncompressed 8-bit RGB thumbnail of
/// [`PIXELS_THUMBNAIL`] in one strip, as CIPA DC-008 4.5.8 allows. The
/// strip lies at `strip_at`, counted from the TIFF header, when given, and
/// otherwise where the builder puts [`thumbnail_pixels`]. Returns the bytes
/// and where the builder put the pixels in them.
fn pixels_exif(strip_at: Option<u32>) -> (Vec<u8>, Range<u64>) {
    let (width, height) = PIXELS_THUMBNAIL;
    let mut tiff = TiffBuilder::new(Order::Little);
    let (ifd0, ifd1) = (tiff.ifd(), tiff.ifd());
    tiff.short(ifd0, ORIENTATION, &[ROTATE_90])
        .next(ifd0, Some(ifd1));
    let blob = tiff.blob(&thumbnail_pixels());
    tiff.long(ifd1, IMAGE_WIDTH, &[width])
        .long(ifd1, IMAGE_LENGTH, &[height])
        .short(ifd1, BITS_PER_SAMPLE, &[8, 8, 8])
        .short(ifd1, COMPRESSION, &[1])
        .short(ifd1, PHOTOMETRIC_INTERPRETATION, &[2])
        .short(ifd1, SAMPLES_PER_PIXEL, &[3]);
    match strip_at {
        Some(at) => {
            tiff.long(ifd1, STRIP_OFFSETS, &[at]).long(
                ifd1,
                STRIP_BYTE_COUNTS,
                &[width * height * 3],
            );
        }
        None => {
            tiff.long_blob(ifd1, STRIP_OFFSETS, blob)
                .long_blob_len(ifd1, STRIP_BYTE_COUNTS, blob);
        }
    }
    let built = tiff.build();
    let at = built.blob_offset(blob);
    (built.bytes, at..at + u64::from(width * height * 3))
}

#[test]
fn an_uncompressed_thumbnail_in_ifd1_is_a_preview_of_pixels() {
    let (tiff, thumbnail) = pixels_exif(None);
    let mut builder = JpegBuilder::new();
    builder.exif(&tiff).frame(MAIN.0, MAIN.1, 0xC0);
    let built = builder.build();
    let (width, height) = PIXELS_THUMBNAIL;
    let previews = [
        (
            in_file(&built, &thumbnail),
            Size { width, height },
            PreviewFormat::Rgb8,
            Orientation::Rotate90,
        ),
        (
            whole(&built),
            size_of(MAIN),
            PreviewFormat::Jpeg,
            Orientation::Rotate90,
        ),
    ];
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::Rotate90),
        "uncompressed thumbnail",
    );
    let file = CameraFile::from_bytes(&built.bytes).unwrap();
    let pixels = file.previews()[0];
    assert_eq!(file.read_preview(&pixels).unwrap(), thumbnail_pixels());
}

#[test]
fn an_uncompressed_thumbnail_outside_the_exif_segment_is_not_a_preview() {
    // IFD1's strip lies after the main image's EOI: inside the file,
    // outside the Exif segment, the pixels whole there. Built once to
    // learn where they land, then again with the offset that points
    // there, as for a JPEG thumbnail.
    let build = |strip_at: u32| {
        let (tiff, _) = pixels_exif(Some(strip_at));
        let mut builder = JpegBuilder::new();
        builder
            .exif(&tiff)
            .frame(MAIN.0, MAIN.1, 0xC0)
            .after_eoi(&thumbnail_pixels());
        builder.build()
    };
    let first = build(0);
    let at = first.after_eoi(0) - first.exif_tiff(0).start;
    let built = build(u32::try_from(at).unwrap());
    assert_eq!(built.after_eoi(0), first.after_eoi(0));
    assert_eq!(built.exif_tiff(0), first.exif_tiff(0));
    assert!(built.after_eoi(0) >= built.exif_tiff(0).end);

    let previews = expected(&[(whole(&built), MAIN)], Orientation::Rotate90);
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::Rotate90),
        "uncompressed thumbnail outside the segment",
    );
}

#[test]
fn an_mpf_image_that_runs_past_the_end_of_the_file_is_dropped() {
    let mut builder = JpegBuilder::new();
    builder.mpf(Order::Little).frame(MAIN.0, MAIN.1, 0xC0);
    for (width, height) in MPF_IMAGES {
        builder.mpf_image(width, height, &[], 512);
    }
    // The second image's entry, after the main image's and the first's,
    // declares more bytes than the file holds after its start.
    builder.mpf_entry_size(2, u32::MAX);
    let built = builder.build();
    let previews = expected(
        &[(built.mpf_image(0), MPF_IMAGES[0]), (whole(&built), MAIN)],
        Orientation::NoTransforms,
    );
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::NoTransforms),
        "MPF image past the end",
    );
}

#[test]
fn a_gain_map_or_another_image_that_is_not_a_large_thumbnail_is_not_a_preview() {
    // A file laid out as an HDR picture saved as a JPEG: the main image, a
    // large thumbnail of class 2, then a gain map a quarter of the
    // picture's area. Asked for the smallest preview that covers the gain
    // map's size, the reader gives the picture, not the gain map.
    let other = (MAIN.0 / 2, MAIN.1 / 2);
    let build = |attribute: u32| {
        let mut builder = JpegBuilder::new();
        builder
            .mpf(Order::Little)
            .frame(MAIN.0, MAIN.1, 0xC0)
            .mpf_image(MPF_IMAGES[1].0, MPF_IMAGES[1].1, &[], 512)
            .mpf_image(other.0, other.1, &[], 512)
            .mpf_entry_attribute(2, attribute);
        builder.build()
    };
    let gain_map = build(0x4005_0000);
    let file = CameraFile::from_bytes(&gain_map.bytes).unwrap();
    let at_least = file.preview_at_least(size_of(other)).unwrap();
    assert_eq!(at_least.byte_range(), whole(&gain_map));
    assert_eq!(at_least.size(), size_of(MAIN));
    // The same of every image that is not a large thumbnail: undefined, a
    // frame of a panorama, of a stereo pair or of a set of views, a second
    // main image, an original kept for preservation and the gain map.
    for mp_type in [
        0x00_0000, 0x02_0001, 0x02_0002, 0x02_0003, 0x03_0000, 0x04_0000, 0x05_0000,
    ] {
        let built = build(0x4000_0000 | mp_type);
        let previews = expected(
            &[(built.mpf_image(0), MPF_IMAGES[1]), (whole(&built), MAIN)],
            Orientation::NoTransforms,
        );
        assert_opens(
            &built.bytes,
            &previews,
            &main_metadata(Orientation::NoTransforms),
            &format!("MP type {mp_type:06X}"),
        );
    }
    // Written as a large thumbnail of class 3, the same image is one.
    let built = build(0x4001_0003);
    let previews = expected(
        &[
            (built.mpf_image(0), MPF_IMAGES[1]),
            (built.mpf_image(1), other),
            (whole(&built), MAIN),
        ],
        Orientation::NoTransforms,
    );
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::NoTransforms),
        "class 3",
    );
}

#[test]
fn of_two_large_thumbnails_of_one_class_the_first_is_kept() {
    // Two images of 1620 by 1080, each written as a large thumbnail of
    // class 2. `skip` moves the first one's offset that many bytes into
    // its image.
    let build = |skip: u32| {
        let mut builder = JpegBuilder::new();
        builder
            .mpf(Order::Little)
            .frame(MAIN.0, MAIN.1, 0xC0)
            .mpf_image(MPF_IMAGES[1].0, MPF_IMAGES[1].1, &[], 512)
            .mpf_image(MPF_IMAGES[1].0, MPF_IMAGES[1].1, &[], 512);
        let built = builder.build();
        let offset = u32::try_from(built.mpf_image(0).start - built.mpf_header()).unwrap();
        builder.mpf_entry_offset(1, offset + skip);
        builder.build()
    };
    let built = build(0);
    let previews = expected(
        &[(built.mpf_image(0), MPF_IMAGES[1]), (whole(&built), MAIN)],
        Orientation::NoTransforms,
    );
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::NoTransforms),
        "two of class 2",
    );
    // The first entry pointing past its image's SOI, where no JPEG
    // starts: it is no preview, and the second, which is one, is still
    // left out.
    let built = build(2);
    let previews = expected(&[(whole(&built), MAIN)], Orientation::NoTransforms);
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::NoTransforms),
        "the first of class 2 no JPEG",
    );
}

#[test]
fn a_jpeg_without_a_picture_to_show_is_of_unknown_format() {
    // A lossless frame header: raw data, not a picture.
    let mut lossless = JpegBuilder::new();
    lossless.frame(MAIN.0, MAIN.1, 0xC3);
    // SOS before the frame header: the walk ends there.
    let mut sos_first = JpegBuilder::new();
    sos_first.segment(0xDA, &[1, 1, 0x00, 0, 63, 0]);
    // A frame header with a zero side, which gives no size.
    let mut zero_width = JpegBuilder::new();
    zero_width.frame(0, MAIN.1, 0xC0);
    for (case, builder) in [
        ("lossless", lossless),
        ("SOS first", sos_first),
        ("zero width", zero_width),
    ] {
        let bytes = builder.build().bytes;
        let err = CameraFile::from_bytes(&bytes).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{case}: {err:?}");
        assert_eq!(err.offset(), None, "{case}");
        if case == "lossless" {
            assert_eq!(
                err.to_string(),
                "the file is a JPEG file, but holds no frame header that gives the picture's \
                 size and is not lossless"
            );
        }
        let err = CameraFile::from_reader(Cursor::new(bytes)).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{case}: {err:?}");
    }
}

#[test]
fn a_jpeg_with_more_fill_bytes_than_the_marker_cap_opens_under_a_raised_cap() {
    // 2,000 fill bytes before the frame header: more markers than the
    // default cap of 1,024 lets the walk read, fewer than a raised cap.
    let mut builder = JpegBuilder::new();
    builder.fill(2000).frame(MAIN.0, MAIN.1, 0xC0);
    let built = builder.build();
    let err = CameraFile::from_bytes(&built.bytes).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
    let previews = expected(&[(whole(&built), MAIN)], Orientation::NoTransforms);
    for limits in [
        Limits::default().with_max_jpeg_markers(4096),
        Limits::unlimited(),
    ] {
        assert_opens_with(
            &Options::new().with_limits(limits),
            &built.bytes,
            &previews,
            &main_metadata(Orientation::NoTransforms),
            &format!("{limits:?}"),
        );
    }
}

#[test]
fn an_mpf_image_past_the_marker_cap_is_left_out_and_the_file_opens() {
    // The main image's walk takes 4 steps: the MPF segment, then the
    // stub's DQT, DHT and frame header. The MPF image gets 10 fill bytes
    // after its SOI, so its walk takes 13. The image is the last thing in
    // the file, so the bytes put in move nothing its entry points at; its
    // entry's size now leaves off its last 10 bytes, past its frame
    // header.
    let mut builder = JpegBuilder::new();
    builder.mpf(Order::Little).frame(MAIN.0, MAIN.1, 0xC0);
    builder.mpf_image(MPF_IMAGES[0].0, MPF_IMAGES[0].1, &[], 1);
    let built = builder.build();
    let image = built.mpf_image(0);
    assert_eq!(image.end, to_u64(built.bytes.len()));
    let at = usize::try_from(image.start).unwrap() + 2;
    let mut bytes = built.bytes.clone();
    bytes.splice(at..at, [0xFF; 10]);
    let file = 0..to_u64(bytes.len());
    let main = main_metadata(Orientation::NoTransforms);
    for (cap, previews) in [
        (
            4,
            expected(&[(file.clone(), MAIN)], Orientation::NoTransforms),
        ),
        (
            12,
            expected(&[(file.clone(), MAIN)], Orientation::NoTransforms),
        ),
        (
            13,
            expected(
                &[(image.clone(), MPF_IMAGES[0]), (file.clone(), MAIN)],
                Orientation::NoTransforms,
            ),
        ),
    ] {
        assert_opens_with(
            &Options::new().with_limits(Limits::default().with_max_jpeg_markers(cap)),
            &bytes,
            &previews,
            &main,
            &format!("cap {cap}"),
        );
    }
}

#[test]
fn a_jpeg_under_a_marker_cap_of_zero_is_of_unknown_format() {
    let built = JpegBuilder::new().build();
    let options = Options::new().with_limits(Limits::default().with_max_jpeg_markers(0));
    assert!(CameraFile::from_bytes(&built.bytes).is_ok());
    let err = options.from_bytes(&built.bytes).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
}

#[test]
fn a_damaged_exif_segment_costs_the_metadata_and_the_thumbnail_only() {
    let (sound, _) = camera_exif(Order::Little, |_, _, _| {});

    // A TIFF header whose byte-order mark is neither `II` nor `MM`.
    let mut no_header = sound.clone();
    no_header[..2].copy_from_slice(b"XX");
    let no_header = camera_file(Order::Little, false, &no_header, &[]);
    // IFD0 after the main image: inside the file, outside the segment. Its
    // copy there would read as IFD0 does, every value it points at lying
    // inside the segment. The header's offset of IFD0 is its bytes 4 to 8.
    let (ifd0, _) = ifd0_and_exif(&sound);
    let ifd0_outside = moved_outside(&sound, ifd_range(&sound, ifd0), 4..8);

    for (case, built) in [
        ("no TIFF header", no_header),
        ("IFD0 outside", ifd0_outside),
    ] {
        let previews = expected(
            &[
                (built.mpf_image(0), MPF_IMAGES[0]),
                (built.mpf_image(1), MPF_IMAGES[1]),
                (whole(&built), MAIN),
            ],
            Orientation::NoTransforms,
        );
        assert_opens(
            &built.bytes,
            &previews,
            &main_metadata(Orientation::NoTransforms),
            case,
        );
    }
}

/// The number of IFDs in the Exif segment of [`camera_jpeg_with_metadata`]:
/// IFD0, the Exif IFD and IFD1, which holds the thumbnail.
const EXIF_IFDS: u32 = 3;

#[test]
fn a_limit_crossed_inside_the_exif_segment_costs_its_metadata_only() {
    let (built, thumbnail) = camera_jpeg_with_metadata(Order::Little);

    // With the default limits, or with exactly the IFDs the segment holds,
    // it gives its thumbnail and values.
    for (options, label) in [
        (Options::new(), "default limits"),
        (
            Options::new().with_limits(Limits::default().with_max_ifds(EXIF_IFDS)),
            "max_ifds at the segment's IFDs",
        ),
    ] {
        assert_opens_with(
            &options,
            &built.bytes,
            &camera_jpeg_previews(&built, &thumbnail),
            &camera_metadata_without(&[]),
            label,
        );
    }

    // Walking the segment needs `EXIF_IFDS` IFDs, so one fewer crosses the
    // limit: the segment's values and thumbnail are lost, not the file.
    let options = Options::new().with_limits(Limits::default().with_max_ifds(EXIF_IFDS - 1));
    let previews = expected(
        &[
            (built.mpf_image(0), MPF_IMAGES[0]),
            (built.mpf_image(1), MPF_IMAGES[1]),
            (whole(&built), MAIN),
        ],
        Orientation::NoTransforms,
    );
    assert_opens_with(
        &options,
        &built.bytes,
        &previews,
        &main_metadata(Orientation::NoTransforms),
        "max_ifds below the segment's IFDs",
    );
}

#[test]
fn a_value_outside_the_exif_segment_costs_only_itself() {
    let (sound, thumbnail) = camera_exif(Order::Little, |_, _, _| {});
    let (ifd0, exif) = ifd0_and_exif(&sound);
    // The text of IFD0's Model, then of the Exif IFD's LensModel, after the
    // main image: inside the file, outside the segment. Its copy there
    // would read as the text the segment holds.
    for (case, ifd, tag) in [("Model", ifd0, MODEL), ("LensModel", exif, LENS_MODEL)] {
        let built = moved_outside(
            &sound,
            ascii_of(&sound, ifd, tag),
            field_of(&sound, ifd, tag),
        );
        let previews = camera_jpeg_previews(&built, &thumbnail);
        assert_opens(
            &built.bytes,
            &previews,
            &camera_metadata_without(&[tag]),
            case,
        );
    }
}

#[test]
fn an_exif_ifd_outside_the_exif_segment_costs_its_values_only() {
    // The Exif IFD after the main image: inside the file, outside the
    // segment. Its copy there would read as the Exif IFD does, every value
    // it points at lying inside the segment.
    let (sound, thumbnail) = camera_exif(Order::Little, |_, _, _| {});
    let (ifd0, exif) = ifd0_and_exif(&sound);
    let built = moved_outside(
        &sound,
        ifd_range(&sound, exif),
        field_of(&sound, ifd0, EXIF_IFD),
    );
    let previews = camera_jpeg_previews(&built, &thumbnail);
    // IFD0's make, model and orientation, and the thumbnail, remain.
    assert_opens(
        &built.bytes,
        &previews,
        &camera_metadata_without(&EXIF_IFD_TAGS),
        "Exif IFD outside",
    );
}

#[test]
fn a_full_mpf_list_of_images_that_never_reach_a_frame_header_costs_only_time() {
    // The most work an MPF list can ask of the reader, near enough: a
    // segment as full of entries as its length allows beside the tags the
    // standard requires (an index with MPEntry alone has room for one
    // more), every one after the first pointing at the same bytes, which
    // hold a frame header further in than the walk's 1,024 steps reach.
    // The entries after the first are large thumbnails of the five classes
    // in turn and images of two other types. Only the first large
    // thumbnail of each class is a candidate, so the finder walks five of
    // them. Each of the five is probed in full, since only one that
    // becomes a preview claims its position, and none is a preview. The test checks that such a file still opens, as the
    // JPEG it is, with the file as its one preview.
    let mut hostile = vec![0xFF, 0xD8];
    for _ in 0..1100 {
        // An empty comment: one step each.
        hostile.extend(segment(0xFE, &[]));
    }
    hostile.extend_from_slice(&jpeg_stub(MPF_IMAGES[1].0, MPF_IMAGES[1].1, 0xC0)[2..]);

    // The MPF payload: the identifier, the MP header and the MP Index IFD,
    // then as many entries as the rest of a segment's 65,533 bytes holds.
    let most = usize::from(u16::MAX) - 2;
    let entries = (most - MPF_ID.len() - usize::try_from(MP_ENTRY_AT).unwrap()) / MP_ENTRY_LEN;
    let payload_len = MPF_ID.len() + usize::try_from(MP_ENTRY_AT).unwrap() + entries * MP_ENTRY_LEN;
    let payload = |header: u64, image_end: u64, hostile_at: u64| {
        let entry_len = u32::try_from(entries * MP_ENTRY_LEN).unwrap();
        let mut payload = MPF_ID.to_vec();
        payload.extend_from_slice(b"II");
        payload.extend_from_slice(&42_u16.to_le_bytes());
        payload.extend_from_slice(&MP_INDEX_AT.to_le_bytes());
        payload.extend_from_slice(&3_u16.to_le_bytes());
        for (tag, typ, count, field) in [
            (MPF_VERSION, UNDEFINED, 4, *b"0100"),
            (
                NUMBER_OF_IMAGES,
                LONG,
                1,
                u32::try_from(entries).unwrap().to_le_bytes(),
            ),
            (MP_ENTRY, UNDEFINED, entry_len, MP_ENTRY_AT.to_le_bytes()),
        ] {
            payload.extend_from_slice(&tag.to_le_bytes());
            payload.extend_from_slice(&typ.to_le_bytes());
            payload.extend_from_slice(&u32::to_le_bytes(count));
            payload.extend_from_slice(&field);
        }
        payload.extend_from_slice(&[0; 4]);
        let mut entry = |attribute: u32, size: u64, offset: u64| {
            payload.extend_from_slice(&attribute.to_le_bytes());
            payload.extend_from_slice(&u32::try_from(size).unwrap().to_le_bytes());
            payload.extend_from_slice(&u32::try_from(offset).unwrap().to_le_bytes());
            payload.extend_from_slice(&[0; 4]);
        };
        entry(0xA003_0000, image_end, 0);
        // Classes 1 to 5, then a gain map and a frame of a panorama.
        let attributes = [
            0x4001_0001,
            0x4001_0002,
            0x4001_0003,
            0x4001_0004,
            0x4001_0005,
            0x4005_0000,
            0x4002_0001,
        ];
        for n in 1..entries {
            let attribute = attributes[n % attributes.len()];
            entry(attribute, to_u64(hostile.len()), hostile_at - header);
        }
        payload
    };
    let build = |payload: &[u8]| {
        let mut builder = JpegBuilder::new();
        builder
            .app2(payload)
            .frame(MAIN.0, MAIN.1, 0xC0)
            .after_eoi(&hostile);
        builder.build()
    };
    // Built once to learn where things land, then with the payload.
    let first = build(&vec![0; payload_len]);
    let header = first.app2_payload(0).start + to_u64(MPF_ID.len());
    let full = payload(header, first.image_end(), first.after_eoi(0));
    assert_eq!(full.len(), payload_len);
    assert!(
        most - payload_len < MP_ENTRY_LEN,
        "no room for one more entry"
    );
    let built = build(&full);
    assert_eq!(built.after_eoi(0), first.after_eoi(0));

    let previews = expected(&[(whole(&built), MAIN)], Orientation::NoTransforms);
    assert_opens(
        &built.bytes,
        &previews,
        &main_metadata(Orientation::NoTransforms),
        "full MPF list",
    );
}

#[test]
fn a_nefs_embedded_jpeg_saved_alone_opens_as_a_jpeg() {
    let stub = jpeg_stub(MPF_IMAGES[1].0, MPF_IMAGES[1].1, 0xC0);
    let previews = expected(
        &[(0..to_u64(stub.len()), MPF_IMAGES[1])],
        Orientation::NoTransforms,
    );
    let metadata = Metadata::default().with_image_size(size_of(MPF_IMAGES[1]));
    assert_opens(&stub, &previews, &metadata, "embedded JPEG");
}

/// The focus centered at `center` in `frame`, with an area of `area`, each
/// width or x first, and focus confirmed.
fn confirmed(frame: (u32, u32), center: (u32, u32), area: (u32, u32)) -> Focus {
    let size = |(width, height)| Size { width, height };
    let (x, y) = center;
    Focus::new(size(frame), Point { x, y }, FocusOrigin::Recorded)
        .and_then(|focus| focus.with_size(size(area)))
        .expect("a usable focus point")
        .with_in_focus(true)
}

/// The focus point a Z 9's JPEG taken in mode `mode` records, as recorded,
/// in the full frame of 8256 by 5504.
fn recorded(mode: Z9Mode) -> Focus {
    let [frame, center, area] = mode.recorded();
    confirmed(frame, center, area)
}

/// The focus points of a Z 9's JPEG built here whose focus point is
/// `focus`: that point alone, the primary.
fn z9_points(focus: Focus) -> FocusPoints {
    FocusPoints::from(focus)
}

/// The previews of the Nikon JPEG `file`, laid out with the MPF index and
/// its two images and a main image of `main`, smallest first: the
/// thumbnail, the two MPF images and the file, all turned by IFD0's
/// Orientation 6.
fn nikon_previews(file: &NikonJpeg, main: (u16, u16)) -> Vec<Seen> {
    let built = &file.built;
    expected(
        &[
            (in_file(built, &file.thumbnail), THUMBNAIL),
            (built.mpf_image(0), MPF_IMAGES[0]),
            (built.mpf_image(1), MPF_IMAGES[1]),
            (whole(built), main),
        ],
        Orientation::Rotate90,
    )
}

/// `metadata` with the camera settings the Z 9's JPEGs built here record
/// in their MakerNote, taken in mode `mode`: the image area that the crop
/// setting of the mode's CropHiSpeed gives, 11, FX uncropped, the full
/// frame, 2, DX, APS-C, 17, FX 1:1, the square, and 6, the 16:9 crop; the
/// focus mode of the FocusMode `AF-S`; and the AF-area mode of the
/// AFInfo2's code 193 under hybrid detection, single point.
fn with_z9_settings(metadata: Metadata, mode: Z9Mode) -> Metadata {
    let area = match mode {
        Z9Mode::Fx => ImageArea::FullFrame,
        Z9Mode::Dx => ImageArea::ApsC,
        Z9Mode::Square => ImageArea::Square,
        Z9Mode::Wide => ImageArea::Wide,
    };
    let settings = metadata
        .camera_settings()
        .clone()
        .with_image_area(area)
        .with_focus_mode(FocusMode::Single)
        .with_focus_area_mode(FocusAreaMode::Single);
    metadata.with_camera_settings(settings)
}

/// `metadata` with the focus mode `mode`, which a fixture's MakerNote
/// records, its other settings kept; `None` leaves the settings as they
/// are.
fn with_focus_mode(metadata: Metadata, mode: Option<FocusMode>) -> Metadata {
    let Some(mode) = mode else {
        return metadata;
    };
    let settings = metadata.camera_settings().clone().with_focus_mode(mode);
    metadata.with_camera_settings(settings)
}

/// `metadata` with `change` made to its camera, its other values kept.
fn with_camera_changed(metadata: Metadata, change: impl FnOnce(Camera) -> Camera) -> Metadata {
    let camera = change(metadata.camera().clone());
    metadata.with_camera(camera)
}

/// The metadata of a Z 9's JPEG that [`z9_jpeg`] lays out in mode `mode`
/// with a main image of `main`: every value [`camera_exif`] writes, the
/// settings of `mode` ([`with_z9_settings`]), the image size `main`, and
/// the focus point `focus`, as the focus points [`z9_points`] gives.
fn z9_metadata(mode: Z9Mode, main: (u16, u16), focus: Option<Focus>) -> Metadata {
    let metadata =
        with_z9_settings(camera_metadata_without(&[]), mode).with_image_size(size_of(main));
    match focus {
        Some(focus) => metadata.with_focus_points(z9_points(focus)),
        None => metadata,
    }
}

/// The capture time that [`camera_exif`] records, but without its offset
/// from UTC, which a Nikon JPEG without OffsetTimeOriginal takes from its
/// MakerNote's WorldTime when it records one: `offset`, in minutes east of
/// UTC, or none.
fn capture_time_at(offset: Option<i16>) -> DateTime {
    let time = DateTime::new(2024, 6, 15, 9, 30, 12)
        .and_then(|time| time.with_subseconds(250_000_000, 2))
        .unwrap();
    match offset {
        Some(offset) => time.with_offset_minutes(offset).unwrap(),
        None => time,
    }
}

/// A lens that only its range describes: `range`, the shortest and the
/// longest focal length, then the f-number at each.
fn lens_of_range(range: [(u32, u32); 4]) -> Lens {
    let [shortest, longest, at_shortest, at_longest] =
        range.map(|(numerator, denominator)| fraction(numerator, denominator));
    Lens::default()
        .with_min_focal_length(shortest)
        .with_max_focal_length(longest)
        .with_f_number_at_min_focal_length(at_shortest)
        .with_f_number_at_max_focal_length(at_longest)
}

/// The pairs of byte orders the Nikon JPEGs are built in: the Exif
/// segment's, then the MakerNote's, each in both, and each with the other.
const NIKON_ORDERS: [(Order, Order); 4] = [
    (Order::Little, Order::Little),
    (Order::Big, Order::Big),
    (Order::Little, Order::Big),
    (Order::Big, Order::Little),
];

#[test]
fn a_nikon_jpeg_gives_the_focus_point_its_makernote_records() {
    // A Z 9's JPEG in FX, the full output: CropHiSpeed records no crop, so
    // the point is as recorded, in the frame of 8256 by 5504, which has the
    // picture's shape. Every value the Exif segment records is kept.
    for (order, makernote_order) in NIKON_ORDERS {
        let file = z9_jpeg(order, makernote_order, Z9Mode::Fx, MAIN, false);
        assert_opens(
            &file.built.bytes,
            &nikon_previews(&file, MAIN),
            &z9_metadata(Z9Mode::Fx, MAIN, Some(recorded(Z9Mode::Fx))),
            &format!("Z 9, {order:?}, MakerNote {makernote_order:?}"),
        );
    }
}

#[test]
fn the_exif_values_win_over_the_makernotes() {
    // The Z 9's FX JPEG, whose MakerNote also records a serial number, an
    // ISO, a lens's range and a time zone, all other than the Exif
    // segment's: the Exif values are kept.
    for (order, makernote_order) in NIKON_ORDERS {
        let mut world_time = makernote_order.u16((-300_i16).cast_unsigned()).to_vec();
        world_time.extend_from_slice(&[0, 0]);
        let (block, _) = nikon_makernote_with(makernote_order, [0x02, 0x11], None, |inner, ifd| {
            inner
                .short(ifd, MAKER_NOTE_ISO, &[0, 6400])
                .ascii(ifd, FOCUS_MODE, "AF-S  ")
                .short(ifd, CROP_HI_SPEED, &Z9Mode::Fx.crop_hi_speed())
                .ascii(ifd, SERIAL_NUMBER, "7654321")
                .undefined(ifd, WORLD_TIME, &world_time)
                .rational(ifd, MAKER_NOTE_LENS, &D300_LENS)
                .undefined(ifd, AF_INFO2, &z9_af_info2(makernote_order));
        });
        let file = nikon_jpeg(order, MAIN, true, &[], |_, _, _| {}, &block, block.len());
        // The settings the MakerNote adds: WorldTime's daylight saving time,
        // off, beside the Z 9's own.
        let metadata = z9_metadata(Z9Mode::Fx, MAIN, Some(recorded(Z9Mode::Fx)));
        let settings = metadata
            .camera_settings()
            .clone()
            .with_daylight_saving_time(false);
        assert_opens(
            &file.built.bytes,
            &nikon_previews(&file, MAIN),
            &metadata.with_camera_settings(settings),
            &format!("{order:?}, MakerNote {makernote_order:?}"),
        );
    }
}

#[test]
fn an_older_nikon_jpeg_takes_what_its_exif_lacks_from_its_makernote() {
    // The D5300's JPEG records no serial number, lens range or offset from
    // UTC in its Exif segment: the MakerNote gives them, the offset from
    // its WorldTime's zone. Its AFInfo2 records a zero frame, a shot
    // through the viewfinder, and raw-files has no table of the D5300's
    // points: no focus point.
    for order in ORDERS {
        let file = d5300_jpeg(order);
        let metadata = with_camera_changed(camera_metadata_without(&D5300_LOST), |camera| {
            camera
                .with_recorded_model(D5300_MODEL)
                .with_serial_number(D5300_SERIAL_NUMBER)
        })
        .with_capture_time(capture_time_at(Some(D5300_TIME_ZONE)))
        .with_lens(lens_of_range(D5300_LENS))
        .with_image_size(size_of(D5300_MAIN));
        // Its FocusMode, `AF-A`, and its AFInfo2's code 0 under phase
        // detection, single point, given though the record gives no point;
        // its WorldTime, with daylight saving time off.
        let settings = metadata
            .camera_settings()
            .clone()
            .with_focus_mode(FocusMode::Automatic)
            .with_focus_area_mode(FocusAreaMode::Single)
            .with_daylight_saving_time(false);
        let metadata = metadata.with_camera_settings(settings);
        assert_eq!(metadata.exposure().iso(), Some(u32::from(D5300_ISO)));
        assert_opens(
            &file.built.bytes,
            &nikon_previews(&file, D5300_MAIN),
            &metadata,
            &format!("D5300, {order:?}"),
        );
    }
}

/// The metadata of the D70's JPEG that [`d70_jpeg`] lays out: what
/// [`camera_exif`] writes but [`D70_LOST`], its own Model, and from its
/// MakerNote the ISO, the lens's range, which its Exif segment lacks, and
/// the focus mode of its FocusMode, `AF-S`. Its MakerNote records no time
/// zone and no AFInfo2.
fn d70_metadata() -> Metadata {
    let metadata = with_camera_changed(camera_metadata_without(&D70_LOST), |camera| {
        camera.with_recorded_model(D70_MODEL)
    });
    let exposure = metadata.exposure().clone().with_iso(u32::from(D70_ISO));
    with_focus_mode(metadata, Some(FocusMode::Single))
        .with_exposure(exposure)
        .with_capture_time(capture_time_at(None))
        .with_lens(lens_of_range(D300_LENS))
        .with_image_size(size_of(D70_MAIN))
}

#[test]
fn the_makernotes_preview_inside_its_declared_length_is_a_preview() {
    // The D70's JPEG, whose MakerNote's byte order is the other from its
    // Exif segment's: its PreviewIFD's JPEG of 564 by 372 lies inside the
    // length the MakerNote declares, and is a preview, turned by IFD0's
    // Orientation like every other.
    for order in ORDERS {
        let (file, preview) = d70_jpeg(order, false);
        let previews = expected(
            &[
                (in_file(&file.built, &file.thumbnail), THUMBNAIL),
                (preview, D70_PREVIEW),
                (whole(&file.built), D70_MAIN),
            ],
            Orientation::Rotate90,
        );
        let label = format!("D70, {order:?}");
        assert_opens(&file.built.bytes, &previews, &d70_metadata(), &label);
    }
}

#[test]
fn a_makernote_preview_outside_the_declared_length_is_not_a_preview() {
    // The D70's JPEG with its MakerNote declared up to where the
    // PreviewIFD's JPEG starts: the JPEG lies inside the Exif segment but
    // outside the MakerNote, and is not a preview. The values the
    // MakerNote holds before it are still read.
    for order in ORDERS {
        let (file, preview) = d70_jpeg(order, true);
        assert!(preview.start >= file.makernote.start, "{order:?}");
        assert!(preview.end <= file.built.exif_tiff(0).end, "{order:?}");
        let previews = expected(
            &[
                (in_file(&file.built, &file.thumbnail), THUMBNAIL),
                (whole(&file.built), D70_MAIN),
            ],
            Orientation::Rotate90,
        );
        let label = format!("D70, preview outside, {order:?}");
        assert_opens(&file.built.bytes, &previews, &d70_metadata(), &label);
    }
}

#[test]
fn an_export_cut_to_another_shape_gives_no_focus_point() {
    // An export of the Z 9's FX shot that keeps the camera's MakerNote,
    // copied from the raw file with its CropArea of 8256 by 5504. The
    // image size is the export's, never CropArea's (a JPEG has no raw size
    // for CropArea to lie inside). The point, recorded in 8256 by 5504, is
    // kept only on an export of that shape: not on one cut to portrait or
    // to a square.
    for order in ORDERS {
        for (main, focus) in [
            ((4128, 2752), Some(recorded(Z9Mode::Fx))),
            ((3648, 5472), None),
            ((1742, 1742), None),
        ] {
            let file = z9_jpeg(order, order, Z9Mode::Fx, main, true);
            assert_opens(
                &file.built.bytes,
                &nikon_previews(&file, main),
                &z9_metadata(Z9Mode::Fx, main, focus),
                &format!("export of {main:?}, {order:?}"),
            );
        }
    }
}

#[test]
fn a_crop_mode_jpeg_places_its_point_on_its_pixels() {
    // The Z 9's crop modes, whose JPEGs hold no CropArea and record their
    // point in the full frame of 8256 by 5504, at each size, as the NEF
    // notes record my shots with a single point in the top-left
    // corner of the picture (ADR015):
    //
    // - DX scales the recorded (636, 572), 420 by 468, onto the JPEG: at
    //   full size, the raw file's CropArea, 5392 by 3592, that is the raw
    //   file's (415, 373), 274 by 305; at 4032 by 2688, the recorded point
    //   scaled by `Focus::scaled_to`, as onto CropArea.
    // - 1:1 keeps the height: the window is 5504 by 5504 at every size,
    //   whose origin is (8256 - 5504) / 2 = 1376 across, so the recorded
    //   (1797, 424) is (421, 424), with the recorded area.
    // - 16:9 keeps the width: the window is 8256 by 8256 x 4640 / 8256 =
    //   4640, and 8256 x 3480 / 6192 = 4640, whose origin is (5504 - 4640)
    //   / 2 = 432 down, so the recorded (502, 715) is (502, 283).
    let middle_dx = recorded(Z9Mode::Dx)
        .scaled_to(Size {
            width: 4032,
            height: 2688,
        })
        .unwrap();
    let square = confirmed((5504, 5504), (421, 424), (291, 323));
    let wide = confirmed((8256, 4640), (502, 283), (291, 323));
    for (order, makernote_order) in NIKON_ORDERS {
        for (mode, main, focus) in [
            (
                Z9Mode::Dx,
                (5392, 3592),
                confirmed((5392, 3592), (415, 373), (274, 305)),
            ),
            (Z9Mode::Dx, (4032, 2688), middle_dx),
            (Z9Mode::Square, (5504, 5504), square),
            (Z9Mode::Square, (2752, 2752), square),
            (Z9Mode::Wide, (8256, 4640), wide),
            (Z9Mode::Wide, (6192, 3480), wide),
        ] {
            let file = z9_jpeg(order, makernote_order, mode, main, false);
            assert_opens(
                &file.built.bytes,
                &nikon_previews(&file, main),
                &z9_metadata(mode, main, Some(focus)),
                &format!("{mode:?} at {main:?}, {order:?}, MakerNote {makernote_order:?}"),
            );
        }
    }
}

#[test]
fn a_crop_mode_jpeg_that_cannot_be_placed_gives_no_focus_point() {
    // A crop whose MakerNote holds the raw file's CropArea, as a MakerNote
    // copied into an export does: a JPEG has no raw size to check it
    // against. And a 16:9 crop on a 4:3 JPEG, whose window would be 8256
    // x 3096 / 4128 = 6192 high, more than the frame's 5504.
    for order in ORDERS {
        for (mode, main, crop_area) in [
            (Z9Mode::Dx, (5392, 3592), true),
            (Z9Mode::Square, (5504, 5504), true),
            (Z9Mode::Wide, (8256, 4640), true),
            (Z9Mode::Wide, (4128, 3096), false),
        ] {
            let file = z9_jpeg(order, order, mode, main, crop_area);
            assert_opens(
                &file.built.bytes,
                &nikon_previews(&file, main),
                &z9_metadata(mode, main, None),
                &format!("{mode:?} at {main:?}, CropArea {crop_area}, {order:?}"),
            );
        }
    }
}

/// A Nikon MakerNote in byte order `order` that holds a serial number, the
/// Z 9's FX CropHiSpeed and AFInfo2, and what `tags` adds, with a
/// PreviewIFD that declares a JPEG of 640 by 424 pixels; and where that
/// JPEG starts in the block.
fn makernote_with_everything(
    order: Order,
    tags: impl FnOnce(&mut TiffBuilder, IfdId),
) -> (Vec<u8>, u64) {
    let preview = jpeg_stub(PREVIEW_JPEG.0, PREVIEW_JPEG.1, 0xC0);
    let (block, at) = nikon_makernote_with(order, [0x02, 0x11], Some(&preview), |inner, ifd| {
        inner
            .ascii(ifd, FOCUS_MODE, "AF-S  ")
            .short(ifd, CROP_HI_SPEED, &Z9Mode::Fx.crop_hi_speed())
            .ascii(ifd, SERIAL_NUMBER, "7654321")
            .undefined(ifd, AF_INFO2, &z9_af_info2(order));
        tags(inner, ifd);
    });
    (block, at.unwrap())
}

#[test]
fn a_nikon_makernote_under_another_makers_make_is_not_read() {
    // A file of another make, whose Exif segment records no serial number,
    // with a sound Nikon MakerNote that records one, a focus point, a
    // preview, a crop setting and a focus mode: nothing of it is read. The
    // same file with Nikon's Make reads all five, the crop setting as the
    // image area.
    for order in ORDERS {
        let (block, at) = makernote_with_everything(order, |_, _| {});
        for make in ["Canon", "NIKON CORPORATION"] {
            let file = nikon_jpeg(
                order,
                MAIN,
                true,
                &[MAKE, BODY_SERIAL_NUMBER],
                |tiff, ifd0, _| {
                    tiff.ascii(ifd0, MAKE, make);
                },
                &block,
                block.len(),
            );
            let mut metadata = with_camera_changed(
                camera_metadata_without(&[MAKE, BODY_SERIAL_NUMBER]),
                |camera| camera.with_recorded_make(make),
            );
            let mut previews = nikon_previews(&file, MAIN);
            if make != "Canon" {
                let settings = with_z9_settings(metadata, Z9Mode::Fx);
                metadata =
                    with_camera_changed(settings, |camera| camera.with_serial_number("7654321"))
                        .with_focus_points(z9_points(recorded(Z9Mode::Fx)));
                let start = file.makernote.start + at;
                let preview = start..start + to_u64(jpeg_stub(640, 424, 0xC0).len());
                previews.insert(
                    1,
                    (
                        preview,
                        size_of(PREVIEW_JPEG),
                        PreviewFormat::Jpeg,
                        Orientation::Rotate90,
                    ),
                );
            }
            assert_opens(
                &file.built.bytes,
                &previews,
                &metadata,
                &format!("{make}, {order:?}"),
            );
        }
    }
}

/// The previews of the D1H's JPEG `file`, whose MakerNote's preview lies
/// at `preview`, smallest first: the thumbnail, the MakerNote's preview
/// when `read`, and the file, all turned by IFD0's Orientation 6.
fn d1h_previews(file: &NikonJpeg, preview: Range<u64>, read: bool) -> Vec<Seen> {
    let mut jpegs = vec![(in_file(&file.built, &file.thumbnail), THUMBNAIL)];
    if read {
        jpegs.push((preview, D1H_PREVIEW_JPEG));
    }
    jpegs.push((whole(&file.built), D1H_MAIN));
    expected(&jpegs, Orientation::Rotate90)
}

/// The metadata of the D1H's JPEG that [`d1h_jpeg`] lays out under the
/// Make `make`: what [`camera_exif`] writes but [`D1H_LOST`], that Make
/// and its own Model, and, when `read`, the ISO, the lens's range and the
/// focus mode of its FocusMode, `AF-S`, that its MakerNote alone records.
/// Its MakerNote records no time zone and no AFInfo2.
fn d1h_metadata(make: &str, read: bool) -> Metadata {
    let metadata = with_camera_changed(camera_metadata_without(&D1H_LOST), |camera| {
        camera
            .with_recorded_make(make)
            .with_recorded_model(D1H_MODEL)
    })
    .with_capture_time(capture_time_at(None))
    .with_image_size(size_of(D1H_MAIN));
    if !read {
        return metadata;
    }
    let exposure = metadata.exposure().clone().with_iso(u32::from(D1H_ISO));
    with_focus_mode(metadata, Some(FocusMode::Single))
        .with_exposure(exposure)
        .with_lens(lens_of_range(D1H_LENS))
}

#[test]
fn a_headerless_nikon_makernote_is_read_at_the_exif_segments_tiff_header() {
    // The D1H's layout in a JPEG: the MakerNote IFD at the block's first
    // byte, its offsets counted from the Exif segment's TIFF header, its
    // numbers in that structure's byte order. The PreviewIFD's JPEG, of
    // 570 by 375, is a preview, and the MakerNote gives the ISO and the
    // lens's range the Exif segment lacks.
    for order in ORDERS {
        let (file, preview) = d1h_jpeg(order, CAMERA_MAKE, |_, _| {});
        assert!(file.makernote.start <= preview.start, "{order:?}");
        assert_eq!(file.makernote.end, preview.end, "{order:?}");
        assert_opens(
            &file.built.bytes,
            &d1h_previews(&file, preview, true),
            &d1h_metadata(CAMERA_MAKE, true),
            &format!("D1H, {order:?}"),
        );
    }
}

/// A tag of Nikon's MakerNote that the reader does not read, numbered
/// between FocusMode and SerialNumber, with no tag between it and
/// SerialNumber whose value is stored out of line, so that its value lies
/// right before SerialNumber's in the IFD's values.
const UNREAD_BEFORE_SERIAL: u16 = 0x0010;

#[test]
fn a_headerless_nikon_makernotes_offsets_count_from_the_exif_segments_tiff_header() {
    // The D1H's JPEG, whose MakerNote holds 32 bytes of a tag the reader
    // does not read, just before the value of SerialNumber, which the
    // Exif segment lacks. The Exif segment comes first, so its TIFF header
    // lies 12 bytes into the file, and the offset SerialNumber's entry
    // holds, counted from the file's start, lands 12 bytes early, inside
    // those 32 bytes, where a decoy lies: another serial number. Counted
    // from the Exif segment's TIFF header, the serial number is the
    // camera's; from the file's start it would be the decoy's.
    let (serial, decoy) = (b"7654321\0", b"1111111\0");
    for order in ORDERS {
        let mut unread = vec![0; 32];
        unread[20..28].copy_from_slice(decoy);
        let (file, preview) = d1h_jpeg(order, CAMERA_MAKE, |tiff, ifd| {
            tiff.undefined(ifd, UNREAD_BEFORE_SERIAL, &unread)
                .ascii(ifd, SERIAL_NUMBER, "7654321");
        });
        let bytes = &file.built.bytes;
        let base = file.built.exif_tiff(0).start;
        assert_eq!(base, 12, "{order:?}");
        let offset = u64::from(field_in(bytes, file.makernote.start, order, SERIAL_NUMBER));
        let at = |pos: u64| &bytes[usize::try_from(pos).unwrap()..][..8];
        assert_eq!(at(base + offset), serial, "{order:?}");
        assert_eq!(at(offset), decoy, "{order:?}");
        assert_opens(
            bytes,
            &d1h_previews(&file, preview, true),
            &with_camera_changed(d1h_metadata(CAMERA_MAKE, true), |camera| {
                camera.with_serial_number("7654321")
            }),
            &format!("{order:?}"),
        );
    }
}

#[test]
fn a_headerless_nikon_makernote_under_another_makers_make_is_not_read() {
    // The D1H's JPEG under Canon's Make: nothing of its MakerNote is read,
    // neither its preview nor its ISO nor its lens's range. Nikon's Make,
    // in any case, reads all three.
    for order in ORDERS {
        for (make, read) in [
            ("Canon", false),
            ("NIKON CORPORATION", true),
            ("Nikon", true),
        ] {
            let (file, preview) = d1h_jpeg(order, make, |_, _| {});
            assert_opens(
                &file.built.bytes,
                &d1h_previews(&file, preview, read),
                &d1h_metadata(make, read),
                &format!("{make}, {order:?}"),
            );
        }
    }
}

#[test]
fn a_damaged_makernote_costs_only_what_it_gives() {
    // A MakerNote whose inner TIFF header has no byte-order mark: the file
    // opens with every value of its Exif segment and its other previews,
    // and without the MakerNote's serial number, focus point and preview.
    for order in ORDERS {
        let (mut block, _) = makernote_with_everything(order, |_, _| {});
        block[10..12].copy_from_slice(b"XX");
        let file = nikon_jpeg(order, MAIN, true, &[], |_, _, _| {}, &block, block.len());
        assert_opens(
            &file.built.bytes,
            &nikon_previews(&file, MAIN),
            &camera_metadata_without(&[]),
            &format!("{order:?}"),
        );
    }
}

#[test]
fn a_limit_crossed_inside_the_makernote_costs_the_makernote_only() {
    // A MakerNote IFD of 20 entries: the version, the PreviewIFD's pointer,
    // the four tags of `makernote_with_everything` and 14 more of no
    // meaning, beside an Exif IFD of 14, the most any other IFD of the file
    // holds. With a limit of 20 entries the MakerNote gives its serial
    // number, focus point, preview, image area and focus mode; with 19 it
    // gives nothing, and the rest of the file is as without it.
    let fillers = |inner: &mut TiffBuilder, ifd: IfdId| {
        for tag in 0x1000..0x100E {
            inner.undefined(ifd, tag, &[0; 4]);
        }
    };
    for order in ORDERS {
        let (block, at) = makernote_with_everything(order, fillers);
        let file = nikon_jpeg(
            order,
            MAIN,
            true,
            &[BODY_SERIAL_NUMBER],
            |_, _, _| {},
            &block,
            block.len(),
        );
        let start = file.makernote.start + at;
        let preview = start..start + to_u64(jpeg_stub(640, 424, 0xC0).len());
        let mut read = nikon_previews(&file, MAIN);
        read.insert(
            1,
            (
                preview,
                size_of(PREVIEW_JPEG),
                PreviewFormat::Jpeg,
                Orientation::Rotate90,
            ),
        );
        let without = camera_metadata_without(&[BODY_SERIAL_NUMBER]);
        let settings = with_z9_settings(without.clone(), Z9Mode::Fx);
        let with = with_camera_changed(settings, |camera| camera.with_serial_number("7654321"))
            .with_focus_points(z9_points(recorded(Z9Mode::Fx)));
        for (entries, previews, metadata) in
            [(20, read, with), (19, nikon_previews(&file, MAIN), without)]
        {
            assert_opens_with(
                &Options::new().with_limits(Limits::default().with_max_ifd_entries(entries)),
                &file.built.bytes,
                &previews,
                &metadata,
                &format!("{entries} entries, {order:?}"),
            );
        }
    }
}

/// The focus point a Sony MakerNote's FocusLocation `location` records:
/// the frame's width and height, then the center's x and y. Sony records
/// no confirmation of focus.
fn sony_focus([width, height, x, y]: [u16; 4]) -> Focus {
    let frame = size_of((width, height));
    Focus::new(
        frame,
        Point {
            x: u32::from(x),
            y: u32::from(y),
        },
        FocusOrigin::Recorded,
    )
    .expect("a usable focus point")
}

/// The previews of the Sony JPEG `file`, laid out with the MPF index and
/// its image and a main image of `main`, smallest first: the thumbnail,
/// the MPF image and the file, padding included, all turned by IFD0's
/// Orientation 6.
fn sony_previews(file: &SonyJpeg, main: (u16, u16)) -> Vec<Seen> {
    let built = &file.built;
    expected(
        &[
            (in_file(built, &file.thumbnail), THUMBNAIL),
            (built.mpf_image(0), SONY_MPF_IMAGE),
            (whole(built), main),
        ],
        Orientation::Rotate90,
    )
}

/// The metadata of a Sony JPEG that `sony_jpeg` lays out with IFD0's
/// Make `make` and Model `model` and a main image of `main`: every value
/// [`camera_exif`] writes but [`SONY_LOST`], that Make and Model, the image
/// size `main`, the focus mode `focus_mode` that its MakerNote's FocusMode
/// gives when the MakerNote is read, and the focus point `focus`.
fn sony_metadata(
    make: &str,
    model: &str,
    main: (u16, u16),
    focus_mode: Option<FocusMode>,
    focus: Option<Focus>,
) -> Metadata {
    let metadata = with_camera_changed(camera_metadata_without(&SONY_LOST), |camera| {
        camera.with_recorded_make(make).with_recorded_model(model)
    })
    .with_image_size(size_of(main));
    let metadata = with_focus_mode(metadata, focus_mode);
    match focus {
        Some(focus) => metadata.with_focus(focus),
        None => metadata,
    }
}

#[test]
fn a_sony_jpeg_gives_the_focus_point_its_makernote_records() {
    // The ILCE-7M3's JPEG at the camera's M size, whose MakerNote, after
    // the `SONY DSC` header, records its point off center in a frame of
    // the JPEG's own size, in AF-C: the point as recorded, with no area
    // and no confirmation. Every value the Exif segment records is kept,
    // and the file's own preview runs through the zeros after its end.
    for order in ORDERS {
        let file = ilce7m3_jpeg(order, ILCE7M3_MAIN);
        let bytes = &file.built.bytes;
        assert!(
            bytes.ends_with(&[0; SONY_PADDING]),
            "{order:?}: the file ends with zeros"
        );
        assert_opens(
            bytes,
            &sony_previews(&file, ILCE7M3_MAIN),
            &sony_metadata(
                SONY_MAKE,
                ILCE7M3_MODEL,
                ILCE7M3_MAIN,
                Some(FocusMode::Continuous),
                Some(sony_focus(ILCE7M3_FOCUS_LOCATION)),
            ),
            &format!("ILCE-7M3, {order:?}"),
        );
    }
}

#[test]
fn a_sony_jpeg_gives_the_camera_settings_its_makernote_records() {
    // The ILCE-7M3's JPEG, whose MakerNote also records a chosen color
    // temperature of 3200 K, a shift of three steps towards amber, which
    // Sony stores as 3, and the electronic front curtain on: the settings
    // as the Sony MakerNote reader gives them, the shift positive towards
    // blue, beside the focus point. The Exif segment records no setting.
    for order in ORDERS {
        let file = ilce7m3_jpeg_with(order, SONY_MAKE, ILCE7M3_MAIN, |tiff, ifd| {
            tiff.long(ifd, SONY_WHITE_BALANCE, &[1])
                .slong(ifd, SONY_FINE_TUNE, &[3, 0])
                .long(ifd, SONY_ELECTRONIC_FRONT_CURTAIN, &[1])
                .long(ifd, SONY_COLOR_TEMPERATURE, &[3200]);
        });
        let step = |n| SignedRational::new(n, 1).unwrap();
        let white_balance = WhiteBalance::default()
            .with_mode(WhiteBalanceMode::ColorTemperature)
            .with_color_temperature(3200)
            .with_fine_tune(WhiteBalanceFineTune::new(step(-3), step(0)));
        let settings = CameraSettings::default()
            .with_white_balance(white_balance)
            .with_electronic_front_curtain_setting(true)
            .with_focus_mode(FocusMode::Continuous);
        let metadata = sony_metadata(
            SONY_MAKE,
            ILCE7M3_MODEL,
            ILCE7M3_MAIN,
            Some(FocusMode::Continuous),
            Some(sony_focus(ILCE7M3_FOCUS_LOCATION)),
        )
        .with_camera_settings(settings);
        assert_opens(
            &file.built.bytes,
            &sony_previews(&file, ILCE7M3_MAIN),
            &metadata,
            &format!("ILCE-7M3, {order:?}"),
        );
    }
}

#[test]
fn a_sony_jpeg_gives_the_area_its_makernote_records() {
    // A JPEG whose MakerNote holds the ILCE-7M4 raw file's FocusLocation
    // and FocusFrameSize, in the file's byte order: the point with its
    // area of 350 by 351.
    let (frame_width, frame_height) = ARW4_FOCUS_FRAME;
    let (x, y) = ARW4_FOCUS_CENTER;
    let focus = sony_focus([frame_width, frame_height, x, y])
        .with_size(size_of(ARW4_FOCUS_SIZE))
        .expect("an area that fits");
    for order in ORDERS {
        let file = ilce7m4_jpeg(order);
        assert_opens(
            &file.built.bytes,
            &sony_previews(&file, ARW4_FULL_SIZE_JPEG),
            &sony_metadata(
                SONY_MAKE,
                ILCE7M4_MODEL,
                ARW4_FULL_SIZE_JPEG,
                Some(FocusMode::Continuous),
                Some(focus),
            ),
            &format!("ILCE-7M4, {order:?}"),
        );
    }
}

#[test]
fn a_smaller_sony_jpeg_of_the_same_shape_keeps_its_point() {
    // The ILCE-7M3's MakerNote in a JPEG of half its size, 1968 by 1312,
    // as an export scaled from it: the frame of 3936 by 2624 has the
    // picture's shape, and the point is kept as recorded, in that frame.
    let main = (1968, 1312);
    for order in ORDERS {
        let file = ilce7m3_jpeg(order, main);
        assert_opens(
            &file.built.bytes,
            &sony_previews(&file, main),
            &sony_metadata(
                SONY_MAKE,
                ILCE7M3_MODEL,
                main,
                Some(FocusMode::Continuous),
                Some(sony_focus(ILCE7M3_FOCUS_LOCATION)),
            ),
            &format!("{main:?}, {order:?}"),
        );
    }
}

#[test]
fn a_sony_export_cut_to_another_shape_gives_no_focus_point() {
    // The ILCE-7M3's MakerNote, kept by an export cut to portrait, or to a
    // square: the frame of 3936 by 2624 has not the picture's shape, and
    // the point is dropped (ADR014).
    for order in ORDERS {
        for main in [(2624, 3936), (2624, 2624)] {
            let file = ilce7m3_jpeg(order, main);
            assert_opens(
                &file.built.bytes,
                &sony_previews(&file, main),
                &sony_metadata(
                    SONY_MAKE,
                    ILCE7M3_MODEL,
                    main,
                    Some(FocusMode::Continuous),
                    None,
                ),
                &format!("{main:?}, {order:?}"),
            );
        }
    }
}

#[test]
fn a_sony_jpeg_in_manual_focus_gives_no_focus_point() {
    // The DSC-RX100M4's JPEG, whose FocusMode is the one BYTE 0, manual
    // focus, and whose FocusLocation is the frame's center: no point.
    for order in ORDERS {
        let file = rx100m4_jpeg(order);
        assert_opens(
            &file.built.bytes,
            &sony_previews(&file, RX100M4_MAIN),
            &sony_metadata(
                SONY_MAKE,
                RX100M4_MODEL,
                RX100M4_MAIN,
                Some(FocusMode::Manual),
                None,
            ),
            &format!("RX100M4, {order:?}"),
        );
    }
}

#[test]
fn a_sony_jpeg_without_a_focus_location_gives_no_focus_point() {
    // The ILCE-6000's JPEG, whose MakerNote holds a FocusMode of AF-A and
    // no FocusLocation, as the bodies before the ILCE-7RM2 write it.
    for order in ORDERS {
        let file = ilce6000_jpeg(order);
        assert_opens(
            &file.built.bytes,
            &sony_previews(&file, ILCE6000_MAIN),
            &sony_metadata(
                SONY_MAKE,
                ILCE6000_MODEL,
                ILCE6000_MAIN,
                Some(FocusMode::Automatic),
                None,
            ),
            &format!("ILCE-6000, {order:?}"),
        );
    }
}

#[test]
fn an_a100_jpeg_opens_with_its_standard_metadata_and_no_focus_point() {
    // The DSLR-A100's JPEG, with no MPF index, whose MakerNote, after the
    // same header, holds tags of an older layout and no FocusLocation:
    // the standard metadata, the thumbnail and the file, and no point.
    for order in ORDERS {
        let file = a100_jpeg(order);
        let previews = expected(
            &[
                (in_file(&file.built, &file.thumbnail), THUMBNAIL),
                (whole(&file.built), A100_MAIN),
            ],
            Orientation::Rotate90,
        );
        // Its ImageStabilization, 0 as on the A100's own JPEG, gives the
        // stabilization off, and its DynamicRangeOptimizer, 0, the D-Range
        // Optimizer off.
        let metadata = sony_metadata(SONY_MAKE, A100_MODEL, A100_MAIN, None, None);
        let settings = metadata
            .camera_settings()
            .clone()
            .with_stabilization(Stabilization::off())
            .with_dynamic_range_optimization(DRangeOptimizer::Off.into());
        assert_opens(
            &file.built.bytes,
            &previews,
            &metadata.with_camera_settings(settings),
            &format!("A100, {order:?}"),
        );
    }
}

/// The 16-bit number at `at` in `bytes`, in byte order `order`.
fn u16_in(bytes: &[u8], at: u64, order: Order) -> u16 {
    let at = usize::try_from(at).unwrap();
    let pair = [bytes[at], bytes[at + 1]];
    match order {
        Order::Little => u16::from_le_bytes(pair),
        Order::Big => u16::from_be_bytes(pair),
    }
}

/// The 32-bit number at `at` in `bytes`, in byte order `order`.
fn u32_in(bytes: &[u8], at: u64, order: Order) -> u32 {
    let (high, low) = (u16_in(bytes, at, order), u16_in(bytes, at + 2, order));
    match order {
        Order::Little => u32::from(low) << 16 | u32::from(high),
        Order::Big => u32::from(high) << 16 | u32::from(low),
    }
}

/// The value field of the entry of tag `tag` in the IFD that lies at `ifd`
/// in `bytes`, in byte order `order`: for a value stored out of line, its
/// offset.
fn field_in(bytes: &[u8], ifd: u64, order: Order, tag: u16) -> u32 {
    let entry = (0..u64::from(u16_in(bytes, ifd, order)))
        .map(|n| ifd + 2 + 12 * n)
        .find(|&entry| u16_in(bytes, entry, order) == tag)
        .expect("the tag is in the IFD");
    u32_in(bytes, entry + 8, order)
}

/// The four SHORTs at `at` in `bytes`, in byte order `order`.
fn shorts_in(bytes: &[u8], at: u64, order: Order) -> [u16; 4] {
    [0, 2, 4, 6].map(|n| u16_in(bytes, at + n, order))
}

/// A tag of Sony's MakerNote that the JPEG reader does not read, numbered
/// below FocusLocation, so that its value lies right before FocusLocation's
/// in the IFD's values.
const UNREAD_BEFORE_FOCUS: u16 = 0x0010;

#[test]
fn a_sony_makernotes_offsets_count_from_the_exif_segments_tiff_header() {
    // The ILCE-7M3's JPEG, whose MakerNote holds 32 bytes of a tag the
    // reader does not read, just before FocusLocation's value. The Exif
    // segment comes first, so its TIFF header lies 12 bytes into the file,
    // and the offset FocusLocation's entry holds, counted from the file's
    // start, lands 12 bytes early, inside those 32 bytes, where a decoy
    // lies: a FocusLocation of the same frame with another center. Counted
    // from the Exif segment's TIFF header, the point is the camera's; from
    // the file's start it would be the decoy's, and from the MakerNote's
    // own start, as Nikon's count, past the MakerNote, and none.
    let decoy = [3936, 2624, 100, 200];
    for order in ORDERS {
        let mut unread = vec![0; 32];
        unread[20..28].copy_from_slice(&decoy.map(|n| order.u16(n)).concat());
        let file = ilce7m3_jpeg_with(order, SONY_MAKE, ILCE7M3_MAIN, |tiff, ifd| {
            tiff.undefined(ifd, UNREAD_BEFORE_FOCUS, &unread);
        });
        let bytes = &file.built.bytes;
        let base = file.built.exif_tiff(0).start;
        assert_eq!(base, 12, "{order:?}");
        let offset = u64::from(field_in(
            bytes,
            file.makernote_ifd,
            order,
            SONY_FOCUS_LOCATION,
        ));
        assert_eq!(
            shorts_in(bytes, base + offset, order),
            ILCE7M3_FOCUS_LOCATION,
            "{order:?}"
        );
        assert_eq!(shorts_in(bytes, offset, order), decoy, "{order:?}");
        assert_opens(
            bytes,
            &sony_previews(&file, ILCE7M3_MAIN),
            &sony_metadata(
                SONY_MAKE,
                ILCE7M3_MODEL,
                ILCE7M3_MAIN,
                Some(FocusMode::Continuous),
                Some(sony_focus(ILCE7M3_FOCUS_LOCATION)),
            ),
            &format!("{order:?}"),
        );
    }
}

#[test]
fn a_sony_makernote_under_another_makers_make_is_not_read() {
    // The ILCE-7M3's JPEG under other Makes: another maker's, Hasselblad's,
    // whose Sony-built bodies the ARW claim tells apart by a raw file's
    // structure, which a JPEG lacks, and Nikon's, whose reader takes
    // Sony's block for a bare IFD, of Nikon's headerless layout, and finds
    // in its first two bytes, `SO`, a count of thousands of entries. None
    // gives the point. Sony's Make in any case reads it.
    for order in ORDERS {
        for (make, read) in [
            ("Canon", false),
            ("HASSELBLAD", false),
            ("NIKON CORPORATION", false),
            ("SONY", true),
            ("sony", true),
        ] {
            let file = ilce7m3_jpeg_with(order, make, ILCE7M3_MAIN, |_, _| {});
            let focus = read.then(|| sony_focus(ILCE7M3_FOCUS_LOCATION));
            let focus_mode = read.then_some(FocusMode::Continuous);
            assert_opens(
                &file.built.bytes,
                &sony_previews(&file, ILCE7M3_MAIN),
                &sony_metadata(make, ILCE7M3_MODEL, ILCE7M3_MAIN, focus_mode, focus),
                &format!("{make}, {order:?}"),
            );
        }
    }
}

#[test]
fn a_make_longer_than_the_value_cap_costs_a_jpeg_its_make_and_makernote_only() {
    // The ILCE-7M3's JPEG under a Make of `SONY` padded with spaces, as the
    // DSLR-A100 pads its own, to 64 bytes with its NUL, longer than every
    // other value the readers read whole; the MakerNote is read in place.
    // Under a cap of 64 the file reads whole, the point included. Under 63
    // the Make cannot be read, so no maker's reader takes the MakerNote:
    // the file still opens with every preview and every other value.
    let make = format!("{:<63}", "SONY");
    let mut lost = SONY_LOST.to_vec();
    lost.push(MAKE);
    let without_make = with_camera_changed(camera_metadata_without(&lost), |camera| {
        camera.with_recorded_model(ILCE7M3_MODEL)
    })
    .with_image_size(size_of(ILCE7M3_MAIN));
    let whole = sony_metadata(
        SONY_MAKE,
        ILCE7M3_MODEL,
        ILCE7M3_MAIN,
        Some(FocusMode::Continuous),
        Some(sony_focus(ILCE7M3_FOCUS_LOCATION)),
    );
    for order in ORDERS {
        let file = ilce7m3_jpeg_with(order, &make, ILCE7M3_MAIN, |_, _| {});
        let previews = sony_previews(&file, ILCE7M3_MAIN);
        for (cap, metadata) in [(64, &whole), (63, &without_make)] {
            assert_opens_with(
                &Options::new().with_limits(Limits::default().with_max_value_bytes(cap)),
                &file.built.bytes,
                &previews,
                metadata,
                &format!("{cap}, {order:?}"),
            );
        }
    }
}

#[test]
fn a_jpeg_opens_under_a_value_cap_of_zero_and_its_entries_hold_their_values() {
    // A JPEG's format is told by its markers, not its Make, so it opens
    // under any cap. Under a cap of 0 a value its entry holds, such as
    // IFD0's Orientation, one SHORT, is still read, and every other value
    // is refused, such as the Make.
    for order in ORDERS {
        let file = ilce7m3_jpeg(order, ILCE7M3_MAIN);
        let options = Options::new().with_limits(Limits::default().with_max_value_bytes(0));
        let opened = options.from_bytes(&file.built.bytes).unwrap();
        assert_eq!(opened.format(), Format::Jpeg, "{order:?}");
        assert_eq!(opened.metadata().focus(), None, "{order:?}");
        let entries = opened.entries();
        let orientation = entries.entry(Directory::Ifd(0), 0x0112).unwrap();
        let make = entries.entry(Directory::Ifd(0), 0x010F).unwrap();
        assert_eq!(
            opened.read_value(&orientation).unwrap(),
            Value::Short(vec![6]),
            "{order:?}"
        );
        let err = opened.read_value(&make).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{order:?}");
    }
}

#[test]
fn a_damaged_sony_makernote_costs_only_its_focus_point() {
    // The ILCE-7M3's JPEG whose MakerNote IFD counts 200 entries, whose
    // table would run far past the MakerNote's end: the file opens with
    // every value of its Exif segment and every preview, and no point.
    for order in ORDERS {
        let mut file = ilce7m3_jpeg(order, ILCE7M3_MAIN);
        let at = usize::try_from(file.makernote_ifd).unwrap();
        assert_eq!(u16_in(&file.built.bytes, file.makernote_ifd, order), 2);
        file.built.bytes[at..at + 2].copy_from_slice(&order.u16(200));
        assert_opens(
            &file.built.bytes,
            &sony_previews(&file, ILCE7M3_MAIN),
            &sony_metadata(SONY_MAKE, ILCE7M3_MODEL, ILCE7M3_MAIN, None, None),
            &format!("{order:?}"),
        );
    }
}

#[test]
fn a_limit_crossed_inside_the_sony_makernote_costs_its_focus_point_only() {
    // A MakerNote IFD of 12 entries: FocusMode, FocusLocation and 10 more
    // of no meaning, beside an Exif IFD of 11, the most any other IFD of
    // the file holds. With a limit of 12 entries the MakerNote gives its
    // point; with 11 it gives none, and the rest of the file is as without
    // it.
    for order in ORDERS {
        let file = ilce7m3_jpeg_with(order, SONY_MAKE, ILCE7M3_MAIN, |tiff, ifd| {
            for tag in 0x1000..0x100A {
                tiff.undefined(ifd, tag, &[0; 4]);
            }
        });
        assert_eq!(u16_in(&file.built.bytes, file.makernote_ifd, order), 12);
        for (entries, focus) in [(12, Some(sony_focus(ILCE7M3_FOCUS_LOCATION))), (11, None)] {
            // The MakerNote is read whole or not at all: its focus mode
            // goes with its point.
            let focus_mode = focus.map(|_| FocusMode::Continuous);
            assert_opens_with(
                &Options::new().with_limits(Limits::default().with_max_ifd_entries(entries)),
                &file.built.bytes,
                &sony_previews(&file, ILCE7M3_MAIN),
                &sony_metadata(SONY_MAKE, ILCE7M3_MODEL, ILCE7M3_MAIN, focus_mode, focus),
                &format!("{entries} entries, {order:?}"),
            );
        }
    }
}

// Five real files, committed. Four JPEGs of my own Z 9, shot in FX, in DX
// crop mode, in 16:9 crop mode and in pinpoint AF, and the JPEG of frame 4
// of my own D600 session, with every image replaced by a stub JPEG of its
// size and their personal fields zeroed in place, their Exif segment
// otherwise as the camera wrote it (`tests/fixtures/README.md`). They hold
// what the files built in code only imitate: the camera's own Exif segment,
// every tag at the camera's offset, with its MakerNote, IFD1's thumbnail,
// and the MPF list of the images after the main one. They are checked by
// rows of the same kinds as the downloaded samples', from
// `tests/fixtures/`, whether or not the samples are downloaded.
//
// The values below were read from each file's bytes by a walk of its
// structure that shares no code with the reader, with the rules of ADR011,
// ADR014 and ADR015 applied to what it read, and on the D600's the rule
// that places a point named by number from the body's table (ADR018).
// Each focus point is, to the pixel, the point the reader gives on the raw
// file of the same shot, scaled onto the same frame.

/// The previews of each committed JPEG, smallest first: IFD1's thumbnail,
/// then the D600's MakerNote preview, which lies inside its MakerNote, then
/// the images of the MPF list, and the file itself, of its frame header's
/// size, which runs to the end of the file. Every image but the file's
/// own is a stub JPEG of 122 bytes: an MPF image exactly that, and the
/// thumbnail or the MakerNote's preview the stub, then zeros to the length
/// IFD1 or the PreviewIFD declares, which the stripping kept so that no
/// offset moved.
const FIXTURES: &[Sample] = &[
    // The Z 9's FX shot.
    Sample {
        file: support::fixtures::Z9_FX_JPEG,
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 39_876,
                len: 12_786,
                after_eoi: 12_664,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 69_754,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 69_876,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 0,
                len: 69_998,
                after_eoi: 0,
            },
        ],
    },
    // The Z 9's DX shot.
    Sample {
        file: support::fixtures::Z9_DX_JPEG,
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 39_876,
                len: 10_681,
                after_eoi: 10_559,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 69_754,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 69_876,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 5392,
                height: 3592,
                offset: 0,
                len: 69_998,
                after_eoi: 0,
            },
        ],
    },
    // The Z 9's 16:9 shot, stored on its side with Orientation 8, which
    // turns every preview.
    Sample {
        file: support::fixtures::Z9_16X9_JPEG,
        orientation: Orientation::Rotate270,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 39_876,
                len: 11_348,
                after_eoi: 11_226,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 69_754,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 69_876,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 6192,
                height: 3480,
                offset: 0,
                len: 69_998,
                after_eoi: 0,
            },
        ],
    },
    // The Z 9's pinpoint shot, in FX, its previews where the FX shot's
    // are; its thumbnail is shorter.
    Sample {
        file: support::fixtures::Z9_PINPOINT_JPEG,
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 39_876,
                len: 7_745,
                after_eoi: 7_623,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 69_754,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 69_876,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 0,
                len: 69_998,
                after_eoi: 0,
            },
        ],
    },
    // The D600's frame 4, upright: Orientation 1. One image in its MPF
    // list.
    Sample {
        file: support::fixtures::D600_FRAME_4_JPEG,
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 39_456,
                len: 9_130,
                after_eoi: 9_008,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 14_352,
                len: 24_943,
                after_eoi: 24_821,
            },
            Jpeg {
                width: 1632,
                height: 1080,
                offset: 69_754,
                len: 122,
                after_eoi: 0,
            },
            Jpeg {
                width: 6016,
                height: 4016,
                offset: 0,
                len: 69_876,
                after_eoi: 0,
            },
        ],
    },
];

#[test]
fn every_jpeg_fixture_gives_its_previews() {
    check_every(
        FIXTURES,
        |sample| sample.file,
        |sample| check(sample, Format::Jpeg, Folder::Fixtures),
    );
}

#[test]
fn every_jpeg_fixture_opens_alike_from_its_bytes_and_holds_stubs() {
    // What a table's row cannot say: that the file opened from its bytes
    // gives what it gives from its path, and that each preview but the
    // largest reads as the stub of its size, then zeros, and the largest
    // as the whole file.
    check_every(
        FIXTURES,
        |sample| sample.file,
        |sample| {
            let label = sample.file;
            let bytes = support::fixtures::read_fixture(label);
            let file = CameraFile::open(support::fixtures::fixture(label)).unwrap();
            let from_bytes = CameraFile::from_bytes(&bytes).unwrap();
            assert_eq!(file.previews(), from_bytes.previews(), "{label}");
            assert_eq!(file.metadata(), from_bytes.metadata(), "{label}");
            let largest = file.largest_preview().unwrap();
            for preview in file.previews() {
                let size = preview.size();
                let read = file.read_preview(preview).unwrap();
                if *preview == largest {
                    assert_eq!(read, bytes, "{label} {size:?}");
                    continue;
                }
                let stub = jpeg_stub(
                    u16::try_from(size.width).unwrap(),
                    u16::try_from(size.height).unwrap(),
                    0xC0,
                );
                assert_eq!(read[..stub.len()], stub[..], "{label} {size:?}");
                assert!(
                    read[stub.len()..].iter().all(|&byte| byte == 0),
                    "{label} {size:?}"
                );
            }
        },
    );
}

/// The metadata of each committed JPEG. None gives a serial number, a
/// text of who made the picture or a location: the stripping zeroed
/// BodySerialNumber, the MakerNote's SerialNumber, Artist, Copyright and
/// UserComment in place, and the GPS IFD holds only GPSVersionID. None
/// gives a lens's identifier either: the stripping zeroed LensData, its
/// version with it. A JPEG holds no raw data, and its image size is its
/// frame header's.
const FIXTURE_METADATA: &[SampleMetadata] = &[
    // The Z 9's FX shot, the camera's full output, at full size:
    // CropHiSpeed `[11, 8280, 5520, 8280, 5520, 0, 0]` records no crop, so
    // the point is as AFInfo2 records it, the center (4225, 2614) and the
    // area 406 by 406 in the frame of 8256 by 5504, which is the JPEG's own
    // size.
    SampleMetadata {
        file: support::fixtures::Z9_FX_JPEG,
        make: Some(Make::Nikon),
        model: Some("Z 9"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON Z 9"),
        software: Some("Ver.05.30"),
        serial_number: None,
        texts: &[],
        location: None,
        // DateTimeOriginal, SubSecTimeOriginal and OffsetTimeOriginal.
        xmp: None,
        iim: None,
        capture_time: Some("2026-10-22T09:26:56.75-03:00"),
        digitized_time: Some("2026-10-22T09:26:56.75-03:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(64),
        exposure_time: Some((10, 2500)),
        f_number: Some((800, 100)),
        focal_length: Some((700, 10)),
        focal_length_in_35mm_film: Some(70),
        exposure_bias: Some((0, 6)),
        // The lens from the Exif IFD: a LensMake that is empty gives no
        // make, and the LensSerialNumber, empty and then zeroed, no serial
        // number.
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
        raw_size: None,
        image_size: Some((8256, 5504)),
        focus: Some(SampleFocus {
            frame: (8256, 5504),
            center: (4225, 2614),
            size: Some((406, 406)),
            in_focus: Some(true),
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        // raw-files has no table of the Z 9's points.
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
        // The same on the three shots but the color temperature and the
        // image area. From the Exif IFD: aperture priority, matrix
        // metering, a Flash of 0, no flash fired and no mode recorded, and
        // the ColorSpace 1, sRGB, which keeps the MakerNote's out. From the
        // MakerNote: auto white balance, its text `AUTO0`, which Exif's
        // auto agrees with; the color temperature it chose; a recorded zero
        // fine-tuning, `0/4, 0/4`; the electronic shutter; and the image
        // area of the crop. A JPEG has no raw image size, whatever its
        // MakerNote's ImageSizeRAW says.
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(5670),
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
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Tracking), // code 207, detection 2
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Continuous),
            stabilization: Some((true, Some(StabilizationMode::Sport))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::Fine),
            jpeg_compression: Some(JpegCompression::OptimalQuality),
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("VIVID"),
                sharpening: steps(20, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: HDR_OFF,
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
    // The Z 9's DX shot, at full size: CropHiSpeed `[2, 8280, 5520, 5408,
    // 3608, 1436, 956]` records a crop that cuts both sides, so the center
    // (1024, 718) and the area 226 by 258 that AFInfo2 records in the full
    // 8256 by 5504 frame are fractions of the picture, and the reader
    // scales them onto the JPEG's 5392 by 3592, each rounded to the
    // nearest pixel.
    SampleMetadata {
        file: support::fixtures::Z9_DX_JPEG,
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
        capture_time: Some("2026-10-22T09:40:59.19-03:00"),
        digitized_time: Some("2026-10-22T09:40:59.19-03:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(64),
        exposure_time: Some((10, 2000)),
        f_number: Some((800, 100)),
        focal_length: Some((780, 10)),
        focal_length_in_35mm_film: Some(117),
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
        raw_size: None,
        image_size: Some((5392, 3592)),
        focus: Some(SampleFocus {
            frame: (5392, 3592),
            center: (669, 469),
            size: Some((148, 168)),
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
            color_temperature: Some(5300),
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
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::ApsC),
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 1
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Sport))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::Basic),
            jpeg_compression: Some(JpegCompression::SizePriority),
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("VIVID"),
                sharpening: steps(20, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: HDR_OFF,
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
    // The Z 9's 16:9 shot, at the middle size, 6192 by 3480, taken in
    // portrait orientation and stored on its side with Orientation 8.
    // CropHiSpeed `[6, 8280, 5520, 8280, 4656, 0, 432]` records a crop that
    // keeps the width, so the center (878, 4504) that AFInfo2 records in
    // the full 8256 by 5504 frame is a position in that frame. The window
    // of the JPEG's shape in it is 8256 wide and 8256 x 3480 / 6192 = 4640
    // high, whose origin is (5504 - 4640) / 2 = 432 down: the reader moves
    // y back to 4072 and keeps the area, 162 by 178.
    SampleMetadata {
        file: support::fixtures::Z9_16X9_JPEG,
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
        capture_time: Some("2026-10-22T19:17:01.01-03:00"),
        digitized_time: Some("2026-10-22T19:17:01.01-03:00"),
        orientation: Orientation::Rotate270,
        iso: Some(1400),
        exposure_time: Some((10, 200)),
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
        raw_size: None,
        image_size: Some((6192, 3480)),
        focus: Some(SampleFocus {
            frame: (8256, 4640),
            center: (878, 4072),
            size: Some((162, 178)),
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
            color_temperature: Some(6130),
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
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::Wide),
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 1
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Sport))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::Basic),
            jpeg_compression: Some(JpegCompression::SizePriority),
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::LowGainUp),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("VIVID"),
                sharpening: steps(20, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: HDR_OFF,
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
    // The JPEG of the Z 9's pinpoint shot, whose NEF `tests/nef/`
    // checks, in FX at full size: no crop, so the point is as AFInfo2
    // records it, the center (5522, 1847) and the area 162 by 178 in the
    // frame of 8256 by 5504, the JPEG's own size; the area mode is 192
    // under detection method 1, contrast detection, as in the NEF.
    SampleMetadata {
        file: support::fixtures::Z9_PINPOINT_JPEG,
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
        raw_size: None,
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
        shutter_count: true,
        mechanical_shutter_count: true,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        // As the three shots above, but spot metering, Exif's
        // MeteringMode 3, and the color temperature.
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Auto),
            color_temperature: Some(5080),
            fine_tune: Some(SampleFineTune {
                amber_blue: (0, 4),
                green_magenta: (0, 4),
            }),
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
                sync: Some(FlashSync::FrontCurtain),
                compensation: None,
            }),
            shutter: Some(Shutter::Electronic),
            electronic_front_curtain_setting: None,
            image_area: Some(ImageArea::FullFrame),
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Pinpoint), // code 192, detection 1
            af_fine_tune: Some((false, None, None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, Some(StabilizationMode::Sport))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::Basic),
            jpeg_compression: Some(JpegCompression::SizePriority),
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::LowGainUp),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0310",
                name: Some("VIVID"),
                sharpening: steps(20, 4),
                contrast: steps(0, 4),
                saturation: steps(0, 4),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: HDR_OFF,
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
    // The JPEG of frame 4 of the D600 session, the shot whose NEF
    // `tests/nef/` checks, made through the viewfinder with the single
    // point 38, the top of the leftmost column. Its values were read from
    // the file's bytes and the record in the NEF notes, not from the
    // reader.
    SampleMetadata {
        file: support::fixtures::D600_FRAME_4_JPEG,
        make: Some(Make::Nikon),
        model: Some("D600"),
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D600"),
        // The firmware the D600 ran, `Ver.1.04 ` with its space trimmed.
        software: Some("Ver.1.04"),
        // The D600 writes its serial number only in the MakerNote's
        // SerialNumber, which the stripping zeroed in place.
        serial_number: None,
        texts: &[],
        location: None,
        // DateTimeOriginal and SubSecTimeOriginal, with the offset from
        // WorldTime, -180 minutes with daylight saving time off, since the
        // D600 writes no OffsetTimeOriginal: the NEF's capture time.
        xmp: None,
        iim: None,
        capture_time: Some("2026-10-26T13:15:08.10-03:00"),
        digitized_time: Some("2026-10-26T13:15:08.10-03:00"),
        orientation: Orientation::NoTransforms,
        // The NEF's: ISO 2200, 1/40 s at f/4 and 35 mm, 35 mm in 35 mm
        // terms on the full-frame body, with no compensation.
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
        raw_size: None,
        image_size: Some((6016, 4016)),
        // AFInfo2 names point 38 in layout 3, with bit 37 of its mask set,
        // area mode 0 under detection method 0, single point, and a zero
        // frame and area. CropHiSpeed's crop setting, 0, records no crop,
        // so the point is placed from the table in the table's own frame,
        // the JPEG's size: at (1812, 1705), with a box of 164 by 164, as
        // the record in the NEF notes gives it, from a table, and with
        // nothing said of focus, though the in-focus byte reads 0. The list
        // is that point alone, numbered 38, the primary.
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
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: None,
        shots_since_power_up: None,
        menu_settings: None,
        // From the Exif IFD: aperture priority, matrix metering, auto white
        // balance, a Flash of 16, the flash off by the camera's setting and
        // not fired, and the ColorSpace 1, sRGB. From the MakerNote: the
        // white balance text `AUTO1`, which Exif's auto agrees with, and
        // the fine-tuning 0x000B records, no shift, whole steps. The D600
        // writes no ColorTemperatureAuto, ShutterMode or ImageSizeRAW, and
        // CropHiSpeed's crop setting, 0, "off", names no image area, so
        // the area is the D600's sensor format from raw-files' table of
        // bodies, full frame.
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
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // code 0, detection 0
            af_fine_tune: Some((true, Some(0), None)),
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((false, None)),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::Basic),
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::HighGainUp),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0100",
                name: Some("STANDARD"),
                sharpening: steps(7, 1),
                contrast: steps(0, 1),
                saturation: steps(0, 1),
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: HDR_OFF,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Off),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
];

#[test]
fn every_jpeg_fixture_gives_its_metadata() {
    check_fixture_tables(FIXTURES, FIXTURE_METADATA);
    check_every(
        FIXTURE_METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Jpeg, Folder::Fixtures),
    );
}

/// Checks that the JPEG of frame 4 of the D600 session gives the layout
/// of the D600's 39 points, from its table, by the Model, in the table's
/// frame, the JPEG's size, with point 38 where the frame's focus point
/// lies and its box of 164 by 164. The frame's row in
/// [`FIXTURE_METADATA`] checks the focus point and the layout's name.
#[test]
fn the_d600_frame_4_jpegs_layout_has_point_38_at_its_focus_point() {
    let label = support::fixtures::D600_FRAME_4_JPEG;
    let file = CameraFile::open(support::fixtures::fixture(label)).unwrap();
    let layout = file
        .metadata()
        .focus_layout()
        .unwrap_or_else(|| panic!("{label}: no layout"));
    assert_eq!(layout.frame(), size_of((6016, 4016)), "{label}");
    assert_eq!(layout.points().len(), 39, "{label}");
    let layout_38 = layout
        .point(38)
        .unwrap_or_else(|| panic!("{label}: no point 38"));
    assert_eq!(layout_38.center(), Point { x: 1812, y: 1705 }, "{label}");
    assert_eq!(layout_38.size(), size_of((164, 164)), "{label}");
    // The JPEG shows the whole frame, so the layout placed on it is the
    // layout itself.
    let metadata = file.metadata();
    let held = check_placed_layout(label, metadata, size_of((6016, 4016)), Point { x: 0, y: 0 });
    assert_eq!(held, 39, "{label}");
}

/// Checks that the JPEG of frame 4 of the D600 session, its frame header
/// changed to say 4016 by 4016, a square, as an export cut to another
/// shape would, gives no focus point and no layout placed on the picture,
/// since the frame of both has not the picture's shape, while it still
/// gives the layout of the D600's points in the table's frame, by the
/// Model.
#[test]
fn a_d600_jpeg_cut_to_another_shape_gives_no_placed_layout() {
    let label = support::fixtures::D600_FRAME_4_JPEG;
    let mut bytes = support::fixtures::read_fixture(label);
    // The main image's frame header: the first SOF0 to SOF2 marker among
    // the segments that follow the start of image, each skipped by its
    // length.
    let mut at = 2;
    let header = loop {
        let marker = bytes[at + 1];
        if (0xC0..=0xC2).contains(&marker) {
            break at;
        }
        at += 2 + usize::from(u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]));
    };
    // Its height and width, two bytes each, after the marker, the length
    // and the precision.
    assert_eq!(&bytes[header + 5..header + 9], &[0x0F, 0xB0, 0x17, 0x80]);
    bytes[header + 7..header + 9].copy_from_slice(&4016_u16.to_be_bytes());
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let metadata = file.metadata();
    assert_eq!(
        metadata.image_size(),
        Some(size_of((4016, 4016))),
        "{label}"
    );
    assert_eq!(metadata.focus_points(), None, "{label}");
    assert_eq!(metadata.placed_focus_layout(), None, "{label}");
    let layout = metadata
        .focus_layout()
        .unwrap_or_else(|| panic!("{label}: no layout"));
    assert_eq!(layout.frame(), size_of((6016, 4016)), "{label}");
}

/// Checks that the D600 JPEG `label`, of `pixels` as its frame header
/// gives it, shot through the viewfinder in 3D-tracking with point 1,
/// gives that point placed from the D600's table at `center` in `frame`,
/// with its box of 164 by 164, from a table and nothing said of focus,
/// as the primary of a list of that point alone, numbered 1, with the area
/// mode `Tracking`; and the layout of the D600's 39 points in the table's
/// frame. AFInfo2 records area mode 9 under detection method 0, layout
/// code 3, primary point 1 and bit 0 of the mask, and CropHiSpeed records
/// no crop, as in the NEF of the same shot. The layout placed on the
/// picture is the table's moved back by `origin`, in `frame`, holding
/// every point of the D600.
fn check_d600_jpeg_point_1(
    label: &str,
    pixels: (u16, u16),
    (frame, origin): ((u16, u16), Point),
    center: Point,
) {
    let file = CameraFile::open(support::fixtures::fixture(label))
        .unwrap_or_else(|error| panic!("{label}: {error}"));
    assert_eq!(file.format(), Format::Jpeg, "{label}");
    let metadata = file.metadata();
    assert_eq!(
        metadata.camera().recorded_model(),
        Some("NIKON D600"),
        "{label}"
    );
    assert_eq!(metadata.raw_size(), None, "{label}");
    assert_eq!(metadata.image_size(), Some(size_of(pixels)), "{label}");
    let frame = size_of(frame);
    let box_164 = size_of((164, 164));
    let placed = Focus::new(frame, center, FocusOrigin::Table)
        .and_then(|focus| focus.with_size(box_164))
        .ok();
    assert_eq!(metadata.focus(), placed, "{label}");
    let points = FocusPoints::new(frame, FocusOrigin::Table)
        .and_then(|points| {
            points.with_point(FocusPoint::new(center).with_number(1).with_size(box_164))
        })
        .and_then(|points| points.with_primary_index(0))
        .ok();
    assert_eq!(metadata.focus_points(), points.as_ref(), "{label}");
    assert_eq!(
        metadata.camera_settings().focus_area_mode(),
        Some(FocusAreaMode::Tracking),
        "{label}"
    );
    let layout = metadata
        .focus_layout()
        .unwrap_or_else(|| panic!("{label}: no layout"));
    assert_eq!(layout.frame(), size_of((6016, 4016)), "{label}");
    assert_eq!(layout.points().len(), 39, "{label}");
    assert_eq!(
        check_placed_layout(label, metadata, frame, origin),
        39,
        "{label}"
    );
}

/// The Medium JPEG of frame 7856, 4512 by 3008, which I shot with my own
/// D600 on 2026-11-03, shows a window centered in the table's frame, as
/// the D600's record measures it on its NEF's full-size preview
/// (`docs/formats/nef/autofocus-points.md`, section 2.9): point 1, at
/// (3008, 2007) in the table, is placed in that window, less its origin,
/// (3, 5), at (3005, 2002). The JPEG reader keeps the point, since the
/// window has the JPEG's shape within its rounding, where the whole frame
/// has not.
#[test]
fn the_d600_medium_jpeg_gives_point_1_placed_in_its_window() {
    check_d600_jpeg_point_1(
        support::fixtures::D600_7856_MEDIUM_JPEG,
        (4512, 3008),
        ((6010, 4006), Point { x: 3, y: 5 }),
        Point { x: 3005, y: 2002 },
    );
}

/// The Small JPEG of frame 7858, 3008 by 2008, which I shot with my own
/// D600 on 2026-11-03, shows the whole frame at half its size: point 1 is
/// placed in the table's 6016 by 4016 frame, at (3008, 2007), as in the
/// NEF.
#[test]
fn the_d600_small_jpeg_gives_point_1_placed_in_the_tables_frame() {
    check_d600_jpeg_point_1(
        support::fixtures::D600_7858_SMALL_JPEG,
        (3008, 2008),
        ((6016, 4016), Point { x: 0, y: 0 }),
        Point { x: 3008, y: 2007 },
    );
}

// Real files, downloaded: eleven camera-original JPEGs of Wikimedia
// Commons, of five Sony bodies, five Nikon bodies, three of them early
// Coolpix, and a Canon, under CC0, a public-domain dedication, the public
// domain of a US government work or CC BY. They are listed with their licenses,
// their authors and their hashes in `tests/samples.tsv`;
// `scripts/fetch-samples.sh` downloads them. They are too large to commit,
// so a test whose file is absent says so and passes: the suite runs
// offline.
//
// The tables below were generated from each file's bytes, by a walk of its
// segments, its Exif segment's TIFF structure, its MakerNote and its MPF
// list that shares no code with the reader, with the rules of ADR011,
// ADR014 and ADR015 applied to what it read; the software and the focal
// length in 35 mm terms too, from IFD0 and the Exif IFD, and the camera
// settings, from the Exif IFD and the Interoperability IFD.

/// The JPEG samples, each with the previews the reader finds in it,
/// smallest first: IFD1's thumbnail, of 160 by 120 on every file but the
/// D70's, of 128 by 85 in an IFD1 that is also the file's Interoperability
/// IFD; the images of the MPF list after the first, one on the ILCE-7M3,
/// ILCE-7RM2, DSC-RX100M4, ILCE-6000 and G7 X and two on the D5300; the
/// D70's MakerNote preview, of 564 by 372, inside the length the MakerNote
/// declares; and the file itself, of its frame header's size, whose bytes
/// run on past the main image, through the MPF images and, on the
/// ILCE-7M3, the ILCE-7RM2 and the ILCE-6000, through the zeros after the
/// last image. Every file has orientation 1.
const SAMPLES: &[Sample] = &[
    // ILCE-7M3 (Wikimedia Commons Acanthodactylus_erythrurus_2025.jpg)
    Sample {
        file: "sony-ilce-7m3.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 39_172,
                len: 7_574,
                after_eoi: 0,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 7_469_056,
                len: 825_078,
                after_eoi: 0,
            },
            Jpeg {
                width: 3936,
                height: 2624,
                offset: 0,
                len: 8_323_072,
                after_eoi: 28_938,
            },
        ],
    },
    // ILCE-7RM2 (Wikimedia Commons Ulpu_Pajari_puhumassa_vastaanotettuaan_tiedonjulkistamisen_valtionpalkinnon_2.jpg)
    Sample {
        file: "sony-ilce-7rm2.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 38_778,
                len: 9_806,
                after_eoi: 0,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 13_115_392,
                len: 615_548,
                after_eoi: 0,
            },
            Jpeg {
                width: 7952,
                height: 5304,
                offset: 0,
                len: 13_762_560,
                after_eoi: 31_620,
            },
        ],
    },
    // DSC-RX100M4 (Wikimedia Commons 여의도한강공원샛강생태공원문화다리_09.jpg)
    Sample {
        file: "sony-dsc-rx100m4.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 34_646,
                len: 10_107,
                after_eoi: 0,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 7_483_392,
                len: 1_005_576,
                after_eoi: 0,
            },
            Jpeg {
                width: 5472,
                height: 3648,
                offset: 0,
                len: 8_488_968,
                after_eoi: 0,
            },
        ],
    },
    // ILCE-6000 (Wikimedia Commons 140319_MS_Queen_Elizabeth_Kobe_Japan01o.JPG)
    Sample {
        file: "sony-ilce-6000.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 38_466,
                len: 5_872,
                after_eoi: 0,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 7_220_736,
                len: 549_648,
                after_eoi: 0,
            },
            Jpeg {
                width: 6000,
                height: 4000,
                offset: 0,
                len: 7_798_784,
                after_eoi: 28_400,
            },
        ],
    },
    // DSLR-A100 (Wikimedia Commons "Krone"_flag_on_line_5_tram_(2564030031).jpg)
    Sample {
        file: "sony-dslr-a100.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 40_306,
                len: 4_129,
                after_eoi: 0,
            },
            Jpeg {
                width: 3872,
                height: 2592,
                offset: 0,
                len: 4_002_446,
                after_eoi: 0,
            },
        ],
    },
    // NIKON D5300 (Wikimedia Commons "Tours"_French_restaurant_in_Omotesando.JPG)
    Sample {
        file: "nikon-d5300.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 15_872,
                len: 7_745,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 7_301_632,
                len: 35_624,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 7_337_472,
                len: 485_513,
                after_eoi: 0,
            },
            Jpeg {
                width: 6000,
                height: 4000,
                offset: 0,
                len: 7_822_985,
                after_eoi: 0,
            },
        ],
    },
    // NIKON D70 (Wikimedia Commons "Stadswandeling".JPG)
    Sample {
        file: "nikon-d70.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 128,
                height: 85,
                offset: 29_228,
                len: 4_554,
                after_eoi: 0,
            },
            Jpeg {
                width: 564,
                height: 372,
                offset: 2_330,
                len: 26_731,
                after_eoi: 0,
            },
            Jpeg {
                width: 3008,
                height: 2000,
                offset: 0,
                len: 4_178_961,
                after_eoi: 0,
            },
        ],
    },
    // NIKON E800 (Wikimedia Commons MIKI-eki.jpg)
    Sample {
        file: "nikon-e800.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 2_048,
                len: 5_086,
                after_eoi: 0,
            },
            Jpeg {
                width: 1600,
                height: 1200,
                offset: 0,
                len: 415_571,
                after_eoi: 0,
            },
        ],
    },
    // NIKON E900 (Wikimedia Commons Petro_Star_refinery.jpg)
    Sample {
        file: "nikon-e900.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 1_012,
                len: 3_715,
                after_eoi: 0,
            },
            Jpeg {
                width: 1280,
                height: 960,
                offset: 0,
                len: 153_026,
                after_eoi: 0,
            },
        ],
    },
    // NIKON E950 (Wikimedia Commons Starr_020628-0045_Prosopis_pallida.jpg)
    Sample {
        file: "nikon-e950.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 2_048,
                len: 4_813,
                after_eoi: 0,
            },
            Jpeg {
                width: 1600,
                height: 1200,
                offset: 0,
                len: 429_450,
                after_eoi: 0,
            },
        ],
    },
    // Canon PowerShot G7 X (Wikimedia Commons DC-3_OH-LCH_at_EFJM_20160717.jpg)
    Sample {
        file: "canon-powershot-g7x.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 19_456,
                len: 5_325,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 8_156_672,
                len: 510_383,
                after_eoi: 0,
            },
            Jpeg {
                width: 5472,
                height: 3648,
                offset: 0,
                len: 8_667_055,
                after_eoi: 0,
            },
        ],
    },
];

#[test]
fn every_jpeg_sample_opens_with_its_previews() {
    check_every(
        SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Jpeg, Folder::Samples),
    );
}

/// The metadata each JPEG sample must give, in the order of
/// `tests/samples.tsv`, its serial numbers by their shape alone (see
/// [`SampleMetadata`]): the standard tags first (ADR011), then the Nikon
/// MakerNote, read by IFD0's Make, for what they lack, the D5300's serial
/// number, lens range and offset from UTC and the D70's ISO and lens range;
/// no raw size, and the frame header's size as the image size (ADR014). The
/// focus point is the one Sony's MakerNote records, as recorded, on the
/// ILCE-7M3, off center in a frame of its picture's size, and on the
/// ILCE-7RM2, at the center; where there is none, a comment says why. The
/// camera settings are those the Exif IFD records, with, on the Nikon and
/// Sony files, those their MakerNote records: every file gives sRGB, from
/// its Exif ColorSpace; the G7 X records no ExposureProgram and the D5300
/// the ExposureProgram 0, "not defined", so neither gives an exposure
/// program; the D5300 gives the fine-tuning `0, 0` of its 0x000B, while the
/// D70's 0x000B holds one value, which gives none; and neither Nikon file
/// gives a raw image size, since a JPEG holds no raw data. The Sony files
/// but the DSLR-A100's give the fine-tuning `0, 0` and the electronic front
/// curtain setting their MakerNote records, off on the RX100M4 and on on
/// the others, and the white balance mode of its WhiteBalance, shade on the
/// RX100M4, as Exif says too, and auto on the others; the DSLR-A100's
/// MakerNote records none of them. The ILCE-6000, ILCE-7M3 and ILCE-7RM2
/// give the electronic front curtain as the shutter used: their 0x9050,
/// deciphered by a tool written apart from the reader, holds shutter words
/// that are not zero, at their layout's place, beside an exposure time that
/// agrees with Exif's. The RX100M4's layout is not checked. The ILCE-7M3
/// gives auto ISO off: its 0x9401, deciphered by the same tool, holds at
/// its version's place a set ISO that agrees with Exif's ISO 320; no other
/// Sony file writes a version that is read. The settings only a MakerNote
/// records are `None` on the Canon file, since the reader reads no Canon
/// MakerNote.
///
/// The lens's identifier and firmware are read as in a raw file of the
/// same body: LensData's on the D5300 and the D70, and on the Sony files
/// those of their enciphered records, generated by a tool written apart
/// from the reader, or the DSLR-A100's 0xB027.
const METADATA: &[SampleMetadata] = &[
    // ILCE-7M3 (Wikimedia Commons Acanthodactylus_erythrurus_2025.jpg)
    SampleMetadata {
        file: "sony-ilce-7m3.jpg",
        make: Some(Make::Sony),
        model: Some("α7 III"),
        recorded_make: Some("SONY"),
        recorded_model: Some("ILCE-7M3"),
        software: Some("ILCE-7M3 v4.01"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: packet(1, &[XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2025-06-05T10:47:33+01:00"),
        digitized_time: Some("2025-06-05T10:47:33+01:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(320),
        exposure_time: Some((1, 200)),
        f_number: Some((160, 10)),
        focal_length: Some((160, 10)),
        focal_length_in_35mm_film: Some(24),
        exposure_bias: Some((0, 10)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("16mm F1.4 DC DN | Contemporary 017"),
            serial_number: false,
            min_focal_length: Some((160, 10)),
            max_focal_length: Some((160, 10)),
            f_number_at_min_focal_length: Some((14, 10)),
            f_number_at_max_focal_length: Some((14, 10)),
            identifier: Some(LensIdentifier::SonyE(50503)),
            firmware: Some((5, 0)),
            make: None,
            model: None,
            display_name: Some("16mm F1.4 DC DN | Contemporary 017"),
        }),
        raw_size: None,
        image_size: Some((3936, 2624)),
        focus: Some(SampleFocus {
            frame: (3936, 2624),
            center: (1783, 1804),
            size: None,
            in_focus: None,
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: Some(40),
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
                mode: Some(FlashMode::Off),
                red_eye_reduction: false,
                return_light: None,
                source: None,
                control: None,
                sync: None,
                compensation: Some((0, 10)),
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: Some(true),
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Single), // 0x201C 3
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Continuous),
            stabilization: Some((true, None)),
            auto_iso: Some(false),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::ExtraFine),
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: None,
            picture_style: Some(SamplePictureStyle::CreativeStyle {
                name: Some("Standard"),
                contrast: Some(0),
                saturation: Some(0),
                sharpness: Some(0),
            }),
            dynamic_range_optimization: d_range_optimizer(DRangeOptimizer::Auto),
            high_dynamic_range: AUTO_HDR_OFF,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: Some(true),
            multi_frame_noise_reduction: Some(false),
            vignetting_correction: shading_compensation(LensCompensation::Auto),
            distortion_correction: distortion_compensation(LensCompensation::Off),
            chromatic_aberration_compensation: Some(LensCompensation::Auto),
            diffraction_compensation: None,
            scene: None,
        },
    },
    // ILCE-7RM2 (Wikimedia Commons Ulpu_Pajari_puhumassa_vastaanotettuaan_tiedonjulkistamisen_valtionpalkinnon_2.jpg)
    SampleMetadata {
        file: "sony-ilce-7rm2.jpg",
        make: Some(Make::Sony),
        model: Some("α7R II"),
        recorded_make: Some("SONY"),
        recorded_model: Some("ILCE-7RM2"),
        software: Some("ILCE-7RM2 v4.00"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2026-06-08T20:03:02"),
        digitized_time: Some("2026-06-08T20:03:02"),
        orientation: Orientation::NoTransforms,
        iso: Some(5000),
        exposure_time: Some((1, 160)),
        f_number: Some((40, 10)),
        focal_length: Some((1050, 10)),
        focal_length_in_35mm_film: Some(105),
        exposure_bias: Some((0, 10)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("FE 24-105mm F4 G OSS"),
            serial_number: false,
            min_focal_length: Some((240, 10)),
            max_focal_length: Some((1050, 10)),
            f_number_at_min_focal_length: Some((40, 10)),
            f_number_at_max_focal_length: Some((40, 10)),
            identifier: Some(LensIdentifier::SonyE(32805)),
            firmware: Some((1, 3)),
            make: None,
            model: None,
            display_name: Some("FE 24-105mm F4 G OSS"),
        }),
        raw_size: None,
        image_size: Some((7952, 5304)),
        focus: Some(SampleFocus {
            frame: (7952, 5304),
            center: (3976, 2652),
            size: None,
            in_focus: None,
            origin: FocusOrigin::Recorded,
            points: 1,
            primary_number: None,
        }),
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: Some(25),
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
                compensation: Some((0, 10)),
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: Some(true),
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // 0x201C 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: Some((true, None)),
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::Fine),
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: None,
            picture_style: Some(SamplePictureStyle::CreativeStyle {
                name: Some("Standard"),
                contrast: Some(0),
                saturation: Some(0),
                sharpness: Some(0),
            }),
            dynamic_range_optimization: d_range_optimizer(DRangeOptimizer::Auto),
            high_dynamic_range: AUTO_HDR_OFF,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: Some(true),
            multi_frame_noise_reduction: Some(false),
            vignetting_correction: shading_compensation(LensCompensation::Auto),
            distortion_correction: distortion_compensation(LensCompensation::Auto),
            chromatic_aberration_compensation: Some(LensCompensation::Auto),
            diffraction_compensation: None,
            scene: scene_selection(SceneSelection::IntelligentAuto),
        },
    },
    // DSC-RX100M4 (Wikimedia Commons 여의도한강공원샛강생태공원문화다리_09.jpg)
    SampleMetadata {
        file: "sony-dsc-rx100m4.jpg",
        make: Some(Make::Sony),
        model: None,
        recorded_make: Some("SONY"),
        recorded_model: Some("DSC-RX100M4"),
        software: Some("DSC-RX100M4 v2.00"),
        serial_number: None,
        texts: &[Text::Artist, Text::Copyright],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2019-11-19T10:51:00"),
        digitized_time: Some("2019-11-19T10:51:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(80),
        exposure_time: Some((1, 320)),
        f_number: Some((40, 10)),
        focal_length: Some((880, 100)),
        focal_length_in_35mm_film: Some(24),
        exposure_bias: Some((0, 10)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((880, 100)),
            max_focal_length: Some((2570, 100)),
            f_number_at_min_focal_length: Some((18, 10)),
            f_number_at_max_focal_length: Some((28, 10)),
            identifier: None,
            firmware: None,
            make: None,
            model: None,
            display_name: Some("8.8-25.7mm f/1.8-2.8"),
        }),
        raw_size: None,
        image_size: Some((5472, 3648)),
        focus: None, // manual focus
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: false,
        mechanical_shutter_count: false,
        ambient_temperature: None,
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: Some(1),
        shots_since_power_up: None,
        menu_settings: None,
        settings: SampleSettings {
            white_balance_mode: Some(WhiteBalanceMode::Shade),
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
                compensation: Some((0, 10)),
            }),
            shutter: None,
            electronic_front_curtain_setting: Some(false),
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // 0x201C 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Manual),
            stabilization: Some((true, None)),
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: Some(ReleaseMode::Continuous),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: None,
            picture_style: Some(SamplePictureStyle::CreativeStyle {
                name: Some("Standard"),
                contrast: Some(0),
                saturation: Some(0),
                sharpness: Some(0),
            }),
            dynamic_range_optimization: d_range_optimizer(DRangeOptimizer::Auto),
            high_dynamic_range: AUTO_HDR_OFF,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: Some(false),
            multi_frame_noise_reduction: Some(false),
            vignetting_correction: None,
            distortion_correction: None,
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
    // ILCE-6000 (Wikimedia Commons 140319_MS_Queen_Elizabeth_Kobe_Japan01o.JPG)
    SampleMetadata {
        file: "sony-ilce-6000.jpg",
        make: Some(Make::Sony),
        model: Some("α6000"),
        recorded_make: Some("SONY"),
        recorded_model: Some("ILCE-6000"),
        software: Some("ILCE-6000 v1.00"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2014-03-19T07:55:02"),
        digitized_time: Some("2014-03-19T07:55:02"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((1, 200)),
        f_number: Some((80, 10)),
        focal_length: Some((240, 10)),
        focal_length_in_35mm_film: Some(36),
        exposure_bias: Some((-3, 10)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: Some("E 16-70mm F4 ZA OSS"),
            serial_number: false,
            min_focal_length: Some((160, 10)),
            max_focal_length: Some((700, 10)),
            f_number_at_min_focal_length: Some((40, 10)),
            f_number_at_max_focal_length: Some((40, 10)),
            identifier: Some(LensIdentifier::SonyE(32791)),
            firmware: Some((1, 2)),
            make: None,
            model: None,
            display_name: Some("E 16-70mm F4 ZA OSS"),
        }),
        raw_size: None,
        image_size: Some((6000, 4000)),
        focus: None, // no FocusLocation: a point number only (AFPointSelected)
        focus_layout: None,
        placed_focus_layout: None,
        shutter_count: true,
        mechanical_shutter_count: false,
        ambient_temperature: Some(16),
        camera_temperature: None,
        battery_level: None,
        angles: None,
        sequence_number: Some(1),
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
                sync: None,
                compensation: Some((0, 10)),
            }),
            shutter: Some(Shutter::ElectronicFrontCurtain),
            electronic_front_curtain_setting: Some(true),
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // 0x201C 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((true, None)),
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: Some(Bracketing::WhiteBalance),
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: None,
            picture_style: Some(SamplePictureStyle::CreativeStyle {
                name: Some("Landscape"),
                contrast: Some(0),
                saturation: Some(0),
                sharpness: Some(0),
            }),
            dynamic_range_optimization: d_range_optimizer(DRangeOptimizer::Level1),
            high_dynamic_range: AUTO_HDR_OFF,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: Some(true),
            multi_frame_noise_reduction: Some(false),
            vignetting_correction: shading_compensation(LensCompensation::Auto),
            distortion_correction: distortion_compensation(LensCompensation::Off),
            chromatic_aberration_compensation: Some(LensCompensation::Auto),
            diffraction_compensation: None,
            scene: None,
        },
    },
    // DSLR-A100 (Wikimedia Commons "Krone"_flag_on_line_5_tram_(2564030031).jpg)
    SampleMetadata {
        file: "sony-dslr-a100.jpg",
        make: Some(Make::Sony),
        model: None,
        recorded_make: Some("SONY"),
        recorded_model: Some("DSLR-A100"),
        software: Some("DSLR-A100 v1.04"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2008-06-09T15:44:33"),
        digitized_time: Some("2008-06-09T15:44:33"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((1, 640)),
        f_number: Some((80, 10)),
        focal_length: Some((3000, 10)),
        focal_length_in_35mm_film: Some(450),
        exposure_bias: Some((0, 10)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: None,
            max_focal_length: None,
            f_number_at_min_focal_length: None,
            f_number_at_max_focal_length: None,
            identifier: Some(LensIdentifier::SonyA(29)),
            firmware: None,
            make: None,
            model: None,
            display_name: None,
        }),
        raw_size: None,
        image_size: Some((3872, 2592)),
        focus: None, // no FocusLocation: only the A100's Minolta block, which is not read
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
            exposure_program: Some(ExposureProgram::ShutterPriority),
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
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: None,
            af_fine_tune: None,
            focus_mode: None,
            stabilization: Some((false, None)),
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: Some(SamplePictureStyle::CreativeStyle {
                name: Some("None"),
                contrast: None,
                saturation: None,
                sharpness: None,
            }),
            dynamic_range_optimization: d_range_optimizer(DRangeOptimizer::AdvancedAuto),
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
    // NIKON D5300 (Wikimedia Commons "Tours"_French_restaurant_in_Omotesando.JPG)
    SampleMetadata {
        file: "nikon-d5300.jpg",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D5300"),
        software: Some("Ver.1.02"),
        serial_number: Some(SerialShape {
            len: 7,
            digits: true,
        }),
        texts: &[],
        location: None,
        xmp: packet(1, &[XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2018-12-02T12:42:13.30+09:00"),
        digitized_time: Some("2018-12-02T12:42:13.30+09:00"),
        orientation: Orientation::NoTransforms,
        iso: Some(400),
        exposure_time: Some((10, 1250)),
        f_number: Some((56, 10)),
        focal_length: Some((180, 10)),
        focal_length_in_35mm_film: Some(27),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((180, 10)),
            max_focal_length: Some((550, 10)),
            f_number_at_min_focal_length: Some((35, 10)),
            f_number_at_max_focal_length: Some((56, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0xA0, 0x40, 0x2D, 0x53, 0x2C, 0x3C, 0xCA, 0x8E,
            ])),
            firmware: None,
            make: Some(Make::Nikon),
            model: Some("AF-P DX NIKKOR 18-55mm f/3.5-5.6G VR"),
            display_name: Some("Nikon AF-P DX NIKKOR 18-55mm f/3.5-5.6G VR"),
        }),
        raw_size: None,
        image_size: Some((6000, 4000)),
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
            exposure_program: None,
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
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // code 8, detection 0
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Automatic),
            stabilization: Some((true, Some(StabilizationMode::Normal))),
            auto_iso: Some(true),
            exposure_fine_tune: Some((0, 6)),
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::Normal),
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Normal),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::LowGainUp),
            picture_style: Some(SamplePictureStyle::PictureControl {
                version: "0100",
                name: Some("STANDARD"),
                sharpening: AUTO,
                contrast: AUTO,
                saturation: AUTO,
            }),
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            high_dynamic_range: HDR_OFF,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: None,
            distortion_correction: auto_distortion_control(AutoDistortionControl::Off),
            chromatic_aberration_compensation: None,
            diffraction_compensation: None,
            scene: scene_mode("AUTO(FLASH OFF)"),
        },
    },
    // NIKON D70 (Wikimedia Commons "Stadswandeling".JPG)
    SampleMetadata {
        file: "nikon-d70.jpg",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON CORPORATION"),
        recorded_model: Some("NIKON D70"),
        software: Some("Ver.1.02"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2009-06-07T11:52:30"),
        digitized_time: Some("2009-06-07T11:52:30"),
        orientation: Orientation::NoTransforms,
        iso: Some(200),
        exposure_time: Some((10, 2500)),
        f_number: Some((80, 10)),
        focal_length: Some((620, 10)),
        focal_length_in_35mm_film: Some(93),
        exposure_bias: Some((0, 6)),
        lens: Some(SampleLens {
            recorded_make: None,
            recorded_model: None,
            serial_number: false,
            min_focal_length: Some((280, 10)),
            max_focal_length: Some((800, 10)),
            f_number_at_min_focal_length: Some((33, 10)),
            f_number_at_max_focal_length: Some((56, 10)),
            identifier: Some(LensIdentifier::NikonF([
                0x68, 0x42, 0x3C, 0x60, 0x2A, 0x3C, 0x6E, 0x06,
            ])),
            firmware: None,
            make: Some(Make::Nikon),
            model: Some("AF Zoom-Nikkor 28-80mm f/3.3-5.6G"),
            display_name: Some("Nikon AF Zoom-Nikkor 28-80mm f/3.3-5.6G"),
        }),
        raw_size: None,
        image_size: Some((3008, 2000)),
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
            exposure_program: Some(ExposureProgram::Program),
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
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: Some(FocusAreaMode::Auto), // AFInfo 2, dynamic area, closest subject
            af_fine_tune: None,
            focus_mode: Some(FocusMode::Single),
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: Some(ReleaseMode::Single),
            bracketing: Some(Bracketing::Off),
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: Some(JpegQuality::Fine),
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
    // NIKON E800 (Wikimedia Commons MIKI-eki.jpg)
    SampleMetadata {
        file: "nikon-e800.jpg",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON"),
        recorded_model: Some("E800"),
        software: Some("v984-75"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: Some("2007-01-24T16:06:55"),
        digitized_time: Some("2007-01-24T16:06:55"),
        orientation: Orientation::NoTransforms,
        iso: Some(100),
        exposure_time: Some((10, 669)),
        f_number: Some((36, 10)),
        focal_length: Some((78, 10)),
        focal_length_in_35mm_film: None,
        exposure_bias: Some((0, 10)),
        lens: None,
        raw_size: None,
        image_size: Some((1600, 1200)),
        focus: None, // the short-header MakerNote records no point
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
            white_balance_mode: None,
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Program),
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
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: None,
            af_fine_tune: None,
            focus_mode: None,
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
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
    // NIKON E900 (Wikimedia Commons Petro_Star_refinery.jpg)
    SampleMetadata {
        file: "nikon-e900.jpg",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON"),
        recorded_model: Some("E900"),
        software: Some("v88-74"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: None,
        digitized_time: None,
        orientation: Orientation::NoTransforms,
        iso: None,
        exposure_time: Some((1, 118)),
        f_number: Some((71, 10)),
        focal_length: Some((80, 10)),
        focal_length_in_35mm_film: None,
        exposure_bias: Some((0, 10)),
        lens: None,
        raw_size: None,
        image_size: Some((1280, 960)),
        focus: None, // the short-header MakerNote records no point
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
            white_balance_mode: None,
            color_temperature: None,
            fine_tune: None,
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
                sync: None,
                compensation: None,
            }),
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: None,
            focus_area_mode: None,
            af_fine_tune: None,
            focus_mode: None,
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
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
    // NIKON E950 (Wikimedia Commons Starr_020628-0045_Prosopis_pallida.jpg)
    SampleMetadata {
        file: "nikon-e950.jpg",
        make: Some(Make::Nikon),
        model: None,
        recorded_make: Some("NIKON"),
        recorded_model: Some("E950"),
        software: Some("v981-79"),
        serial_number: None,
        texts: &[],
        location: None,
        xmp: None,
        iim: None,
        capture_time: None,
        digitized_time: None,
        orientation: Orientation::NoTransforms,
        iso: Some(80),
        exposure_time: Some((10, 5320)),
        f_number: Some((74, 10)),
        focal_length: Some((72, 10)),
        focal_length_in_35mm_film: None,
        exposure_bias: Some((0, 10)),
        lens: None,
        raw_size: None,
        image_size: Some((1600, 1200)),
        focus: None, // the short-header MakerNote records no point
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
            white_balance_mode: None,
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            fluorescent_lamp: None,
            exposure_program: Some(ExposureProgram::Program),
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
            shutter: None,
            electronic_front_curtain_setting: None,
            image_area: None,
            aps_c_capture_setting: None,
            raw_image_size: None,
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: None,
            af_fine_tune: None,
            focus_mode: None,
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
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
    // Canon PowerShot G7 X (Wikimedia Commons DC-3_OH-LCH_at_EFJM_20160717.jpg)
    SampleMetadata {
        file: "canon-powershot-g7x.jpg",
        make: Some(Make::Canon),
        model: None,
        recorded_make: Some("Canon"),
        recorded_model: Some("Canon PowerShot G7 X"),
        software: None,
        serial_number: None,
        texts: &[],
        location: None,
        xmp: packet(1, &[XMP], UNRATED, &[]),
        iim: None,
        capture_time: Some("2016-07-17T17:30:26"),
        digitized_time: Some("2016-07-17T17:30:26"),
        orientation: Orientation::NoTransforms,
        iso: Some(125),
        exposure_time: Some((1, 200)),
        f_number: Some((40, 10)),
        focal_length: Some((23008, 1000)),
        focal_length_in_35mm_film: None,
        exposure_bias: Some((0, 3)),
        lens: None,
        raw_size: None,
        image_size: Some((5472, 3648)),
        focus: None, // the MakerNote of a maker no reader reads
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
            exposure_program: None,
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
            color_space: Some(ColorSpace::Srgb),
            focus_area_mode: None,
            af_fine_tune: None,
            focus_mode: None,
            stabilization: None,
            auto_iso: None,
            exposure_fine_tune: None,
            release_mode: None,
            bracketing: None,
            daylight_saving_time: None,
            raw_bit_depth: None,
            raw_compression: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: None,
            saturation: None,
            sharpness: None,
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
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
];

#[test]
fn the_dslr_a100s_placeholder_is_recorded_and_gives_no_description() {
    // The one sample JPEG the JPEG notes (section 4) list as writing it.
    check_placeholder_description("sony-dslr-a100.jpg", Format::Jpeg);
}

#[test]
fn every_jpeg_sample_gives_its_metadata() {
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Jpeg, Folder::Samples),
    );
}

#[test]
fn the_sample_list_and_the_tables_of_previews_metadata_and_entries_name_the_same_jpeg_files() {
    // The list is compiled in, so this runs without any download.
    let normal = |file| (file, "normal");
    check_tables(
        "jpeg",
        &[
            (
                "previews",
                SAMPLES.iter().map(|sample| normal(sample.file)).collect(),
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

/// The entries of every camera JPEG sample, each directory in the order the
/// reader finds it with its entries listed and left out, a Nikon or Sony
/// MakerNote's directories after the Exif segment's and before the MP
/// Index. The counts were checked on 9 November 2026 against a walker of my
/// own, written from the TIFF 6.0 and Exif standards and the format notes,
/// which found the same directories with the same number of entries in
/// each, though it lists some in another order.
const ENTRIES: &[SampleEntries] = &[
    SampleEntries {
        file: "sony-ilce-7m3.jpg",
        directories: &[
            ("IFD0", 13, 0),
            ("Exif", 41, 0),
            ("IFD1", 13, 0),
            ("Interop", 2, 0),
            ("GPS", 4, 0),
            ("MakerNote", 102, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (12, 0),
    },
    SampleEntries {
        file: "sony-ilce-7rm2.jpg",
        directories: &[
            ("IFD0", 12, 0),
            ("Exif", 38, 0),
            ("IFD1", 13, 0),
            ("Interop", 2, 0),
            ("MakerNote", 97, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (12, 0),
    },
    SampleEntries {
        file: "sony-dsc-rx100m4.jpg",
        directories: &[
            ("IFD0", 14, 0),
            ("Exif", 37, 0),
            ("IFD1", 15, 0),
            ("Interop", 2, 0),
            ("MakerNote", 93, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (10, 0),
    },
    SampleEntries {
        file: "sony-ilce-6000.jpg",
        directories: &[
            ("IFD0", 12, 0),
            ("Exif", 38, 0),
            ("IFD1", 13, 0),
            ("Interop", 2, 0),
            ("MakerNote", 93, 1),
            ("MP Index", 3, 0),
        ],
        deciphered: (12, 0),
    },
    SampleEntries {
        file: "sony-dslr-a100.jpg",
        directories: &[
            ("IFD0", 12, 0),
            ("Exif", 36, 0),
            ("IFD1", 8, 0),
            ("Interop", 2, 0),
            ("MakerNote", 28, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-d5300.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 41, 0),
            ("IFD1", 7, 0),
            ("Interop", 2, 0),
            ("GPS", 1, 0),
            ("MakerNote", 58, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d70.jpg",
        directories: &[
            ("IFD0", 10, 0),
            ("Exif", 39, 0),
            ("IFD1", 7, 0),
            ("MakerNote", 42, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-e800.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 24, 0),
            ("IFD1", 6, 0),
            ("Interop", 2, 0),
            ("MakerNote", 11, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-e900.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 18, 0),
            ("IFD1", 6, 0),
            ("MakerNote", 5, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-e950.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 24, 0),
            ("IFD1", 6, 0),
            ("Interop", 2, 0),
            ("MakerNote", 11, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-powershot-g7x.jpg",
        directories: &[
            ("IFD0", 13, 0),
            ("Exif", 35, 0),
            ("IFD1", 6, 0),
            ("Interop", 4, 0),
            ("GPS", 1, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (0, 0),
    },
];

#[test]
fn every_samples_entries_are_its_directories_with_their_counts() {
    check_every(ENTRIES, |expected| expected.file, check_entries);
}

#[test]
fn a_makernote_preview_ifd_tag_of_another_shape_is_listed_as_skipped() {
    // A Nikon JPEG whose MakerNote's PreviewIFD tag is not the one LONG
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
            let built = nikon_jpeg(order, MAIN, false, &[], |_, _, _| {}, &block, block.len());
            let file = CameraFile::from_bytes(&built.built.bytes).unwrap();
            let what = format!("{order:?}, {shape}");
            assert_eq!(file.format(), Format::Jpeg, "{what}");
            let entries = file.entries();
            assert!(
                entries.directories().contains(&Directory::MakerNote),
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
fn an_exif_ifd_that_cannot_be_read_is_listed_as_skipped() {
    // IFD0 links to an Exif IFD past the end of the TIFF structure, or to
    // bytes whose count of entries, 0xFFFF, is over the default cap.
    for order in ORDERS {
        for (link, kind) in [
            (0x0010_0000, ErrorKind::Malformed),
            (1024, ErrorKind::LimitExceeded),
        ] {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            builder.ascii(ifd0, MAKE, CAMERA_MAKE);
            builder.long(ifd0, EXIF_IFD, &[link]);
            builder.blob_at(1024, &[0xFF; 32]);
            let built = camera_file(order, false, &builder.build().bytes, &[]);
            let file = CameraFile::from_bytes(&built.bytes).unwrap();
            let what = format!("{order:?}, {link:#X}");
            assert_eq!(file.format(), Format::Jpeg, "{what}");
            let entries = file.entries();
            assert!(entries.in_directory(Directory::Exif).is_empty(), "{what}");
            let [skipped] = entries.skipped_directories() else {
                panic!("{what}: {:?}", entries.skipped_directories());
            };
            // The link counts from the TIFF header, six bytes after the
            // segment's "Exif\0\0".
            let header = built
                .bytes
                .windows(6)
                .position(|window| window == b"Exif\0\0")
                .map(|at| u64::try_from(at + 6).unwrap())
                .expect("an Exif segment");
            assert_eq!(skipped.parent(), Directory::Ifd(0), "{what}");
            assert_eq!(skipped.tag(), Some(EXIF_IFD), "{what}");
            assert_eq!(skipped.offset(), Some(header + u64::from(link)), "{what}");
            assert_eq!(skipped.kind(), kind, "{what}");
        }
    }
}
