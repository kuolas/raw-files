// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{check_codes, record_of, written};
use super::super::{
    FILE_INFO, HDR_INFO, LIGHTING_OPT, MULTI_EXP, PROCESSING_INFO, USER_PICTURE_STYLES,
    VIGNETTING_CORR_2,
};
use super::*;
use crate::canon_builder::{long_record, record, signed};
use crate::error::ErrorKind;
use crate::testing::{FAR, FailsFar, format_notes};
use crate::tiff_builder::{IfdId, Order, TiffBuilder};
use std::io::Cursor;

/// The settings that CameraSettings alone records, as a body without them writes them.
const NONE: &[(usize, u16)] = &[(11, 1), (51, 32_767), (52, 0xFFFF)];

/// A CameraSettings of a later body that holds `numbers` at their places.
fn camera(numbers: &[(usize, u16)]) -> Record {
    record_of(&record(73, numbers)).unwrap()
}

/// What the directory that `note` writes gives, with a FileInfo that holds `file_info`
/// at its places and a CameraSettings that records no setting read here alone.
fn given(
    file_info: Option<&[(usize, u16)]>,
    note: impl FnOnce(&mut TiffBuilder, IfdId),
) -> CameraSettings {
    let (mut src, ifd) = written(note);
    let file_info = file_info.map(|numbers| record_of(&record(91, numbers)).unwrap());
    let settings = CameraSettings::default();
    processing(
        &mut src,
        &ifd,
        settings,
        &camera(NONE),
        file_info.as_ref(),
        None,
    )
    .unwrap()
}

/// What a LightingOpt of `count` numbers gives, with `numbers` at their places.
fn lighting(count: usize, numbers: &[(usize, u32)]) -> CameraSettings {
    given(None, |tiff, ifd| {
        tiff.long(ifd, LIGHTING_OPT, &long_record(count, numbers));
    })
}

/// The Picture Style of a file whose ProcessingInfo, CameraSettings and FileInfo hold
/// these numbers at their places, and whose user-defined styles have these bases.
fn style(
    info: &[(usize, u16)],
    camera_numbers: &[(usize, u16)],
    file_info: &[(usize, u16)],
) -> Option<CanonPictureStyle> {
    let [info, file_info] = [info, file_info].map(|numbers| record_of(&record(73, numbers)));
    let bases = Some([133, 65, 0]);
    let camera = camera(camera_numbers);
    picture_style(&info.unwrap(), bases, &camera, file_info.as_ref())
}

/// The rows of the table in the CR3 notes under `heading`: a code and a name each.
/// `None` in the packaged crate, which has no notes.
fn named_in_the_notes(heading: &str) -> Option<Vec<(u32, String)>> {
    let notes = format_notes("cr3/makernote-and-metadata.md")?;
    let (_, table) = notes.split_once(heading).expect("the table's heading");
    let rows = table
        .lines()
        .skip(1)
        .skip_while(|line| !line.starts_with("| "));
    let rows = rows.take_while(|line| line.starts_with('|')).skip(2);
    Some(
        rows.map(|row| {
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            (cells[1].parse().expect(row), cells[2].to_owned())
        })
        .collect(),
    )
}

#[test]
fn a_picture_style_has_the_name_that_the_notes_give_its_code() {
    let Some(named) = named_in_the_notes("**The codes of the picture styles**") else {
        return;
    };
    assert_eq!(named.len(), 14);
    for (code, name) in &named {
        let given = style_kind(*code).unwrap_or_else(|| panic!("{code}"));
        // The menu shortens "defined", and starts every word with a capital.
        let name = name.replace("Def.", "defined");
        assert!(given.name().eq_ignore_ascii_case(&name), "{code}: {name}");
    }
    // No other code names one.
    let codes: Vec<u32> = (0..=0xFFFF)
        .filter(|&code| style_kind(code).is_some())
        .collect();
    let mut expected: Vec<u32> = named.iter().map(|&(code, _)| code).collect();
    expected.sort_unstable();
    assert_eq!(codes, expected);
}

#[test]
fn the_effects_of_a_monochrome_style_are_named_by_their_codes() {
    check_codes(
        filter_effect,
        &[
            (&[0], CanonPictureStyleFilterEffect::Off),
            (&[1], CanonPictureStyleFilterEffect::Yellow),
            (&[2], CanonPictureStyleFilterEffect::Orange),
            (&[3], CanonPictureStyleFilterEffect::Red),
            (&[4], CanonPictureStyleFilterEffect::Green),
        ],
    );
    check_codes(
        toning_effect,
        &[
            (&[0], CanonPictureStyleToningEffect::Off),
            (&[1], CanonPictureStyleToningEffect::Sepia),
            (&[2], CanonPictureStyleToningEffect::Blue),
            (&[3], CanonPictureStyleToningEffect::Purple),
            (&[4], CanonPictureStyleToningEffect::Green),
        ],
    );
}

#[test]
fn a_picture_style_has_the_values_of_four_records() {
    let info = [(2, 7), (10, 134), (14, 5), (15, 1)];
    let camera = [(13, signed(-4)), (14, 4), (42, signed(-1))];
    let expected = CanonPictureStyle::new(CanonPictureStyleKind::Monochrome)
        .with_sharpness(7)
        .with_sharpness_fineness(5)
        .with_sharpness_threshold(1)
        .with_contrast(-4)
        .with_saturation(4)
        .with_color_tone(-1)
        .with_filter_effect(CanonPictureStyleFilterEffect::Red)
        .with_toning_effect(CanonPictureStyleToningEffect::Sepia);
    assert_eq!(style(&info, &camera, &[(14, 3), (15, 1)]), Some(expected));
}

#[test]
fn a_value_that_the_camera_does_not_record_is_none() {
    let none = signed(-1);
    let info = [(2, none), (10, 129), (14, none), (15, none)];
    let camera = [(13, 32_767), (14, 32_767), (42, 32_767)];
    let empty = CanonPictureStyle::new(CanonPictureStyleKind::Standard);
    assert_eq!(
        style(&info, &camera, &[(14, none), (15, none)]),
        Some(empty)
    );
}

#[test]
fn only_a_user_defined_style_has_a_base() {
    let base = |code| style(&[(10, code)], &[], &[]).unwrap().base();
    assert_eq!(base(33), Some(CanonPictureStyleKind::Faithful));
    assert_eq!(base(34), Some(CanonPictureStyleKind::Pc1));
    // Its own code names no style.
    assert_eq!(base(35), None);
    assert_eq!(base(129), None);
}

#[test]
fn a_file_without_a_picture_style_gives_none_of_its_values() {
    // Bodies from before Picture Styles, and a compact.
    for code in [0, 1, 3, 4, 5, 255, 0xFFFF] {
        assert_eq!(
            style(&[(2, 3), (10, code)], &[(13, 1)], &[]),
            None,
            "{code}"
        );
    }
    let settings = given(Some(&[]), |tiff, ifd| {
        tiff.short(ifd, USER_PICTURE_STYLES, &[129, 129, 129]);
    });
    assert_eq!(settings.picture_style(), None);
    // A damaged list of bases costs the base alone.
    let settings = given(None, |tiff, ifd| {
        tiff.short(ifd, PROCESSING_INFO, &record(19, &[(10, 33)]))
            .short(ifd, USER_PICTURE_STYLES, &[129, 129]);
    });
    let PictureStyle::Canon(style) = settings.picture_style().unwrap() else {
        panic!("another maker's style");
    };
    assert_eq!(style.kind(), CanonPictureStyleKind::UserDefined1);
    assert_eq!((style.base(), style.sharpness()), (None, Some(0)));
}

#[test]
fn the_dynamic_range_settings_are_named_by_their_codes() {
    check_codes(
        auto_lighting_optimizer,
        &[
            (&[0], AutoLightingOptimizer::Standard),
            (&[1], AutoLightingOptimizer::Low),
            (&[2], AutoLightingOptimizer::High),
            (&[3], AutoLightingOptimizer::Off),
        ],
    );
    check_codes(
        highlight_tone_priority,
        &[
            (&[0], HighlightTonePriority::Off),
            (&[1], HighlightTonePriority::On),
            (&[2], HighlightTonePriority::Enhanced),
        ],
    );
    check_codes(
        hdr_mode,
        &[(&[0], CanonHdrMode::off()), (&[1, 2], CanonHdrMode::on())],
    );
    check_codes(on_or_off, &[(&[0], false), (&[1], true)]);
}

#[test]
fn the_dynamic_range_settings_are_those_of_their_places() {
    let settings = lighting(4, &[(2, 1), (3, 2)]);
    let optimizer = DynamicRangeOptimization::Canon(AutoLightingOptimizer::Low);
    assert_eq!(settings.dynamic_range_optimization(), Some(optimizer));
    let priority = HighlightTonePriority::Enhanced;
    assert_eq!(settings.highlight_tone_priority(), Some(priority));

    let settings = given(None, |tiff, ifd| {
        tiff.long(ifd, HDR_INFO, &long_record(9, &[(1, 2)]));
    });
    let on = HighDynamicRange::Canon(CanonHdrMode::on());
    assert_eq!(settings.high_dynamic_range(), Some(on));
    assert_eq!(settings.dynamic_range_optimization(), None);
}

#[test]
fn the_lens_corrections_are_named_by_their_codes() {
    check_codes(
        lens_correction,
        &[
            (&[0], LensAberrationCorrection::Off),
            (&[1], LensAberrationCorrection::On),
        ],
    );
    check_codes(
        digital_lens_optimizer,
        &[
            (&[0], DigitalLensOptimizer::Off),
            (&[1], DigitalLensOptimizer::Standard),
            (&[2], DigitalLensOptimizer::High),
        ],
    );
}

#[test]
fn the_lens_corrections_are_those_that_the_camera_made() {
    let (off, on) = (LensAberrationCorrection::Off, LensAberrationCorrection::On);
    // Whether the peripheral illumination, the distortion and the chromatic aberration
    // were corrected, by a record of `count` numbers beside a LightingOpt that has all
    // three on.
    let of = |count: usize, numbers: &[(usize, u32)]| {
        let settings = given(None, |tiff, ifd| {
            let set = long_record(14, &[(1, 1), (6, 1), (7, 1), (10, 2)]);
            tiff.long(ifd, VIGNETTING_CORR_2, &long_record(count, numbers))
                .long(ifd, LIGHTING_OPT, &set);
        });
        assert_eq!(
            settings.digital_lens_optimizer(),
            Some(DigitalLensOptimizer::High)
        );
        (
            settings.vignetting_correction(),
            settings.distortion_correction(),
            settings.chromatic_aberration_correction(),
        )
    };
    let made = |vignetting: LensAberrationCorrection,
                distortion: LensAberrationCorrection,
                chromatic: LensAberrationCorrection| {
        (
            Some(vignetting.into()),
            Some(distortion.into()),
            Some(chromatic.into()),
        )
    };
    assert_eq!(of(10, &[(5, 1)]), made(on, off, off));
    assert_eq!(of(10, &[(6, 1)]), made(off, off, on));
    assert_eq!(of(10, &[(7, 1)]), made(off, on, off));
    // The older bodies' record ends after the first or the second.
    assert_eq!(of(6, &[(5, 1)]), (Some(on.into()), None, None));
    assert_eq!(of(7, &[]), (Some(off.into()), None, Some(off.into())));
    // LightingOpt gives none of them.
    let settings = lighting(14, &[(1, 1), (6, 1), (7, 1)]);
    assert_eq!(settings.vignetting_correction(), None);
    assert_eq!(settings.distortion_correction(), None);
    assert_eq!(settings.chromatic_aberration_correction(), None);
}

#[test]
fn a_scene_has_the_name_that_the_notes_give_its_code() {
    let Some(named) = named_in_the_notes("### The scene modes") else {
        return;
    };
    assert_eq!(named.len(), 75);
    // The documentation numbers some modes twice, and writes "Fisheye".
    let plain = |name: &str| {
        let name = name.strip_suffix(" 2").unwrap_or(name);
        name.replace('-', "").to_ascii_lowercase()
    };
    for (code, name) in &named {
        let given = special_scene_mode(*code).map(|mode| plain(mode.name()));
        // "Manual" is no scene.
        let expected = (*code != 1).then(|| plain(name));
        assert_eq!(given, expected, "{code}");
    }
    let codes = (0..=0xFFFF).filter(|&code| special_scene_mode(code).is_some());
    assert_eq!(codes.count(), 74);
}

#[test]
fn a_multiple_exposure_has_its_parts_where_it_was_on() {
    check_codes(
        exposure_blend_mode,
        &[
            (&[0], MultipleExposureBlendMode::Additive),
            (&[1], MultipleExposureBlendMode::Average),
            (&[2], MultipleExposureBlendMode::Bright),
            (&[3], MultipleExposureBlendMode::Dark),
        ],
    );
    let of = |numbers: [u32; 4]| {
        let settings = given(None, |tiff, ifd| {
            let [on, mode, count, more] = numbers;
            tiff.long(ifd, MULTI_EXP, &[20, on, mode, count, more]);
        });
        settings.multiple_exposure()
    };
    let on = MultipleExposure::on();
    let additive = on.with_blend_mode(MultipleExposureBlendMode::Additive);
    // As an EOS 5D Mark IV writes one, and with the documentation's on for RAW.
    assert_eq!(of([1, 0, 2, 2]), Some(additive.with_exposure_count(2)));
    assert_eq!(of([2, 0, 3, 3]), Some(additive.with_exposure_count(3)));
    assert_eq!(of([1, 4, 2, 2]), Some(on.with_exposure_count(2)));
    assert_eq!(of([0, 1, 2, 2]), Some(MultipleExposure::off()));
    assert_eq!(of([3, 1, 2, 2]), None);
}

#[test]
fn clarity_is_given_on_the_models_whose_manual_has_it() {
    let of = |level: u16, model: Option<&str>| {
        let (mut src, ifd) = written(|tiff, ifd| _ = tiff.short(ifd, FILE_INFO, &[2]));
        let (settings, camera) = (CameraSettings::default(), camera(&[(51, level)]));
        let settings = processing(&mut src, &ifd, settings, &camera, None, model);
        settings.unwrap().clarity()
    };
    // Written out, so that a name misspelled in the reader's list fails.
    let models = [
        "Canon EOS-1D X Mark III",
        "Canon EOS R3",
        "Canon EOS R5",
        "Canon EOS R5m2",
        "Canon EOS R6",
        "Canon EOS R6m2",
        "Canon EOS R6 Mark III",
        "Canon EOS R7",
        "Canon EOS R8",
        "Canon EOS R10",
        "Canon EOS R50",
        "Canon EOS R50 V",
        "Canon PowerShot V1",
    ];
    assert_eq!(models.len(), MODELS_WITH_CLARITY.len());
    for model in models {
        assert_eq!(of(signed(-4), Some(model)), Some(-4), "{model}");
    }
    let r8 = Some("Canon EOS R8");
    assert_eq!((of(0, r8), of(32_767, r8)), (Some(0), None));
    // A PowerShot that holds 1 and has no such setting, and a file with no model.
    assert_eq!(of(1, Some("Canon PowerShot G5 X Mark II")), None);
    assert_eq!(of(0, None), None);
}

#[test]
fn dual_pixel_raw_and_anti_flicker_shooting_are_those_of_their_places() {
    assert_eq!(lighting(14, &[(11, 1)]).dual_pixel_raw(), Some(true));
    assert_eq!(lighting(14, &[(10, 1)]).dual_pixel_raw(), Some(false));
    let anti_flicker = |code: u16| {
        let note = |tiff: &mut TiffBuilder, ifd| _ = tiff.short(ifd, FILE_INFO, &[2]);
        given(Some(&[(32, code)]), note).anti_flicker_shooting()
    };
    assert_eq!(anti_flicker(1), Some(true));
    assert_eq!(anti_flicker(0), Some(false));
    assert_eq!(anti_flicker(signed(-1)), None);
}

#[test]
fn camera_settings_records_some_settings_alone() {
    let model = Some("Canon EOS R8");
    let with = |numbers: &[(usize, u16)]| {
        let (mut src, ifd) = written(|tiff, ifd| _ = tiff.short(ifd, FILE_INFO, &[2]));
        let settings = CameraSettings::default();
        processing(&mut src, &ifd, settings, &camera(numbers), None, model).unwrap()
    };
    assert_eq!(with(&[(52, 1)]).hdr_pq(), Some(true));
    assert_eq!(with(&[(52, 0)]).hdr_pq(), Some(false));
    let food = Scene::Canon(SpecialSceneMode::Food);
    assert_eq!(with(&[(11, 68)]).scene(), Some(&food));
    assert_eq!(with(NONE), CameraSettings::default());
}

#[test]
fn the_noise_reductions_are_named_by_their_codes() {
    check_codes(
        high_iso,
        &[
            (&[0], HighIsoNoiseReduction::Standard),
            (&[1], HighIsoNoiseReduction::Low),
            (&[2], HighIsoNoiseReduction::High),
            (&[3], HighIsoNoiseReduction::Off),
        ],
    );
    check_codes(
        long_exposure,
        &[
            (&[0], LongExposureNoiseReduction::Off),
            (&[1], LongExposureNoiseReduction::Auto),
            (&[2], LongExposureNoiseReduction::On),
        ],
    );
    check_codes(
        older_long_exposure,
        &[
            (&[1, 3], LongExposureNoiseReduction::On),
            (&[4], LongExposureNoiseReduction::Auto),
        ],
    );
}

#[test]
fn the_noise_reductions_are_lighting_opts() {
    let of = |settings: CameraSettings| {
        let high_iso = settings.high_iso_noise_reduction();
        (high_iso, settings.long_exposure_noise_reduction())
    };
    let expected = (
        Some(HighIsoNoiseReduction::Low),
        Some(LongExposureNoiseReduction::On),
    );
    assert_eq!(of(lighting(14, &[(4, 2), (5, 1)])), expected);
    // Many EOS bodies write three numbers alone.
    assert_eq!(of(lighting(3, &[])), (None, None));
}

#[test]
fn an_older_bodys_long_exposure_noise_reduction_is_file_infos() {
    let of = |code: u16, lighting: Option<u32>| {
        let settings = given(Some(&[(8, code)]), |tiff, ifd| {
            // A directory has at least one entry.
            tiff.short(ifd, FILE_INFO, &[2]);
            if let Some(code) = lighting {
                tiff.long(ifd, LIGHTING_OPT, &long_record(7, &[(4, code)]));
            }
        });
        settings.long_exposure_noise_reduction()
    };
    let (off, on) = (
        LongExposureNoiseReduction::Off,
        LongExposureNoiseReduction::On,
    );
    assert_eq!(of(3, None), Some(on));
    // 0 may say only that this picture was not reduced.
    assert_eq!(of(0, None), None);
    // A body that has the number in LightingOpt writes -1 in FileInfo.
    assert_eq!(of(signed(-1), None), None);
    assert_eq!(of(signed(-1), Some(0)), Some(off));
    // Where both have one, LightingOpt's counts, though it names nothing.
    assert_eq!(of(3, Some(0)), Some(off));
    assert_eq!(of(3, Some(7)), None);
}

#[test]
fn a_record_of_another_type_costs_its_own_values_alone() {
    let settings = given(Some(&[(8, 4), (32, 0xFFFF)]), |tiff, ifd| {
        tiff.short(ifd, LIGHTING_OPT, &record(14, &[(4, 2), (5, 2)]))
            .short(ifd, FILE_INFO, &[2]);
    });
    let auto = LongExposureNoiseReduction::Auto;
    let expected = CameraSettings::default().with_long_exposure_noise_reduction(auto);
    assert_eq!(settings, expected);
}

#[test]
fn a_reader_that_fails_at_a_record_is_an_error() {
    // `tag` holds a record that is read here, far from the directory.
    let fails_at = |tag: u16, short: bool| {
        let mut tiff = TiffBuilder::new(Order::Little);
        let ifd = tiff.ifd();
        tiff.unsorted(ifd)
            .undefined(ifd, 0x4001, &vec![0; usize::try_from(FAR).unwrap()]);
        if short {
            tiff.short(ifd, tag, &[6, 0, 0]);
        } else {
            tiff.long(ifd, tag, &long_record(4, &[]));
        }
        let bytes = tiff.build().bytes;
        let (_, ifd) = super::super::testing::directory(bytes.clone());
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let given = processing(
            &mut src,
            &ifd,
            CameraSettings::default(),
            &camera(&[]),
            None,
            None,
        );
        assert_eq!(given.unwrap_err().kind(), ErrorKind::Io, "{tag:#06x}");
    };
    for (tag, short) in [
        (PROCESSING_INFO, true),
        (USER_PICTURE_STYLES, true),
        (LIGHTING_OPT, false),
        (HDR_INFO, false),
        (MULTI_EXP, false),
        (VIGNETTING_CORR_2, false),
    ] {
        fails_at(tag, short);
    }
}
