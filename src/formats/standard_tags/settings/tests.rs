// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::read;
use super::super::testing::{metadata_of, read_bytes, too_long, too_long_of};
use super::*;
use crate::containers::tiff::tags::*;
use crate::containers::tiff::{Block, walk};
use crate::error::ErrorKind;
use crate::formats::testing;
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::metadata::camera::Camera;
use crate::metadata::exposure::Exposure;
use crate::testing::{FAR, FailsFar, fraction};
use crate::tiff_builder::{ASCII, IfdId, Order, RawValue, SHORT, TiffBuilder};
use std::io::Cursor;

/// The InteroperabilityVersion, a tag of the Interoperability IFD the
/// reader does not read, which cameras write beside the InteropIndex:
/// it keeps the IFD from being empty, which would be damage, in the
/// tests that leave the index out.
const INTEROP_VERSION: u16 = 0x0002;

/// The camera settings read from a file whose Exif IFD holds the
/// ExposureTime 1/320 s, so that it is never empty, and what `build`
/// adds, given the builder and the Exif IFD's ID.
fn settings(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> CameraSettings {
    let (mut src, tree) = testing::file(|builder, ifd| {
        let exif = builder.ifd();
        builder
            .exif(ifd, exif)
            .rational(exif, EXPOSURE_TIME, &[(10, 3200)]);
        build(builder, exif);
    });
    read(&mut src, &tree).unwrap().metadata.camera_settings
}

/// The camera settings of [`settings`]'s file with the one SHORT `code`
/// in tag `tag` of its Exif IFD.
fn settings_of(tag: u16, code: u16) -> CameraSettings {
    settings(|builder, exif| {
        builder.short(exif, tag, &[code]);
    })
}

#[test]
fn every_exposure_program_exif_defines_gives_its_program() {
    let named = [
        (1, ExposureProgram::Manual),
        (2, ExposureProgram::Program),
        (3, ExposureProgram::AperturePriority),
        (4, ExposureProgram::ShutterPriority),
        (5, ExposureProgram::Creative),
        (6, ExposureProgram::Action),
        (7, ExposureProgram::Portrait),
        (8, ExposureProgram::Landscape),
    ];
    for (code, program) in named {
        let read = settings_of(EXPOSURE_PROGRAM, code);
        assert_eq!(read.exposure_program, Some(program), "{code}");
    }
}

#[test]
fn an_exposure_program_exif_does_not_define_is_none() {
    // 0 is Exif's "not defined", as on recent Z bodies' samples; 9 is
    // the "bulb" that ExifTool's documentation lists and Exif does not
    // define.
    for code in [0, 9, 10, 255, 65535] {
        let read = settings_of(EXPOSURE_PROGRAM, code);
        assert_eq!(read.exposure_program, None, "{code}");
    }
}

#[test]
fn every_metering_mode_exif_defines_gives_its_mode() {
    let named = [
        (1, MeteringMode::Average),
        (2, MeteringMode::CenterWeighted),
        (3, MeteringMode::Spot),
        (4, MeteringMode::MultiSpot),
        (5, MeteringMode::MultiSegment),
        (6, MeteringMode::Partial),
        (255, MeteringMode::Other),
    ];
    for (code, mode) in named {
        let read = settings_of(METERING_MODE, code);
        assert_eq!(read.metering_mode, Some(mode), "{code}");
    }
}

#[test]
fn a_metering_mode_exif_does_not_define_is_none() {
    // 0 is Exif's "unknown".
    for code in [0, 7, 254, 256, 65535] {
        let read = settings_of(METERING_MODE, code);
        assert_eq!(read.metering_mode, None, "{code}");
    }
}

#[test]
fn a_flash_gives_whether_it_fired_and_its_mode() {
    let fired = |mode| Some(with_mode(Flash::fired(), mode));
    let not_fired = |mode| Some(with_mode(Flash::not_fired(), mode));
    let cases = [
        // Values of the public samples, the return light aside: the
        // Z 9's and many more, and most Sony bodies'.
        (0x00, not_fired(None)),
        (0x10, not_fired(Some(FlashMode::Off))),
        // Each mode, fired and not.
        (0x01, fired(None)),
        (0x08, not_fired(Some(FlashMode::Fill))),
        (0x09, fired(Some(FlashMode::Fill))),
        (0x11, fired(Some(FlashMode::Off))),
        (0x18, not_fired(Some(FlashMode::Auto))),
        (0x19, fired(Some(FlashMode::Auto))),
    ];
    for (bits, flash) in cases {
        assert_eq!(settings_of(FLASH, bits).flash, flash, "{bits:#06X}");
    }
}

/// `flash` with the mode `mode`, when there is one.
fn with_mode(flash: Flash, mode: Option<FlashMode>) -> Flash {
    match mode {
        Some(mode) => flash.with_mode(mode),
        None => flash,
    }
}

#[test]
fn a_flash_gives_its_return_light_by_bits_1_and_2() {
    let fill = Flash::fired().with_mode(FlashMode::Fill);
    let cases = [
        // The D750's and the D810's, fired with the return light
        // detected; the D100's, the same without a mode; and the
        // D3200's JPEGs', not detected.
        (0x0F, Some(fill.with_return_light(true))),
        (0x07, Some(Flash::fired().with_return_light(true))),
        (0x0D, Some(fill.with_return_light(false))),
        // 0, no detection function, and the reserved 1 give none.
        (0x09, Some(fill)),
        (0x0B, Some(fill)),
        // A flash that did not fire sent no light back, whatever the
        // bits say.
        (0x04, Some(Flash::not_fired())),
        (0x06, Some(Flash::not_fired())),
        (0x14, Some(Flash::not_fired().with_mode(FlashMode::Off))),
    ];
    for (bits, flash) in cases {
        assert_eq!(settings_of(FLASH, bits).flash, flash, "{bits:#06X}");
    }
}

#[test]
fn a_flash_gives_red_eye_reduction_by_bit_6() {
    let cases = [
        // Fired, compulsory, red-eye reduction: as on Canon JPEGs.
        (
            0x49,
            Flash::fired()
                .with_mode(FlashMode::Fill)
                .with_red_eye_reduction(true),
        ),
        // Fired in auto mode, red-eye reduction: as on Fujifilm JPEGs.
        (
            0x59,
            Flash::fired()
                .with_mode(FlashMode::Auto)
                .with_red_eye_reduction(true),
        ),
        // Alone, and as every defined bit but bit 5.
        (0x40, Flash::not_fired().with_red_eye_reduction(true)),
        (
            0x5F,
            Flash::fired()
                .with_mode(FlashMode::Auto)
                .with_red_eye_reduction(true)
                .with_return_light(true),
        ),
    ];
    for (bits, flash) in cases {
        let read = settings_of(FLASH, bits).flash;
        assert_eq!(read, Some(flash), "{bits:#06X}");
        // The same value with bit 6 clear reads as off.
        let clear = settings_of(FLASH, bits & !0x40).flash;
        assert_eq!(
            clear,
            Some(flash.with_red_eye_reduction(false)),
            "{bits:#06X}"
        );
    }
}

#[test]
fn a_camera_without_a_flash_function_has_a_flash_that_did_not_fire_with_no_mode() {
    // Bit 5 alone, and with each mode, the return light and red-eye
    // reduction, which it leaves unread.
    for bits in [0x20, 0x28, 0x30, 0x38, 0x26, 0x60, 0x7E] {
        assert_eq!(
            settings_of(FLASH, bits).flash,
            Some(Flash::not_fired()),
            "{bits:#06X}"
        );
    }
}

#[test]
fn a_flash_that_contradicts_itself_or_sets_a_reserved_bit_is_none() {
    // A flash that fired on a camera without a flash function: alone,
    // with a mode, and as every defined bit (0x7F).
    for bits in [0x21, 0x39, 0x7F] {
        assert_eq!(settings_of(FLASH, bits).flash, None, "{bits:#06X}");
    }
    // Each reserved bit, 7 to 15, alone and beside a sound value.
    for bit in 7..16 {
        for sound in [0x00, 0x10, 0x0F] {
            let bits = sound | 1 << bit;
            assert_eq!(settings_of(FLASH, bits).flash, None, "{bits:#06X}");
        }
    }
}

/// The white balance mode read from [`settings`]'s file with the
/// WhiteBalance `white_balance` and the LightSource `light`, each one
/// SHORT when `Some`.
fn white_balance(white_balance: Option<u16>, light: Option<u16>) -> Option<WhiteBalanceMode> {
    settings(|builder, exif| {
        if let Some(code) = white_balance {
            builder.short(exif, WHITE_BALANCE, &[code]);
        }
        if let Some(code) = light {
            builder.short(exif, LIGHT_SOURCE, &[code]);
        }
    })
    .white_balance
    .mode
}

#[test]
fn an_auto_white_balance_is_auto_whatever_the_light_source() {
    for light in [None, Some(0), Some(1), Some(11), Some(17), Some(255)] {
        assert_eq!(
            white_balance(Some(0), light),
            Some(WhiteBalanceMode::Auto),
            "{light:?}"
        );
    }
}

#[test]
fn a_manual_white_balance_is_the_mode_its_light_source_names() {
    let named = [
        (1, WhiteBalanceMode::Daylight),
        (9, WhiteBalanceMode::Daylight),
        (10, WhiteBalanceMode::Cloudy),
        (11, WhiteBalanceMode::Shade),
        (3, WhiteBalanceMode::Tungsten),
        (24, WhiteBalanceMode::Tungsten),
        (2, WhiteBalanceMode::Fluorescent),
        (12, WhiteBalanceMode::Fluorescent),
        (13, WhiteBalanceMode::Fluorescent),
        (14, WhiteBalanceMode::Fluorescent),
        (15, WhiteBalanceMode::Fluorescent),
        (16, WhiteBalanceMode::Fluorescent),
        (4, WhiteBalanceMode::Flash),
    ];
    for (light, mode) in named {
        assert_eq!(white_balance(Some(1), Some(light)), Some(mode), "{light}");
    }
    // Every other code: 0, "unknown", the standard lights 17 to 23,
    // the light sources and LEDs 25 to 34, 255, "other", and codes
    // Exif does not define.
    let others = (0..=40).chain([254, 255, 256, 65535]);
    for light in others.filter(|light| named.iter().all(|&(code, _)| code != *light)) {
        assert_eq!(white_balance(Some(1), Some(light)), None, "{light}");
    }
}

#[test]
fn a_manual_white_balance_without_a_light_source_it_can_read_is_none() {
    assert_eq!(white_balance(Some(1), None), None);
    let read = settings(|builder, exif| {
        builder.short(exif, WHITE_BALANCE, &[1]);
        builder.long(exif, LIGHT_SOURCE, &[11]);
    });
    assert_eq!(read.white_balance.mode, None);
}

#[test]
fn a_white_balance_exif_does_not_define_or_none_is_none() {
    for code in [2, 255, 65535] {
        assert_eq!(white_balance(Some(code), Some(11)), None, "{code}");
    }
    // A LightSource alone says nothing of the white balance.
    assert_eq!(white_balance(None, Some(11)), None);
}

/// The kind of fluorescent lamp read from [`settings`]'s file with the
/// WhiteBalance `white_balance` and the LightSource `light`, each one
/// SHORT when `Some`.
fn lamp(white_balance: Option<u16>, light: Option<u16>) -> Option<FluorescentLamp> {
    settings(|builder, exif| {
        if let Some(code) = white_balance {
            builder.short(exif, WHITE_BALANCE, &[code]);
        }
        if let Some(code) = light {
            builder.short(exif, LIGHT_SOURCE, &[code]);
        }
    })
    .white_balance
    .fluorescent_lamp
}

#[test]
fn each_fluorescent_light_source_gives_its_lamp() {
    let lamps = [
        (12, FluorescentLamp::Daylight),
        (13, FluorescentLamp::DayWhite),
        (14, FluorescentLamp::CoolWhite),
        (15, FluorescentLamp::White),
        (16, FluorescentLamp::WarmWhite),
    ];
    // Under a manual white balance, as the frames shot under each lamp
    // record it.
    for (light, lamp_read) in lamps {
        assert_eq!(lamp(Some(1), Some(light)), Some(lamp_read), "{light}");
    }
    // Every other code: 2, a fluorescent lamp of no named kind, 11,
    // shade, 17, standard light A, and the rest.
    let others = (0..=40).chain([255, 65535]);
    for light in others.filter(|light| !(12..=16).contains(light)) {
        assert_eq!(lamp(Some(1), Some(light)), None, "{light}");
    }
    assert_eq!(lamp(Some(1), None), None);
}

#[test]
fn a_white_balance_other_than_manual_gives_no_lamp() {
    // Under auto, under a code Exif does not define and without a
    // WhiteBalance, LightSource records no setting: as for the mode.
    for white_balance in [Some(0), Some(2), None] {
        for light in 12..=16 {
            assert_eq!(
                lamp(white_balance, Some(light)),
                None,
                "{white_balance:?}, {light}"
            );
        }
    }
}

#[test]
fn a_light_source_of_another_type_gives_no_lamp() {
    let read = settings(|builder, exif| {
        builder.short(exif, WHITE_BALANCE, &[1]);
        builder.long(exif, LIGHT_SOURCE, &[14]);
    });
    assert_eq!(read.white_balance.fluorescent_lamp, None);
}

/// What the InteropIndex of [`color_space`]'s file is.
#[derive(Clone, Copy, Debug)]
enum Index {
    /// No Interoperability IFD at all.
    NoIfd,
    /// An Interoperability IFD without an InteropIndex.
    Missing,
    /// This text, as ASCII with the NUL the builder adds.
    Text(&'static str),
    /// These bytes, of type UNDEFINED.
    Undefined(&'static [u8]),
}

/// The color space read from [`settings`]'s file with the ColorSpace
/// `code`, one SHORT, when `Some`, and the Interoperability IFD
/// `index` says, which holds the InteroperabilityVersion too.
fn color_space(code: Option<u16>, index: Index) -> Option<ColorSpace> {
    settings(|builder, exif| {
        if let Some(code) = code {
            builder.short(exif, COLOR_SPACE, &[code]);
        }
        if matches!(index, Index::NoIfd) {
            return;
        }
        let interop = builder.ifd();
        builder
            .interop(exif, interop)
            .undefined(interop, INTEROP_VERSION, b"0100");
        match index {
            Index::NoIfd | Index::Missing => {}
            Index::Text(text) => {
                builder.ascii(interop, INTEROP_INDEX, text);
            }
            Index::Undefined(bytes) => {
                builder.undefined(interop, INTEROP_INDEX, bytes);
            }
        }
    })
    .color_space
}

#[test]
fn a_color_space_of_srgb_is_srgb_whatever_the_index() {
    // `R98` beside it, as on 39 of the public samples; no index, as
    // on two; and `R03`, which does not overrule it.
    for index in [
        Index::Text("R98"),
        Index::NoIfd,
        Index::Missing,
        Index::Text("R03"),
    ] {
        assert_eq!(
            color_space(Some(1), index),
            Some(ColorSpace::Srgb),
            "{index:?}"
        );
    }
}

#[test]
fn an_uncalibrated_color_space_with_the_dcf_option_files_index_is_adobe_rgb() {
    // As on the public A900 and DSC-R1 samples. The index is text,
    // cleaned as every text is, so the spaces that pad it are dropped.
    for text in ["R03", "R03 ", " R03  "] {
        assert_eq!(
            color_space(Some(65535), Index::Text(text)),
            Some(ColorSpace::AdobeRgb),
            "{text:?}"
        );
    }
}

#[test]
fn an_uncalibrated_color_space_without_the_dcf_option_files_index_is_none() {
    let cases = [
        // Another index, an empty one, as on the public DSLR-A100
        // sample, or one that is not exactly `R03`.
        Index::Text("R98"),
        Index::Text(""),
        Index::Text("r03"),
        Index::Text("R030"),
        Index::Text("R0 3"),
        // An index of the wrong type, none, and no Interoperability
        // IFD, as on a JPEG a program rewrote.
        Index::Undefined(b"R03\0"),
        Index::Missing,
        Index::NoIfd,
    ];
    for index in cases {
        assert_eq!(color_space(Some(65535), index), None, "{index:?}");
    }
}

#[test]
fn the_index_alone_or_beside_an_undefined_color_space_is_none() {
    // No ColorSpace, as in every Nikon raw file checked, and codes Exif
    // does not define: `R03` does not make them Adobe RGB.
    for code in [None, Some(0), Some(2), Some(65534)] {
        assert_eq!(color_space(code, Index::Text("R03")), None, "{code:?}");
    }
}

#[test]
fn the_index_is_read_from_the_interoperability_ifd_alone() {
    // Tag 0x0001 means the InteropIndex only there: in the Exif IFD it
    // is not read.
    let read = settings(|builder, exif| {
        builder
            .short(exif, COLOR_SPACE, &[65535])
            .ascii(exif, INTEROP_INDEX, "R03");
    });
    assert_eq!(read.color_space, None);
}

#[test]
fn the_index_is_read_from_an_interoperability_ifd_that_is_also_ifd1() {
    // The Nikon D70's layout: IFD0's next-IFD pointer and the Exif
    // IFD's Interoperability IFD tag both lead to IFD1, which the walk
    // keeps in the chain. Its InteropIndex is still read.
    for (code, expected) in [(65535, ColorSpace::AdobeRgb), (1, ColorSpace::Srgb)] {
        let (mut src, tree) = testing::file(|builder, ifd0| {
            let (exif, ifd1) = (builder.ifd(), builder.ifd());
            builder
                .exif(ifd0, exif)
                .short(exif, COLOR_SPACE, &[code])
                .next(ifd0, Some(ifd1))
                .interop(exif, ifd1)
                .undefined(ifd1, INTEROP_VERSION, b"0100")
                .ascii(ifd1, INTEROP_INDEX, "R03");
        });
        // IFD0, the Exif IFD and IFD1, which is not also placed as an
        // Interoperability IFD: the Exif IFD alone holds no image.
        assert_eq!(tree.iter().count(), 3);
        let no_image = tree.iter().filter(|(link, _)| link.holds_no_image());
        assert_eq!(no_image.count(), 1);
        let read = read(&mut src, &tree).unwrap().metadata.camera_settings;
        assert_eq!(read.color_space, Some(expected), "{code}");
    }
}

/// The settings of [`full_settings_except`]'s file, each one SHORT:
/// aperture priority, multi-segment metering, a flash that fired in
/// fill mode, a manual white balance for shade, a color space that is
/// "uncalibrated", which the InteropIndex `R03` beside it makes Adobe
/// RGB, and auto bracket, exposure bracketing; then how the camera
/// processed the picture: hard contrast, low saturation, soft
/// sharpness, a night scene, a custom process and a high gain down.
const FULL_SETTINGS: [(u16, u16); 13] = [
    (EXPOSURE_PROGRAM, 3),
    (METERING_MODE, 5),
    // Fired in fill mode, the return light detected, red-eye
    // reduction on.
    (FLASH, 0x4F),
    (WHITE_BALANCE, 1),
    (LIGHT_SOURCE, 11),
    (COLOR_SPACE, 65535),
    (EXPOSURE_MODE, 2),
    (CONTRAST, 2),
    (SATURATION, 1),
    (SHARPNESS, 1),
    (SCENE_CAPTURE_TYPE, 3),
    (CUSTOM_RENDERED, 1),
    (GAIN_CONTROL, 4),
];

/// The metadata of a file whose IFD0 holds the Make `SONY`, whose Exif
/// IFD holds the ExposureTime 1/320 s and [`FULL_SETTINGS`], and whose
/// Interoperability IFD holds the InteroperabilityVersion and the
/// InteropIndex `R03`, all but tag `except`. `change` is then given
/// the builder and the IDs of the Exif and Interoperability IFDs, to
/// add what the test needs in its place.
fn full_settings_except(
    except: u16,
    change: impl FnOnce(&mut TiffBuilder, IfdId, IfdId),
) -> Metadata {
    metadata_of(|builder, ifd0| {
        let (exif, interop) = (builder.ifd(), builder.ifd());
        builder
            .exif(ifd0, exif)
            .interop(exif, interop)
            .rational(exif, EXPOSURE_TIME, &[(10, 3200)])
            .undefined(interop, INTEROP_VERSION, b"0100");
        for &(tag, code) in FULL_SETTINGS.iter().filter(|(tag, _)| *tag != except) {
            builder.short(exif, tag, &[code]);
        }
        if except != INTEROP_INDEX {
            builder.ascii(interop, INTEROP_INDEX, "R03");
        }
        change(builder, exif, interop);
    })
}

/// What [`full_settings_except`]'s whole file gives, with `change`
/// made to its settings.
fn full_settings_expected(change: impl FnOnce(&mut CameraSettings)) -> Metadata {
    let mut settings = CameraSettings {
        exposure_program: Some(ExposureProgram::AperturePriority),
        metering_mode: Some(MeteringMode::MultiSegment),
        flash: Some(
            Flash::fired()
                .with_mode(FlashMode::Fill)
                .with_return_light(true)
                .with_red_eye_reduction(true),
        ),
        white_balance: WhiteBalance {
            mode: Some(WhiteBalanceMode::Shade),
            ..WhiteBalance::default()
        },
        color_space: Some(ColorSpace::AdobeRgb),
        bracketing: Some(Bracketing::Exposure),
        contrast: Some(Contrast::Hard),
        saturation: Some(Saturation::Low),
        sharpness: Some(Sharpness::Soft),
        scene_capture_type: Some(SceneCaptureType::NightScene),
        custom_rendered: Some(true),
        gain_control: Some(GainControl::HighGainDown),
        ..CameraSettings::default()
    };
    change(&mut settings);
    Metadata {
        camera: Camera::default().with_recorded_make("SONY"),
        exposure: Exposure {
            exposure_time: Some(fraction(10, 3200)),
            ..Exposure::default()
        },
        camera_settings: settings,
        ..Metadata::default()
    }
}

#[test]
fn every_setting_exif_records_is_read() {
    assert_eq!(
        full_settings_except(0, |_, _, _| {}),
        full_settings_expected(|_| {})
    );
}

#[test]
fn a_setting_missing_or_of_another_type_or_count_is_none_and_costs_no_other() {
    type Unset = fn(&mut CameraSettings);
    let settings: [(u16, Unset); 13] = [
        (EXPOSURE_PROGRAM, |settings| {
            settings.exposure_program = None
        }),
        (METERING_MODE, |settings| settings.metering_mode = None),
        (FLASH, |settings| settings.flash = None),
        (WHITE_BALANCE, |settings| settings.white_balance.mode = None),
        (LIGHT_SOURCE, |settings| settings.white_balance.mode = None),
        (COLOR_SPACE, |settings| settings.color_space = None),
        (EXPOSURE_MODE, |settings| settings.bracketing = None),
        (CONTRAST, |settings| settings.contrast = None),
        (SATURATION, |settings| settings.saturation = None),
        (SHARPNESS, |settings| settings.sharpness = None),
        (SCENE_CAPTURE_TYPE, |settings| {
            settings.scene_capture_type = None
        }),
        (CUSTOM_RENDERED, |settings| settings.custom_rendered = None),
        (GAIN_CONTROL, |settings| settings.gain_control = None),
    ];
    // Each with the code that gives a value as one SHORT.
    type Damage = fn(&mut TiffBuilder, IfdId, u16, u16);
    let damages: [(&str, Damage); 6] = [
        ("missing", |_, _, _, _| {}),
        ("a LONG", |builder, exif, tag, code| {
            builder.long(exif, tag, &[u32::from(code)]);
        }),
        ("a BYTE", |builder, exif, tag, code| {
            builder.byte(exif, tag, &[u8::try_from(code).unwrap_or(u8::MAX)]);
        }),
        ("two SHORTs", |builder, exif, tag, code| {
            builder.short(exif, tag, &[code, code]);
        }),
        ("no SHORT", |builder, exif, tag, _| {
            builder.short(exif, tag, &[]);
        }),
        ("too long to read", |builder, exif, tag, _| {
            too_long_of(builder, exif, tag, SHORT, 2);
        }),
    ];
    for (tag, unset) in settings {
        let code = FULL_SETTINGS.iter().find(|&&(t, _)| t == tag).unwrap().1;
        for (damage, add) in damages {
            let metadata = full_settings_except(tag, |builder, exif, _| {
                add(builder, exif, tag, code);
            });
            assert_eq!(
                metadata,
                full_settings_expected(unset),
                "{tag:#06X}: {damage}"
            );
        }
    }
}

#[test]
fn only_an_exposure_mode_of_auto_bracket_gives_a_bracketing() {
    // 2, auto bracket, is exposure bracketing; 0 and 1, auto and manual
    // exposure, say nothing of a series, and 3 is no code Exif defines.
    for (code, expected) in [
        (2, Some(Bracketing::Exposure)),
        (0, None),
        (1, None),
        (3, None),
        (65535, None),
    ] {
        assert_eq!(
            settings_of(EXPOSURE_MODE, code).bracketing,
            expected,
            "{code}"
        );
    }
}

#[test]
fn every_contrast_saturation_and_sharpness_exif_defines_gives_its_direction() {
    for (code, contrast, saturation, sharpness) in [
        (0, Contrast::Normal, Saturation::Normal, Sharpness::Normal),
        (1, Contrast::Soft, Saturation::Low, Sharpness::Soft),
        (2, Contrast::Hard, Saturation::High, Sharpness::Hard),
    ] {
        assert_eq!(settings_of(CONTRAST, code).contrast, Some(contrast));
        assert_eq!(settings_of(SATURATION, code).saturation, Some(saturation));
        assert_eq!(settings_of(SHARPNESS, code).sharpness, Some(sharpness));
    }
}

#[test]
fn a_contrast_saturation_or_sharpness_exif_reserves_is_none() {
    // Exif reserves every code from 3 on; no camera file measured
    // holds one.
    for code in [3, 4, 255, 65535] {
        assert_eq!(settings_of(CONTRAST, code).contrast, None, "{code}");
        assert_eq!(settings_of(SATURATION, code).saturation, None, "{code}");
        assert_eq!(settings_of(SHARPNESS, code).sharpness, None, "{code}");
    }
}

#[test]
fn every_scene_capture_type_exif_defines_gives_its_type() {
    // 0, standard, is a type the camera recorded, as on most files.
    for (code, scene) in [
        (0, SceneCaptureType::Standard),
        (1, SceneCaptureType::Landscape),
        (2, SceneCaptureType::Portrait),
        (3, SceneCaptureType::NightScene),
    ] {
        let read = settings_of(SCENE_CAPTURE_TYPE, code);
        assert_eq!(read.scene_capture_type, Some(scene), "{code}");
    }
}

#[test]
fn a_scene_capture_type_exif_reserves_is_none() {
    // 4, 5, 6 and 64 are on phones' JPEGs measured; Exif reserves every
    // code from 4 on.
    for code in [4, 5, 6, 64, 255, 65535] {
        let read = settings_of(SCENE_CAPTURE_TYPE, code);
        assert_eq!(read.scene_capture_type, None, "{code}");
    }
}

#[test]
fn custom_rendered_says_whether_the_process_was_custom() {
    for (code, expected) in [(0, Some(false)), (1, Some(true))] {
        let read = settings_of(CUSTOM_RENDERED, code);
        assert_eq!(read.custom_rendered, expected, "{code}");
    }
    // Apple's phones write 3 and 4; Exif reserves every code from 2 on.
    for code in [2, 3, 4, 255, 65535] {
        let read = settings_of(CUSTOM_RENDERED, code);
        assert_eq!(read.custom_rendered, None, "{code}");
    }
}

#[test]
fn every_gain_control_exif_defines_gives_its_adjustment() {
    for (code, gain) in [
        (0, GainControl::NoAdjustment),
        (1, GainControl::LowGainUp),
        (2, GainControl::HighGainUp),
        (3, GainControl::LowGainDown),
        (4, GainControl::HighGainDown),
    ] {
        let read = settings_of(GAIN_CONTROL, code);
        assert_eq!(read.gain_control, Some(gain), "{code}");
    }
    // Exif reserves every code from 5 on.
    for code in [5, 6, 255, 65535] {
        let read = settings_of(GAIN_CONTROL, code);
        assert_eq!(read.gain_control, None, "{code}");
    }
}

#[test]
fn a_damaged_index_costs_only_the_color_space() {
    type Damage = fn(&mut TiffBuilder, IfdId);
    let damages: [(&str, Damage); 5] = [
        ("missing", |_, _| {}),
        ("UNDEFINED", |builder, interop| {
            builder.undefined(interop, INTEROP_INDEX, b"R03\0");
        }),
        ("BYTE", |builder, interop| {
            builder.byte(interop, INTEROP_INDEX, b"R03\0");
        }),
        ("of 256 bytes", |builder, interop| {
            builder.ascii(interop, INTEROP_INDEX, &format!("R03{}", " ".repeat(253)));
        }),
        ("too long to read", |builder, interop| {
            too_long(builder, interop, INTEROP_INDEX);
        }),
    ];
    for (damage, add) in damages {
        let metadata = full_settings_except(INTEROP_INDEX, |builder, _, interop| {
            add(builder, interop);
        });
        assert_eq!(
            metadata,
            full_settings_expected(|settings| settings.color_space = None),
            "{damage}"
        );
    }
}

#[test]
fn a_failure_of_the_reader_reading_the_index_is_the_readers_error() {
    // The index stored far away, padded with NULs so that it is longer
    // than four bytes and so not held in its entry. The settings read
    // as one SHORT are held in their entries, so reading them never
    // reads the file, and no failure of the reader can reach them.
    let far = u32::try_from(2 * FAR).unwrap();
    let value = b"R03\0\0\0\0\0";
    let count = u32::try_from(value.len()).unwrap();
    let mut builder = TiffBuilder::new(Order::Little);
    let (ifd0, exif, interop) = (builder.ifd(), builder.ifd(), builder.ifd());
    builder
        .exif(ifd0, exif)
        .interop(exif, interop)
        .short(exif, COLOR_SPACE, &[65535])
        .blob_at(2 * FAR, value);
    builder.raw(interop, INTEROP_INDEX, ASCII, count, RawValue::Offset(far));
    let bytes = builder.build().bytes;
    // The file is sound, for a reader that does not fail.
    assert_eq!(
        read_bytes(bytes.clone()).camera_settings.color_space,
        Some(ColorSpace::AdobeRgb)
    );

    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let file_block = Block::file(src.len());
    let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
    let err = read(&mut src, &tree).expect_err("the read fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
}
