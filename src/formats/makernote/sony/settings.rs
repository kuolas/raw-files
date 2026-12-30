// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera settings the Sony MakerNote records, each read by its tag's
//! own rule, so that a damaged one costs only itself. The shutter used, the
//! raw compression and the family of the body are told here too, for
//! [`metadata`](fn@super::metadata).
//!
//! The ARW notes give each tag and its codes
//! (`docs/formats/arw/makernote-and-metadata.md`, sections 9.7, 9.10 and
//! 9.11).

use std::io::{Read, Seek};

use super::block::MakerNote;
use super::{CREATIVE_LOOK_VALUES, rules};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::{Picture, checked_color_temperature};
use crate::formats::raw_decoder::SONY_ARW_1;
use crate::formats::standard_tags::{self, RawStorage};
use crate::geometry::Size;
use crate::io::{ByteOrder, Source};
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::dynamic_range_optimization::{
    DRangeOptimizer, DynamicRangeOptimization,
};
use crate::metadata::camera_settings::flash::FlashSource;
use crate::metadata::camera_settings::focusing::{FocusAreaMode, FocusMode};
use crate::metadata::camera_settings::high_dynamic_range::{
    AutoHdr, AutoHdrExposureDifference, HighDynamicRange,
};
use crate::metadata::camera_settings::image_quality::{JpegQuality, RawCompression};
use crate::metadata::camera_settings::lens_corrections::{
    ChromaticAberrationCorrection, DistortionCorrection, LensCompensation, VignettingCorrection,
};
use crate::metadata::camera_settings::noise_reduction::{
    HighIsoNoiseReduction, LongExposureNoiseReduction,
};
use crate::metadata::camera_settings::picture_style::{
    CreativeLook, CreativeStyle, PictureStyle, SonyPictureStyle,
};
use crate::metadata::camera_settings::scene::{Scene, SceneSelection};
use crate::metadata::camera_settings::shutter_release::{Bracketing, ReleaseMode, Shutter};
use crate::metadata::camera_settings::stabilization::Stabilization;
use crate::metadata::camera_settings::white_balance::{WhiteBalanceFineTune, WhiteBalanceMode};
use crate::rational::{Rational, SignedRational};

/// How the camera was set for the picture: `settings`, what the standard
/// tags gave, with what `makernote` records. Each value is read by its own
/// rule, so that a damaged one costs only itself:
///
/// - **The white balance mode** is the one WhiteBalance's code names
///   ([`white_balance_mode`]), in place of the Exif tags' mode, which
///   records only auto or the kind of light, and calls the underwater
///   setting auto. When the code names none, the Exif tags' mode stays.
///   When it names a mode other than fluorescent, the lamp the Exif tags
///   gave is dropped: a lamp belongs to a fluorescent white balance alone.
///   No measured file shows them disagreeing.
/// - **The color temperature** is ColorTemperature, from 1 to 99,999 K
///   ([`checked_color_temperature`]), under whichever white balance
///   setting: the chosen color temperature under that setting, and the
///   custom white balance's own under custom. 0, which every other setting
///   holds on every file checked, records none.
/// - **The fine-tuning** is WBShiftAB_GM's ([`fine_tune`]).
/// - **The electronic front curtain setting** is
///   ElectronicFrontCurtainShutter's ([`electronic_front_curtain_setting`]).
/// - **The focus mode** is the one FocusMode's code names ([`focus_mode`]).
///   The focus point's reader takes manual focus from it ([`focus`]).
/// - **The AF-area mode** is the one AFAreaModeSetting's code names in the
///   list of `family`, the body's family ([`area_mode`]), whatever the
///   focus mode and whether or not the file gives a point. Without a
///   family, in a file with no Model, it is `None`.
/// - **The stabilization** is ImageStabilization's, on or off
///   ([`stabilization`]), with no mode.
/// - **The exposure fine-tuning** is ExposureStandardAdjustment's
///   ([`exposure_fine_tune`]).
/// - **The release mode** is the one ReleaseMode's code names
///   ([`release_mode`]). **The bracketing** it names takes the place of
///   the one the Exif tags gave, exposure bracketing from ExposureMode 2,
///   when it names one; when it names none, as for code 5, the Exif tags'
///   stays.
/// - **The flash** the Exif tags gave gains its source, from FlashAction's
///   code ([`flash_source`]), and its compensation, from
///   FlashExposureComp ([`flash_compensation`]). A file whose Exif tags
///   give no flash gets none from the MakerNote either, and one from a
///   camera without a flash function gets what the MakerNote records: the
///   RX0 and the FX30 record a compensation of zero. FlashLevel (0xB048), which repeats the
///   compensation in thirds of a stop, is not read.
/// - **The JPEG quality** is the first of Quality2, Quality in the JPEG
///   that `picture` says the file is, and JPEGQuality that names a step
///   ([`jpeg_quality`]).
/// - **The picture style** is the Creative Style or the Creative Look that
///   CreativeStyle's name and the three values beside it record
///   ([`picture_style`]).
/// - **The dynamic range optimization** is the D-Range Optimizer step
///   that DynamicRangeOptimizer's code names ([`d_range_optimizer`]).
///   0xB04F, which repeats it in three steps, is not read.
/// - **The high dynamic range setting** is the Auto HDR that the first
///   16-bit number of HDR records ([`auto_hdr`]). The second, whether the
///   camera made the HDR picture, is not read.
/// - **The high ISO noise reduction** is the step HighISONoiseReduction's
///   code names in the file that `picture` says it is
///   ([`high_iso_noise_reduction`]): a raw file's 0 gives none. 0xB050,
///   the DSC bodies' second tag, is not read.
/// - **The long exposure noise reduction** is the low half of
///   LongExposureNoiseReduction, one LONG or one SLONG
///   ([`long_exposure_noise_reduction`]). The high half, whether the
///   camera took the dark frame, is not read.
/// - **The multi-frame noise reduction** is MultiFrameNoiseReduction's
///   ([`multi_frame_noise_reduction`]).
/// - **The vignetting correction**, **the chromatic aberration
///   compensation** and **the distortion correction** are the three lens
///   compensations that 0x2011, 0x2012 and 0x2013 record
///   ([`lens_compensation`]), in a raw file and a JPEG alike. The raw
///   SubIFD's own correction codes are not read: they are not the menu's
///   settings.
/// - **The scene** is the Scene Selection that SceneMode's code names
///   ([`scene_selection`]), in a raw file and a JPEG alike.
///
/// The shutter used, the image area and the raw image size stay as
/// `settings` has them, `None`. [`MakerNote::metadata`] reads the shutter
/// used and the APS-C capture setting from an enciphered record. Sony
/// records no image area, only that setting, and gives an APS-C raw the raw
/// size code of a medium one. The exposure program, the metering mode and
/// the color space are the Exif tags' alone. Neither 0xB054 nor 0x0112,
/// which ExifTool's documentation names for the white balance, is read: on
/// the files checked, neither records the setting.
///
/// # Errors
///
/// `Io` when the reader fails.
///
/// [`MakerNote::metadata`]: crate::formats::makernote::Reader::metadata
/// [`focus`]: super::focus::focus
pub(super) fn camera_settings<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    mut settings: CameraSettings,
    family: Option<Family>,
    picture: Picture,
) -> Result<CameraSettings> {
    let ifd = &makernote.ifd;
    settings.jpeg_quality = jpeg_quality(ifd, picture);
    let mode = ifd
        .held(rules::WHITE_BALANCE)
        .and_then(|[code]| white_balance_mode(code));
    if let Some(mode) = mode {
        settings.white_balance.mode = Some(mode);
        // A lamp belongs to a fluorescent white balance alone.
        if mode != WhiteBalanceMode::Fluorescent {
            settings.white_balance.fluorescent_lamp = None;
        }
    }
    settings.white_balance.color_temperature = ifd
        .held(rules::COLOR_TEMPERATURE)
        .and_then(|[kelvin]| checked_color_temperature(kelvin));
    settings.white_balance.fine_tune = fine_tune(src, makernote)?;
    settings.electronic_front_curtain_setting = ifd
        .held(rules::ELECTRONIC_FRONT_CURTAIN)
        .and_then(|[code]| electronic_front_curtain_setting(code));
    settings.focus_mode = recorded_focus_mode(makernote);
    settings.focus_area_mode = family
        .zip(ifd.held(rules::AF_AREA_MODE))
        .and_then(|(family, [code])| area_mode(family, code));
    settings.stabilization = ifd
        .held(rules::IMAGE_STABILIZATION)
        .and_then(|[code]| stabilization(code));
    settings.exposure_fine_tune = exposure_fine_tune(src, makernote)?;
    if let Some([code]) = ifd.held(rules::RELEASE_MODE) {
        let (mode, bracketing) = release_mode(code);
        settings.release_mode = mode;
        if let Some(bracketing) = bracketing {
            settings.bracketing = Some(bracketing);
        }
    }
    settings.picture_style = picture_style(src, ifd)?;
    settings.dynamic_range_optimization = ifd
        .held(rules::DYNAMIC_RANGE_OPTIMIZER)
        .and_then(|[code]| d_range_optimizer(code))
        .map(DynamicRangeOptimization::Sony);
    settings.high_dynamic_range = ifd
        .held(rules::AUTO_HDR)
        .and_then(|[value]| auto_hdr(first_half(value, ifd.order())))
        .map(HighDynamicRange::Sony);
    settings.high_iso_noise_reduction = ifd
        .held(rules::HIGH_ISO_NOISE_REDUCTION)
        .and_then(|[code]| high_iso_noise_reduction(code, picture));
    settings.long_exposure_noise_reduction = ifd
        .held(rules::LONG_EXPOSURE_NOISE_REDUCTION)
        .map(|[value]| value)
        .or_else(|| {
            ifd.held(rules::SIGNED_LONG_EXPOSURE_NOISE_REDUCTION)
                .map(|[value]| value.cast_unsigned())
        })
        .and_then(long_exposure_noise_reduction);
    settings.multi_frame_noise_reduction = ifd
        .held(rules::MULTI_FRAME_NOISE_REDUCTION)
        .and_then(|[code]| multi_frame_noise_reduction(code));
    settings.vignetting_correction = ifd
        .held(rules::SHADING_COMPENSATION)
        .and_then(|[code]| lens_compensation(code))
        .map(VignettingCorrection::Sony);
    settings.chromatic_aberration_correction = ifd
        .held(rules::CHROMATIC_ABERRATION_COMPENSATION)
        .and_then(|[code]| lens_compensation(code))
        .map(ChromaticAberrationCorrection::Sony);
    settings.distortion_correction = ifd
        .held(rules::DISTORTION_COMPENSATION)
        .and_then(|[code]| lens_compensation(code))
        .map(DistortionCorrection::Sony);
    settings.scene = ifd
        .held(rules::SCENE_MODE)
        .and_then(|[code]| scene_selection(code))
        .map(Scene::Sony);
    if let Some(flash) = settings.flash.as_mut() {
        if let Some(source) = ifd
            .held(rules::FLASH_ACTION)
            .and_then(|[code]| flash_source(code))
        {
            *flash = flash.with_source(source);
        }
        if let Some(compensation) = flash_compensation(src, makernote)? {
            *flash = flash.with_compensation(compensation);
        }
    }
    Ok(settings)
}

/// The picture style that the MakerNote's IFD `ifd` records: its name,
/// CreativeStyle's text, read by the text rule ([`standard_tags::text`]),
/// and its contrast, saturation and sharpness, each one SLONG as recorded.
/// Each part is read on its own, so that a damaged one costs only itself.
///
/// It is a [`CreativeLook`] when the IFD also holds an entry of any of a
/// Creative Look's five further values ([`CREATIVE_LOOK_VALUES`]),
/// whatever its type, and a [`CreativeStyle`] otherwise (ARW notes,
/// section 9.11). An entry the IFD skipped as damaged keeps no tag, so
/// it is not counted: a look whose five entries were all skipped reads as
/// a Creative Style. Giving no style whenever the IFD skipped an entry
/// would cost every file with any damaged entry its style. `None` when none of the four parts gives a value: a
/// look's further values alone give no style. ColorMode (0xB029), which
/// repeats the name as a code, is not read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn picture_style<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<PictureStyle>> {
    let name = standard_tags::text(src, ifd, rules::CREATIVE_STYLE)?;
    let [contrast, saturation, sharpness] = [rules::CONTRAST, rules::SATURATION, rules::SHARPNESS]
        .map(|rule| ifd.held(rule).map(|[steps]| steps));
    if name.is_none() && contrast.is_none() && saturation.is_none() && sharpness.is_none() {
        return Ok(None);
    }
    let look = CREATIVE_LOOK_VALUES
        .clone()
        .any(|tag| ifd.entry(tag).is_some());
    Ok(Some(PictureStyle::Sony(if look {
        SonyPictureStyle::CreativeLook(CreativeLook {
            name,
            contrast,
            saturation,
            sharpness,
        })
    } else {
        SonyPictureStyle::CreativeStyle(CreativeStyle {
            name,
            contrast,
            saturation,
            sharpness,
        })
    })))
}

/// The D-Range Optimizer step a DynamicRangeOptimizer `code` names, in the
/// list ExifTool's published documentation gives, read whole, since files
/// hold part of it (ARW notes, section 9.11):
///
/// - 0 [`Off`](DRangeOptimizer::Off), 1
///   [`Standard`](DRangeOptimizer::Standard), 2
///   [`AdvancedAuto`](DRangeOptimizer::AdvancedAuto) and 3
///   [`Auto`](DRangeOptimizer::Auto), each on files;
/// - 8 to 12, [`AdvancedLevel1`](DRangeOptimizer::AdvancedLevel1) to
///   [`AdvancedLevel5`](DRangeOptimizer::AdvancedLevel5), documented only;
/// - 16 to 23, [`Level1`](DRangeOptimizer::Level1) to
///   [`Level8`](DRangeOptimizer::Level8), of which 16 and 20 are on
///   files.
///
/// `None` for every other code, such as 4 to 7 or 13 to 15, which the
/// list lacks.
fn d_range_optimizer(code: u32) -> Option<DRangeOptimizer> {
    use DRangeOptimizer::*;
    Some(match code {
        0 => Off,
        1 => Standard,
        2 => AdvancedAuto,
        3 => Auto,
        8 => AdvancedLevel1,
        9 => AdvancedLevel2,
        10 => AdvancedLevel3,
        11 => AdvancedLevel4,
        12 => AdvancedLevel5,
        16 => Level1,
        17 => Level2,
        18 => Level3,
        19 => Level4,
        20 => Level5,
        21 => Level6,
        22 => Level7,
        23 => Level8,
        _ => return None,
    })
}

/// The first of the two 16-bit numbers that the LONG `value`, read in
/// byte order `order`, holds as stored: the number in the value's first
/// two bytes. That is its low half in a little-endian file, as every
/// measured file that holds HDR is, and its high half in a big-endian
/// one.
fn first_half(value: u32, order: ByteOrder) -> u32 {
    match order {
        ByteOrder::Little => value & 0xFFFF,
        ByteOrder::Big => value >> 16,
    }
}

/// The Auto HDR that the first number of HDR, `code`, names, in the list
/// ExifTool's published documentation gives, read whole, since files hold
/// part of it (ARW notes, section 9.11):
///
/// - 0 [`off`](AutoHdr::off), which every measured file holds;
/// - 1, which the documentation calls auto, [`on`](AutoHdr::on) with the
///   exposure difference left to the camera,
///   [`Auto`](AutoHdrExposureDifference::Auto), documented only;
/// - 0x10 to 0x1A, on with a difference of 1.0 to 6.0 EV in steps of half
///   an EV, [`Ev`](AutoHdrExposureDifference::Ev) of `2/2` to `12/2`,
///   documented only.
///
/// `None` for every other code.
fn auto_hdr(code: u32) -> Option<AutoHdr> {
    match code {
        0 => Some(AutoHdr::off()),
        1 => Some(AutoHdr::on().with_exposure_difference(AutoHdrExposureDifference::Auto)),
        0x10..=0x1A => Some(
            AutoHdr::on().with_exposure_difference(AutoHdrExposureDifference::Ev(Rational {
                numerator: code - 0x10 + 2,
                denominator: 2,
            })),
        ),
        _ => None,
    }
}

/// The high ISO noise reduction step a HighISONoiseReduction `code` names
/// in the file that `picture` says it is, in the list ExifTool's
/// published documentation gives, read whole, since files hold part of it
/// (ARW notes, section 9.11):
///
/// - 0 [`Off`](HighIsoNoiseReduction::Off), in a picture file alone,
///   documented only for a JPEG and read alike in a TIFF picture, of which
///   no Sony file is known;
/// - 1 [`Low`](HighIsoNoiseReduction::Low), documented only;
/// - 2 [`Normal`](HighIsoNoiseReduction::Normal) and 3
///   [`High`](HighIsoNoiseReduction::High), on files;
/// - 256 [`Auto`](HighIsoNoiseReduction::Auto), documented only.
///
/// A raw file's 0 gives `None`. On all 2,024 shots of my ILCE-7M2 with
/// one raw file and one JPEG, the raw file holds 0 and the JPEG 2, so the
/// file contradicts the code's meaning there, and the rest of the list
/// stands. `None` too for every other code, the documentation's 65535,
/// "n/a", among them.
fn high_iso_noise_reduction(code: u32, picture: Picture) -> Option<HighIsoNoiseReduction> {
    Some(match code {
        0 => match picture {
            Picture::Rendered => HighIsoNoiseReduction::Off,
            Picture::Raw | Picture::Converted => return None,
        },
        1 => HighIsoNoiseReduction::Low,
        2 => HighIsoNoiseReduction::Normal,
        3 => HighIsoNoiseReduction::High,
        256 => HighIsoNoiseReduction::Auto,
        _ => return None,
    })
}

/// The long exposure noise reduction, on or off, as the low 16 bits of a
/// LongExposureNoiseReduction `value` record it: 0 off and 1 on
/// (ARW notes, section 9.11).
///
/// ExifTool's published documentation names whole values: 0 "Off", 1 "On
/// (unused)", 0x00010001 "On (dark subtracted)", and 0xFFFF0000 and
/// 0xFFFF0001, which eight older DSLRs write, "Off (65535)" and "On
/// (65535)". Their low half is the setting, and the files agree: every
/// file whose high half says the dark frame was taken is an exposure of
/// 1 s or longer. The high half is not read. `None` for any other low
/// half, as in 0xFFFFFFFF, "n/a".
fn long_exposure_noise_reduction(value: u32) -> Option<LongExposureNoiseReduction> {
    match value & 0xFFFF {
        0 => Some(LongExposureNoiseReduction::Off),
        1 => Some(LongExposureNoiseReduction::On),
        _ => None,
    }
}

/// Whether the multi-frame noise reduction was on, as a
/// MultiFrameNoiseReduction `code` records it: 0 off, which every
/// measured file holds, and 1 on, documented only (ARW notes, section
/// 9.11). `None` for every other code, the documentation's 255, "n/a",
/// among them.
fn multi_frame_noise_reduction(code: u32) -> Option<bool> {
    match code {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// The lens compensation that a `code` of 0x2011, 0x2012 or 0x2013
/// records, in the list ExifTool's published documentation gives for the
/// three, read whole, since files hold part of it (ARW notes, section
/// 9.11): 0 [`Off`](LensCompensation::Off) and 2
/// [`Auto`](LensCompensation::Auto), each on files. `None` for every other
/// code, the documentation's 4294967295, "n/a", among them, which the
/// fixed-lens bodies write.
fn lens_compensation(code: u32) -> Option<LensCompensation> {
    match code {
        0 => Some(LensCompensation::Off),
        2 => Some(LensCompensation::Auto),
        _ => None,
    }
}

/// The Scene Selection that a SceneMode `code` names, in the list
/// ExifTool's published documentation gives, read whole, since files hold
/// part of it (ARW notes, section 9.11):
///
/// - 1 [`Portrait`](SceneSelection::Portrait), 5
///   [`SportsAction`](SceneSelection::SportsAction), 6
///   [`Landscape`](SceneSelection::Landscape), 8
///   [`Macro`](SceneSelection::Macro), 16
///   [`IntelligentAuto`](SceneSelection::IntelligentAuto) and 22
///   [`AutoPlus`](SceneSelection::AutoPlus), on public files, and 17
///   [`NightViewPortrait`](SceneSelection::NightViewPortrait), on mine
///   alone;
/// - the rest documented only: 2 text, 3 night scene, 4 sunset, 7 night
///   portrait, 9 super macro, 18 sweep panorama, 19 Hand-held Twilight,
///   20 anti motion blur, 21 continuous priority AE, 23 3D sweep
///   panorama, 24 Superior Auto, 25 high sensitivity, 26 fireworks, 27
///   food, 28 pet and 33 HDR.
///
/// `None` for 0, the documentation's "Standard", which every file holds
/// under the program, priority and manual modes, for 65535, "n/a", and
/// for every code the list lacks, such as 10 to 15.
fn scene_selection(code: u32) -> Option<SceneSelection> {
    use SceneSelection::*;
    Some(match code {
        1 => Portrait,
        2 => Text,
        3 => NightScene,
        4 => Sunset,
        5 => SportsAction,
        6 => Landscape,
        7 => NightPortrait,
        8 => Macro,
        9 => SuperMacro,
        16 => IntelligentAuto,
        17 => NightViewPortrait,
        18 => SweepPanorama,
        19 => HandHeldTwilight,
        20 => AntiMotionBlur,
        21 => ContinuousPriorityAe,
        22 => AutoPlus,
        23 => SweepPanorama3d,
        24 => SuperiorAuto,
        25 => HighSensitivity,
        26 => Fireworks,
        27 => Food,
        28 => Pet,
        33 => Hdr,
        _ => return None,
    })
}

/// The JPEG quality step that the MakerNote's IFD `ifd` records, from the
/// first of three tags that names one, as the ARW notes give their lists,
/// each read whole, since files hold part of each (section 9.10):
///
/// 1. Quality2's second value ([`quality2_step`]), the step of the JPEG
///    written with the file. Its 0, no JPEG, names none, and in a raw file
///    ends the search: with no JPEG written, a step the tags below record
///    would be the menu's.
/// 2. Quality, in a picture file alone, whose `picture` is
///    [`Picture::Rendered`] ([`quality_step`]). The TIFF reader clears the
///    step this gives a TIFF picture, which holds no JPEG. In a raw file its
///    codes say whether a JPEG was written beside it, and name no step; so
///    does its 6 in a JPEG of a raw and JPEG pair.
/// 3. JPEGQuality ([`jpeg_quality_step`]), unless Quality says the camera
///    wrote the raw file alone, 0 or 7: the RX1 records a step there (file
///    2647) that is the menu's, not that of a JPEG it wrote.
///
/// A raw file of a raw and JPEG pair so gives the step of the JPEG written
/// beside it. The ILCE-7M2 writes no Quality2, a Quality of 0 or 6 and a
/// JPEGQuality of 65535, so it gives none: which plain tag, if any, records
/// its step is not known.
fn jpeg_quality(ifd: &Ifd, picture: Picture) -> Option<JpegQuality> {
    // The camera wrote the MakerNote into a raw file.
    let raw = match picture {
        Picture::Raw | Picture::Converted => true,
        Picture::Rendered => false,
    };
    if let Some([_, code]) = ifd.held(rules::QUALITY2) {
        if let Some(step) = quality2_step(code) {
            return Some(step);
        }
        if code == NO_JPEG && raw {
            return None;
        }
    }
    let quality = ifd.held(rules::QUALITY).map(|[code]| code);
    if !raw && let Some(step) = quality.and_then(quality_step) {
        return Some(step);
    }
    if quality.is_some_and(|code| matches!(code, RAW | COMPRESSED_RAW)) {
        return None;
    }
    ifd.held(rules::JPEG_QUALITY)
        .and_then(|[code]| jpeg_quality_step(code))
}

/// Quality2's second value when no JPEG was written with the file.
const NO_JPEG: u32 = 0;

/// Quality's code for a raw file written alone.
const RAW: u32 = 0;

/// Quality's code for a compressed raw file written alone.
const COMPRESSED_RAW: u32 = 7;

/// The step that Quality2's second value `code` names: 1
/// [`Standard`](JpegQuality::Standard), 2 [`Fine`](JpegQuality::Fine), 3
/// [`ExtraFine`](JpegQuality::ExtraFine) and 4
/// [`Light`](JpegQuality::Light). Files hold 2 and 3; 1 and 4 are
/// documented only. `None` for 0, no JPEG written, and every other code.
fn quality2_step(code: u32) -> Option<JpegQuality> {
    Some(match code {
        1 => JpegQuality::Standard,
        2 => JpegQuality::Fine,
        3 => JpegQuality::ExtraFine,
        4 => JpegQuality::Light,
        _ => return None,
    })
}

/// The step that a JPEG's Quality `code` names: 1
/// [`SuperFine`](JpegQuality::SuperFine) and 4
/// [`Economy`](JpegQuality::Economy), the steps of Sony's older compacts;
/// 2 [`Fine`](JpegQuality::Fine), 3 [`Standard`](JpegQuality::Standard),
/// 5 [`ExtraFine`](JpegQuality::ExtraFine) and 9
/// [`Light`](JpegQuality::Light). Files hold 2 and 5; the others are
/// documented only. `None` for the codes that say what files were
/// written, 0 and 6 to 8, and every other code.
fn quality_step(code: u32) -> Option<JpegQuality> {
    Some(match code {
        1 => JpegQuality::SuperFine,
        2 => JpegQuality::Fine,
        3 => JpegQuality::Standard,
        4 => JpegQuality::Economy,
        5 => JpegQuality::ExtraFine,
        9 => JpegQuality::Light,
        _ => return None,
    })
}

/// The step that a JPEGQuality `code` names: 0
/// [`Standard`](JpegQuality::Standard), 1 [`Fine`](JpegQuality::Fine) and
/// 2 [`ExtraFine`](JpegQuality::ExtraFine). Files hold 1; 0 and 2 are
/// documented only. `None` for 65535, "n/a", and every other code.
fn jpeg_quality_step(code: u32) -> Option<JpegQuality> {
    Some(match code {
        0 => JpegQuality::Standard,
        1 => JpegQuality::Fine,
        2 => JpegQuality::ExtraFine,
        _ => return None,
    })
}

/// The raw compression that Sony's own codes in the raw data's
/// Compression name, as `storage` records it, in raw data of `raw_size`
/// (ARW notes, section 9.10):
///
/// - 7, lossless compressed, [`Lossless`](RawCompression::Lossless);
/// - 32767, one of three layouts, told apart in the order in which the
///   decoder of the raw data tells them (`docs/formats/arw/raw-data.md`):
///   1. where SonyRawFileType is 3, the coded differences of the DSLR-A200 to
///      A390, of any size, [`Lossless`](RawCompression::Lossless);
///   2. where the data is one strip of one byte a pixel of the raw size,
///      Sony's compressed raw, [`Lossy`](RawCompression::Lossy);
///   3. where it is one strip of three bytes for two pixels, the packed 12-bit
///      samples of the DSLR-A850 and A900,
///      [`Uncompressed`](RawCompression::Uncompressed);
/// - 32766, the ILCE-7M5's compressed and compressed HQ raws,
///   [`Lossy`](RawCompression::Lossy): the body writes its lossless raws
///   under 7, so these two lose data, an inference the notes mark.
///
/// `None` for every other code. 1 is among them, since the standard tags
/// already give it as uncompressed. Without a SonyRawFileType of 3, 32767 gives
/// `None` too at any other size, without a raw size and without the byte count
/// of one strip. 0x2029, RAWFileType, repeats the Compression on every file
/// that has both, and is not read.
pub(super) fn raw_compression(
    storage: RawStorage,
    raw_size: Option<Size>,
) -> Option<RawCompression> {
    match storage.compression? {
        LOSSLESS => Some(RawCompression::Lossless),
        COMPRESSED_7M5 => Some(RawCompression::Lossy),
        COMPRESSED if storage.sony_raw_file_type == Some(SONY_ARW_1) => {
            Some(RawCompression::Lossless)
        }
        COMPRESSED => {
            // Twice the bytes, so that 1.5 a pixel is a whole number too.
            let twice = u128::from(storage.strip_bytes?) * 2;
            let pixels = u128::from(raw_size?.area());
            if twice == pixels * 2 {
                Some(RawCompression::Lossy)
            } else if twice == pixels * 3 {
                Some(RawCompression::Uncompressed)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// The Compression of Sony's lossless compressed raw data.
const LOSSLESS: u32 = 7;

/// The Compression of Sony's compressed raw data, cRAW, and of the raw data of
/// ten older bodies, which loses nothing ([`raw_compression`]).
const COMPRESSED: u32 = 32767;

/// The Compression of the ILCE-7M5's compressed and compressed HQ raw data.
const COMPRESSED_7M5: u32 = 32766;

/// The flash compensation that `makernote`'s FlashExposureComp records, in
/// EV as stored: its one SRATIONAL, such as `-7/10`, which rounds two
/// thirds of a stop, or `0/10`, a compensation of zero. ExifTool's
/// published documentation gives the tag's name and type; the files agree
/// with FlashLevel, which gives the same in thirds of a stop (ARW notes,
/// section 9.10).
///
/// `None` when the tag is missing, as on the DSLR-A100 and the DSC-R1,
/// breaks its rule or stores its value outside the block, and when its
/// denominator is zero.
///
/// # Errors
///
/// `Io` when the reader fails.
fn flash_compensation<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
) -> Result<Option<SignedRational>> {
    let Some([value]) = makernote.ifd.get(src, rules::FLASH_EXPOSURE_COMP)? else {
        return Ok(None);
    };
    Ok(value.checked().ok())
}

/// The flash's source that a FlashAction `code` names, in the list
/// ExifTool's published documentation gives, read as documentation and
/// read whole, since files hold part of it: 2, an external flash fired,
/// and 3, a wirelessly controlled flash fired,
/// [`External`](FlashSource::External). 0, did not fire, and 1, fired,
/// name no source, and nor does any other code. Files hold 0 and 1; 2 and
/// 3 are documented only (ARW notes, section 9.10).
fn flash_source(code: u32) -> Option<FlashSource> {
    matches!(code, 2 | 3).then_some(FlashSource::External)
}

/// The white balance mode a WhiteBalance `code` names:
///
/// - 0 [`Auto`](WhiteBalanceMode::Auto);
/// - 1, a chosen color temperature,
///   [`ColorTemperature`](WhiteBalanceMode::ColorTemperature);
/// - 16 [`Daylight`](WhiteBalanceMode::Daylight), 32
///   [`Cloudy`](WhiteBalanceMode::Cloudy) and 48
///   [`Shade`](WhiteBalanceMode::Shade);
/// - 64 [`Tungsten`](WhiteBalanceMode::Tungsten) and 80
///   [`Flash`](WhiteBalanceMode::Flash);
/// - 96, each of the four fluorescent lamps,
///   [`Fluorescent`](WhiteBalanceMode::Fluorescent);
/// - 112 [`Custom`](WhiteBalanceMode::Custom) and 128
///   [`Underwater`](WhiteBalanceMode::Underwater).
///
/// ExifTool's documentation names 1 a color temperature or a color filter.
/// No checked file was shot with a color filter, so whether one writes 1
/// too is unchecked. `None` for every other code: a code joins the table
/// only once a file shows it, and until then the Exif tags' mode stands.
fn white_balance_mode(code: u32) -> Option<WhiteBalanceMode> {
    Some(match code {
        0 => WhiteBalanceMode::Auto,
        1 => WhiteBalanceMode::ColorTemperature,
        16 => WhiteBalanceMode::Daylight,
        32 => WhiteBalanceMode::Cloudy,
        48 => WhiteBalanceMode::Shade,
        64 => WhiteBalanceMode::Tungsten,
        80 => WhiteBalanceMode::Flash,
        96 => WhiteBalanceMode::Fluorescent,
        112 => WhiteBalanceMode::Custom,
        128 => WhiteBalanceMode::Underwater,
        _ => return None,
    })
}

/// The white balance fine-tuning that `makernote`'s WBShiftAB_GM records,
/// signed as [`WhiteBalanceFineTune`] signs it ([`fine_tune_of`]): its two
/// SLONGs, whole steps, the shift from amber to blue and then the one from
/// green to magenta. A recorded zero shift, `0, 0`, is a fine-tuning like
/// any other.
///
/// `None` when the tag is missing, as on the oldest bodies, breaks its rule
/// or stores its values outside the block, and when [`fine_tune_of`] gives
/// none.
///
/// # Errors
///
/// `Io` when the reader fails.
fn fine_tune<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
) -> Result<Option<WhiteBalanceFineTune>> {
    let Some([blue_amber, green_magenta]) = makernote.ifd.get(src, rules::FINE_TUNE)? else {
        return Ok(None);
    };
    Ok(fine_tune_of(blue_amber, green_magenta))
}

/// The fine-tuning of Sony's two values, `blue_amber` and `green_magenta`,
/// whole steps, each as a fraction over 1. The first has its sign turned
/// around, and the second is kept.
///
/// Sony stores a shift towards amber and one towards magenta as positive,
/// as frames shot on an ILCE-7M2 with a known shift show.
/// [`WhiteBalanceFineTune`] signs each value as its axis is named, so its
/// amber to blue shift is positive towards blue, and Sony's first value is
/// turned around (ADR011).
///
/// `None` when the first value is `i32::MIN`, whose negation does not fit.
/// No file checked holds it.
fn fine_tune_of(blue_amber: i32, green_magenta: i32) -> Option<WhiteBalanceFineTune> {
    let amber_blue = SignedRational::new(blue_amber.checked_neg()?, 1).ok()?;
    let green_magenta = SignedRational::new(green_magenta, 1).ok()?;
    Some(WhiteBalanceFineTune::new(amber_blue, green_magenta))
}

/// The electronic front curtain setting an ElectronicFrontCurtainShutter
/// `code` records: 0 off, `false`, and 1 on, `true`. `None` for every other
/// code, which no checked file holds.
fn electronic_front_curtain_setting(code: u32) -> Option<bool> {
    match code {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// The shutter used, from whether 0x9050 says the release was
/// `electronic` and from the electronic front curtain `setting`
/// ([`electronic_front_curtain_setting`]).
///
/// An electronic release is [`Shutter::Electronic`], whatever the
/// setting: the camera may release silently with it on or off. Any other
/// release used the mechanical shutter to end the exposure, and the
/// setting says what started it: [`Shutter::ElectronicFrontCurtain`] when
/// on, [`Shutter::Mechanical`] when off, and `None` when the file records
/// no setting. Where 0x9400 records its documented shutter type, it says
/// mechanical only when the setting is off, on every measured file, and
/// holds another code when the setting is on (ARW notes, section 4).
pub(super) fn shutter(electronic: bool, setting: Option<bool>) -> Option<Shutter> {
    if electronic {
        return Some(Shutter::Electronic);
    }
    setting.map(|on| {
        if on {
            Shutter::ElectronicFrontCurtain
        } else {
            Shutter::Mechanical
        }
    })
}

/// A family of Sony bodies, whose AF-area codes are a list of their own in
/// ExifTool's published tag documentation, read as documentation. The
/// same code can mean different things across families: 8 is zone on an
/// SLT or ILCA body and in no list of an E-mount body, and 12 is expanded
/// flexible spot on an E-mount or ILCA body and in no list of an SLT
/// body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Family {
    /// The SLT bodies, whose Model starts `SLT-`.
    Slt,
    /// The A-mount ILCA bodies, whose Model starts `ILCA-`.
    Ilca,
    /// Every other body: the documentation's list for "NEX, ILCE and some
    /// DSC models", which the E-mount bodies and the compacts take, the
    /// NEX, ILCE, ILME, ZV, DSC and UMC bodies measured among them. Every
    /// code of the ILME, ZV and UMC bodies measured falls in it.
    EMount,
}

/// The family of the body whose Model is `model`, by the Model's start:
/// `SLT-` and `ILCA-` name their own, and every other Model the E-mount
/// family. A body with no AFAreaModeSetting, such as an A-mount DSLR, has
/// a family too, which names nothing.
pub(super) fn family(model: &str) -> Family {
    if model.starts_with("SLT-") {
        Family::Slt
    } else if model.starts_with("ILCA-") {
        Family::Ilca
    } else {
        Family::EMount
    }
}

/// The AF-area mode an AFAreaModeSetting `code` names in the list of
/// `family`:
///
/// - on every family, 0, wide, the camera choosing within the whole frame,
///   [`Auto`](FocusAreaMode::Auto);
/// - on an E-mount body or a compact, 1, center, 3, flexible spot, and 4
///   and 9, flexible spot and center through Sony's A-mount adapter,
///   [`Single`](FocusAreaMode::Single); 11, zone, and 13, a custom AF
///   area, [`Zone`](FocusAreaMode::Zone); 12, expanded flexible spot,
///   [`Dynamic`](FocusAreaMode::Dynamic);
/// - on an ILCA body, 4, flexible spot, and 9, center,
///   [`Single`](FocusAreaMode::Single); 8, zone,
///   [`Zone`](FocusAreaMode::Zone); 12, expanded flexible spot,
///   [`Dynamic`](FocusAreaMode::Dynamic);
/// - on an SLT body, 4, local, and 9, spot, each one point,
///   [`Single`](FocusAreaMode::Single); 8, zone,
///   [`Zone`](FocusAreaMode::Zone).
///
/// Each list is read whole, since files hold part of each; the ARW notes
/// (section 9.10) mark each code observed or documented only. `None` for
/// every code the family's list does not hold.
fn area_mode(family: Family, code: u8) -> Option<FocusAreaMode> {
    Some(match (family, code) {
        (_, 0) => FocusAreaMode::Auto,
        (Family::EMount, 1 | 3 | 4 | 9) | (Family::Ilca, 4 | 9) | (Family::Slt, 4 | 9) => {
            FocusAreaMode::Single
        }
        (Family::EMount, 11 | 13) | (Family::Ilca | Family::Slt, 8) => FocusAreaMode::Zone,
        (Family::EMount | Family::Ilca, 12) => FocusAreaMode::Dynamic,
        _ => return None,
    })
}

/// The stabilization an ImageStabilization `code` records: 0
/// [`off`](Stabilization::off) and 1 [`on`](Stabilization::on), with no
/// mode, which no plain Sony tag records. The fixed-lens RX1 bodies, which
/// have none, record 0 (ARW notes, section 9.10). `None` for every other
/// code, the documentation's 4294967295, "n/a", among them.
fn stabilization(code: u32) -> Option<Stabilization> {
    match code {
        0 => Some(Stabilization::off()),
        1 => Some(Stabilization::on()),
        _ => None,
    }
}

/// The exposure fine-tuning that `makernote`'s ExposureStandardAdjustment
/// records, in EV as stored: its one SRATIONAL, such as `0/6`, a
/// fine-tuning of zero. ExifTool's published documentation gives the tag's
/// name and type alone. Every file that holds it holds `0/6`, so its sign
/// and its steps are the file's own (ARW notes, section 9.10).
///
/// `None` when the tag is missing, as on the ILCE-7M2, breaks its rule or
/// stores its value outside the block, and when its denominator is zero.
///
/// # Errors
///
/// `Io` when the reader fails.
fn exposure_fine_tune<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
) -> Result<Option<SignedRational>> {
    let Some([value]) = makernote.ifd.get(src, rules::EXPOSURE_FINE_TUNE)? else {
        return Ok(None);
    };
    Ok(value.checked().ok())
}

/// The release mode and the bracketing a ReleaseMode `code` names, in the
/// list ExifTool's published documentation gives, read as documentation
/// and read whole, since files hold every code of it:
///
/// - 0, a normal release, one frame for each press,
///   [`Single`](ReleaseMode::Single), and no bracketing,
///   [`Off`](Bracketing::Off);
/// - 2, continuous release, [`Continuous`](ReleaseMode::Continuous), and
///   [`Off`](Bracketing::Off);
/// - 6 and 8, white balance and DRO bracketing, no release mode and
///   [`WhiteBalance`](Bracketing::WhiteBalance) or
///   [`DynamicRange`](Bracketing::DynamicRange): a bracket does not say
///   whether its frames were shot one at a time or as a burst.
///
/// 5, which the documentation names exposure bracketing, gives neither:
/// the ILCE-7RM3's pixel-shift frames hold it with Exif's ExposureMode 1,
/// manual exposure, which contradicts it (ARW notes, section 9.10). Every
/// other code gives neither, 65535, "n/a", among them.
fn release_mode(code: u32) -> (Option<ReleaseMode>, Option<Bracketing>) {
    match code {
        0 => (Some(ReleaseMode::Single), Some(Bracketing::Off)),
        2 => (Some(ReleaseMode::Continuous), Some(Bracketing::Off)),
        6 => (None, Some(Bracketing::WhiteBalance)),
        8 => (None, Some(Bracketing::DynamicRange)),
        _ => (None, None),
    }
}

/// The focus mode `makernote`'s FocusMode records, by its code
/// ([`focus_mode`]). `None` when the tag is missing or breaks its rule,
/// one BYTE.
pub(super) fn recorded_focus_mode(makernote: &MakerNote) -> Option<FocusMode> {
    makernote
        .ifd
        .held(rules::FOCUS_MODE)
        .and_then(|[code]| focus_mode(code))
}

/// The focus mode a FocusMode `code` names: 0
/// [`Manual`](FocusMode::Manual), 2, AF-S, [`Single`](FocusMode::Single),
/// 3, AF-C, and 7, AF-D, [`Continuous`](FocusMode::Continuous), 4, AF-A,
/// [`Automatic`](FocusMode::Automatic), and 6, DMF,
/// [`DirectManual`](FocusMode::DirectManual).
///
/// The list is read whole, since files hold part of it. 7, which no
/// measured file holds, is the depth map assist continuous AF of Sony's
/// SLT-A99 manual (the ARW notes, section 9.10). `None` for every other
/// code.
fn focus_mode(code: u8) -> Option<FocusMode> {
    Some(match code {
        0 => FocusMode::Manual,
        2 => FocusMode::Single,
        3 | 7 => FocusMode::Continuous,
        4 => FocusMode::Automatic,
        6 => FocusMode::DirectManual,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
