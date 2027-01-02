// SPDX-License-Identifier: GPL-3.0-or-later

//! Canon's MakerNote through the public API, in each way a file holds one: a JPEG,
//! a TIFF picture, a DNG that a program merged, a DNG that Adobe's converter made,
//! a CR2 and a CR3. The files are built in code around one MakerNote
//! (`tests/support/canon_files.rs`), so each has to give the same values and the
//! same entries.

mod support;

use raw_files::{
    AfFineTune, AutoLightingOptimizer, Bracketing, CameraFile, CameraSettings, CameraState,
    CanonHdrMode, CanonPictureStyle, CanonPictureStyleKind, ColorSpace, DigitalLensOptimizer,
    Directory, Flash, FlashControl, FlashMode, FlashSource, FocusAreaMode, FocusMode, FocusOrigin,
    FocusPoint, FocusPoints, Format, HighIsoNoiseReduction, HighlightTonePriority, ImageArea,
    JpegQuality, Lens, LensAberrationCorrection, LensIdentifier, LongExposureNoiseReduction,
    Metadata, MultipleExposure, MultipleExposureBlendMode, RawImageSize, ReleaseMode, Shutter,
    SignedRational, SpecialSceneMode, Stabilization, Value, WhiteBalance, WhiteBalanceFineTune,
    WhiteBalanceMode,
};
use support::canon::{EF_NUMBER, Note, RF_NUMBER, SENSOR_INFO, SERIAL, SQUARE, compact, older, rf};
use support::canon_files::{converted_dng, in_every_file, merged_dng};
use support::dng::converted_file;
use support::fraction;
use support::samples::sides;
use support::tiff_builder::{Order, TiffBuilder};

/// A signed fraction, as a test expects it.
fn signed_fraction(numerator: i32, denominator: i32) -> SignedRational {
    SignedRational {
        numerator,
        denominator,
    }
}

/// The lens of 24 to 105 mm that both notes describe, with its name and number.
fn lens(name: &str, identifier: LensIdentifier) -> Lens {
    Lens::default()
        .with_recorded_model(name)
        .with_identifier(identifier)
        .with_min_focal_length(fraction(24, 1))
        .with_max_focal_length(fraction(105, 1))
}

/// The settings of `metadata` without the color space, which goes by the kind of file,
/// and without what the raw data itself records.
fn settings_of(metadata: &Metadata) -> CameraSettings {
    let settings = metadata.camera_settings();
    let mut expected =
        CameraSettings::default().with_white_balance(settings.white_balance().clone());
    macro_rules! copy {
        ($($get:ident $set:ident),*) => {
            $(if let Some(value) = settings.$get() { expected = expected.$set(value); })*
        };
    }
    copy!(
        flash with_flash, shutter with_shutter, image_area with_image_area,
        focus_mode with_focus_mode, focus_area_mode with_focus_area_mode,
        af_fine_tune with_af_fine_tune, stabilization with_stabilization,
        release_mode with_release_mode, bracketing with_bracketing,
        daylight_saving_time with_daylight_saving_time, auto_iso with_auto_iso,
        dynamic_range_optimization with_dynamic_range_optimization,
        highlight_tone_priority with_highlight_tone_priority,
        high_dynamic_range with_high_dynamic_range, hdr_pq with_hdr_pq,
        high_iso_noise_reduction with_high_iso_noise_reduction,
        clarity with_clarity, dual_pixel_raw with_dual_pixel_raw,
        anti_flicker_shooting with_anti_flicker_shooting,
        multiple_exposure with_multiple_exposure,
        vignetting_correction with_vignetting_correction,
        distortion_correction with_distortion_correction,
        chromatic_aberration_correction with_chromatic_aberration_correction,
        digital_lens_optimizer with_digital_lens_optimizer,
        long_exposure_noise_reduction with_long_exposure_noise_reduction,
        jpeg_quality with_jpeg_quality, raw_image_size with_raw_image_size
    );
    if let Some(style) = settings.picture_style() {
        expected = expected.with_picture_style(style.clone());
    }
    if let Some(scene) = settings.scene() {
        expected = expected.with_scene(scene.clone());
    }
    expected
}

/// Checks the values of `note` in every file by `check`, and that every file has the
/// entries of the first with the same values.
fn in_each(note: Note, check: fn(&Metadata, &str)) {
    let mut first: Option<Vec<(u16, Value)>> = None;
    for (name, bytes) in in_every_file(note) {
        let file = CameraFile::from_bytes(&bytes).unwrap();
        check(file.metadata(), name);
        let entries = file.entries().in_directory(Directory::MakerNote);
        let values: Vec<(u16, Value)> = entries
            .iter()
            // Only the CR2 needs one, for the size of its raw data.
            .filter(|entry| entry.tag() != SENSOR_INFO)
            .map(|entry| (entry.tag(), file.read_value(entry).unwrap()))
            .collect();
        assert_eq!(values.len(), first.as_ref().map_or(values.len(), Vec::len));
        assert!(values.len() >= 4, "{name}");
        assert_eq!(
            *first.get_or_insert_with(|| values.clone()),
            values,
            "{name}"
        );
        assert!(file.entries().skipped_directories().is_empty(), "{name}");
        // A CR3 lists the box's directory once, though its reader reads it twice over.
        let listed = file.entries().directories().iter();
        let listed = listed.filter(|&&listed| listed == Directory::MakerNote);
        assert_eq!(listed.count(), 1, "{name}");
    }
}

#[test]
fn an_early_bodys_makernote_gives_the_same_in_every_file() {
    in_each(older, |metadata, name| {
        let camera = metadata.camera();
        let serial = SERIAL.to_string();
        assert_eq!(camera.serial_number(), Some(serial.as_str()), "{name}");
        assert_eq!(camera.owner_name(), Some("Claude Monet"), "{name}");
        let identifier = LensIdentifier::CanonEf(EF_NUMBER);
        let expected = lens("EF24-105mm f/4L IS USM", identifier);
        assert_eq!(metadata.lens(), &expected, "{name}");
        let shown = metadata.lens().display_name();
        assert_eq!(shown.as_deref(), Some("EF24-105mm f/4L IS USM"), "{name}");
        let flash = Flash::fired()
            .with_mode(FlashMode::Fill)
            .with_source(FlashSource::BuiltIn)
            .with_control(FlashControl::Ttl)
            .with_compensation(signed_fraction(1, 3));
        let expected = CameraSettings::default()
            .with_white_balance(WhiteBalance::default().with_mode(WhiteBalanceMode::Daylight))
            .with_focus_mode(FocusMode::Manual)
            .with_auto_iso(false)
            .with_release_mode(ReleaseMode::SelfTimer)
            .with_bracketing(Bracketing::Exposure)
            .with_image_area(ImageArea::FullFrame)
            .with_flash(flash);
        assert_eq!(settings_of(metadata), expected, "{name}");
        assert_eq!(metadata.aspect_crop(), None, "{name}");
        assert_eq!(metadata.camera_state(), &CameraState::default(), "{name}");
    });
}

#[test]
fn an_rf_bodys_makernote_gives_the_same_in_every_file() {
    in_each(rf, |metadata, name| {
        assert_eq!(metadata.camera().serial_number(), None, "{name}");
        assert_eq!(metadata.camera().owner_name(), None, "{name}");
        let identifier = LensIdentifier::CanonRf(RF_NUMBER);
        let expected = lens("RF24-105mm F4 L IS USM", identifier);
        assert_eq!(metadata.lens(), &expected, "{name}");
        let shift = WhiteBalanceFineTune::new(signed_fraction(9, 1), signed_fraction(-4, 1));
        let white_balance = WhiteBalance::default()
            .with_mode(WhiteBalanceMode::ColorTemperature)
            .with_color_temperature(6000)
            .with_fine_tune(shift);
        let flash = Flash::fired()
            .with_mode(FlashMode::Fill)
            .with_source(FlashSource::External)
            .with_control(FlashControl::Ttl)
            .with_compensation(signed_fraction(-5, 3));
        let style = CanonPictureStyle::new(CanonPictureStyleKind::UserDefined2)
            .with_base(CanonPictureStyleKind::Landscape)
            .with_sharpness(4)
            .with_sharpness_fineness(2)
            .with_sharpness_threshold(3)
            .with_contrast(-1)
            .with_saturation(2)
            .with_color_tone(0);
        let mut expected = CameraSettings::default()
            .with_picture_style(style.into())
            .with_white_balance(white_balance)
            .with_shutter(Shutter::Electronic)
            .with_focus_mode(FocusMode::Continuous)
            .with_auto_iso(true)
            .with_focus_area_mode(FocusAreaMode::Auto)
            .with_af_fine_tune(AfFineTune::on().with_value(2))
            .with_stabilization(Stabilization::on())
            .with_release_mode(ReleaseMode::Continuous)
            .with_bracketing(Bracketing::Off)
            .with_daylight_saving_time(true)
            .with_dynamic_range_optimization(AutoLightingOptimizer::High.into())
            .with_highlight_tone_priority(HighlightTonePriority::On)
            .with_high_dynamic_range(CanonHdrMode::off().into())
            .with_hdr_pq(true)
            .with_vignetting_correction(LensAberrationCorrection::On.into())
            .with_distortion_correction(LensAberrationCorrection::Off.into())
            .with_chromatic_aberration_correction(LensAberrationCorrection::On.into())
            .with_digital_lens_optimizer(DigitalLensOptimizer::Standard)
            .with_clarity(-1)
            .with_dual_pixel_raw(true)
            .with_anti_flicker_shooting(true)
            .with_multiple_exposure(
                MultipleExposure::on()
                    .with_blend_mode(MultipleExposureBlendMode::Average)
                    .with_exposure_count(9),
            )
            .with_scene(SpecialSceneMode::Food.into())
            .with_high_iso_noise_reduction(HighIsoNoiseReduction::High)
            .with_long_exposure_noise_reduction(LongExposureNoiseReduction::Auto)
            .with_flash(flash);
        // Its ratio is 1:1. It does not cut the picture of a raw file.
        if let Some(area) = match name {
            "a CR2" | "a CR3" => Some(ImageArea::FullFrame),
            "a JPEG" | "a TIFF picture" => Some(ImageArea::Square),
            _ => None,
        } {
            expected = expected.with_image_area(area);
        }
        // The note says both, and a file has one of the two. A TIFF picture is no JPEG.
        expected = match name {
            "a JPEG" => expected.with_jpeg_quality(JpegQuality::SuperFine),
            "a TIFF picture" => expected,
            _ => expected.with_raw_image_size(RawImageSize::Medium),
        };
        assert_eq!(settings_of(metadata), expected, "{name}");
        let state = CameraState::default()
            .with_camera_temperature(25)
            .with_sequence_number(2)
            .with_roll(fraction(3565, 10))
            .with_pitch(fraction(21, 10));
        assert_eq!(metadata.camera_state(), &state, "{name}");
    });
}

/// Whether the MakerNote names the color space, and whether the ratio's crop is given,
/// go by the kind of file.
#[test]
fn the_color_space_and_the_crop_go_by_the_kind_of_file() {
    let raw = Some(ColorSpace::AdobeRgb);
    // As in `in_every_file`: a JPEG, a TIFF picture, two DNG files, a CR2 and a CR3.
    let expected = [None, None, raw, raw, raw, raw];
    let files = in_every_file(rf);
    for ((name, bytes), expected) in files.iter().zip(expected) {
        let file = CameraFile::from_bytes(bytes).unwrap();
        let metadata = file.metadata();
        let color_space = metadata.camera_settings().color_space();
        assert_eq!(color_space, expected, "{name}");
        let crop = metadata.aspect_crop().map(sides);
        let raw_file = matches!(file.format(), Format::Cr2 | Format::Cr3);
        let square = raw_file.then_some(SQUARE);
        assert_eq!(crop, square, "{name}");
    }
}

/// The time zone of the camera's clock, with the hour of daylight saving time in it
/// already, goes to the two times of every file. The early body records none.
#[test]
fn the_times_take_the_clocks_offset_from_utc_in_every_file() {
    for (note, offset) in [(rf as Note, Some(60)), (older, None)] {
        for (name, bytes) in in_every_file(note) {
            let file = CameraFile::from_bytes(&bytes).unwrap();
            let metadata = file.metadata();
            let times = [metadata.capture_time(), metadata.digitized_time()];
            let offsets = times.map(|time| time.expect("a time").offset_minutes());
            assert_eq!(offsets, [offset; 2], "{name}");
        }
    }
}

#[test]
fn each_file_is_of_its_format() {
    let formats = in_every_file(rf).map(|(_, bytes)| {
        let file = CameraFile::from_bytes(&bytes).unwrap();
        file.format()
    });
    let expected = [
        Format::Jpeg,
        Format::Tiff,
        Format::Dng,
        Format::Dng,
        Format::Cr2,
        Format::Cr3,
    ];
    assert_eq!(formats, expected);
}

#[test]
fn a_dng_reads_the_makernote_under_exifs_tag_where_the_private_data_has_none() {
    let exif_tag = |bytes: &[u8]| {
        let file = CameraFile::from_bytes(bytes).unwrap();
        file.entries().entry(Directory::Exif, 0x927C).is_some()
    };
    assert!(exif_tag(&merged_dng(older)));
    assert!(!exif_tag(&converted_dng(older)));
    // Private data of another writer's holds none.
    let other = TiffBuilder::new(Order::Little);
    let file = support::dng::dng_file_with(other, "Canon", |tiff, ifd0| {
        let (exif, makernote) = (tiff.ifd(), tiff.ifd());
        older(tiff, makernote);
        tiff.byte(ifd0, 0xC634, b"Another writer's bytes, no block")
            .exif(ifd0, exif)
            .undefined_ifd(exif, 0x927C, makernote);
    });
    let file = CameraFile::from_bytes(&file.bytes).unwrap();
    let identifier = file.metadata().lens().identifier();
    assert_eq!(identifier, Some(LensIdentifier::CanonEf(EF_NUMBER)));
}

#[test]
fn the_makernote_in_the_private_data_comes_before_the_one_under_exifs_tag() {
    let bytes = converted_file(Order::Little, &merged_dng(older), |tiff, ifd0, _| {
        let (exif, makernote) = (tiff.ifd(), tiff.ifd());
        rf(tiff, makernote);
        tiff.exif(ifd0, exif).undefined_ifd(exif, 0x927C, makernote);
    });
    let file = CameraFile::from_bytes(&bytes).unwrap();
    assert!(file.entries().entry(Directory::Exif, 0x927C).is_some());
    let identifier = file.metadata().lens().identifier();
    assert_eq!(identifier, Some(LensIdentifier::CanonEf(EF_NUMBER)));
}

/// The points of `metadata`: their frame, each center with its area, and the index of the
/// primary.
fn points(metadata: &Metadata) -> Option<(String, Vec<String>, Option<usize>)> {
    let list = metadata.focus_points()?;
    assert_eq!(list.origin(), FocusOrigin::Recorded);
    let shown = |point: &FocusPoint| {
        assert_eq!((point.in_focus(), point.number()), (Some(true), None));
        format!("{} at {}", point.size().unwrap(), point.center())
    };
    let shown = list.points().iter().map(shown).collect();
    Some((list.frame().to_string(), shown, list.primary_index()))
}

/// The size of the picture of each file of [`in_every_file`], in its order, and whether it
/// has the shape of 6000 by 4000, to within a pixel.
const PICTURES: [(&str, bool); 6] = [
    ("640x480", false),
    ("16x10", true),
    ("16x12", false),
    ("16x12", false),
    ("6000x4000", true),
    ("6000x4000", true),
];

#[test]
fn the_focus_points_are_given_where_their_frame_fits_the_picture() {
    for ((name, bytes), (size, fits)) in in_every_file(rf).into_iter().zip(PICTURES) {
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let metadata = file.metadata();
        assert_eq!(metadata.image_size().unwrap().to_string(), size, "{name}");
        let expected = fits.then(|| {
            let areas = ["360x300 at (3390, 976)", "360x300 at (3780, 976)"];
            (
                "6000x4000".to_owned(),
                areas.map(str::to_owned).to_vec(),
                None,
            )
        });
        assert_eq!(points(metadata), expected, "{name}");
        // Two areas are in focus, and nothing says which is the primary.
        assert_eq!(
            metadata.focus_points().and_then(FocusPoints::primary_focus),
            None,
            "{name}"
        );
    }
}

#[test]
fn a_compacts_focus_point_is_the_primary_it_names() {
    let bytes = support::canon_files::cr3(compact);
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let areas = ["600x492 at (3600, 1508)", "600x492 at (4200, 1508)"];
    let expected = (
        "6000x4000".to_owned(),
        areas.map(str::to_owned).to_vec(),
        Some(1),
    );
    let metadata = file.metadata();
    assert_eq!(points(metadata), Some(expected));
    let focus = metadata
        .focus_points()
        .and_then(FocusPoints::primary_focus)
        .unwrap();
    assert_eq!(focus.center().to_string(), "(4200, 1508)");
    assert_eq!(focus.in_focus(), Some(true));
    assert_eq!(focus.origin(), FocusOrigin::Recorded);
}
