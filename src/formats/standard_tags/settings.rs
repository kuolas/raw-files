// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera was set for the picture, as the Exif IFD records it, with
//! the Interoperability IFD for the color space. The other settings, which
//! only a maker's MakerNote records, are its reader's to fill (ADR011).
//!
//! What the cameras write in these tags is in the format notes:
//! `docs/formats/nef/makernote-and-metadata.md`, sections 8.7 and 8.11, and
//! `docs/formats/arw/makernote-and-metadata.md`, sections 9.7 and 9.11.

use std::io::{Read, Seek};

use super::{rules, text};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::exif_processing::{
    Contrast, GainControl, Saturation, SceneCaptureType, Sharpness,
};
use crate::metadata::camera_settings::exposure_control::{ExposureProgram, MeteringMode};
use crate::metadata::camera_settings::flash::{Flash, FlashMode};
use crate::metadata::camera_settings::image_quality::ColorSpace;
use crate::metadata::camera_settings::shutter_release::Bracketing;
use crate::metadata::camera_settings::white_balance::{
    FluorescentLamp, WhiteBalance, WhiteBalanceMode,
};

/// The ColorSpace Exif writes for sRGB.
const SRGB: u32 = 1;

/// The ColorSpace Exif writes for "uncalibrated": any color space but
/// sRGB, which the Interoperability IFD's InteropIndex may then name.
const UNCALIBRATED: u32 = 0xFFFF;

/// The InteropIndex of a DCF option file, which names Adobe RGB beside a
/// ColorSpace of [`UNCALIBRATED`].
///
/// Exif gives the index only the meaning "DCF option file". That such a
/// file is in Adobe RGB is from ExifTool's published documentation of the
/// tag, read as documentation. The camera files the JPEG notes checked
/// agree (`docs/formats/jpeg/container-and-metadata.md`, section 4), and
/// ADR011 reads it so.
const DCF_OPTION_FILE: &str = "R03";

/// How the camera was set for the picture, as the Exif IFD `exif` records
/// it: the exposure program, the metering mode, the flash, the white
/// balance mode and, for a manual one, its kind of fluorescent lamp
/// ([`fluorescent_lamp`]), the color space, exposure bracketing
/// ([`bracketing`]), the directions of contrast ([`contrast`]),
/// saturation ([`saturation`]) and sharpness ([`sharpness`]), the scene
/// capture type ([`scene_capture_type`]), custom rendering
/// ([`custom_rendered`]) and gain control ([`gain_control`]). The color
/// space also reads the Interoperability IFD `interop`, when the tree has
/// one.
///
/// Each tag must be exactly one SHORT, as the standard gives it. Each code
/// Exif defines and a variant names gives that variant. Every other code,
/// the ones Exif writes for "not defined" or "unknown" among them, gives
/// `None`.
///
/// The other settings, which only a maker's MakerNote records, are `None`.
/// A format's MakerNote reader fills them where its MakerNote records them.
/// It also puts the MakerNote's white balance setting, finer than Exif's,
/// in place of the mode read here, when the MakerNote names one. No
/// MakerNote reader touches the six values of how the camera processed the
/// picture, from the directions of contrast to gain control: a maker's
/// finer values and its scene modes are its own (ADR011).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn camera_settings<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
    interop: Option<&Ifd>,
) -> Result<CameraSettings> {
    Ok(CameraSettings {
        white_balance: WhiteBalance {
            mode: white_balance_mode(exif),
            // Only a maker's MakerNote records the color temperature, the
            // fine-tuning and the preset slot: Nikon's and Sony's readers
            // fill them.
            color_temperature: None,
            fine_tune: None,
            preset_slot: None,
            // As for the mode, LightSource gives the light a manual white
            // balance, 1, was set for.
            fluorescent_lamp: match exif.held(rules::WHITE_BALANCE) {
                Some([1]) => exif
                    .held(rules::LIGHT_SOURCE)
                    .and_then(|[code]| fluorescent_lamp(code)),
                _ => None,
            },
        },
        exposure_program: exif
            .held(rules::EXPOSURE_PROGRAM)
            .and_then(|[code]| exposure_program(code)),
        metering_mode: exif
            .held(rules::METERING_MODE)
            .and_then(|[code]| metering_mode(code)),
        flash: exif.held(rules::FLASH).and_then(|[bits]| flash(bits)),
        // Only a maker's MakerNote records these. Nikon's reader fills all
        // but the electronic front curtain setting, which Nikon does not
        // record, nor the APS-C capture setting. Sony's reader fills the
        // first from a plain tag, and the shutter and the second from an
        // enciphered record: Sony records no image area, and its raw size
        // in a code that does not tell APS-C from medium.
        shutter: None,
        electronic_front_curtain_setting: None,
        image_area: None,
        aps_c_capture_setting: None,
        raw_image_size: None,
        color_space: color_space(src, exif, interop)?,
        // No standard tag records the focus mode, the AF-area mode or AF
        // fine-tune: the MakerNote readers fill them.
        focus_mode: None,
        focus_area_mode: None,
        af_fine_tune: None,
        // Only a maker's MakerNote records the stabilization, whether auto
        // ISO was on, the exposure fine-tuning and how the shutter was
        // released.
        stabilization: None,
        auto_iso: None,
        exposure_fine_tune: None,
        release_mode: None,
        bracketing: exif
            .held(rules::EXPOSURE_MODE)
            .and_then(|[code]| bracketing(code)),
        // Only Nikon's MakerNote records whether daylight saving time was
        // on, with the clock's time zone.
        daylight_saving_time: None,
        // The IFD of the raw data records these, not the Exif IFD: `read`
        // fills them, the raw compression when it is uncompressed, and a
        // maker's MakerNote reader any other.
        raw_bit_depth: None,
        raw_compression: None,
        // Only a maker's MakerNote records the JPEG quality and how the
        // JPEG was compressed.
        jpeg_quality: None,
        jpeg_compression: None,
        contrast: exif.held(rules::CONTRAST).and_then(|[code]| contrast(code)),
        saturation: exif
            .held(rules::SATURATION)
            .and_then(|[code]| saturation(code)),
        sharpness: exif
            .held(rules::SHARPNESS)
            .and_then(|[code]| sharpness(code)),
        scene_capture_type: exif
            .held(rules::SCENE_CAPTURE_TYPE)
            .and_then(|[code]| scene_capture_type(code)),
        custom_rendered: exif
            .held(rules::CUSTOM_RENDERED)
            .and_then(|[code]| custom_rendered(code)),
        gain_control: exif
            .held(rules::GAIN_CONTROL)
            .and_then(|[code]| gain_control(code)),
        // Only a maker's MakerNote records the picture style, in the
        // maker's own words.
        picture_style: None,
        // Only a maker's MakerNote records how the camera optimized the
        // dynamic range, in the maker's own words.
        dynamic_range_optimization: None,
        // Only a maker's MakerNote records the high dynamic range setting.
        high_dynamic_range: None,
        // Only a maker's MakerNote records the noise reductions.
        high_iso_noise_reduction: None,
        long_exposure_noise_reduction: None,
        multi_frame_noise_reduction: None,
        // Only a maker's MakerNote records the lens corrections.
        vignetting_correction: None,
        distortion_correction: None,
        chromatic_aberration_correction: None,
        // Only Nikon's menu block records it.
        diffraction_compensation: None,
        // Only a maker's MakerNote records the scene in the maker's own
        // words; Exif's scene capture type is a value of its own.
        scene: None,
        // Only Canon's MakerNote records these.
        clarity: None,
        dual_pixel_raw: None,
        multiple_exposure: None,
        anti_flicker_shooting: None,
        digital_lens_optimizer: None,
        hdr_pq: None,
        highlight_tone_priority: None,
    })
}

/// Whether an Exif CustomRendered `code` marks a custom process: 0, normal
/// process, `false`, and 1, custom process, `true` (Exif 3.1, 4.6.6.7.35).
/// `None` for every code Exif reserves, 2 and above, such as the 3 and 4
/// that Apple's phones write.
fn custom_rendered(code: u32) -> Option<bool> {
    match code {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// The adjustment an Exif GainControl `code` names: 0, none,
/// [`NoAdjustment`](GainControl::NoAdjustment), 1
/// [`LowGainUp`](GainControl::LowGainUp), 2
/// [`HighGainUp`](GainControl::HighGainUp), 3
/// [`LowGainDown`](GainControl::LowGainDown) and 4
/// [`HighGainDown`](GainControl::HighGainDown) (Exif 3.1, 4.6.6.7.41).
/// `None` for every code Exif reserves, 5 and above.
fn gain_control(code: u32) -> Option<GainControl> {
    Some(match code {
        0 => GainControl::NoAdjustment,
        1 => GainControl::LowGainUp,
        2 => GainControl::HighGainUp,
        3 => GainControl::LowGainDown,
        4 => GainControl::HighGainDown,
        _ => return None,
    })
}

/// The type an Exif SceneCaptureType `code` names: 0
/// [`Standard`](SceneCaptureType::Standard), 1
/// [`Landscape`](SceneCaptureType::Landscape), 2
/// [`Portrait`](SceneCaptureType::Portrait) and 3
/// [`NightScene`](SceneCaptureType::NightScene) (Exif 3.1, 4.6.6.7.40).
/// `None` for every code Exif reserves, 4 and above, such as the 4, 5, 6
/// and 64 that phones write.
fn scene_capture_type(code: u32) -> Option<SceneCaptureType> {
    Some(match code {
        0 => SceneCaptureType::Standard,
        1 => SceneCaptureType::Landscape,
        2 => SceneCaptureType::Portrait,
        3 => SceneCaptureType::NightScene,
        _ => return None,
    })
}

/// The direction an Exif Contrast `code` names: 0
/// [`Normal`](Contrast::Normal), 1 [`Soft`](Contrast::Soft) and 2
/// [`Hard`](Contrast::Hard) (Exif 3.1, 4.6.6.7.42). `None` for every code
/// Exif reserves, 3 and above.
fn contrast(code: u32) -> Option<Contrast> {
    Some(match code {
        0 => Contrast::Normal,
        1 => Contrast::Soft,
        2 => Contrast::Hard,
        _ => return None,
    })
}

/// The direction an Exif Saturation `code` names: 0
/// [`Normal`](Saturation::Normal), 1, low saturation,
/// [`Low`](Saturation::Low), and 2, high saturation,
/// [`High`](Saturation::High) (Exif 3.1, 4.6.6.7.43). `None` for every
/// code Exif reserves, 3 and above.
fn saturation(code: u32) -> Option<Saturation> {
    Some(match code {
        0 => Saturation::Normal,
        1 => Saturation::Low,
        2 => Saturation::High,
        _ => return None,
    })
}

/// The direction an Exif Sharpness `code` names: 0
/// [`Normal`](Sharpness::Normal), 1 [`Soft`](Sharpness::Soft) and 2
/// [`Hard`](Sharpness::Hard) (Exif 3.1, 4.6.6.7.44). `None` for every code
/// Exif reserves, 3 and above.
fn sharpness(code: u32) -> Option<Sharpness> {
    Some(match code {
        0 => Sharpness::Normal,
        1 => Sharpness::Soft,
        2 => Sharpness::Hard,
        _ => return None,
    })
}

/// The bracketing an Exif ExposureMode `code` records: 2, auto bracket,
/// [`Exposure`](Bracketing::Exposure). `None` for 0 and 1, auto and manual
/// exposure, which say nothing of a series, and for every code Exif does
/// not define. A format's MakerNote reader puts its own in place of this
/// one where it records one, as Nikon's and Sony's do.
fn bracketing(code: u32) -> Option<Bracketing> {
    (code == 2).then_some(Bracketing::Exposure)
}

/// The exposure program an Exif ExposureProgram `code` names: 1 manual,
/// 2 program ("normal program"), 3 aperture priority, 4 shutter priority,
/// 5 creative, 6 action, 7 portrait and 8 landscape. `None` for 0, "not
/// defined", and for every code Exif does not define, such as 9.
fn exposure_program(code: u32) -> Option<ExposureProgram> {
    Some(match code {
        1 => ExposureProgram::Manual,
        2 => ExposureProgram::Program,
        3 => ExposureProgram::AperturePriority,
        4 => ExposureProgram::ShutterPriority,
        5 => ExposureProgram::Creative,
        6 => ExposureProgram::Action,
        7 => ExposureProgram::Portrait,
        8 => ExposureProgram::Landscape,
        _ => return None,
    })
}

/// The metering mode an Exif MeteringMode `code` names: 1 average, 2
/// center-weighted average, 3 spot, 4 multi-spot, 5 multi-segment (Exif's
/// "pattern"), 6 partial and 255 other. `None` for 0, "unknown", and for
/// every code Exif does not define.
fn metering_mode(code: u32) -> Option<MeteringMode> {
    Some(match code {
        1 => MeteringMode::Average,
        2 => MeteringMode::CenterWeighted,
        3 => MeteringMode::Spot,
        4 => MeteringMode::MultiSpot,
        5 => MeteringMode::MultiSegment,
        6 => MeteringMode::Partial,
        255 => MeteringMode::Other,
        _ => return None,
    })
}

/// The flash an Exif Flash value `bits` records, by its bits:
///
/// - bit 0, whether it fired;
/// - bits 1 and 2, whether its return light was detected;
/// - bits 3 and 4, its mode;
/// - bit 5, that the camera has no flash function;
/// - bit 6, red-eye reduction.
///
/// The return light is 2 not detected and 3 detected, read only when the
/// flash fired: a flash that did not fire sent no light back. 0, "no
/// strobe return detection function", and the reserved 1 give none.
///
/// The mode is 1 [`Fill`](FlashMode::Fill) ("compulsory flash firing"), 2
/// [`Off`](FlashMode::Off) ("compulsory flash suppression") and 3
/// [`Auto`](FlashMode::Auto). 0, "unknown", gives no mode.
///
/// Bit 6 set is red-eye reduction on. Clear, Exif's "no red-eye reduction
/// mode or unknown", it reads as off.
///
/// Under bit 5 the flash did not fire, and the other bits are not read: a
/// camera without a flash function has no flash mode, no red-eye
/// reduction and no return light. A maker's tags may still add the parts
/// they record, as the MakerNote readers do for any flash Exif gives.
///
/// `None` when any of the reserved bits 7 to 15 is set, which no camera
/// writes. `None` too when bits 0 and 5 are both set, a flash that fired on
/// a camera without one: the value contradicts itself. `bits` is a SHORT
/// widened, so no bit above 15 is set.
fn flash(bits: u32) -> Option<Flash> {
    const FIRED: u32 = 1;
    const NO_FLASH_FUNCTION: u32 = 1 << 5;
    const RED_EYE_REDUCTION: u32 = 1 << 6;
    const RESERVED: u32 = 0xFF80;
    if bits & RESERVED != 0 {
        return None;
    }
    let fired = bits & FIRED != 0;
    if bits & NO_FLASH_FUNCTION != 0 {
        return (!fired).then_some(Flash::not_fired());
    }
    let flash = if fired {
        Flash::fired()
    } else {
        Flash::not_fired()
    };
    let flash = flash.with_red_eye_reduction(bits & RED_EYE_REDUCTION != 0);
    let flash = match (fired, (bits >> 1) & 0b11) {
        (true, 2) => flash.with_return_light(false),
        (true, 3) => flash.with_return_light(true),
        _ => flash,
    };
    Some(match (bits >> 3) & 0b11 {
        1 => flash.with_mode(FlashMode::Fill),
        2 => flash.with_mode(FlashMode::Off),
        3 => flash.with_mode(FlashMode::Auto),
        _ => flash,
    })
}

/// The white balance mode the Exif IFD `exif` records: its WhiteBalance,
/// 0 for auto, and, when it is 1, "manual", the kind of light its
/// LightSource names ([`white_balance_of_light`]). Each must be exactly
/// one SHORT.
///
/// `None` when the WhiteBalance is missing, cannot be read or holds
/// another code, and for a manual white balance whose LightSource is
/// missing, cannot be read or names no mode.
fn white_balance_mode(exif: &Ifd) -> Option<WhiteBalanceMode> {
    match exif.held(rules::WHITE_BALANCE) {
        Some([0]) => Some(WhiteBalanceMode::Auto),
        Some([1]) => exif
            .held(rules::LIGHT_SOURCE)
            .and_then(|[code]| white_balance_of_light(code)),
        _ => None,
    }
}

/// The white balance mode a manual white balance set for the light an
/// Exif LightSource `code` names:
///
/// - 1 daylight and 9 fine weather give
///   [`Daylight`](WhiteBalanceMode::Daylight);
/// - 10 cloudy weather gives [`Cloudy`](WhiteBalanceMode::Cloudy);
/// - 11 shade gives [`Shade`](WhiteBalanceMode::Shade);
/// - 3 tungsten and 24 ISO studio tungsten give
///   [`Tungsten`](WhiteBalanceMode::Tungsten);
/// - 2 fluorescent and 12 to 16, its five kinds of lamp, give
///   [`Fluorescent`](WhiteBalanceMode::Fluorescent);
/// - 4 flash gives [`Flash`](WhiteBalanceMode::Flash).
///
/// `None` for every other code, since no mode stands for its light:
///
/// - 0, "unknown", and 255, "other";
/// - 17 to 23, the standard lights A to D50;
/// - 25 to 34, light sources and LEDs by color temperature;
/// - every code Exif does not define.
fn white_balance_of_light(code: u32) -> Option<WhiteBalanceMode> {
    Some(match code {
        1 | 9 => WhiteBalanceMode::Daylight,
        10 => WhiteBalanceMode::Cloudy,
        11 => WhiteBalanceMode::Shade,
        3 | 24 => WhiteBalanceMode::Tungsten,
        2 | 12..=16 => WhiteBalanceMode::Fluorescent,
        4 => WhiteBalanceMode::Flash,
        _ => return None,
    })
}

/// The kind of fluorescent lamp an Exif LightSource `code` names, as Exif
/// 3.1 names the five (4.6.6.7.20): 12
/// [`Daylight`](FluorescentLamp::Daylight), 13
/// [`DayWhite`](FluorescentLamp::DayWhite), 14
/// [`CoolWhite`](FluorescentLamp::CoolWhite), 15
/// [`White`](FluorescentLamp::White) and 16
/// [`WarmWhite`](FluorescentLamp::WarmWhite). `None` for every other code,
/// 2, a fluorescent lamp of no named kind, among them.
///
/// Its caller reads it under a manual white balance alone, Exif's
/// WhiteBalance 1, as the mode's LightSource is read
/// ([`white_balance_mode`]): under auto, LightSource records no setting.
/// The frames of the ILCE-7M2 under each lamp, and those of the Z 9 and
/// the D300S under cool white, record it beside WhiteBalance 1
/// (`docs/formats/jpeg/container-and-metadata.md`, section 4).
fn fluorescent_lamp(code: u32) -> Option<FluorescentLamp> {
    Some(match code {
        12 => FluorescentLamp::Daylight,
        13 => FluorescentLamp::DayWhite,
        14 => FluorescentLamp::CoolWhite,
        15 => FluorescentLamp::White,
        16 => FluorescentLamp::WarmWhite,
        _ => return None,
    })
}

/// The color space the Exif IFD `exif` records in its ColorSpace, exactly
/// one SHORT. [`SRGB`] is sRGB, and [`UNCALIBRATED`] is Adobe RGB when the
/// Interoperability IFD `interop` holds the InteropIndex
/// [`DCF_OPTION_FILE`], read by [`text`].
///
/// `None` when:
///
/// - the ColorSpace is missing, cannot be read or holds another code, such
///   as 2, which Exif does not define;
/// - it is "uncalibrated", and there is no Interoperability IFD, or its
///   InteropIndex is missing, cannot be read or is another, such as `R98`,
///   a DCF basic file.
///
/// The InteropIndex is read only for an "uncalibrated" ColorSpace: with
/// sRGB, it changes nothing.
///
/// # Errors
///
/// `Io` when the reader fails.
fn color_space<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
    interop: Option<&Ifd>,
) -> Result<Option<ColorSpace>> {
    match exif.held(rules::COLOR_SPACE) {
        Some([SRGB]) => Ok(Some(ColorSpace::Srgb)),
        Some([UNCALIBRATED]) => {
            let Some(interop) = interop else {
                return Ok(None);
            };
            let index = text(src, interop, rules::INTEROP_INDEX)?;
            Ok((index.as_deref() == Some(DCF_OPTION_FILE)).then_some(ColorSpace::AdobeRgb))
        }
        _ => Ok(None),
    }
}

/// Whether the ColorSpace of the Exif IFD `exif` is [`UNCALIBRATED`].
pub(super) fn is_uncalibrated(exif: &Ifd) -> bool {
    exif.held(rules::COLOR_SPACE) == Some([UNCALIBRATED])
}

#[cfg(test)]
mod tests;
