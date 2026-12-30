// SPDX-License-Identifier: GPL-3.0-or-later

use super::dynamic_range_optimization::ActiveDLighting;
use super::flash::{FlashControl, FlashMode, FlashSource, FlashSync};
use super::high_dynamic_range::{Hdr, HdrExposureDifferential, HdrSmoothing, HdrStrength};
use super::lens_corrections::{AutoDistortionControl, LensCompensation, VignetteControl};
use super::picture_style::{
    PictureControl, PictureControlAdjustment, PictureControlFilterEffect, PictureControlToning,
    PictureControlValue,
};
use super::stabilization::StabilizationMode;
use super::testing::{full_control, full_hdr, nikon_white_balance, steps};
use super::white_balance::{FluorescentLamp, WhiteBalanceFineTune, WhiteBalanceMode};
use super::*;
use crate::rational::Rational;
use crate::testing::signed_fraction;

/// Settings with every value set, each one different from what the
/// builders set in the tests below, so that a builder writing another
/// value, or clearing one, is caught.
fn full_settings() -> CameraSettings {
    CameraSettings {
        white_balance: nikon_white_balance(),
        exposure_program: Some(ExposureProgram::AperturePriority),
        metering_mode: Some(MeteringMode::MultiSegment),
        flash: Some(Flash {
            fired: true,
            mode: Some(FlashMode::Fill),
            red_eye_reduction: true,
            return_light: Some(true),
            source: Some(FlashSource::External),
            control: Some(FlashControl::Ttl),
            sync: Some(FlashSync::Slow),
            compensation: Some(signed_fraction(-2, 6)),
        }),
        shutter: Some(Shutter::ElectronicFrontCurtain),
        anti_flicker_shooting: Some(true),
        electronic_front_curtain_setting: Some(true),
        image_area: Some(ImageArea::FullFrame),
        aps_c_capture_setting: Some(ApsCCapture::On),
        raw_image_size: Some(RawImageSize::Large),
        color_space: Some(ColorSpace::AdobeRgb),
        focus_mode: Some(FocusMode::Continuous),
        focus_area_mode: Some(FocusAreaMode::Tracking),
        af_fine_tune: Some(AfFineTune {
            on: true,
            value: Some(-5),
            tele_value: None,
        }),
        stabilization: Some(Stabilization {
            on: true,
            mode: Some(StabilizationMode::Active),
        }),
        auto_iso: Some(true),
        exposure_fine_tune: Some(signed_fraction(-3, 6)),
        release_mode: Some(ReleaseMode::Continuous),
        bracketing: Some(Bracketing::Exposure),
        multiple_exposure: Some(MultipleExposure::on()),
        daylight_saving_time: Some(true),
        raw_bit_depth: Some(14),
        raw_compression: Some(RawCompression::Lossless),
        dual_pixel_raw: Some(true),
        jpeg_quality: Some(JpegQuality::Fine),
        jpeg_compression: Some(JpegCompression::OptimalQuality),
        contrast: Some(Contrast::Hard),
        saturation: Some(Saturation::Low),
        sharpness: Some(Sharpness::Soft),
        scene_capture_type: Some(SceneCaptureType::Portrait),
        custom_rendered: Some(true),
        gain_control: Some(GainControl::HighGainUp),
        picture_style: Some(PictureStyle::Nikon(full_control())),
        clarity: Some(-2),
        dynamic_range_optimization: Some(DynamicRangeOptimization::Nikon(ActiveDLighting::High)),
        highlight_tone_priority: Some(HighlightTonePriority::Enhanced),
        high_dynamic_range: Some(HighDynamicRange::Nikon(full_hdr())),
        hdr_pq: Some(true),
        high_iso_noise_reduction: Some(HighIsoNoiseReduction::MediumHigh),
        long_exposure_noise_reduction: Some(LongExposureNoiseReduction::On),
        multi_frame_noise_reduction: Some(false),
        vignetting_correction: Some(VignettingCorrection::Nikon(VignetteControl::Low)),
        distortion_correction: Some(DistortionCorrection::Nikon(
            AutoDistortionControl::OnUnderwater,
        )),
        chromatic_aberration_correction: Some(ChromaticAberrationCorrection::Sony(
            LensCompensation::Auto,
        )),
        digital_lens_optimizer: Some(DigitalLensOptimizer::High),
        diffraction_compensation: Some(true),
        scene: Some(Scene::Nikon("AUTO(FLASH OFF)".to_owned())),
    }
}

#[test]
fn the_empty_record_has_no_value() {
    let settings = CameraSettings::default();
    assert_eq!(settings.white_balance(), &WhiteBalance::default());
    assert_eq!(settings.exposure_program(), None);
    assert_eq!(settings.metering_mode(), None);
    assert_eq!(settings.flash(), None);
    assert_eq!(settings.shutter(), None);
    assert_eq!(settings.anti_flicker_shooting(), None);
    assert_eq!(settings.electronic_front_curtain_setting(), None);
    assert_eq!(settings.image_area(), None);
    assert_eq!(settings.raw_image_size(), None);
    assert_eq!(settings.color_space(), None);
    assert_eq!(settings.focus_mode(), None);
    assert_eq!(settings.focus_area_mode(), None);
    assert_eq!(settings.af_fine_tune(), None);
    assert_eq!(settings.stabilization(), None);
    assert_eq!(settings.auto_iso(), None);
    assert_eq!(settings.exposure_fine_tune(), None);
    assert_eq!(settings.release_mode(), None);
    assert_eq!(settings.bracketing(), None);
    assert_eq!(settings.multiple_exposure(), None);
    assert_eq!(settings.daylight_saving_time(), None);
    assert_eq!(settings.raw_bit_depth(), None);
    assert_eq!(settings.raw_compression(), None);
    assert_eq!(settings.dual_pixel_raw(), None);
    assert_eq!(settings.jpeg_quality(), None);
    assert_eq!(settings.jpeg_compression(), None);
    assert_eq!(settings.contrast(), None);
    assert_eq!(settings.saturation(), None);
    assert_eq!(settings.sharpness(), None);
    assert_eq!(settings.scene_capture_type(), None);
    assert_eq!(settings.custom_rendered(), None);
    assert_eq!(settings.gain_control(), None);
    assert_eq!(settings.picture_style(), None);
    assert_eq!(settings.clarity(), None);
    assert_eq!(settings.dynamic_range_optimization(), None);
    assert_eq!(settings.highlight_tone_priority(), None);
    assert_eq!(settings.high_dynamic_range(), None);
    assert_eq!(settings.hdr_pq(), None);
    assert_eq!(settings.high_iso_noise_reduction(), None);
    assert_eq!(settings.long_exposure_noise_reduction(), None);
    assert_eq!(settings.multi_frame_noise_reduction(), None);
    assert_eq!(settings.vignetting_correction(), None);
    assert_eq!(settings.distortion_correction(), None);
    assert_eq!(settings.chromatic_aberration_correction(), None);
    assert_eq!(settings.digital_lens_optimizer(), None);
    assert_eq!(settings.diffraction_compensation(), None);
    assert_eq!(settings.scene(), None);
}

#[test]
fn getters_return_what_was_set() {
    let settings = full_settings();
    assert_eq!(settings.white_balance(), &nikon_white_balance());
    assert_eq!(
        settings.exposure_program(),
        Some(ExposureProgram::AperturePriority)
    );
    assert_eq!(settings.metering_mode(), Some(MeteringMode::MultiSegment));
    assert_eq!(
        settings.flash(),
        Some(Flash {
            fired: true,
            mode: Some(FlashMode::Fill),
            red_eye_reduction: true,
            return_light: Some(true),
            source: Some(FlashSource::External),
            control: Some(FlashControl::Ttl),
            sync: Some(FlashSync::Slow),
            compensation: Some(signed_fraction(-2, 6)),
        })
    );
    let flash = settings.flash().unwrap();
    assert!(flash.has_fired());
    assert_eq!(flash.mode(), Some(FlashMode::Fill));
    assert!(flash.red_eye_reduction());
    assert_eq!(flash.return_light(), Some(true));
    assert_eq!(flash.source(), Some(FlashSource::External));
    assert_eq!(flash.control(), Some(FlashControl::Ttl));
    assert_eq!(flash.sync(), Some(FlashSync::Slow));
    assert_eq!(flash.compensation(), Some(signed_fraction(-2, 6)));
    assert_eq!(settings.shutter(), Some(Shutter::ElectronicFrontCurtain));
    assert_eq!(settings.anti_flicker_shooting(), Some(true));
    assert_eq!(settings.electronic_front_curtain_setting(), Some(true));
    assert_eq!(settings.image_area(), Some(ImageArea::FullFrame));
    assert_eq!(settings.raw_image_size(), Some(RawImageSize::Large));
    assert_eq!(settings.color_space(), Some(ColorSpace::AdobeRgb));
    assert_eq!(settings.focus_mode(), Some(FocusMode::Continuous));
    assert_eq!(settings.focus_area_mode(), Some(FocusAreaMode::Tracking));
    assert_eq!(
        settings.af_fine_tune(),
        Some(AfFineTune {
            on: true,
            value: Some(-5),
            tele_value: None,
        })
    );
    assert_eq!(
        settings.stabilization(),
        Some(Stabilization {
            on: true,
            mode: Some(StabilizationMode::Active),
        })
    );
    assert_eq!(settings.auto_iso(), Some(true));
    assert_eq!(settings.exposure_fine_tune(), Some(signed_fraction(-3, 6)));
    assert_eq!(settings.release_mode(), Some(ReleaseMode::Continuous));
    assert_eq!(settings.bracketing(), Some(Bracketing::Exposure));
    assert_eq!(settings.multiple_exposure(), Some(MultipleExposure::on()));
    assert_eq!(settings.daylight_saving_time(), Some(true));
    assert_eq!(settings.raw_bit_depth(), Some(14));
    assert_eq!(settings.raw_compression(), Some(RawCompression::Lossless));
    assert_eq!(settings.dual_pixel_raw(), Some(true));
    assert_eq!(settings.jpeg_quality(), Some(JpegQuality::Fine));
    assert_eq!(
        settings.jpeg_compression(),
        Some(JpegCompression::OptimalQuality)
    );
    assert_eq!(settings.contrast(), Some(Contrast::Hard));
    assert_eq!(settings.saturation(), Some(Saturation::Low));
    assert_eq!(settings.sharpness(), Some(Sharpness::Soft));
    assert_eq!(
        settings.scene_capture_type(),
        Some(SceneCaptureType::Portrait)
    );
    assert_eq!(settings.custom_rendered(), Some(true));
    assert_eq!(settings.gain_control(), Some(GainControl::HighGainUp));
    assert_eq!(
        settings.picture_style(),
        Some(&PictureStyle::Nikon(full_control()))
    );
    assert_eq!(settings.clarity(), Some(-2));
    assert_eq!(
        settings.dynamic_range_optimization(),
        Some(DynamicRangeOptimization::Nikon(ActiveDLighting::High))
    );
    assert_eq!(
        settings.highlight_tone_priority(),
        Some(HighlightTonePriority::Enhanced)
    );
    assert_eq!(
        settings.high_dynamic_range(),
        Some(HighDynamicRange::Nikon(full_hdr()))
    );
    assert_eq!(settings.hdr_pq(), Some(true));
    assert_eq!(
        settings.high_iso_noise_reduction(),
        Some(HighIsoNoiseReduction::MediumHigh)
    );
    assert_eq!(
        settings.long_exposure_noise_reduction(),
        Some(LongExposureNoiseReduction::On)
    );
    assert_eq!(settings.multi_frame_noise_reduction(), Some(false));
    assert_eq!(
        settings.vignetting_correction(),
        Some(VignettingCorrection::Nikon(VignetteControl::Low))
    );
    assert_eq!(
        settings.distortion_correction(),
        Some(DistortionCorrection::Nikon(
            AutoDistortionControl::OnUnderwater
        ))
    );
    assert_eq!(
        settings.chromatic_aberration_correction(),
        Some(ChromaticAberrationCorrection::Sony(LensCompensation::Auto))
    );
    assert_eq!(
        settings.digital_lens_optimizer(),
        Some(DigitalLensOptimizer::High)
    );
    assert_eq!(settings.diffraction_compensation(), Some(true));
    assert_eq!(
        settings.scene(),
        Some(&Scene::Nikon("AUTO(FLASH OFF)".to_owned()))
    );
}

#[test]
fn each_settings_builder_sets_its_own_value_and_no_other() {
    let white_balance = WhiteBalance {
        mode: Some(WhiteBalanceMode::Shade),
        ..WhiteBalance::default()
    };
    let flash = Flash {
        fired: false,
        mode: Some(FlashMode::Off),
        red_eye_reduction: false,
        return_light: Some(false),
        source: Some(FlashSource::BuiltIn),
        control: Some(FlashControl::Manual),
        sync: Some(FlashSync::RearCurtain),
        compensation: Some(signed_fraction(7, 10)),
    };
    // From the empty record, and from a full one whose every value
    // differs from the one set. The expected value is built field by
    // field, not through the builders.
    for start in [CameraSettings::default(), full_settings()] {
        let cases = [
            (
                start.clone().with_white_balance(white_balance.clone()),
                CameraSettings {
                    white_balance: white_balance.clone(),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_exposure_program(ExposureProgram::Landscape),
                CameraSettings {
                    exposure_program: Some(ExposureProgram::Landscape),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_metering_mode(MeteringMode::Spot),
                CameraSettings {
                    metering_mode: Some(MeteringMode::Spot),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_flash(flash),
                CameraSettings {
                    flash: Some(flash),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_shutter(Shutter::Electronic),
                CameraSettings {
                    shutter: Some(Shutter::Electronic),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_anti_flicker_shooting(false),
                CameraSettings {
                    anti_flicker_shooting: Some(false),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_electronic_front_curtain_setting(false),
                CameraSettings {
                    electronic_front_curtain_setting: Some(false),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_image_area(ImageArea::ApsCWide),
                CameraSettings {
                    image_area: Some(ImageArea::ApsCWide),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_aps_c_capture_setting(ApsCCapture::Off),
                CameraSettings {
                    aps_c_capture_setting: Some(ApsCCapture::Off),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_raw_image_size(RawImageSize::Small),
                CameraSettings {
                    raw_image_size: Some(RawImageSize::Small),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_color_space(ColorSpace::Srgb),
                CameraSettings {
                    color_space: Some(ColorSpace::Srgb),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_focus_mode(FocusMode::Manual),
                CameraSettings {
                    focus_mode: Some(FocusMode::Manual),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_focus_area_mode(FocusAreaMode::Zone),
                CameraSettings {
                    focus_area_mode: Some(FocusAreaMode::Zone),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_af_fine_tune(AfFineTune::off()),
                CameraSettings {
                    af_fine_tune: Some(AfFineTune {
                        on: false,
                        value: None,
                        tele_value: None,
                    }),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_stabilization(Stabilization::off()),
                CameraSettings {
                    stabilization: Some(Stabilization {
                        on: false,
                        mode: None,
                    }),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_auto_iso(false),
                CameraSettings {
                    auto_iso: Some(false),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_exposure_fine_tune(signed_fraction(0, 6)),
                CameraSettings {
                    exposure_fine_tune: Some(signed_fraction(0, 6)),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_release_mode(ReleaseMode::Remote),
                CameraSettings {
                    release_mode: Some(ReleaseMode::Remote),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_bracketing(Bracketing::Off),
                CameraSettings {
                    bracketing: Some(Bracketing::Off),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_multiple_exposure(MultipleExposure::off()),
                CameraSettings {
                    multiple_exposure: Some(MultipleExposure::off()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_daylight_saving_time(false),
                CameraSettings {
                    daylight_saving_time: Some(false),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_raw_bit_depth(12),
                CameraSettings {
                    raw_bit_depth: Some(12),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_raw_compression(RawCompression::HighEfficiency),
                CameraSettings {
                    raw_compression: Some(RawCompression::HighEfficiency),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_dual_pixel_raw(false),
                CameraSettings {
                    dual_pixel_raw: Some(false),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_jpeg_quality(JpegQuality::Basic),
                CameraSettings {
                    jpeg_quality: Some(JpegQuality::Basic),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_jpeg_compression(JpegCompression::SizePriority),
                CameraSettings {
                    jpeg_compression: Some(JpegCompression::SizePriority),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_contrast(Contrast::Normal),
                CameraSettings {
                    contrast: Some(Contrast::Normal),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_saturation(Saturation::High),
                CameraSettings {
                    saturation: Some(Saturation::High),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_sharpness(Sharpness::Hard),
                CameraSettings {
                    sharpness: Some(Sharpness::Hard),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_scene_capture_type(SceneCaptureType::Standard),
                CameraSettings {
                    scene_capture_type: Some(SceneCaptureType::Standard),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_custom_rendered(false),
                CameraSettings {
                    custom_rendered: Some(false),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_gain_control(GainControl::NoAdjustment),
                CameraSettings {
                    gain_control: Some(GainControl::NoAdjustment),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_picture_style(PictureControl::default().into()),
                CameraSettings {
                    picture_style: Some(PictureStyle::Nikon(PictureControl::default())),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_clarity(3),
                CameraSettings {
                    clarity: Some(3),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_dynamic_range_optimization(ActiveDLighting::Off.into()),
                CameraSettings {
                    dynamic_range_optimization: Some(DynamicRangeOptimization::Nikon(
                        ActiveDLighting::Off,
                    )),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_highlight_tone_priority(HighlightTonePriority::On),
                CameraSettings {
                    highlight_tone_priority: Some(HighlightTonePriority::On),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_high_dynamic_range(Hdr::off().into()),
                CameraSettings {
                    high_dynamic_range: Some(HighDynamicRange::Nikon(Hdr::off())),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_hdr_pq(false),
                CameraSettings {
                    hdr_pq: Some(false),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_high_iso_noise_reduction(HighIsoNoiseReduction::Auto),
                CameraSettings {
                    high_iso_noise_reduction: Some(HighIsoNoiseReduction::Auto),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_long_exposure_noise_reduction(LongExposureNoiseReduction::Off),
                CameraSettings {
                    long_exposure_noise_reduction: Some(LongExposureNoiseReduction::Off),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_multi_frame_noise_reduction(true),
                CameraSettings {
                    multi_frame_noise_reduction: Some(true),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_vignetting_correction(VignetteControl::High.into()),
                CameraSettings {
                    vignetting_correction: Some(VignettingCorrection::Nikon(VignetteControl::High)),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_distortion_correction(AutoDistortionControl::Off.into()),
                CameraSettings {
                    distortion_correction: Some(DistortionCorrection::Nikon(
                        AutoDistortionControl::Off,
                    )),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_chromatic_aberration_correction(LensCompensation::Off.into()),
                CameraSettings {
                    chromatic_aberration_correction: Some(ChromaticAberrationCorrection::Sony(
                        LensCompensation::Off,
                    )),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_digital_lens_optimizer(DigitalLensOptimizer::Standard),
                CameraSettings {
                    digital_lens_optimizer: Some(DigitalLensOptimizer::Standard),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_diffraction_compensation(false),
                CameraSettings {
                    diffraction_compensation: Some(false),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_scene(Scene::Nikon("PORTRAIT".to_owned())),
                CameraSettings {
                    scene: Some(Scene::Nikon("PORTRAIT".to_owned())),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
}

#[test]
fn every_builder_in_a_chain_equals_the_value_built_field_by_field() {
    let settings = CameraSettings::default()
        .with_white_balance(
            WhiteBalance::default()
                .with_mode(WhiteBalanceMode::Auto)
                .with_color_temperature(5_200)
                .with_fine_tune(WhiteBalanceFineTune::new(
                    signed_fraction(-24, 4),
                    signed_fraction(4, 4),
                ))
                .with_preset_slot(2)
                .with_fluorescent_lamp(FluorescentLamp::CoolWhite),
        )
        .with_exposure_program(ExposureProgram::AperturePriority)
        .with_metering_mode(MeteringMode::MultiSegment)
        .with_flash(
            Flash::fired()
                .with_mode(FlashMode::Fill)
                .with_red_eye_reduction(true)
                .with_return_light(true)
                .with_source(FlashSource::External)
                .with_control(FlashControl::Ttl)
                .with_sync(FlashSync::Slow)
                .with_compensation(signed_fraction(-2, 6)),
        )
        .with_shutter(Shutter::ElectronicFrontCurtain)
        .with_anti_flicker_shooting(true)
        .with_electronic_front_curtain_setting(true)
        .with_image_area(ImageArea::FullFrame)
        .with_aps_c_capture_setting(ApsCCapture::On)
        .with_raw_image_size(RawImageSize::Large)
        .with_color_space(ColorSpace::AdobeRgb)
        .with_focus_mode(FocusMode::Continuous)
        .with_focus_area_mode(FocusAreaMode::Tracking)
        .with_af_fine_tune(AfFineTune::on().with_value(-5))
        .with_stabilization(Stabilization::on().with_mode(StabilizationMode::Active))
        .with_auto_iso(true)
        .with_exposure_fine_tune(signed_fraction(-3, 6))
        .with_release_mode(ReleaseMode::Continuous)
        .with_bracketing(Bracketing::Exposure)
        .with_multiple_exposure(MultipleExposure::on())
        .with_daylight_saving_time(true)
        .with_raw_bit_depth(14)
        .with_raw_compression(RawCompression::Lossless)
        .with_dual_pixel_raw(true)
        .with_jpeg_quality(JpegQuality::Fine)
        .with_jpeg_compression(JpegCompression::OptimalQuality)
        .with_contrast(Contrast::Hard)
        .with_saturation(Saturation::Low)
        .with_sharpness(Sharpness::Soft)
        .with_scene_capture_type(SceneCaptureType::Portrait)
        .with_custom_rendered(true)
        .with_gain_control(GainControl::HighGainUp)
        .with_picture_style(PictureStyle::from(
            PictureControl::default()
                .with_name("VIVID-KR")
                .with_base("VIVID")
                .with_adjustment(PictureControlAdjustment::FullControl)
                .with_quick_adjust(steps(1, 1))
                .with_quick_sharp(steps(2, 1))
                .with_sharpening(steps(20, 4))
                .with_mid_range_sharpening(steps(14, 4))
                .with_clarity(steps(8, 4))
                .with_contrast(PictureControlValue::Auto)
                .with_brightness(steps(-4, 4))
                .with_saturation(steps(3, 4))
                .with_hue(steps(-1, 4))
                .with_filter_effect(PictureControlFilterEffect::Red)
                .with_toning(PictureControlToning::Sepia)
                .with_toning_saturation(steps(5, 4)),
        ))
        .with_clarity(-2)
        .with_dynamic_range_optimization(DynamicRangeOptimization::from(ActiveDLighting::High))
        .with_highlight_tone_priority(HighlightTonePriority::Enhanced)
        .with_high_dynamic_range(HighDynamicRange::from(
            Hdr::on()
                .with_strength(HdrStrength::ExtraHigh)
                .with_exposure_differential(HdrExposureDifferential::Ev(Rational {
                    numerator: 2,
                    denominator: 1,
                }))
                .with_smoothing(HdrSmoothing::High),
        ))
        .with_hdr_pq(true)
        .with_high_iso_noise_reduction(HighIsoNoiseReduction::MediumHigh)
        .with_long_exposure_noise_reduction(LongExposureNoiseReduction::On)
        .with_multi_frame_noise_reduction(false)
        .with_vignetting_correction(VignettingCorrection::from(VignetteControl::Low))
        .with_distortion_correction(DistortionCorrection::from(
            AutoDistortionControl::OnUnderwater,
        ))
        .with_chromatic_aberration_correction(LensCompensation::Auto.into())
        .with_digital_lens_optimizer(DigitalLensOptimizer::High)
        .with_diffraction_compensation(true)
        .with_scene(Scene::Nikon("AUTO(FLASH OFF)".to_owned()));
    assert_eq!(settings, full_settings());
}

#[test]
fn a_later_value_replaces_an_earlier_one() {
    let earlier = CameraSettings::default()
        .with_white_balance(WhiteBalance::default().with_color_temperature(1))
        .with_exposure_program(ExposureProgram::Manual)
        .with_metering_mode(MeteringMode::Average)
        .with_flash(Flash::not_fired())
        .with_shutter(Shutter::Mechanical)
        .with_anti_flicker_shooting(false)
        .with_electronic_front_curtain_setting(false)
        .with_image_area(ImageArea::Crop2_7x)
        .with_aps_c_capture_setting(ApsCCapture::Off)
        .with_raw_image_size(RawImageSize::Medium)
        .with_color_space(ColorSpace::Srgb)
        .with_focus_mode(FocusMode::Single)
        .with_focus_area_mode(FocusAreaMode::Pinpoint)
        .with_af_fine_tune(AfFineTune::off().with_value(3))
        .with_stabilization(Stabilization::off().with_mode(StabilizationMode::Sport))
        .with_auto_iso(false)
        .with_exposure_fine_tune(signed_fraction(1, 6))
        .with_release_mode(ReleaseMode::SelfTimer)
        .with_bracketing(Bracketing::DynamicRange)
        .with_multiple_exposure(MultipleExposure::off())
        .with_daylight_saving_time(false)
        .with_raw_bit_depth(12)
        .with_raw_compression(RawCompression::Lossy)
        .with_dual_pixel_raw(false)
        .with_jpeg_quality(JpegQuality::Light)
        .with_jpeg_compression(JpegCompression::SizePriority)
        .with_contrast(Contrast::Soft)
        .with_saturation(Saturation::High)
        .with_sharpness(Sharpness::Hard)
        .with_scene_capture_type(SceneCaptureType::NightScene)
        .with_custom_rendered(false)
        .with_gain_control(GainControl::LowGainDown)
        .with_picture_style(PictureControl::default().with_name("FLAT").into())
        .with_clarity(3)
        .with_dynamic_range_optimization(ActiveDLighting::Low.into())
        .with_highlight_tone_priority(HighlightTonePriority::On)
        .with_high_dynamic_range(Hdr::off().into())
        .with_hdr_pq(false)
        .with_high_iso_noise_reduction(HighIsoNoiseReduction::Off)
        .with_long_exposure_noise_reduction(LongExposureNoiseReduction::Off)
        .with_multi_frame_noise_reduction(true)
        .with_vignetting_correction(VignetteControl::Normal.into())
        .with_distortion_correction(AutoDistortionControl::On.into())
        .with_chromatic_aberration_correction(LensCompensation::Off.into())
        .with_digital_lens_optimizer(DigitalLensOptimizer::Standard)
        .with_diffraction_compensation(false)
        .with_scene(Scene::Nikon("SPORT".to_owned()));
    // Every value of `earlier` differs from the full record's, so each
    // builder below has one to replace.
    let full = full_settings();
    let settings = earlier
        .with_white_balance(full.white_balance.clone())
        .with_exposure_program(ExposureProgram::AperturePriority)
        .with_metering_mode(MeteringMode::MultiSegment)
        .with_flash(full.flash.unwrap())
        .with_shutter(Shutter::ElectronicFrontCurtain)
        .with_anti_flicker_shooting(true)
        .with_electronic_front_curtain_setting(true)
        .with_image_area(ImageArea::FullFrame)
        .with_aps_c_capture_setting(ApsCCapture::On)
        .with_raw_image_size(RawImageSize::Large)
        .with_color_space(ColorSpace::AdobeRgb)
        .with_focus_mode(FocusMode::Continuous)
        .with_focus_area_mode(FocusAreaMode::Tracking)
        .with_af_fine_tune(AfFineTune::on().with_value(-5))
        .with_stabilization(Stabilization::on().with_mode(StabilizationMode::Active))
        .with_auto_iso(true)
        .with_exposure_fine_tune(signed_fraction(-3, 6))
        .with_release_mode(ReleaseMode::Continuous)
        .with_bracketing(Bracketing::Exposure)
        .with_multiple_exposure(MultipleExposure::on())
        .with_daylight_saving_time(true)
        .with_raw_bit_depth(14)
        .with_raw_compression(RawCompression::Lossless)
        .with_dual_pixel_raw(true)
        .with_jpeg_quality(JpegQuality::Fine)
        .with_jpeg_compression(JpegCompression::OptimalQuality)
        .with_contrast(Contrast::Hard)
        .with_saturation(Saturation::Low)
        .with_sharpness(Sharpness::Soft)
        .with_scene_capture_type(SceneCaptureType::Portrait)
        .with_custom_rendered(true)
        .with_gain_control(GainControl::HighGainUp)
        .with_picture_style(full_control().into())
        .with_clarity(-2)
        .with_dynamic_range_optimization(ActiveDLighting::High.into())
        .with_highlight_tone_priority(HighlightTonePriority::Enhanced)
        .with_high_dynamic_range(full_hdr().into())
        .with_hdr_pq(true)
        .with_high_iso_noise_reduction(HighIsoNoiseReduction::MediumHigh)
        .with_long_exposure_noise_reduction(LongExposureNoiseReduction::On)
        .with_multi_frame_noise_reduction(false)
        .with_vignetting_correction(VignetteControl::Low.into())
        .with_distortion_correction(AutoDistortionControl::OnUnderwater.into())
        .with_chromatic_aberration_correction(LensCompensation::Auto.into())
        .with_digital_lens_optimizer(DigitalLensOptimizer::High)
        .with_diffraction_compensation(true)
        .with_scene(full.scene.clone().unwrap());
    assert_eq!(settings, full);
}

#[test]
fn settings_collect_in_a_set() {
    let all: std::collections::HashSet<CameraSettings> =
        [full_settings(), CameraSettings::default(), full_settings()]
            .into_iter()
            .collect();
    assert_eq!(all.len(), 2);
}
