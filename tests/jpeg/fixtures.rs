// SPDX-License-Identifier: GPL-3.0-or-later

//! The previews and the metadata that the committed JPEGs must give.
//! `every_jpeg_fixture_gives_its_previews` and
//! `every_jpeg_fixture_gives_its_metadata` check them.

use raw_files::{
    ActiveDLighting, AutoDistortionControl, Bracketing, ColorSpace, Contrast, ExposureProgram,
    FlashMode, FlashSync, FocusAreaMode, FocusMode, FocusOrigin, GainControl,
    HighIsoNoiseReduction, ImageArea, JpegCompression, JpegQuality, Make, MeteringMode,
    Orientation, ReleaseMode, Saturation, SceneCaptureType, Sharpness, Shutter, StabilizationMode,
    VignetteControl, WhiteBalanceMode,
};

use crate::support;
use crate::support::samples::{
    HDR_OFF, Jpeg, Sample, SampleFineTune, SampleFlash, SampleFocus, SampleLens, SampleMetadata,
    SamplePictureStyle, SamplePlacedLayout, SampleSettings, active_d_lighting,
    auto_distortion_control, steps, vignette_control,
};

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
pub(crate) const FIXTURES: &[Sample] = &[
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

/// The metadata of each committed JPEG. None gives a serial number, a
/// text of who made the picture or a location: the stripping zeroed
/// BodySerialNumber, the MakerNote's SerialNumber, Artist, Copyright and
/// UserComment in place, and the GPS IFD holds only GPSVersionID. None
/// gives a lens's identifier either: the stripping zeroed LensData, its
/// version with it. A JPEG holds no raw data, and its image size is its
/// frame header's.
pub(crate) const FIXTURE_METADATA: &[SampleMetadata] = &[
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            dual_pixel_raw: None,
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
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: HDR_OFF,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            dual_pixel_raw: None,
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
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: HDR_OFF,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            dual_pixel_raw: None,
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
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: HDR_OFF,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            dual_pixel_raw: None,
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
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: HDR_OFF,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Normal),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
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
            has_primary: true,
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
            anti_flicker_shooting: None,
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
            multiple_exposure: None,
            daylight_saving_time: Some(false),
            raw_bit_depth: None,
            raw_compression: None,
            dual_pixel_raw: None,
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
            clarity: None,
            dynamic_range_optimization: active_d_lighting(ActiveDLighting::Auto),
            highlight_tone_priority: None,
            high_dynamic_range: HDR_OFF,
            hdr_pq: None,
            high_iso_noise_reduction: Some(HighIsoNoiseReduction::Normal),
            long_exposure_noise_reduction: None,
            multi_frame_noise_reduction: None,
            vignetting_correction: vignette_control(VignetteControl::Off),
            distortion_correction: auto_distortion_control(AutoDistortionControl::On),
            chromatic_aberration_correction: None,
            digital_lens_optimizer: None,
            diffraction_compensation: None,
            scene: None,
        },
    },
];
