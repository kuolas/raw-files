// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera settings in the Nikon MakerNote: the white balance with its
//! preset slot, the shutter used, the image area, the raw size and
//! compression, the JPEG quality and compression, the color space, the
//! focus mode, the AF-area mode, AF fine-tune, the stabilization, auto ISO,
//! the exposure fine-tuning, the release mode and bracketing, daylight
//! saving time, the flash's source, control, sync and compensation, the
//! Picture Control, Active D-Lighting, HDR, the high ISO and long exposure
//! noise reductions, vignette control, auto distortion control and the
//! scene mode.
//!
//! The MakerNote records how the camera was set for the picture beyond
//! what the Exif tags record (ADR011). [`camera_settings`] reads each
//! setting from one tag, by its own rule:
//!
//! - the white balance mode from WhiteBalance's text
//!   ([`white_balance_of_text`]), finer than Exif's, and the preset slot
//!   from the same text ([`preset_slot_of_text`]);
//! - the color temperature from ColorTemperatureAuto, else from a
//!   WhiteBalance text that records a chosen one ([`color_temperature`]);
//! - the fine-tuning from 0x003F, else from 0x000B ([`fine_tune`]);
//! - the shutter used from ShutterMode ([`shutter`]);
//! - the image area from CropHiSpeed's crop setting ([`image_area`]), or,
//!   where it is "off" or missing, from the body's sensor format in
//!   raw-files' table;
//! - the raw size from ImageSizeRAW ([`raw_image_size`]), or, where a raw
//!   file holds none, large for a body raw-files' table says offers no raw
//!   sizes;
//! - the raw compression from NEFCompression, else from tag 0x0051
//!   ([`nef_compression_code`], [`nef_compression`]);
//! - the JPEG quality from Quality's text ([`jpeg_quality_of_text`]), and
//!   the JPEG compression from JPGCompression ([`jpeg_compression`]);
//! - the color space from ColorSpace ([`color_space`]);
//! - the focus mode from FocusMode's text ([`focus_mode_of_text`]);
//! - the AF-area mode from AFInfo2 ([`area_mode_of`]), else from AFInfo
//!   ([`af_info_area_mode`]);
//! - AF fine-tune from AFTune ([`af_fine_tune`]);
//! - the stabilization from VRInfo ([`stabilization`]);
//! - auto ISO from ShootingMode's bit 5 ([`auto_iso`]), else from
//!   ISOSelection's text ([`auto_iso_of_text`]);
//! - the exposure fine-tuning from ExposureTuning
//!   ([`exposure_fine_tune`]);
//! - the release mode and bracketing from ShootingMode's bits
//!   ([`release_mode`], [`bracketing`]);
//! - daylight saving time from WorldTime ([`daylight_saving_time`]);
//! - the flash's source and control from FlashType's text
//!   ([`flash_type_of_text`]), its sync from FlashSetting's
//!   ([`flash_sync_of_text`]), and its compensation from
//!   FlashExposureComp ([`flash_compensation`]);
//! - the picture style from PictureControlData, else from the Coolpix
//!   bodies' copy of it ([`picture_control_record`], [`picture_control`]);
//! - the dynamic range optimization from ActiveD-Lighting
//!   ([`active_d_lighting`]);
//! - the high dynamic range setting from HDRInfo ([`hdr`]);
//! - the high ISO noise reduction from HighISONoiseReduction
//!   ([`high_iso_noise_reduction`]);
//! - the long exposure noise reduction from NoiseReduction's text
//!   ([`long_exposure_noise_reduction_of_text`]);
//! - the vignetting correction from VignetteControl
//!   ([`vignette_control`]);
//! - the distortion correction from DistortInfo
//!   ([`auto_distortion_control`]);
//! - the scene from VariProgram's text, else from the Coolpix bodies'
//!   SceneMode ([`scene_mode`]).
//!
//! A code or a text gives a value only where its meaning is known, as the
//! next paragraph says. Anything else costs that value alone.
//! Nothing the block holds is an error.
//!
//! The meaning of each code is ExifTool's, read in its published tag
//! documentation, or Nikon's for a camera's own text. The codes of the
//! settings of section 8.7 of the NEF notes were each confirmed on the
//! public samples and on frames I shot for these values with a Z 9 and a
//! D600. Those of sections 8.6 and 8.10, such as the focus modes, come
//! from lists the documentation gives, each read whole once the measured
//! files hold part of it: each code is confirmed by such a frame, observed
//! on files, or documented only, and the notes say which
//! (`docs/formats/nef/makernote-and-metadata.md`).

use std::io::{Read, Seek};

use super::af_info2::area_mode_of;
use super::block::MakerNote;
use super::crop::CropHiSpeed;
use super::picture_control::picture_control;
use super::rules;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::{Picture, checked_color_temperature};
use crate::formats::standard_tags;
use crate::io::Source;
use crate::metadata::camera::BodyFacts;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::dynamic_range_optimization::{
    ActiveDLighting, DynamicRangeOptimization,
};
use crate::metadata::camera_settings::flash::{Flash, FlashControl, FlashSource, FlashSync};
use crate::metadata::camera_settings::focusing::{AfFineTune, FocusAreaMode, FocusMode};
use crate::metadata::camera_settings::high_dynamic_range::{
    Hdr, HdrExposureDifferential, HdrSmoothing, HdrStrength, HighDynamicRange,
};
use crate::metadata::camera_settings::image_area::ImageArea;
use crate::metadata::camera_settings::image_quality::{
    ColorSpace, JpegCompression, JpegQuality, RawCompression, RawImageSize,
};
use crate::metadata::camera_settings::lens_corrections::{
    AutoDistortionControl, DistortionCorrection, VignetteControl, VignettingCorrection,
};
use crate::metadata::camera_settings::noise_reduction::{
    HighIsoNoiseReduction, LongExposureNoiseReduction,
};
use crate::metadata::camera_settings::picture_style::PictureStyle;
use crate::metadata::camera_settings::scene::Scene;
use crate::metadata::camera_settings::shutter_release::{Bracketing, ReleaseMode, Shutter};
use crate::metadata::camera_settings::stabilization::{Stabilization, StabilizationMode};
use crate::metadata::camera_settings::white_balance::{WhiteBalanceFineTune, WhiteBalanceMode};
use crate::rational::{Rational, SignedRational};

/// What the standard tags gave that the camera settings build on.
pub(super) struct FromStandardTags<'a> {
    /// The camera settings the Exif tags record.
    pub(super) settings: CameraSettings,
    /// The Model, read by the text rule, if any.
    pub(super) model: Option<&'a str>,
    /// The published facts of the body the Make and Model name, from
    /// raw-files' table ([`Camera::body_facts`]), if it holds any.
    ///
    /// [`Camera::body_facts`]: crate::metadata::camera::Camera::body_facts
    pub(super) body: Option<BodyFacts>,
    /// Whether the file holds raw data: the standard tags gave a raw size.
    /// A TIFF image a Nikon body or program wrote is read as a raw file
    /// too, and holds none.
    pub(super) holds_raw_data: bool,
    /// Whether the Exif IFD keeps a ColorSpace entry
    /// ([`Standard`](standard_tags::Standard)).
    pub(super) exif_records_color_space: bool,
    /// The Compression of the raw data, as the IFD that gives the raw size
    /// records it ([`RawStorage`](standard_tags::RawStorage)).
    pub(super) raw_compression: Option<u32>,
}

/// The Compression of raw data in Nikon's compressed form
/// (`docs/formats/nef/raw-data.md`), which NEFCompression refines.
const NIKON_COMPRESSED: u32 = 34713;

/// How the camera was set for the picture: `standard.settings`, what the
/// standard tags gave, with what `makernote` records. Each value is read
/// by its own rule, so that a damaged one costs only itself:
///
/// - **The white balance mode** is the one WhiteBalance's text names
///   ([`white_balance_of_text`]), in place of the Exif tags' mode, which
///   records only auto or the kind of light. The text is read once, by the
///   text rule ([`standard_tags::text`]). When it names no mode, the Exif
///   tags' mode stays. When it names a mode other than fluorescent, the
///   lamp the Exif tags gave is dropped: a lamp belongs to a fluorescent
///   white balance alone. No measured file shows them disagreeing.
/// - **The preset slot** is the number a WhiteBalance text that names a
///   preset records ([`preset_slot_of_text`]).
/// - **The color temperature** is ColorTemperatureAuto's, or a chosen one
///   that the WhiteBalance text records ([`color_temperature`]).
/// - **The fine-tuning** is read from 0x003F, else from 0x000B
///   ([`fine_tune`]).
/// - **The shutter used** is ShutterMode's code ([`shutter`]).
/// - **The image area** is the crop setting of `crop_hi_speed`,
///   CropHiSpeed as [`crop_hi_speed`] read it ([`image_area`]). Where the
///   setting is 0, "off", or the MakerNote holds no CropHiSpeed at all, it
///   is the sensor format of `standard.body`, the body's facts from
///   raw-files' table, when the table holds them (ADR011). A CropHiSpeed
///   that breaks its rule gives none, since its setting may have named a
///   crop, and so does one the IFD skipped as damaged ([`holds_no`]); so
///   does a setting that names no area for another reason, such as a 3:2
///   crop or a movie crop, and a setting of "off" whose cropped size is
///   smaller than its original, which no measured file holds.
/// - **The raw image size** is ImageSizeRAW's code ([`raw_image_size`]),
///   for a raw file's picture, or that of a DNG made from one. Where the MakerNote holds no
///   ImageSizeRAW, it is large when `standard.body` says the body offers
///   no raw sizes (ADR011), in a file that holds raw data
///   (`standard.holds_raw_data`): a TIFF image holds none, whatever its
///   body. An ImageSizeRAW that breaks its rule, that the IFD skipped as
///   damaged ([`holds_no`]), or whose code [`raw_image_size`] does not
///   read, such as 0, which no table names, gives none. In a picture file, a
///   JPEG or a TIFF picture, whose `picture` is [`Picture::Rendered`], it
///   gives none: in a JPEG the tag follows the JPEG's own size, and a
///   picture file holds no raw data (ADR014).
/// - **The raw compression**, for a raw file's picture whose
///   `standard.raw_compression` is Nikon's compressed form, 34713, is the
///   one NEFCompression's code names, read from NEFCompression or, on the
///   bodies without it, from tag 0x0051 ([`nef_compression_code`],
///   [`nef_compression`]). Under any other Compression it stays as
///   `settings` has it: uncompressed for 1, else `None`.
/// - **The JPEG quality** is the one Quality's text names
///   ([`jpeg_quality_of_text`]), read by the text rule, for a picture
///   file's picture alone: a raw file's Quality says `RAW`, whatever JPEG
///   the camera wrote beside it. **The JPEG compression** is
///   JPGCompression's code ([`jpeg_compression`]), for a picture file's
///   picture alone too. The TIFF reader clears both for a TIFF picture,
///   which holds no JPEG.
/// - **The color space** is ColorSpace's code ([`color_space`]), only when
///   `standard.exif_records_color_space` is `false`. Where the Exif IFD
///   keeps a ColorSpace, it alone decides
///   ([`Standard`](standard_tags::Standard)).
/// - **The focus mode** is the one FocusMode's text names
///   ([`focus_mode_of_text`]), read by the text rule. The focus point's
///   reader takes manual focus from it, and does not read the tag again
///   ([`focus`](super::focus)).
/// - **The AF-area mode** is the one `af_info2`, AFInfo2 as the MakerNote's
///   reader read it once, records ([`area_mode_of`]), whatever the focus
///   mode and whether or not the record gives a point. On a body without
///   AFInfo2 it is AFInfo's ([`af_info_area_mode`]). A body with AFInfo2
///   never falls back on AFInfo, which no file holds beside it.
/// - **AF fine-tune** is AFTune's ([`af_fine_tune`]).
/// - **The stabilization** is VRInfo's ([`stabilization`]).
/// - **Auto ISO** is ShootingMode's bit 5 ([`auto_iso`]), on a body other
///   than the D70, which `standard.model`, the Model the standard tags
///   read, names.
///   Only when the file has no ShootingMode that can be read is it the
///   text of ISOSelection ([`auto_iso_of_text`]), as the Coolpix bodies
///   record it.
/// - **The exposure fine-tuning** is ExposureTuning's
///   ([`exposure_fine_tune`]).
/// - **The release mode** is the one ShootingMode's bits name
///   ([`release_mode`]). **The bracketing** they name ([`bracketing`])
///   takes the place of the one the Exif tags gave, exposure bracketing
///   from ExposureMode 2, when it names one; when it names none, as for
///   two bracketing bits set together, the Exif tags' stays.
/// - **Daylight saving time** is WorldTime's third byte
///   ([`daylight_saving_time`]), read from the tag that gives the capture
///   time its offset ([`world_time`](super::metadata::world_time)).
/// - **The flash** the Exif tags gave gains the parts the MakerNote
///   records ([`flash`]). A file whose Exif tags give no flash gets none
///   from the MakerNote either: its parts have nothing to belong to.
/// - **The picture style** is the Picture Control that PictureControlData
///   records, or, on a body without it, the Coolpix bodies' copy
///   ([`picture_control_record`]), read at its version's layout
///   ([`picture_control`]), in a raw file and a JPEG alike.
/// - **The dynamic range optimization** is the Active D-Lighting step
///   that ActiveD-Lighting's code names ([`active_d_lighting`]).
/// - **The high dynamic range setting** is the HDR that HDRInfo records
///   ([`hdr`]), in a raw file and a JPEG alike.
/// - **The high ISO noise reduction** is the step HighISONoiseReduction's
///   code names ([`high_iso_noise_reduction`]), in a raw file and a JPEG
///   alike.
/// - **The long exposure noise reduction** is on where NoiseReduction's
///   text, read by the text rule, says it ran
///   ([`long_exposure_noise_reduction_of_text`]), and `None` otherwise.
/// - **The vignetting correction** is the vignette control step that
///   VignetteControl's code names ([`vignette_control`]), in a raw file
///   and a JPEG alike.
/// - **The distortion correction** is the auto distortion control that
///   DistortInfo records ([`auto_distortion_control`]), in a raw file and
///   a JPEG alike.
/// - **The scene** is the scene mode that VariProgram's text, or on a
///   body without it the Coolpix bodies' SceneMode, records
///   ([`scene_mode`]), in a raw file and a JPEG alike.
///
/// Nikon records no multi-frame noise reduction, and no chromatic
/// aberration compensation in a plain tag, so each stays `None`.
///
/// Nikon records no electronic front curtain setting, so it stays as
/// `settings` has it, `None`. The exposure program and the metering mode
/// are the Exif tags' alone.
///
/// # Errors
///
/// `Io` when the reader fails.
///
/// [`crop_hi_speed`]: super::crop::crop_hi_speed
pub(super) fn camera_settings<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    standard: FromStandardTags<'_>,
    crop_hi_speed: Option<CropHiSpeed>,
    af_info2: Option<&[u8]>,
    picture: Picture,
) -> Result<CameraSettings> {
    let FromStandardTags {
        mut settings,
        model,
        body,
        holds_raw_data,
        exif_records_color_space,
        raw_compression,
    } = standard;
    let Some(ifd) = makernote.tagged() else {
        return Ok(settings);
    };
    // Read once, for the white balance mode, the preset slot and the color
    // temperature.
    let white_balance = standard_tags::text(src, ifd, rules::WHITE_BALANCE)?;
    let white_balance = white_balance.as_deref();
    if let Some(mode) = white_balance.and_then(white_balance_of_text) {
        settings.white_balance.mode = Some(mode);
        // A lamp belongs to a fluorescent white balance alone.
        if mode != WhiteBalanceMode::Fluorescent {
            settings.white_balance.fluorescent_lamp = None;
        }
    }
    settings.white_balance.preset_slot = white_balance.and_then(preset_slot_of_text);
    settings.white_balance.color_temperature = color_temperature(makernote, white_balance);
    settings.white_balance.fine_tune = fine_tune(src, makernote)?;
    settings.shutter = ifd
        .held(rules::SHUTTER_MODE)
        .and_then(|[code]| shutter(code));
    let sensor = body.map(|facts| facts.sensor);
    settings.image_area = match crop_hi_speed {
        // "Off" says nothing of the sensor; the body's facts do, for a
        // picture the crop kept whole.
        Some(crop @ CropHiSpeed { mode: 0, .. }) if crop.is_uncropped() => sensor,
        Some(CropHiSpeed { mode: 0, .. }) => None,
        Some(crop) => image_area(crop.mode),
        None if holds_no(ifd, super::CROP_HI_SPEED) => sensor,
        None => None,
    };
    settings.raw_image_size = match picture {
        // A body that offers no raw sizes writes every raw file at its
        // large one.
        Picture::Raw | Picture::Converted if holds_no(ifd, super::IMAGE_SIZE_RAW) => body
            .filter(|facts| holds_raw_data && !facts.offers_raw_sizes)
            .map(|_| RawImageSize::Large),
        Picture::Raw | Picture::Converted => ifd
            .held(rules::IMAGE_SIZE_RAW)
            .and_then(|[code]| raw_image_size(code)),
        Picture::Rendered => None,
    };
    match picture {
        Picture::Raw if raw_compression == Some(NIKON_COMPRESSED) => {
            settings.raw_compression = nef_compression_code(src, ifd)?.and_then(nef_compression);
        }
        // A DNG says its own, and a picture file has none.
        Picture::Raw | Picture::Rendered | Picture::Converted => {}
    }
    settings.jpeg_quality = match picture {
        Picture::Rendered => standard_tags::text(src, ifd, rules::QUALITY)?
            .and_then(|text| jpeg_quality_of_text(&text)),
        Picture::Raw | Picture::Converted => None,
    };
    settings.jpeg_compression = match picture {
        Picture::Rendered => ifd
            .held(rules::JPG_COMPRESSION)
            .and_then(|[code]| jpeg_compression(code)),
        Picture::Raw | Picture::Converted => None,
    };
    if !exif_records_color_space {
        settings.color_space = ifd
            .held(rules::COLOR_SPACE)
            .and_then(|[code]| color_space(code));
    }
    settings.focus_mode = standard_tags::text(src, ifd, rules::FOCUS_MODE)?
        .and_then(|text| focus_mode_of_text(&text));
    settings.focus_area_mode = match ifd.entry(super::AF_INFO2) {
        Some(_) => af_info2.and_then(area_mode_of),
        None => ifd
            .held(rules::AF_INFO)
            .and_then(|[code, ..]| af_info_area_mode(code)),
    };
    settings.af_fine_tune = ifd.held(rules::AF_TUNE).and_then(af_fine_tune);
    settings.stabilization = ifd
        .get(src, rules::VR_INFO)?
        .as_deref()
        .and_then(stabilization);
    settings.exposure_fine_tune = ifd
        .held(rules::EXPOSURE_TUNING)
        .and_then(exposure_fine_tune);
    if let Some([bits]) = ifd.held(rules::SHOOTING_MODE) {
        settings.auto_iso = auto_iso(bits, model);
        settings.release_mode = release_mode(bits);
        if let Some(bracketing) = bracketing(bits) {
            settings.bracketing = Some(bracketing);
        }
    } else {
        settings.auto_iso = standard_tags::text(src, ifd, rules::ISO_SELECTION)?
            .and_then(|text| auto_iso_of_text(&text));
    }
    settings.daylight_saving_time = ifd
        .held(rules::WORLD_TIME)
        .and_then(|[_, _, daylight_saving, _]| daylight_saving_time(daylight_saving));
    if let Some(exif_flash) = settings.flash {
        settings.flash = Some(flash(src, ifd, exif_flash)?);
    }
    settings.picture_style = picture_control_record(src, ifd)?
        .as_deref()
        .and_then(picture_control)
        .map(PictureStyle::Nikon);
    settings.dynamic_range_optimization = ifd
        .held(rules::ACTIVE_D_LIGHTING)
        .and_then(|[code]| active_d_lighting(code))
        .map(DynamicRangeOptimization::Nikon);
    settings.high_dynamic_range = ifd
        .get(src, rules::HDR_INFO)?
        .as_deref()
        .and_then(hdr)
        .map(HighDynamicRange::Nikon);
    settings.high_iso_noise_reduction = ifd
        .held(rules::HIGH_ISO_NOISE_REDUCTION)
        .and_then(|[code]| high_iso_noise_reduction(code));
    settings.long_exposure_noise_reduction = standard_tags::text(src, ifd, rules::NOISE_REDUCTION)?
        .and_then(|text| long_exposure_noise_reduction_of_text(&text));
    settings.vignetting_correction = ifd
        .held(rules::VIGNETTE_CONTROL)
        .and_then(|[code]| vignette_control(code))
        .map(VignettingCorrection::Nikon);
    settings.distortion_correction = ifd
        .get(src, rules::DISTORT_INFO)?
        .as_deref()
        .and_then(auto_distortion_control)
        .map(DistortionCorrection::Nikon);
    settings.scene = scene_mode(src, ifd)?.map(Scene::Nikon);
    Ok(settings)
}

/// The bytes of the Picture Control record that the MakerNote's IFD `ifd`
/// holds: PictureControlData (0x0023), else the copy the Coolpix bodies
/// write under 0x00BD, read only when the IFD keeps no 0x0023. No
/// measured file holds both. A PictureControlData that breaks its rule, a
/// type other than UNDEFINED, gives none, and does not give way to the
/// copy. An entry the IFD skipped as damaged does not stop the copy from
/// being read, unlike the tags [`holds_no`] guards: the two hold the same
/// record, so the copy can stand for a 0x0023 that was skipped.
///
/// # Errors
///
/// `Io` when the reader fails.
fn picture_control_record<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
) -> Result<Option<Vec<u8>>> {
    if ifd.entry(super::PICTURE_CONTROL).is_none() {
        ifd.get(src, rules::COOLPIX_PICTURE_CONTROL)
    } else {
        ifd.get(src, rules::PICTURE_CONTROL)
    }
}

/// The scene mode's text that the MakerNote's IFD `ifd` records, read by
/// the text rule ([`standard_tags::text`]): VariProgram (0x00AB), else
/// the Coolpix bodies' SceneMode (0x008F), read only when the IFD keeps
/// no 0x00AB. No measured file holds both. A VariProgram that gives
/// none, blank or of another type, does not give way to SceneMode. As
/// with the Picture Control, an entry the IFD skipped as damaged does not
/// stop SceneMode from being read.
///
/// The text is given as the camera writes it, such as `AUTO` or
/// `PORTRAIT`: raw-files keeps no list of the texts (NEF notes, section
/// 8.11). A blank text, which the files hold under the program, priority
/// and manual modes, gives none.
///
/// # Errors
///
/// `Io` when the reader fails.
fn scene_mode<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<String>> {
    if ifd.entry(super::VARI_PROGRAM).is_none() {
        standard_tags::text(src, ifd, rules::COOLPIX_SCENE_MODE)
    } else {
        standard_tags::text(src, ifd, rules::VARI_PROGRAM)
    }
}

/// The Active D-Lighting step an ActiveD-Lighting `code` names, in the
/// list ExifTool's published documentation gives, read whole, since files
/// hold part of it (NEF notes, section 8.11):
///
/// - 0 [`Off`](ActiveDLighting::Off), 1 [`Low`](ActiveDLighting::Low), 3
///   [`Normal`](ActiveDLighting::Normal), 5 [`High`](ActiveDLighting::High)
///   and 65535 [`Auto`](ActiveDLighting::Auto), each on files;
/// - 7 [`ExtraHigh`](ActiveDLighting::ExtraHigh), and 8 to 11
///   [`ExtraHigh1`](ActiveDLighting::ExtraHigh1) to
///   [`ExtraHigh4`](ActiveDLighting::ExtraHigh4), documented only.
///
/// `None` for every other code, such as 2, 4 or 6, which the list lacks.
fn active_d_lighting(code: u32) -> Option<ActiveDLighting> {
    Some(match code {
        0 => ActiveDLighting::Off,
        1 => ActiveDLighting::Low,
        3 => ActiveDLighting::Normal,
        5 => ActiveDLighting::High,
        7 => ActiveDLighting::ExtraHigh,
        8 => ActiveDLighting::ExtraHigh1,
        9 => ActiveDLighting::ExtraHigh2,
        10 => ActiveDLighting::ExtraHigh3,
        11 => ActiveDLighting::ExtraHigh4,
        65535 => ActiveDLighting::Auto,
        _ => return None,
    })
}

/// The HDR that HDRInfo's `record` holds, at the versions whose layout
/// ExifTool's published documentation gives and measured files hold,
/// each of its length: 0100, on the D600 and a Nikon 1 J2, and 0101, on
/// Coolpix bodies, of 8 bytes; 0200, on the D7100 and later bodies, of 6
/// bytes (NEF notes, section 8.11).
///
/// Byte 4 is 0 off and 1 on. Under on, the parts are read by the lists
/// the documentation gives, each read whole, since files hold part of
/// each: at 0200, byte 5 the strength ([`hdr_strength`]); at 0100 and
/// 0101, byte 5 the exposure differential
/// ([`hdr_exposure_differential`]) and byte 6 the smoothing
/// ([`hdr_smoothing`]). A code a list lacks gives no part. Under off, the
/// record gives no parts: the D600's files hold 0 in both bytes there,
/// which would read as a smoothing of off, a step its menu does not
/// offer.
///
/// `None` for any other version, a record of another length than its
/// version's, and any other byte 4, such as 48, which the documentation
/// calls auto: it says neither on nor off, and no file holds it. Byte 7 of
/// the 8-byte versions, which the documentation calls a second level, is
/// not read.
fn hdr(record: &[u8]) -> Option<Hdr> {
    let len = match record.get(..4)? {
        b"0100" | b"0101" => 8,
        b"0200" => 6,
        _ => return None,
    };
    if record.len() != len {
        return None;
    }
    let &[_, _, _, _, on, fifth, ref rest @ ..] = record else {
        return None;
    };
    match on {
        0 => Some(Hdr::off()),
        1 => {
            let mut hdr = Hdr::on();
            if let [sixth, _] = *rest {
                if let Some(differential) = hdr_exposure_differential(fifth) {
                    hdr = hdr.with_exposure_differential(differential);
                }
                if let Some(smoothing) = hdr_smoothing(sixth) {
                    hdr = hdr.with_smoothing(smoothing);
                }
            } else if let Some(strength) = hdr_strength(fifth) {
                hdr = hdr.with_strength(strength);
            }
            Some(hdr)
        }
        _ => None,
    }
}

/// The HDR strength that byte 5 of HDRInfo's version 0200, `code`, names:
/// 1 [`Normal`](HdrStrength::Normal), 2 [`Low`](HdrStrength::Low), 3
/// [`High`](HdrStrength::High), 4, the documentation's "High+", the
/// D7100's extra high, [`ExtraHigh`](HdrStrength::ExtraHigh), and 5
/// [`Auto`](HdrStrength::Auto), which my D7100's files hold. `None` for
/// 0, which the documentation calls not available, and every other code.
fn hdr_strength(code: u8) -> Option<HdrStrength> {
    Some(match code {
        1 => HdrStrength::Normal,
        2 => HdrStrength::Low,
        3 => HdrStrength::High,
        4 => HdrStrength::ExtraHigh,
        5 => HdrStrength::Auto,
        _ => return None,
    })
}

/// The exposure differential that byte 5 of HDRInfo's versions 0100 and
/// 0101, `code`, names: 0 [`Auto`](HdrExposureDifferential::Auto), and 1
/// to 3 that many EV, [`Ev`](HdrExposureDifferential::Ev) of `1/1` to
/// `3/1`. `None` for every other code.
fn hdr_exposure_differential(code: u8) -> Option<HdrExposureDifferential> {
    match code {
        0 => Some(HdrExposureDifferential::Auto),
        1..=3 => Some(HdrExposureDifferential::Ev(Rational {
            numerator: u32::from(code),
            denominator: 1,
        })),
        _ => None,
    }
}

/// The smoothing that byte 6 of HDRInfo's versions 0100 and 0101, `code`,
/// names: 0 [`Off`](HdrSmoothing::Off), 1 [`Normal`](HdrSmoothing::Normal),
/// 2 [`Low`](HdrSmoothing::Low), 3 [`High`](HdrSmoothing::High) and 48
/// [`Auto`](HdrSmoothing::Auto). `None` for every other code.
fn hdr_smoothing(code: u8) -> Option<HdrSmoothing> {
    Some(match code {
        0 => HdrSmoothing::Off,
        1 => HdrSmoothing::Normal,
        2 => HdrSmoothing::Low,
        3 => HdrSmoothing::High,
        48 => HdrSmoothing::Auto,
        _ => return None,
    })
}

/// The high ISO noise reduction step a HighISONoiseReduction `code`
/// names, in the list ExifTool's published documentation gives, read
/// whole, since files hold part of it (NEF notes, section 8.11):
///
/// - 0 [`Off`](HighIsoNoiseReduction::Off), 1
///   [`Minimal`](HighIsoNoiseReduction::Minimal), 2
///   [`Low`](HighIsoNoiseReduction::Low), 4
///   [`Normal`](HighIsoNoiseReduction::Normal) and 6
///   [`High`](HighIsoNoiseReduction::High), each on files, 6 on mine
///   alone;
/// - 3 [`MediumLow`](HighIsoNoiseReduction::MediumLow) and 5
///   [`MediumHigh`](HighIsoNoiseReduction::MediumHigh), documented only.
///
/// `None` for every other code.
fn high_iso_noise_reduction(code: u32) -> Option<HighIsoNoiseReduction> {
    Some(match code {
        0 => HighIsoNoiseReduction::Off,
        1 => HighIsoNoiseReduction::Minimal,
        2 => HighIsoNoiseReduction::Low,
        3 => HighIsoNoiseReduction::MediumLow,
        4 => HighIsoNoiseReduction::Normal,
        5 => HighIsoNoiseReduction::MediumHigh,
        6 => HighIsoNoiseReduction::High,
        _ => return None,
    })
}

/// The long exposure noise reduction, as a NoiseReduction `text`, as read,
/// shows it, looked up whole: `FPNR`, which says the camera took a dark frame
/// and subtracted it, gives [`On`](LongExposureNoiseReduction::On).
///
/// The text says whether the reduction ran on the picture, not how the
/// camera was set, as the files show: on my D3200 every exposure over 1 s
/// says `FPNR` and every shorter one `OFF`, and no file of mine or of the
/// public set says `FPNR` under 1 s (NEF notes, section 8.11). So `OFF`
/// proves nothing of the setting and gives `None`, and so does every other
/// text. ExifTool's published documentation gives the tag as a string and
/// lists no values; the D600's manual says the reduction runs at shutter
/// speeds slower than 1 s.
fn long_exposure_noise_reduction_of_text(text: &str) -> Option<LongExposureNoiseReduction> {
    (text == "FPNR").then_some(LongExposureNoiseReduction::On)
}

/// The vignette control step a VignetteControl `code` names, in the list
/// ExifTool's published documentation gives, read whole, since files hold
/// part of it (NEF notes, section 8.11): 0 [`Off`](VignetteControl::Off),
/// 1 [`Low`](VignetteControl::Low) and 3
/// [`Normal`](VignetteControl::Normal), each on files, and 5
/// [`High`](VignetteControl::High), documented only. `None` for every
/// other code, such as 2 or 4, which the list lacks.
fn vignette_control(code: u32) -> Option<VignetteControl> {
    Some(match code {
        0 => VignetteControl::Off,
        1 => VignetteControl::Low,
        3 => VignetteControl::Normal,
        5 => VignetteControl::High,
        _ => return None,
    })
}

/// The auto distortion control that DistortInfo's `record` holds, at the
/// one version whose layout ExifTool's published documentation gives and
/// measured files hold: 0100, of 16 bytes (NEF notes, section 8.11). Its
/// byte 4 is read by the documentation's list, read whole, since files
/// hold part of it: 0 [`Off`](AutoDistortionControl::Off) and 1
/// [`On`](AutoDistortionControl::On), each on files, and 2
/// [`OnUnderwater`](AutoDistortionControl::OnUnderwater), documented only.
/// Bytes 5 to 7 vary with the lens and are not documented, and are not
/// read.
///
/// `None` for any other version, a record of another length, and any
/// other byte 4, such as 3.
fn auto_distortion_control(record: &[u8]) -> Option<AutoDistortionControl> {
    let &[b'0', b'1', b'0', b'0', setting, ..] = record else {
        return None;
    };
    if record.len() != 16 {
        return None;
    }
    Some(match setting {
        0 => AutoDistortionControl::Off,
        1 => AutoDistortionControl::On,
        2 => AutoDistortionControl::OnUnderwater,
        _ => return None,
    })
}

/// `exif_flash`, the flash the Exif tags gave, with the parts the
/// MakerNote's IFD `ifd` records, each by its own rule, so that a damaged
/// one costs only itself and leaves the part as `exif_flash` has it:
///
/// - the source and the control, from FlashType's text, read by the text
///   rule ([`flash_type_of_text`]);
/// - the sync, from FlashSetting's text, read the same way
///   ([`flash_sync_of_text`]). Its red-eye reduction text turns red-eye
///   reduction on, which Exif's bit for it, when clear, leaves unknown;
/// - the compensation, from FlashExposureComp
///   ([`flash_compensation`]). ExternalFlashExposureComp (0x0017), which
///   holds a flash unit's own setting beside it, is not read.
///
/// The parts are added to any flash Exif gives, one from a camera without
/// a flash function included: they are what the MakerNote records.
///
/// # Errors
///
/// `Io` when the reader fails.
fn flash<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd, exif_flash: Flash) -> Result<Flash> {
    let mut flash = exif_flash;
    if let Some((source, control)) =
        standard_tags::text(src, ifd, rules::FLASH_TYPE)?.and_then(|text| flash_type_of_text(&text))
    {
        flash = flash.with_source(source).with_control(control);
    }
    if let Some((sync, red_eye_reduction)) = standard_tags::text(src, ifd, rules::FLASH_SETTING)?
        .and_then(|text| flash_sync_of_text(&text))
    {
        flash = flash.with_sync(sync);
        if red_eye_reduction {
            flash = flash.with_red_eye_reduction(true);
        }
    }
    if let Some(compensation) = ifd
        .held(rules::FLASH_EXPOSURE_COMP)
        .and_then(flash_compensation)
    {
        flash = flash.with_compensation(compensation);
    }
    Ok(flash)
}

/// The flash compensation, in EV, that FlashExposureComp's four bytes
/// record: a signed count, then a factor and a divisor, read as the count
/// times the factor over the divisor, as ExposureTuning is read
/// ([`exposure_fine_tune`]), then a zero. So `fa 01 06 00` is -6/6 EV, and
/// a recorded zero, `00 01 06 00`, is a compensation of zero, as stored.
///
/// ExifTool's published documentation gives the tag's name and its four
/// bytes alone, and says the camera may record it whether or not the flash
/// fires. The reading rests on the D600's manual, which sets the
/// compensation from -3 to +1 EV in steps of 1/3 EV, and on the files:
/// every count is a multiple of two, from -18 to +6, with 1 and 6 after it
/// (NEF notes, section 8.10). It is the camera's setting for whichever
/// flash fires: files whose flash unit fired hold counts other than zero.
///
/// `None` when the divisor is zero, as the Z 50 and the Z50II write it
/// (`00 01 00 00`), and when the factor or the fourth byte breaks the
/// shape, a factor of zero, which would read any count as zero, or a
/// fourth byte other than zero; no file holds either.
fn flash_compensation([count, factor, divisor, zero]: [u8; 4]) -> Option<SignedRational> {
    if factor == 0 || zero != 0 {
        return None;
    }
    let numerator = i32::from(count.cast_signed()) * i32::from(factor);
    SignedRational::new(numerator, i32::from(divisor)).ok()
}

/// The flash sync that a FlashSetting `text`, as read, names, and whether
/// it also says red-eye reduction was on, looked up whole among the texts
/// files hold:
///
/// - `NORMAL`, front-curtain sync, [`FrontCurtain`](FlashSync::FrontCurtain);
/// - `REAR`, rear-curtain sync, [`RearCurtain`](FlashSync::RearCurtain);
/// - `SLOW`, slow sync, [`Slow`](FlashSync::Slow);
/// - `REAR SLOW`, rear-curtain with slow sync,
///   [`SlowRearCurtain`](FlashSync::SlowRearCurtain);
/// - `RED-EYE`, red-eye reduction, under which a lamp lights before the
///   flash fires as the shutter opens,
///   [`FrontCurtain`](FlashSync::FrontCurtain) with red-eye reduction on.
///
/// ExifTool's published documentation gives the tag as a string and lists
/// no values; each text's meaning is Nikon's, as the D600's manual names
/// the flash modes (NEF notes, section 8.10). `None` for every other text,
/// and for the blank some bodies write. A mode the manual offers but no
/// file shows, such as red-eye reduction with slow sync, gives none until
/// a file shows its text.
fn flash_sync_of_text(text: &str) -> Option<(FlashSync, bool)> {
    Some(match text {
        "NORMAL" => (FlashSync::FrontCurtain, false),
        "REAR" => (FlashSync::RearCurtain, false),
        "SLOW" => (FlashSync::Slow, false),
        "REAR SLOW" => (FlashSync::SlowRearCurtain, false),
        "RED-EYE" => (FlashSync::FrontCurtain, true),
        _ => return None,
    })
}

/// The flash's source and control that a FlashType `text`, as read,
/// names, looked up whole among the texts files hold. The part before the
/// comma is the source, `Built-in` [`BuiltIn`](FlashSource::BuiltIn) and
/// `Optional`, a flash unit, [`External`](FlashSource::External); the
/// part after it the control:
///
/// - `TTL` and `TTL-BL`, i-TTL and i-TTL balanced fill-flash,
///   [`Ttl`](FlashControl::Ttl);
/// - `AA`, auto aperture, [`AutoAperture`](FlashControl::AutoAperture);
/// - `M` [`Manual`](FlashControl::Manual);
/// - `RPT&Comdr.`, repeating flash in commander mode,
///   [`Repeating`](FlashControl::Repeating), and `TTL&Comdr.`, i-TTL in
///   commander mode, [`Ttl`](FlashControl::Ttl). Commander mode, in which
///   the camera fires other units, is not given.
///
/// ExifTool's published documentation gives the tag as a string and lists
/// no values; each text's meaning is Nikon's, as the D600's manual names
/// the settings (NEF notes, section 8.10). `None` for every other text:
/// the D100's `NEW_TTL`, which names neither a source nor a control, a
/// text the table lacks, and the blank a body writes when no flash fired.
/// A setting the manual offers but no file shows, such as the built-in
/// flash under manual control, gives none until a file shows its text.
fn flash_type_of_text(text: &str) -> Option<(FlashSource, FlashControl)> {
    use FlashControl::{AutoAperture, Manual, Repeating, Ttl};
    use FlashSource::{BuiltIn, External};
    Some(match text {
        "Built-in,TTL" | "Built-in,TTL-BL" => (BuiltIn, Ttl),
        "Optional,TTL" | "Optional,TTL-BL" | "Optional,TTL&Comdr." => (External, Ttl),
        "Optional,AA" => (External, AutoAperture),
        "Optional,M" => (External, Manual),
        "Optional,RPT&Comdr." => (External, Repeating),
        _ => return None,
    })
}

/// The color temperature, in kelvin, of the white balance `makernote`
/// records: ColorTemperatureAuto, when it gives one; otherwise the number
/// of `white_balance`, the WhiteBalance text, when that text records a
/// chosen color temperature ([`kelvin_of_text`]). Either gives one only
/// from 1 to 99,999 K ([`checked_color_temperature`]). So a
/// ColorTemperatureAuto of 0, which records none, gives way to the text.
///
/// ColorTemperatureAuto comes first, under whichever setting: it records
/// the temperature the camera applied, a chosen one included. The Z 9
/// writes both, 3230 beside `3230K`. The text is there for the bodies
/// before the D5 and the D850, which write no ColorTemperatureAuto: it is
/// all they record of a temperature, `3230K` on the D600 too.
fn color_temperature(makernote: &MakerNote, white_balance: Option<&str>) -> Option<u32> {
    let recorded = makernote
        .tagged()
        .and_then(|ifd| ifd.held(rules::COLOR_TEMPERATURE))
        .and_then(|[kelvin]| checked_color_temperature(kelvin));
    recorded.or_else(|| {
        white_balance
            .and_then(kelvin_of_text)
            .and_then(checked_color_temperature)
    })
}

/// The white balance mode that the WhiteBalance text `text`, as read,
/// names. Its words cannot be guessed from one another, such as `COOL WHT
/// FL` for a cool white fluorescent lamp. So each is looked up whole in a
/// table of the texts that checked files hold:
///
/// - `AUTO`, `AUTO0`, `AUTO1`, `AUTO2` and `NATURAL AUTO` give
///   [`Auto`](WhiteBalanceMode::Auto);
/// - `SUNNY` [`Daylight`](WhiteBalanceMode::Daylight), `CLOUDY`
///   [`Cloudy`](WhiteBalanceMode::Cloudy) and `SHADE`
///   [`Shade`](WhiteBalanceMode::Shade);
/// - `INCANDESCENT` [`Tungsten`](WhiteBalanceMode::Tungsten) and `COOL WHT
///   FL` [`Fluorescent`](WhiteBalanceMode::Fluorescent);
/// - `FLASH` [`Flash`](WhiteBalanceMode::Flash);
/// - `PRESET`, a custom white balance whose slot the text does not give,
///   [`Custom`](WhiteBalanceMode::Custom).
///
/// Two texts are read by their form, since no table could list every
/// number:
///
/// - a chosen color temperature, written as its number
///   ([`kelvin_of_text`]), gives
///   [`ColorTemperature`](WhiteBalanceMode::ColorTemperature);
/// - a preset slot, `PRESET` and the slot's number, such as `PRESET1` or
///   the D3X's `PRESET0` ([`preset_slot_of_text`]), gives
///   [`Custom`](WhiteBalanceMode::Custom).
///
/// `None` for every other text, such as `AUTO3`, which no checked file
/// holds. A text joins the table only once a file shows it, and until then
/// the Exif tags' mode stands.
fn white_balance_of_text(text: &str) -> Option<WhiteBalanceMode> {
    Some(match text {
        "AUTO" | "AUTO0" | "AUTO1" | "AUTO2" | "NATURAL AUTO" => WhiteBalanceMode::Auto,
        "SUNNY" => WhiteBalanceMode::Daylight,
        "CLOUDY" => WhiteBalanceMode::Cloudy,
        "SHADE" => WhiteBalanceMode::Shade,
        "INCANDESCENT" => WhiteBalanceMode::Tungsten,
        "COOL WHT FL" => WhiteBalanceMode::Fluorescent,
        "FLASH" => WhiteBalanceMode::Flash,
        "PRESET" => WhiteBalanceMode::Custom,
        _ if kelvin_of_text(text).is_some() => WhiteBalanceMode::ColorTemperature,
        _ if preset_slot_of_text(text).is_some() => WhiteBalanceMode::Custom,
        _ => return None,
    })
}

/// The most digits a WhiteBalance text that records a chosen color
/// temperature may have: the rule's own bound, past the four of every such
/// text checked. Its largest number is the bound of every color
/// temperature a MakerNote gives
/// ([`MAX_COLOR_TEMPERATURE`](super::super::MAX_COLOR_TEMPERATURE)).
const MAX_KELVIN_DIGITS: usize = 5;

// The text's largest number is the shared bound, so that one bound holds
// whatever a WhiteBalance text gives.
const _: () =
    assert!(10_u32.pow(MAX_KELVIN_DIGITS as u32) - 1 == super::super::MAX_COLOR_TEMPERATURE);

/// The color temperature that the WhiteBalance text `text`, as read,
/// records as its number when the photographer chose one: `3230K` for
/// 3230 K. That is one to [`MAX_KELVIN_DIGITS`] ASCII digits, then an
/// upper-case `K`, and nothing else, so `K` alone, `3230 K` and `3230k`
/// give `None`.
///
/// `0K` has the form and gives 0, which records no temperature. Its caller
/// judges the number ([`color_temperature`]), while the form alone names
/// the mode ([`white_balance_of_text`]).
fn kelvin_of_text(text: &str) -> Option<u32> {
    let digits = text.strip_suffix('K')?;
    if !(1..=MAX_KELVIN_DIGITS).contains(&digits.len())
        || !digits.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    // At most five ASCII digits always parse into a u32.
    digits.parse().ok()
}

/// The most digits the number of a WhiteBalance text that records a preset
/// slot may have: the rule's own bound, past the one digit of every such
/// text checked. The bodies number their slots from 0 or 1 to at most 6.
const MAX_PRESET_DIGITS: usize = 2;

/// The preset slot that the WhiteBalance text `text`, as read, records as
/// the number after `PRESET`: `PRESET1` for slot 1, the one NX Studio
/// calls "d-1", and the D3X's `PRESET0` for slot 0. That is `PRESET`, then
/// one to [`MAX_PRESET_DIGITS`] ASCII digits, and nothing else, so `PRESET`
/// alone, `PRESETX`, `PRESET 1` and `preset1` give `None`.
///
/// The NEF notes mark `PRESET1` to `PRESET4` confirmed by my frames, and
/// `PRESET0` read by its form from the D3X's file (section 8.10).
fn preset_slot_of_text(text: &str) -> Option<u32> {
    let digits = text.strip_prefix("PRESET")?;
    if !(1..=MAX_PRESET_DIGITS).contains(&digits.len())
        || !digits.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    // At most two ASCII digits always parse into a u32.
    digits.parse().ok()
}

/// The white balance fine-tuning that `makernote` records, signed as
/// [`WhiteBalanceFineTune`] signs it ([`fine_tune_of`]):
///
/// - from 0x003F, two SRATIONALs in the camera's own steps, as stored,
///   such as `-12/4`;
/// - else, when 0x003F is missing, breaks its rule or gives none, from
///   0x000B, two SSHORTs in whole steps, each read as a fraction over 1.
///
/// Either holds the shift from amber to blue, then the one from magenta to
/// green. A recorded zero shift, such as `0/4, 0/4`, is a fine-tuning like
/// any other. A 0x000B of one value breaks its rule and gives none: no
/// file shows its axis or its sign.
///
/// # Errors
///
/// `Io` when the reader fails.
fn fine_tune<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
) -> Result<Option<WhiteBalanceFineTune>> {
    let Some(ifd) = makernote.tagged() else {
        return Ok(None);
    };
    let fraction = |value: SignedRational| (value.numerator, value.denominator);
    if let Some([amber_blue, magenta_green]) = ifd.get(src, rules::FINE_TUNE)?
        && let Some(fine_tune) = fine_tune_of(fraction(amber_blue), fraction(magenta_green))
    {
        return Ok(Some(fine_tune));
    }
    let Some([amber_blue, magenta_green]) = ifd.held(rules::FINE_TUNE_STEPS) else {
        return Ok(None);
    };
    Ok(fine_tune_of(
        (i32::from(amber_blue), 1),
        (i32::from(magenta_green), 1),
    ))
}

/// The fine-tuning of Nikon's two values, `amber_blue` and
/// `magenta_green`, each a numerator and a denominator as stored. The first
/// is kept, and the second has its numerator negated.
///
/// Nikon stores a shift towards blue and one towards green as positive, as
/// frames shot on a Z 9 and a D600 with a known shift show.
/// [`WhiteBalanceFineTune`] signs each value as its axis is named, so its
/// green to magenta shift is positive towards magenta, and Nikon's second
/// value is turned around (ADR011).
///
/// `None` when either denominator is zero, which records no fraction, and
/// when the second numerator is `i32::MIN`, whose negation does not fit. No
/// file checked holds either.
fn fine_tune_of(
    (amber_blue, amber_blue_denominator): (i32, i32),
    (magenta_green, magenta_green_denominator): (i32, i32),
) -> Option<WhiteBalanceFineTune> {
    let amber_blue = SignedRational::new(amber_blue, amber_blue_denominator).ok()?;
    let green_magenta =
        SignedRational::new(magenta_green.checked_neg()?, magenta_green_denominator).ok()?;
    Some(WhiteBalanceFineTune::new(amber_blue, green_magenta))
}

/// The shutter a ShutterMode `code` names: 0 the mechanical shutter, 16 the
/// electronic one, and the auto setting's codes for the shutter the camera
/// chose, 80 the mechanical shutter and 81 the electronic front curtain.
///
/// `None` for every other code. 64 is a movie's electronic shutter, which a
/// still does not record. ExifTool's documentation names 48 the electronic
/// front curtain and 96 a high-speed electronic shutter, but no checked
/// file holds either.
fn shutter(code: u32) -> Option<Shutter> {
    Some(match code {
        0 | 80 => Shutter::Mechanical,
        16 => Shutter::Electronic,
        81 => Shutter::ElectronicFrontCurtain,
        _ => return None,
    })
}

/// Whether the MakerNote's IFD `ifd` holds no entry of tag `tag` at all.
/// An entry the IFD skipped as damaged, such as one of an unknown type or
/// whose value lies outside the block, is not kept by its tag, so `true`
/// only when the IFD skipped none: a skipped entry might be the tag's, and
/// what it recorded unknown.
fn holds_no(ifd: &Ifd, tag: u16) -> bool {
    ifd.entry(tag).is_none() && ifd.invalid_entries() == 0
}

/// The image area a CropHiSpeed crop setting `mode` names:
///
/// - 11, FX uncropped, [`FullFrame`](ImageArea::FullFrame);
/// - 2, a DX crop, and 12, a DX body uncropped, [`ApsC`](ImageArea::ApsC);
/// - 17, FX 1:1, [`Square`](ImageArea::Square), and 18, DX 1:1,
///   [`ApsCSquare`](ImageArea::ApsCSquare);
/// - 6, 16:9, [`Wide`](ImageArea::Wide);
/// - 9, which ExifTool's documentation names a DX movie's 16:9 crop and DX
///   bodies write on still pictures, [`ApsCWide`](ImageArea::ApsCWide);
/// - 1, the 1.3x crop, and 10, the 1.3x movie crop, which a DX body writes
///   on still pictures too, [`Crop1_3x`](ImageArea::Crop1_3x).
///
/// `None` for 0, "off", which FX and DX bodies both write, so it does not
/// say which sensor the body has: [`camera_settings`] then takes the
/// body's sensor format from raw-files' table. `None` too for 3, a 5:4
/// crop, 4, a 3:2 crop, and 8, a 2.7x crop, which no checked file holds;
/// for the other movie crops; and for every code nothing names.
pub(super) fn image_area(mode: u32) -> Option<ImageArea> {
    Some(match mode {
        11 => ImageArea::FullFrame,
        2 | 12 => ImageArea::ApsC,
        17 => ImageArea::Square,
        18 => ImageArea::ApsCSquare,
        6 => ImageArea::Wide,
        9 => ImageArea::ApsCWide,
        1 | 10 => ImageArea::Crop1_3x,
        _ => return None,
    })
}

/// The raw size an ImageSizeRAW `code` names: 1
/// [`Large`](RawImageSize::Large), 2 [`Medium`](RawImageSize::Medium) and 3
/// [`Small`](RawImageSize::Small). `None` for 0, which no table names, and
/// for every other code.
fn raw_image_size(code: u32) -> Option<RawImageSize> {
    Some(match code {
        1 => RawImageSize::Large,
        2 => RawImageSize::Medium,
        3 => RawImageSize::Small,
        _ => return None,
    })
}

/// The code of Nikon's NEFCompression list that the MakerNote's IFD `ifd`
/// records for a compressed raw: NEFCompression's one SHORT, or, on a body
/// that writes no NEFCompression, the 16-bit number at bytes 10 and 11 of
/// tag 0x0051, in the MakerNote's byte order, as the NEF notes give it
/// (section 2). A body that writes NEFCompression never falls back on
/// 0x0051, which no file holds beside it.
///
/// `None` when NEFCompression breaks its rule, and when 0x0051 is missing,
/// is not UNDEFINED, stores its value outside the block or does not hold
/// 24 bytes, the length every measured file holds. Its count is checked
/// before anything is read, so a 0x0051 that claims a longer value costs
/// no read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn nef_compression_code<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<u32>> {
    if ifd.entry(super::NEF_COMPRESSION).is_some() {
        return Ok(ifd.held(rules::NEF_COMPRESSION).map(|[code]| code));
    }
    let Some(record) = ifd.get(src, rules::COMPRESSION_RECORD)? else {
        return Ok(None);
    };
    Ok(Some(u32::from(ifd.order().u16([record[10], record[11]]))))
}

/// The raw compression a NEFCompression `code` names, in the one list
/// ExifTool's published documentation gives for NEFCompression and for
/// tag 0x0051. The list is read whole, since files hold part of it in
/// each tag (NEF notes, section 8.10):
///
/// - 1, lossy (type 1), and 4, lossy (type 2),
///   [`Lossy`](RawCompression::Lossy);
/// - 2, uncompressed; 5, striped packed 12 bits; 6, uncompressed reduced
///   to 12 bits; 7, unpacked 12 bits; 9, packed 12 bits; and 10, packed 14
///   bits, [`Uncompressed`](RawCompression::Uncompressed): packings of
///   uncompressed data;
/// - 3, lossless, [`Lossless`](RawCompression::Lossless);
/// - 13, High Efficiency, [`HighEfficiency`](RawCompression::HighEfficiency);
/// - 14, High Efficiency\*,
///   [`HighEfficiencyStar`](RawCompression::HighEfficiencyStar).
///
/// Code 5 is documented only; the others are on files. `None` for 8,
/// small, which names a size and not a compression, and for every code the
/// list lacks.
fn nef_compression(code: u32) -> Option<RawCompression> {
    Some(match code {
        1 | 4 => RawCompression::Lossy,
        2 | 5 | 6 | 7 | 9 | 10 => RawCompression::Uncompressed,
        3 => RawCompression::Lossless,
        13 => RawCompression::HighEfficiency,
        14 => RawCompression::HighEfficiencyStar,
        _ => return None,
    })
}

/// The JPEG quality step that a JPEG's Quality text `text`, as read,
/// names, looked up whole among the texts files hold, as the D600's
/// manual and the Z 9's Reference Guide name the steps (NEF notes,
/// section 8.10):
///
/// - `FINE`, JPEG fine, [`Fine`](JpegQuality::Fine);
/// - `NORMAL`, JPEG normal, [`Normal`](JpegQuality::Normal);
/// - `BASIC`, JPEG basic, [`Basic`](JpegQuality::Basic).
///
/// `None` for every other text: `RAW`, which a JPEG holds when a program
/// made it from a raw file and kept the raw file's MakerNote, and a text
/// the table lacks.
fn jpeg_quality_of_text(text: &str) -> Option<JpegQuality> {
    Some(match text {
        "FINE" => JpegQuality::Fine,
        "NORMAL" => JpegQuality::Normal,
        "BASIC" => JpegQuality::Basic,
        _ => return None,
    })
}

/// The JPEG compression a JPGCompression `code` names, in the list
/// ExifTool's published documentation gives, read whole: 1
/// [`SizePriority`](JpegCompression::SizePriority) and 3
/// [`OptimalQuality`](JpegCompression::OptimalQuality), both on files.
/// `None` for 0, which the documentation does not give and every raw file
/// that records the tag holds, and for every other code. On every measured
/// file, 3 comes with a JPEG fine and 1 with a JPEG basic; that the code
/// is the star and not the step rests on the documentation and the Z 9's
/// Reference Guide (NEF notes, section 8.10).
fn jpeg_compression(code: u32) -> Option<JpegCompression> {
    Some(match code {
        1 => JpegCompression::SizePriority,
        3 => JpegCompression::OptimalQuality,
        _ => return None,
    })
}

/// The focus mode that the FocusMode text `text`, as read, names. Each
/// text is looked up whole in a table of the texts that files hold, as the
/// white balance texts are ([`white_balance_of_text`]):
///
/// - `MANUAL` [`Manual`](FocusMode::Manual);
/// - `AF-S`, single-servo AF, [`Single`](FocusMode::Single);
/// - `AF-C`, continuous-servo AF, [`Continuous`](FocusMode::Continuous);
/// - `AF-A`, auto-servo AF, [`Automatic`](FocusMode::Automatic);
/// - `AF-F`, full-time AF, [`FullTime`](FocusMode::FullTime).
///
/// The bodies pad an autofocus mode with spaces to six characters, which
/// the text rule trims. `None` for every other text, such as `manual` in
/// lower case.
fn focus_mode_of_text(text: &str) -> Option<FocusMode> {
    Some(match text {
        "MANUAL" => FocusMode::Manual,
        "AF-S" => FocusMode::Single,
        "AF-C" => FocusMode::Continuous,
        "AF-A" => FocusMode::Automatic,
        "AF-F" => FocusMode::FullTime,
        _ => return None,
    })
}

/// The AF-area mode that AFInfo's first byte, `code`, names, in the list
/// ExifTool's published documentation gives, read as documentation and
/// read whole, since files hold part of it:
///
/// - 0, single area, and 4, single area with the wide focus frame,
///   [`Single`](FocusAreaMode::Single);
/// - 1, dynamic area, and 5, dynamic area with the wide focus frame,
///   [`Dynamic`](FocusAreaMode::Dynamic);
/// - 2, dynamic area with the closest subject, the camera picking the
///   point, [`Auto`](FocusAreaMode::Auto);
/// - 3, group dynamic, a group of points the photographer places, in
///   which the camera chooses, [`Zone`](FocusAreaMode::Zone).
///
/// The bodies without AFInfo2, from the D1 to the D80 and the Coolpix
/// bodies, write 0 or 1, and the public D70 JPEG writes 2; 3 to 5 are
/// documented only (NEF notes, section 8.6). `None` for every other code.
fn af_info_area_mode(code: u8) -> Option<FocusAreaMode> {
    Some(match code {
        0 | 4 => FocusAreaMode::Single,
        1 | 5 => FocusAreaMode::Dynamic,
        2 => FocusAreaMode::Auto,
        3 => FocusAreaMode::Zone,
        _ => return None,
    })
}

/// The AF fine-tune that AFTune's four bytes record: the first says
/// whether it is on, 0 off, 1 or 2 on, 3 on for a zoom tuned at both ends;
/// the third is the value, signed, given when it is on; the fourth is the
/// value at the zoom's long end, signed, given under 3 alone. The second,
/// the saved lens's index, is not given.
///
/// ExifTool's published documentation, read as documentation, names the
/// codes, and calls the fourth byte valid only under 3. The list is read
/// whole, since files hold part of it: my D600 writes 0, 1 and 2, and 3
/// is documented only (NEF notes, section 8.10). What tells 1 from 2 is
/// not documented, and both read as on. `None` for any other first byte.
fn af_fine_tune([on, _lens, value, tele_value]: [u8; 4]) -> Option<AfFineTune> {
    let value = i32::from(value.cast_signed());
    match on {
        0 => Some(AfFineTune::off()),
        1 | 2 => Some(AfFineTune::on().with_value(value)),
        3 => Some(
            AfFineTune::on()
                .with_value(value)
                .with_tele_value(i32::from(tele_value.cast_signed())),
        ),
        _ => None,
    }
}

/// The stabilization that VRInfo's `record` holds, at the versions whose
/// layout ExifTool's published documentation gives and measured files
/// hold, each of its length: 0100, on the DSLRs from the D2Hs and the D2X
/// on, and 0101, on the Nikon 1 bodies, of 8 bytes; 0200, on the Z
/// bodies, the D6 and the D780, of 9 bytes.
///
/// Byte 4 is 1 on and 2 off. Under on, byte 6 gives the mode by the
/// version's list ([`stabilization_mode`]), and a code the list does not
/// name gives none. Under off, the record gives no mode.
///
/// `None` for any other version, for a record of another length than its
/// version's, and for any other byte 4, such as the 0 four public files
/// hold. Byte 5, which repeats byte 4 on the files, and byte 8 of version
/// 0200, the kind of stabilization, are not read (NEF notes, section
/// 8.10).
fn stabilization(record: &[u8]) -> Option<Stabilization> {
    let len = match record.get(..4)? {
        b"0100" | b"0101" => 8,
        b"0200" => 9,
        _ => return None,
    };
    if record.len() != len {
        return None;
    }
    let &[v0, v1, v2, v3, on, _, mode, ..] = record else {
        return None;
    };
    match on {
        1 => {
            let on = Stabilization::on();
            Some(match stabilization_mode([v0, v1, v2, v3], mode) {
                Some(mode) => on.with_mode(mode),
                None => on,
            })
        }
        2 => Some(Stabilization::off()),
        _ => None,
    }
}

/// The stabilization mode VRInfo's seventh byte, `code`, names in the list
/// the documentation gives for the record's `version`, each read whole,
/// since files hold part of each:
///
/// - at 0100 and 0101, 0 [`Normal`](StabilizationMode::Normal), 2
///   [`Active`](StabilizationMode::Active) and 3
///   [`Sport`](StabilizationMode::Sport); 1, which the documentation calls
///   "On (1)", names no mode;
/// - at 0200, the list for the Z bodies, 1
///   [`Normal`](StabilizationMode::Normal) and 3
///   [`Sport`](StabilizationMode::Sport); 0, which it calls "Off", names
///   no mode, since byte 4 says whether it was on.
///
/// `None` for every other code.
fn stabilization_mode(version: [u8; 4], code: u8) -> Option<StabilizationMode> {
    Some(match (&version, code) {
        (b"0100" | b"0101", 0) | (b"0200", 1) => StabilizationMode::Normal,
        (b"0100" | b"0101", 2) => StabilizationMode::Active,
        (b"0100" | b"0101" | b"0200", 3) => StabilizationMode::Sport,
        _ => return None,
    })
}

/// The exposure fine-tuning, in EV, that ExposureTuning's three bytes
/// record: a signed count, then a factor and a divisor, read as the count
/// times the factor over the divisor, so that `fd 01 06` is -3/6 EV. A
/// recorded zero, `00 01 06`, is a fine-tuning of zero, as stored.
///
/// ExifTool's published documentation gives the tag's name and its three
/// bytes alone. The reading rests on the D600's manual, which sets the
/// fine-tuning from -1 to +1 EV in steps of 1/6 EV, and on the files:
/// every one holds 1 and 6 after the count, and the four public D750 files
/// that tune it hold -3 (NEF notes, section 8.10).
///
/// `None` when the divisor is zero, which records no fraction, and when
/// the factor is zero, which would read any count as zero, as for the
/// flash compensation ([`flash_compensation`]); no file holds either.
fn exposure_fine_tune([count, factor, divisor]: [u8; 3]) -> Option<SignedRational> {
    if factor == 0 {
        return None;
    }
    let numerator = i32::from(count.cast_signed()) * i32::from(factor);
    SignedRational::new(numerator, i32::from(divisor)).ok()
}

/// ShootingMode's bit for continuous release.
const CONTINUOUS: u32 = 1 << 0;
/// ShootingMode's bit for the self-timer.
const SELF_TIMER: u32 = 1 << 3;
/// ShootingMode's bit for exposure bracketing.
const EXPOSURE_BRACKETING: u32 = 1 << 4;
/// ShootingMode's bit for auto ISO, on every body but the D70.
const AUTO_ISO: u32 = 1 << 5;
/// ShootingMode's bit for white balance bracketing.
const WHITE_BALANCE_BRACKETING: u32 = 1 << 6;
/// ShootingMode's bit for a release by an infrared remote, which the
/// documentation names IR Control.
const REMOTE: u32 = 1 << 7;
/// ShootingMode's bit for Active D-Lighting bracketing.
const ACTIVE_D_LIGHTING_BRACKETING: u32 = 1 << 8;
/// ShootingMode's bit for pre-capture, a burst that begins before the
/// shutter button is pressed all the way.
const PRE_CAPTURE: u32 = 1 << 11;

/// The Model of the one body whose ShootingMode gives bit 5 another
/// meaning than auto ISO, as ExifTool's published documentation says.
const D70: &str = "NIKON D70";

/// Whether auto ISO was on, as ShootingMode's `bits` record it in bit 5:
/// `true` when set, `false` when clear.
///
/// `None` when `model`, the file's Model, is the D70's: the documentation
/// gives its bit 5 another meaning, and the one public D70 file sets it.
/// A file without a Model takes the meaning every other body's bit has
/// (NEF notes, section 8.10).
fn auto_iso(bits: u32, model: Option<&str>) -> Option<bool> {
    (model != Some(D70)).then_some(bits & AUTO_ISO != 0)
}

/// Whether auto ISO was on, as the Coolpix bodies' ISOSelection `text`,
/// as read, records it: `AUTO` `true`, and `MANUAL`, a chosen ISO,
/// `false`. Both are on public files. `None` for every other text, such
/// as `auto` in lower case.
fn auto_iso_of_text(text: &str) -> Option<bool> {
    match text {
        "AUTO" => Some(true),
        "MANUAL" => Some(false),
        _ => None,
    }
}

/// The release mode that ShootingMode's `bits` record, in the list of bits
/// ExifTool's published documentation gives, read as documentation and
/// read whole, since files hold part of it:
///
/// - bit 0, continuous, [`Continuous`](ReleaseMode::Continuous);
/// - bit 3, the self-timer, [`SelfTimer`](ReleaseMode::SelfTimer);
/// - bit 7, IR Control, an infrared remote,
///   [`Remote`](ReleaseMode::Remote);
/// - none of the three, [`Single`](ReleaseMode::Single): no bit names a
///   single frame, and Nikon's single frame, quiet release and mirror up
///   all set none, so the three fold into one (NEF notes, section 8.10).
///
/// `None` when two of the three are set, which names two modes and which
/// no file holds, and when bit 11, pre-capture, is set: a burst, which
/// would otherwise read as a single frame, and which no file holds. The
/// other bits play no part: the exposure delay mode and a release from a
/// computer, bits 1 and 2, come with any of the modes.
fn release_mode(bits: u32) -> Option<ReleaseMode> {
    if bits & PRE_CAPTURE != 0 {
        return None;
    }
    match bits & (CONTINUOUS | SELF_TIMER | REMOTE) {
        0 => Some(ReleaseMode::Single),
        CONTINUOUS => Some(ReleaseMode::Continuous),
        SELF_TIMER => Some(ReleaseMode::SelfTimer),
        REMOTE => Some(ReleaseMode::Remote),
        _ => None,
    }
}

/// The bracketing that ShootingMode's `bits` record, in the same list:
///
/// - bit 4 [`Exposure`](Bracketing::Exposure);
/// - bit 6 [`WhiteBalance`](Bracketing::WhiteBalance);
/// - bit 8, Active D-Lighting bracketing,
///   [`DynamicRange`](Bracketing::DynamicRange);
/// - none of the three [`Off`](Bracketing::Off).
///
/// Files hold bit 4; bits 6 and 8 are documented only, and named with the
/// list. `None` when two of the three are set, which no file holds.
fn bracketing(bits: u32) -> Option<Bracketing> {
    match bits & (EXPOSURE_BRACKETING | WHITE_BALANCE_BRACKETING | ACTIVE_D_LIGHTING_BRACKETING) {
        0 => Some(Bracketing::Off),
        EXPOSURE_BRACKETING => Some(Bracketing::Exposure),
        WHITE_BALANCE_BRACKETING => Some(Bracketing::WhiteBalance),
        ACTIVE_D_LIGHTING_BRACKETING => Some(Bracketing::DynamicRange),
        _ => None,
    }
}

/// Whether daylight saving time was on, as WorldTime's third byte,
/// `daylight_saving`, records it: 0 off, `false`, and 1 on, `true`
/// (ExifTool's published tag documentation, read as documentation; NEF
/// notes, section 8.2). The files agree: where the byte is 1, the zone
/// plus an hour equals the Exif offset (section 8.10). `None` for every
/// other value, which no file holds, as the offset's reader refuses it.
fn daylight_saving_time(daylight_saving: u8) -> Option<bool> {
    match daylight_saving {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// The color space a ColorSpace `code` of the MakerNote names: 1
/// [`Srgb`](ColorSpace::Srgb) and 2 [`AdobeRgb`](ColorSpace::AdobeRgb).
/// `None` for 4, BT.2100, which no variant names and no checked file
/// holds, and for every other code.
fn color_space(code: u32) -> Option<ColorSpace> {
    Some(match code {
        1 => ColorSpace::Srgb,
        2 => ColorSpace::AdobeRgb,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
