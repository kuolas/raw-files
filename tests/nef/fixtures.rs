// SPDX-License-Identifier: GPL-3.0-or-later

//! The previews and the metadata that the committed NEF files must give.
//! `every_nikon_fixture_gives_its_previews` and
//! `every_nikon_fixture_gives_its_metadata` check them.

use raw_files::{
    ActiveDLighting, Bracketing, ColorSpace, Contrast, ExposureProgram, FlashMode, FocusAreaMode,
    FocusMode, FocusOrigin, GainControl, HighIsoNoiseReduction, ImageArea, Make, MeteringMode,
    Orientation, RawCompression, RawImageSize, ReleaseMode, Saturation, SceneCaptureType,
    Sharpness, Shutter, VignetteControl, WhiteBalanceMode,
};

use crate::support;
use crate::support::samples::{
    Jpeg, Sample, SampleFineTune, SampleFlash, SampleFocus, SampleLens, SampleMetadata,
    SamplePlacedLayout, SampleSettings, active_d_lighting, vignette_control,
};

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
pub(crate) const FIXTURES: &[Sample] = &[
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

/// The metadata of each committed NEF. None gives a serial number, a
/// text of who made the picture or a location: the stripping removed
/// BodySerialNumber and the MakerNote's SerialNumber, and the files hold
/// no such text and no GPS IFD.
/// None gives a lens's identifier either: the stripping removed LensData.
pub(crate) const FIXTURE_METADATA: &[SampleMetadata] = &[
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: None,
            dual_pixel_raw: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: None,
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: None,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: None,
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: None,
            dual_pixel_raw: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::NoAdjustment),
            picture_style: None,
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: None,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: None,
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: None,
            dual_pixel_raw: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(true),
            gain_control: Some(GainControl::LowGainUp),
            picture_style: None,
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: None,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: None,
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: Some(14),
            raw_compression: Some(RawCompression::Lossless),
            dual_pixel_raw: None,
            jpeg_quality: None,
            jpeg_compression: None,
            contrast: Some(Contrast::Normal),
            saturation: Some(Saturation::Normal),
            sharpness: Some(Sharpness::Hard),
            scene_capture_type: Some(SceneCaptureType::Standard),
            custom_rendered: Some(false),
            gain_control: Some(GainControl::HighGainUp),
            picture_style: None,
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: None,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Off),
            distortion_correction: None,
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
];
