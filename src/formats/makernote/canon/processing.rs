// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera processed the picture, as Canon's MakerNote records it, with the
//! settings that Canon alone has and the scene.
//!
//! The CR3 notes say where each value lies, which codes files hold and which of two
//! records is read where both have a value
//! (`docs/formats/cr3/makernote-and-metadata.md`, sections 10
//! and 11). The codes and their
//! names are ExifTool's, read in its published tag documentation, with Canon's own
//! words where its manuals have others.
//!
//! A list of codes is read whole, since files hold part of each (ADR011).

use std::io::{Read, Seek};

use super::record::Record;
use super::rules;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::dynamic_range_optimization::{
    AutoLightingOptimizer, DynamicRangeOptimization, HighlightTonePriority,
};
use crate::metadata::camera_settings::high_dynamic_range::{CanonHdrMode, HighDynamicRange};
use crate::metadata::camera_settings::lens_corrections::{
    ChromaticAberrationCorrection, DigitalLensOptimizer, DistortionCorrection,
    LensAberrationCorrection, VignettingCorrection,
};
use crate::metadata::camera_settings::multiple_exposure::{
    MultipleExposure, MultipleExposureBlendMode,
};
use crate::metadata::camera_settings::noise_reduction::{
    HighIsoNoiseReduction, LongExposureNoiseReduction,
};
use crate::metadata::camera_settings::picture_style::{
    CanonPictureStyle, CanonPictureStyleFilterEffect, CanonPictureStyleKind,
    CanonPictureStyleToningEffect, PictureStyle,
};
use crate::metadata::camera_settings::scene::{Scene, SpecialSceneMode};

/// The places in CameraSettings that this file reads.
mod camera_settings_places {
    /// The special scene mode, or the auto mode.
    pub(super) const SCENE_MODE: usize = 11;
    /// The contrast of the Picture Style.
    pub(super) const CONTRAST: usize = 13;
    /// Its saturation.
    pub(super) const SATURATION: usize = 14;
    /// Its color tone.
    pub(super) const COLOR_TONE: usize = 42;
    /// Clarity.
    pub(super) const CLARITY: usize = 51;
    /// HDR shooting (PQ).
    pub(super) const HDR_PQ: usize = 52;
}

/// The places in ProcessingInfo that this file reads.
mod processing_info_places {
    /// The sharpness of the Picture Style, its strength on later bodies.
    pub(super) const SHARPNESS: usize = 2;
    /// The Picture Style.
    pub(super) const PICTURE_STYLE: usize = 10;
    /// The fineness of its sharpness.
    pub(super) const FINENESS: usize = 14;
    /// The threshold of its sharpness.
    pub(super) const THRESHOLD: usize = 15;
}

/// The places in FileInfo that this file reads.
mod file_info_places {
    /// The long exposure noise reduction, on a body that does not have it in
    /// LightingOpt. Every body that has it there writes -1 here.
    pub(super) const LONG_EXPOSURE_NOISE_REDUCTION: usize = 8;
    /// The filter effect of a monochrome Picture Style.
    pub(super) const FILTER_EFFECT: usize = 14;
    /// Its toning effect.
    pub(super) const TONING_EFFECT: usize = 15;
    /// Anti-flicker shooting.
    pub(super) const ANTI_FLICKER: usize = 32;
}

/// The places in LightingOpt that this file reads.
mod lighting_places {
    /// The Auto Lighting Optimizer.
    pub(super) const AUTO_LIGHTING_OPTIMIZER: usize = 2;
    /// Highlight tone priority.
    pub(super) const HIGHLIGHT_TONE_PRIORITY: usize = 3;
    /// The long exposure noise reduction.
    pub(super) const LONG_EXPOSURE_NOISE_REDUCTION: usize = 4;
    /// The high ISO speed noise reduction.
    pub(super) const HIGH_ISO_NOISE_REDUCTION: usize = 5;
    /// The Digital Lens Optimizer.
    pub(super) const DIGITAL_LENS_OPTIMIZER: usize = 10;
    /// Dual Pixel RAW.
    pub(super) const DUAL_PIXEL_RAW: usize = 11;
}

/// The places in MultiExp that this file reads.
mod multiple_exposure_places {
    /// Whether the picture was merged from several exposures.
    pub(super) const MULTIPLE_EXPOSURE: usize = 1;
    /// How they were merged.
    pub(super) const BLEND_MODE: usize = 2;
    /// How many there were.
    pub(super) const EXPOSURE_COUNT: usize = 3;
}

/// The places in VignettingCorr2 that this file reads. LightingOpt has the same
/// corrections in its numbers 1, 6 and 7, which seem to say how the camera was set. The
/// first of them contradicts its documentation, and the others have none.
mod lens_correction_places {
    /// The peripheral illumination correction.
    pub(super) const PERIPHERAL_ILLUMINATION: usize = 5;
    /// The chromatic aberration correction.
    pub(super) const CHROMATIC_ABERRATION: usize = 6;
    /// The distortion correction.
    pub(super) const DISTORTION: usize = 7;
}

/// The place in HDRInfo of HDR Mode.
const HDR_MODE: usize = 1;

/// The models whose manual has Clarity, by the name their files record. Each file of them
/// holds 0 for it.
///
/// Every other model gives none. Six more hold [`NO_VALUE`]. The PowerShot G5 X Mark II
/// and G7 X Mark III hold 1 on every file, and the guide of the first has no such
/// setting. So the number is no proof of the setting on a model not looked at.
const MODELS_WITH_CLARITY: [&str; 13] = [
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

/// What CameraSettings holds for a value that the camera does not record, read as
/// signed.
const NO_VALUE: i32 = 32_767;

/// `settings` with how the camera processed the picture, from what the MakerNote's
/// directory `ifd` records. `camera_settings` and `file_info` are its records
/// CameraSettings and FileInfo, which its caller has read, and `model` the camera's name
/// as the file records it. Each value is read by its own rule, so that a damaged one costs only itself:
///
/// - **the picture style** is the Picture Style that ProcessingInfo names, with the
///   values of four records ([`picture_style`]);
/// - **the dynamic range optimization** is the Auto Lighting Optimizer of LightingOpt
///   ([`auto_lighting_optimizer`]), and **Highlight tone priority** the number after it
///   ([`highlight_tone_priority`]);
/// - **the high dynamic range setting** is the HDR Mode of HDRInfo ([`hdr_mode`]), and
///   **HDR shooting (PQ)** is CameraSettings' ([`on_or_off`]);
/// - **the long exposure noise reduction** is LightingOpt's ([`long_exposure`]), or
///   FileInfo's where LightingOpt is missing or ends before it, as on many EOS bodies
///   ([`older_long_exposure`]);
/// - **the high ISO noise reduction** is LightingOpt's ([`high_iso`]);
/// - **the vignetting, distortion and chromatic aberration corrections** are those of
///   VignettingCorr2 ([`lens_correction`]);
/// - **the Digital Lens Optimizer** is LightingOpt's ([`digital_lens_optimizer`]);
/// - **Clarity** is CameraSettings', on the [`MODELS_WITH_CLARITY`];
/// - **Dual Pixel RAW** is LightingOpt's and **anti-flicker shooting** FileInfo's, each
///   on or off ([`on_or_off`]);
/// - **the multiple exposure** is MultiExp's ([`multiple_exposure`]);
/// - **the scene** is the special scene mode of CameraSettings ([`special_scene_mode`]).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn processing<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    mut settings: CameraSettings,
    camera_settings: &Record,
    file_info: Option<&Record>,
    model: Option<&str>,
) -> Result<CameraSettings> {
    let processing_info = Record::read(src, ifd, rules::PROCESSING_INFO)?;
    let user_styles = ifd.get(src, rules::USER_PICTURE_STYLES)?;
    settings.picture_style = processing_info
        .and_then(|info| picture_style(&info, user_styles, camera_settings, file_info))
        .map(PictureStyle::Canon);
    let lighting = Record::read(src, ifd, rules::LIGHTING_OPT)?;
    let lighting = |place| lighting.as_ref().and_then(|record| record.number(place));
    let file_info = |place| file_info.and_then(|record| record.number(place));
    settings.dynamic_range_optimization = lighting(lighting_places::AUTO_LIGHTING_OPTIMIZER)
        .and_then(auto_lighting_optimizer)
        .map(DynamicRangeOptimization::Canon);
    settings.highlight_tone_priority =
        lighting(lighting_places::HIGHLIGHT_TONE_PRIORITY).and_then(highlight_tone_priority);
    settings.high_dynamic_range = Record::read(src, ifd, rules::HDR_INFO)?
        .and_then(|record| record.number(HDR_MODE))
        .and_then(hdr_mode)
        .map(HighDynamicRange::Canon);
    settings.hdr_pq = camera_settings
        .number(camera_settings_places::HDR_PQ)
        .and_then(on_or_off);
    settings.high_iso_noise_reduction =
        lighting(lighting_places::HIGH_ISO_NOISE_REDUCTION).and_then(high_iso);
    settings.long_exposure_noise_reduction =
        match lighting(lighting_places::LONG_EXPOSURE_NOISE_REDUCTION) {
            Some(code) => long_exposure(code),
            None => file_info(file_info_places::LONG_EXPOSURE_NOISE_REDUCTION)
                .and_then(older_long_exposure),
        };
    settings.digital_lens_optimizer =
        lighting(lighting_places::DIGITAL_LENS_OPTIMIZER).and_then(digital_lens_optimizer);
    let corrections = Record::read(src, ifd, rules::VIGNETTING_CORR_2)?;
    let correction = |place| {
        let code = corrections.as_ref()?.number(place)?;
        lens_correction(code)
    };
    settings.vignetting_correction = correction(lens_correction_places::PERIPHERAL_ILLUMINATION)
        .map(VignettingCorrection::Canon);
    settings.distortion_correction =
        correction(lens_correction_places::DISTORTION).map(DistortionCorrection::Canon);
    settings.chromatic_aberration_correction =
        correction(lens_correction_places::CHROMATIC_ABERRATION)
            .map(ChromaticAberrationCorrection::Canon);
    settings.clarity = camera_settings
        .signed_short(camera_settings_places::CLARITY)
        .filter(|&level| level != NO_VALUE)
        .filter(|_| model.is_some_and(|model| MODELS_WITH_CLARITY.contains(&model)));
    settings.dual_pixel_raw = lighting(lighting_places::DUAL_PIXEL_RAW).and_then(on_or_off);
    settings.anti_flicker_shooting = file_info(file_info_places::ANTI_FLICKER).and_then(on_or_off);
    settings.multiple_exposure =
        Record::read(src, ifd, rules::MULTI_EXP)?.and_then(|record| multiple_exposure(&record));
    settings.scene = camera_settings
        .number(camera_settings_places::SCENE_MODE)
        .and_then(special_scene_mode)
        .map(Scene::Canon);
    Ok(settings)
}

/// The Picture Style that ProcessingInfo, `info`, names ([`style_kind`]), with its
/// values. `None` where it names none.
///
/// - **The base** is the one of `user_styles`, the codes of 0x4008, that belongs to a
///   user-defined style. The three codes stand in the order of the three styles.
/// - **The sharpness** with its fineness and its threshold is ProcessingInfo's, where -1
///   stands for no value.
/// - **The contrast, the saturation and the color tone** are CameraSettings', where
///   [`NO_VALUE`] stands for none. All of these are of the style in use.
/// - **The filter and the toning effect** are FileInfo's.
///
/// Every file holds values in the ranges of Canon's manuals.
fn picture_style(
    info: &Record,
    user_styles: Option<[u32; 3]>,
    camera_settings: &Record,
    file_info: Option<&Record>,
) -> Option<CanonPictureStyle> {
    let code = info.number(processing_info_places::PICTURE_STYLE)?;
    let base = match code {
        33 => user_styles.map(|[first, _, _]| first),
        34 => user_styles.map(|[_, second, _]| second),
        35 => user_styles.map(|[_, _, third]| third),
        _ => None,
    };
    let sharpness = |place| info.signed_short(place).filter(|&value| value != -1);
    let value = |place| {
        let value = camera_settings.signed_short(place);
        value.filter(|&value| value != NO_VALUE)
    };
    let effect = |place| file_info.and_then(|info| info.number(place));
    Some(CanonPictureStyle {
        kind: style_kind(code)?,
        base: base.and_then(style_kind),
        sharpness: sharpness(processing_info_places::SHARPNESS),
        sharpness_fineness: sharpness(processing_info_places::FINENESS),
        sharpness_threshold: sharpness(processing_info_places::THRESHOLD),
        contrast: value(camera_settings_places::CONTRAST),
        saturation: value(camera_settings_places::SATURATION),
        color_tone: value(camera_settings_places::COLOR_TONE),
        filter_effect: effect(file_info_places::FILTER_EFFECT).and_then(filter_effect),
        toning_effect: effect(file_info_places::TONING_EFFECT).and_then(toning_effect),
    })
}

/// The Picture Style that a `code` of ProcessingInfo or of 0x4008 names: 129 to 136 the
/// camera's presets and 33 to 35 the photographer's own, each on files, and 65 to 67 the
/// documentation's PC 1 to PC 3, on files as the base of a user-defined style.
///
/// `None` for 0 to 7, which bodies from before Picture Styles write. The documentation
/// names them after an older setting, such as "High Saturation" for 3, and Canon calls
/// none of them a Picture Style. `None` too for 255 and 65535, which stand for no style,
/// and for every other code.
fn style_kind(code: u32) -> Option<CanonPictureStyleKind> {
    Some(match code {
        33 => CanonPictureStyleKind::UserDefined1,
        34 => CanonPictureStyleKind::UserDefined2,
        35 => CanonPictureStyleKind::UserDefined3,
        65 => CanonPictureStyleKind::Pc1,
        66 => CanonPictureStyleKind::Pc2,
        67 => CanonPictureStyleKind::Pc3,
        129 => CanonPictureStyleKind::Standard,
        130 => CanonPictureStyleKind::Portrait,
        131 => CanonPictureStyleKind::Landscape,
        132 => CanonPictureStyleKind::Neutral,
        133 => CanonPictureStyleKind::Faithful,
        134 => CanonPictureStyleKind::Monochrome,
        135 => CanonPictureStyleKind::Auto,
        136 => CanonPictureStyleKind::FineDetail,
        _ => return None,
    })
}

/// The filter effect that a `code` of FileInfo names: 0
/// [`Off`](CanonPictureStyleFilterEffect::Off), the one code on files, 1 yellow, 2
/// orange, 3 red and 4 green. `None` for every other code, the 65535 of most files among
/// them.
fn filter_effect(code: u32) -> Option<CanonPictureStyleFilterEffect> {
    Some(match code {
        0 => CanonPictureStyleFilterEffect::Off,
        1 => CanonPictureStyleFilterEffect::Yellow,
        2 => CanonPictureStyleFilterEffect::Orange,
        3 => CanonPictureStyleFilterEffect::Red,
        4 => CanonPictureStyleFilterEffect::Green,
        _ => return None,
    })
}

/// The toning effect that a `code` of FileInfo names: 0
/// [`Off`](CanonPictureStyleToningEffect::Off), the one code on files, 1 sepia, 2 blue, 3
/// purple and 4 green. `None` for every other code, the 65535 of most files among them.
fn toning_effect(code: u32) -> Option<CanonPictureStyleToningEffect> {
    Some(match code {
        0 => CanonPictureStyleToningEffect::Off,
        1 => CanonPictureStyleToningEffect::Sepia,
        2 => CanonPictureStyleToningEffect::Blue,
        3 => CanonPictureStyleToningEffect::Purple,
        4 => CanonPictureStyleToningEffect::Green,
        _ => return None,
    })
}

/// The step of the Auto Lighting Optimizer that a `code` of LightingOpt names: 0
/// [`Standard`](AutoLightingOptimizer::Standard), 1 [`Low`](AutoLightingOptimizer::Low),
/// 2 [`High`](AutoLightingOptimizer::High), which the documentation calls strong, and 3
/// [`Off`](AutoLightingOptimizer::Off), each on files. `None` for every other code.
fn auto_lighting_optimizer(code: u32) -> Option<AutoLightingOptimizer> {
    Some(match code {
        0 => AutoLightingOptimizer::Standard,
        1 => AutoLightingOptimizer::Low,
        2 => AutoLightingOptimizer::High,
        3 => AutoLightingOptimizer::Off,
        _ => return None,
    })
}

/// Highlight tone priority, as a `code` of LightingOpt names it: 0
/// [`Off`](HighlightTonePriority::Off) and 1 [`On`](HighlightTonePriority::On), each on
/// files, and 2 [`Enhanced`](HighlightTonePriority::Enhanced), documented only. `None`
/// for every other code.
fn highlight_tone_priority(code: u32) -> Option<HighlightTonePriority> {
    Some(match code {
        0 => HighlightTonePriority::Off,
        1 => HighlightTonePriority::On,
        2 => HighlightTonePriority::Enhanced,
        _ => return None,
    })
}

/// HDR Mode, as a `code` of HDRInfo names it: 0 [`off`](CanonHdrMode::off), which every
/// file holds, and 1 and 2 [`on`](CanonHdrMode::on), documented only.
///
/// The documentation calls 1 auto. The menu's Auto is a dynamic range that the camera
/// chooses, under an HDR Mode that is on, so 1 is read as on. `None` for every other
/// code.
fn hdr_mode(code: u32) -> Option<CanonHdrMode> {
    match code {
        0 => Some(CanonHdrMode::off()),
        1 | 2 => Some(CanonHdrMode::on()),
        _ => None,
    }
}

/// Whether a setting was on, from a `code` that is 0 for off and 1 for on. `None` for
/// every other code, the 65535 of a body without the setting among them.
fn on_or_off(code: u32) -> Option<bool> {
    match code {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// The high ISO noise reduction that a `code` of LightingOpt names: 0
/// [`Standard`](HighIsoNoiseReduction::Standard), 1
/// [`Low`](HighIsoNoiseReduction::Low), 2 [`High`](HighIsoNoiseReduction::High), which
/// the documentation calls strong, and 3 [`Off`](HighIsoNoiseReduction::Off), each on
/// files. `None` for every other code.
fn high_iso(code: u32) -> Option<HighIsoNoiseReduction> {
    Some(match code {
        0 => HighIsoNoiseReduction::Standard,
        1 => HighIsoNoiseReduction::Low,
        2 => HighIsoNoiseReduction::High,
        3 => HighIsoNoiseReduction::Off,
        _ => return None,
    })
}

/// The long exposure noise reduction that a `code` of LightingOpt names: 0
/// [`Off`](LongExposureNoiseReduction::Off), 1
/// [`Auto`](LongExposureNoiseReduction::Auto) and 2
/// [`On`](LongExposureNoiseReduction::On), each on files. `None` for every other code.
fn long_exposure(code: u32) -> Option<LongExposureNoiseReduction> {
    Some(match code {
        0 => LongExposureNoiseReduction::Off,
        1 => LongExposureNoiseReduction::Auto,
        2 => LongExposureNoiseReduction::On,
        _ => return None,
    })
}

/// The long exposure noise reduction that a `code` of FileInfo names: 3, and 1 on the
/// EOS-1D, [`On`](LongExposureNoiseReduction::On), and 4
/// [`Auto`](LongExposureNoiseReduction::Auto). 1 is documented only.
///
/// `None` for 0, which is documented as off. The documentation says that the number is
/// on some bodies how the camera was set, and on others what it did. A 0 of the second
/// kind says that this picture was not reduced, and nothing of the setting. The number is
/// the setting on eight bodies, whose files hold 3 or 4 on a short exposure. Nothing tells
/// for the others. One rule serves them all, so a file of these bodies never says off, as
/// a Nikon file never does.
///
/// `None` for every other code, the 65535 of a body that has it in LightingOpt among
/// them.
fn older_long_exposure(code: u32) -> Option<LongExposureNoiseReduction> {
    Some(match code {
        1 | 3 => LongExposureNoiseReduction::On,
        4 => LongExposureNoiseReduction::Auto,
        _ => return None,
    })
}

/// The lens aberration correction that a `code` of VignettingCorr2 names: 0
/// [`Off`](LensAberrationCorrection::Off) and 1 [`On`](LensAberrationCorrection::On), each
/// on files for each of the three. `None` for every other code.
///
/// It seems to say what the camera did, where LightingOpt says how it was set. On four
/// EOS R files LightingOpt has a correction on and this record none. Their lens has no
/// name in the file, and Canon's guide says that the camera corrects when it has the
/// lens's data.
fn lens_correction(code: u32) -> Option<LensAberrationCorrection> {
    match code {
        0 => Some(LensAberrationCorrection::Off),
        1 => Some(LensAberrationCorrection::On),
        _ => None,
    }
}

/// The step of the Digital Lens Optimizer that a `code` of LightingOpt names: 0
/// [`Off`](DigitalLensOptimizer::Off) and 1 [`Standard`](DigitalLensOptimizer::Standard),
/// each on files, and 2 [`High`](DigitalLensOptimizer::High), documented only. `None` for
/// every other code.
fn digital_lens_optimizer(code: u32) -> Option<DigitalLensOptimizer> {
    Some(match code {
        0 => DigitalLensOptimizer::Off,
        1 => DigitalLensOptimizer::Standard,
        2 => DigitalLensOptimizer::High,
        _ => return None,
    })
}

/// The multiple exposure of the record MultiExp: off for 0, and on for 1, which two files
/// hold, and 2, on for RAW, documented only. `None` for every other number.
///
/// Where it is on, the record says how the exposures were blended ([`exposure_blend_mode`])
/// and how many there were.
pub(super) fn multiple_exposure(record: &Record) -> Option<MultipleExposure> {
    match record.number(multiple_exposure_places::MULTIPLE_EXPOSURE)? {
        0 => Some(MultipleExposure::off()),
        1 | 2 => Some(MultipleExposure {
            on: true,
            blend_mode: record
                .number(multiple_exposure_places::BLEND_MODE)
                .and_then(exposure_blend_mode),
            exposure_count: record.number(multiple_exposure_places::EXPOSURE_COUNT),
        }),
        _ => None,
    }
}

/// How the exposures were blended, as a `code` of MultiExp names it: 0
/// [`Additive`](MultipleExposureBlendMode::Additive) and 1
/// [`Average`](MultipleExposureBlendMode::Average), each on a file, and 2
/// [`Bright`](MultipleExposureBlendMode::Bright) and 3
/// [`Dark`](MultipleExposureBlendMode::Dark), documented only. `None` for every other code.
fn exposure_blend_mode(code: u32) -> Option<MultipleExposureBlendMode> {
    Some(match code {
        0 => MultipleExposureBlendMode::Additive,
        1 => MultipleExposureBlendMode::Average,
        2 => MultipleExposureBlendMode::Bright,
        3 => MultipleExposureBlendMode::Dark,
        _ => return None,
    })
}

/// The special scene mode, or the auto mode, that a `code` of CameraSettings names. The
/// notes say which codes files hold (section 10, The scene modes).
///
/// The documentation's Super Macro 2, Night 2 and Low Light 2 are the modes without the
/// number. `None` for 1, which files hold under every mode that is no scene, and for
/// every code that the list lacks.
fn special_scene_mode(code: u32) -> Option<SpecialSceneMode> {
    Some(match code {
        0 => SpecialSceneMode::FullAuto,
        2 => SpecialSceneMode::Landscape,
        3 => SpecialSceneMode::FastShutter,
        4 => SpecialSceneMode::SlowShutter,
        5 | 258 => SpecialSceneMode::Night,
        6 => SpecialSceneMode::GrayScale,
        7 => SpecialSceneMode::Sepia,
        8 => SpecialSceneMode::Portrait,
        9 => SpecialSceneMode::Sports,
        10 => SpecialSceneMode::Macro,
        11 => SpecialSceneMode::BlackAndWhite,
        12 => SpecialSceneMode::PanFocus,
        13 => SpecialSceneMode::Vivid,
        14 => SpecialSceneMode::Neutral,
        15 => SpecialSceneMode::FlashOff,
        16 => SpecialSceneMode::LongShutter,
        17 | 29 => SpecialSceneMode::SuperMacro,
        18 => SpecialSceneMode::Foliage,
        19 => SpecialSceneMode::Indoor,
        20 => SpecialSceneMode::Fireworks,
        21 => SpecialSceneMode::Beach,
        22 => SpecialSceneMode::Underwater,
        23 => SpecialSceneMode::Snow,
        24 => SpecialSceneMode::KidsAndPets,
        25 => SpecialSceneMode::NightSnapshot,
        26 => SpecialSceneMode::DigitalMacro,
        27 => SpecialSceneMode::MyColors,
        28 => SpecialSceneMode::MovieSnap,
        30 => SpecialSceneMode::ColorAccent,
        31 => SpecialSceneMode::ColorSwap,
        32 => SpecialSceneMode::Aquarium,
        33 => SpecialSceneMode::Iso3200,
        34 => SpecialSceneMode::Iso6400,
        35 => SpecialSceneMode::CreativeLightEffect,
        36 => SpecialSceneMode::Easy,
        37 => SpecialSceneMode::QuickShot,
        38 => SpecialSceneMode::CreativeAuto,
        39 => SpecialSceneMode::ZoomBlur,
        40 | 265 => SpecialSceneMode::LowLight,
        41 => SpecialSceneMode::Nostalgic,
        42 => SpecialSceneMode::SuperVivid,
        43 => SpecialSceneMode::PosterEffect,
        44 => SpecialSceneMode::FaceSelfTimer,
        45 => SpecialSceneMode::Smile,
        46 => SpecialSceneMode::WinkSelfTimer,
        47 => SpecialSceneMode::FishEyeEffect,
        48 => SpecialSceneMode::MiniatureEffect,
        49 => SpecialSceneMode::HighSpeedBurst,
        50 => SpecialSceneMode::BestImageSelection,
        51 => SpecialSceneMode::HighDynamicRange,
        52 => SpecialSceneMode::HandheldNightScene,
        53 => SpecialSceneMode::MovieDigest,
        54 => SpecialSceneMode::LiveViewControl,
        55 => SpecialSceneMode::Discreet,
        56 => SpecialSceneMode::BlurReduction,
        57 => SpecialSceneMode::Monochrome,
        58 => SpecialSceneMode::ToyCameraEffect,
        59 => SpecialSceneMode::SceneIntelligentAuto,
        60 => SpecialSceneMode::HighSpeedBurstHq,
        61 => SpecialSceneMode::SmoothSkin,
        62 => SpecialSceneMode::SoftFocus,
        68 => SpecialSceneMode::Food,
        84 => SpecialSceneMode::HdrArtStandard,
        85 => SpecialSceneMode::HdrArtVivid,
        93 => SpecialSceneMode::HdrArtBold,
        257 => SpecialSceneMode::Spotlight,
        259 => SpecialSceneMode::NightPlus,
        260 => SpecialSceneMode::SuperNight,
        261 => SpecialSceneMode::Sunset,
        263 => SpecialSceneMode::NightScene,
        264 => SpecialSceneMode::Surface,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
