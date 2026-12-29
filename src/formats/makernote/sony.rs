// SPDX-License-Identifier: GPL-3.0-or-later

//! The Sony MakerNote reader: how its directory is found and checked, and
//! the focus point and the camera settings read from it.
//!
//! The MakerNote is a directory of Sony's tags, an IFD like the file's
//! own. raw-files reads it for what no standard tag records. Sony keeps
//! in plain tags the point where the camera focused (ADR012) and the
//! camera settings that only the MakerNote records (ADR011). It
//! enciphers several tags' values, which [`cipher`] deciphers.
//! [`record_9050`] reads the shutter count, the shutter used and the
//! APS-C capture setting from one of them, where the body's files check
//! its place (ADR025), [`record_9401`] whether auto ISO was on from
//! another, at the place its version gives on a body whose files check
//! it, and by the plain ExposureMode where the record holds a 0 with no
//! bounds, [`lens`] the lens's number and firmware, where two records
//! agree, and [`state`] the temperature around the camera, the camera's
//! own, the battery level and the shots since power-up, from four more.
//! FileFormat (0xB000) and SonyModelID (0xB001) are not read, and the
//! lens's model and range come from the standard tags.
//!
//! The parts, in the order a file is read:
//!
//! - [`MakerNote::lookup`] tells the block's layout by its first bytes
//!   ([`ifd_start`]), and reads its IFD once, into a [`MakerNote`];
//! - [`MakerNote::metadata`] reads the camera settings
//!   ([`camera_settings`]), the focus point ([`focus`]), the shutter
//!   count, the shutter used and the APS-C capture setting
//!   ([`record_9050`]), auto ISO ([`record_9401`]), the lens's
//!   identifier and firmware ([`lens`]), the temperatures, the battery
//!   level and the shots since power-up ([`state`]), and the picture's
//!   place in a burst ([`sequence_number`]);
//! - [`MakerNote::add_entries`] lists the IFD's entries in the raw view.
//!
//! The three are the Sony reader's side of the MakerNote readers' trait
//! ([`Reader`]).
//!
//! The Make is not looked at here: the format's reader has taken the file
//! for a Sony one by its Make ([`MakerNote::MAKE`]). Every offset inside
//! the block counts from the TIFF header of the structure that holds the
//! MakerNote, as in Nikon's headerless layout. Every number is in that
//! structure's byte order. So the IFD is read through the block
//! ([`MakerNoteBlock::ifd_at`]).
//!
//! The four bytes after the IFD's entries are not a next-IFD pointer to
//! rely on. They are zero on the older bodies, such as the A100, the NEX-5
//! and the DSC-R1, and the first bytes of the values on the newer ones.
//! They are neither used nor required, as the ARW security notes ask
//! (`docs/formats/arw/security.md`, item A5). Nor need the tags be sorted:
//! the IFD keeps the file's order, and each tag is found wherever it is.
//!
//! Nothing the block holds is an error. A block too short for its header
//! or for the IFD's count, or an IFD cut short, with no entries or with
//! more than the limits allow, costs the MakerNote, never the file.
//!
//! The meaning of each code is ExifTool's, read in its published tag
//! documentation. The codes of the settings of section 9.7 of the ARW
//! notes were each confirmed on the public samples and on frames I shot
//! with an ILCE-7M2 under each setting, also read in Sony's Imaging Edge
//! Desktop, run as a reader to compare with. Those of section 9.10, the
//! focus mode's among them, come from lists the documentation gives, each
//! read whole once the measured files hold part of it, and the notes mark
//! each code observed or documented only. The ARW notes give the layouts
//! (`docs/formats/arw/makernote-and-metadata.md`, section 1), what each
//! focus tag records (section 9.6) and each settings tag (sections 9.7 and
//! 9.10). A sample cited here by number is the file of that
//! number on raw.pixls.us.
//!
//! The tags' numbers and rules are here, with [`metadata`](fn@metadata),
//! which calls the parts. Each part has a file of its own in this module's
//! folder:
//!
//! - [`block`]: the block's layout, and its IFD, read into a
//!   [`MakerNote`];
//! - [`cipher`]: Sony's cipher, and which tags it enciphers;
//! - [`focus`](mod@focus): the focus point;
//! - [`lens`]: the lens's identifier and firmware;
//! - [`record_9050`]: the shutter count, the shutter used and the APS-C
//!   capture setting;
//! - [`record_9401`]: auto ISO;
//! - [`settings`]: the camera settings;
//! - [`state`]: the temperatures, the battery level and the shots since
//!   power-up.
//!
//! [`MakerNote::lookup`]: super::Reader::lookup
//! [`ifd_start`]: block
//! [`MakerNote::metadata`]: super::Reader::metadata
//! [`MakerNote::add_entries`]: super::Reader::add_entries
//! [`Reader`]: super::Reader
//! [`MakerNote::MAKE`]: super::Reader::MAKE
//! [`MakerNoteBlock::ifd_at`]: super::MakerNoteBlock::ifd_at
//! [`focus`]: focus::focus

mod block;
pub(in crate::formats) mod cipher;
mod focus;
mod lens;
mod record_9050;
mod record_9401;
mod settings;
mod state;
#[cfg(test)]
mod testing;

pub(in crate::formats) use block::MakerNote;
#[cfg(test)]
pub(in crate::formats) use block::read;

use std::io::{Read, Seek};

use focus::focus;
use record_9050::Count;
use settings::{camera_settings, family, raw_compression, shutter};

use super::{Cipher, Picture};
use crate::error::Result;
use crate::formats::standard_tags::Standard;
use crate::io::Source;
use crate::metadata::Metadata;
use crate::metadata::camera_settings::focusing::FocusMode;
use crate::metadata::focus::FocusPoints;

/// The Sony MakerNote tag that records the image quality (Quality): one
/// LONG. In a raw file it says whether a JPEG was written beside it: 0 the
/// raw file alone, 6 with a JPEG, 7 a compressed raw file alone and 8 with
/// a JPEG. In a JPEG it is the JPEG's quality step, such as 2 for fine, or
/// 6 for the JPEG of a raw and JPEG pair.
const QUALITY: u16 = 0x0102;

/// The Sony MakerNote tag that records the white balance setting
/// (WhiteBalance): one LONG, a code for the setting, such as 0 for auto,
/// 48 for shade or 1 for a chosen color temperature.
pub(in crate::formats) const WHITE_BALANCE: u16 = 0x0115;

/// The Sony MakerNote tag that records the white balance fine-tuning
/// (WBShiftAB_GM): two SLONGs, whole steps, the shift from amber to blue,
/// positive towards amber, then the one from green to magenta, positive
/// towards magenta.
pub(in crate::formats) const FINE_TUNE: u16 = 0x2014;

/// The Sony MakerNote tag that records the flash compensation the
/// photographer set (FlashExposureComp): one SRATIONAL, in EV, such as
/// `-7/10` for two thirds of a stop down, and `0/10` for none.
pub(in crate::formats) const FLASH_EXPOSURE_COMP: u16 = 0x0104;

/// The Sony MakerNote tag that records whether the flash fired, and which
/// (FlashAction): one LONG, 0 did not fire, 1 fired, 2 an external flash
/// fired, 3 a wirelessly controlled flash fired.
pub(in crate::formats) const FLASH_ACTION: u16 = 0x2017;

/// The Sony MakerNote tag that records the electronic front curtain
/// setting (ElectronicFrontCurtainShutter): one LONG, 0 off and 1 on. It is
/// the menu setting, not the shutter used: on four samples the release was
/// electronic, as the enciphered 0x9050 records ([`record_9050`]), with
/// the setting on or off. With a release that 0x9050 says was not
/// electronic, it tells the electronic front curtain from the mechanical
/// shutter ([`shutter`]).
pub(in crate::formats) const ELECTRONIC_FRONT_CURTAIN: u16 = 0x201A;

/// The Sony MakerNote tag that records how the camera focused
/// (FocusMode): one BYTE, 0 for manual focus, and 2, 3, 4, 6 or 7 for the
/// autofocus modes AF-S, AF-C, AF-A, DMF and AF-D. Read once, as a camera
/// setting, which also says whether the shot is in manual focus.
pub(in crate::formats) const FOCUS_MODE: u16 = 0x201B;

/// The Sony MakerNote tag that records the AF-area mode the photographer
/// set (AFAreaModeSetting): one BYTE, a code whose meaning depends on the
/// body family, such as 0 for wide on every family and 11 for zone on an
/// E-mount body.
pub(in crate::formats) const AF_AREA_MODE: u16 = 0x201C;

/// The Sony MakerNote tag that records where the camera focused
/// (FocusLocation): four SHORTs, the width and height of the frame, then
/// the x and y of the focus area's center in it.
pub(in crate::formats) const FOCUS_LOCATION: u16 = 0x2027;

/// The Sony MakerNote tag that records the photographer's fine-tuning of
/// the camera's metering (ExposureStandardAdjustment): one SRATIONAL, in
/// EV, `0/6` on every file checked.
pub(in crate::formats) const EXPOSURE_FINE_TUNE: u16 = 0x202D;

/// The Sony MakerNote tag that records the long exposure noise reduction
/// (LongExposureNoiseReduction): one LONG, or one SLONG on some older
/// bodies. Its low 16 bits are the setting, 0 off and 1 on; its high 16
/// bits say whether the camera took the dark frame.
const LONG_EXPOSURE_NOISE_REDUCTION: u16 = 0x2008;

/// The Sony MakerNote tag that records the high ISO noise reduction
/// (HighISONoiseReduction): one SHORT, a code for its step, such as 0
/// off, 2 normal and 256 auto. A raw file holds 0 where its JPEG holds
/// the step.
const HIGH_ISO_NOISE_REDUCTION: u16 = 0x2009;

/// The Sony MakerNote tag that records Auto HDR (HDR): one LONG, which
/// the documentation reads as two 16-bit numbers. The first is the
/// setting, 0 off, 1 on with the exposure difference left to the camera,
/// and 0x10 to 0x1A on with a difference of 1.0 to 6.0 EV in half steps;
/// the second says whether the camera made the HDR picture.
const AUTO_HDR: u16 = 0x200A;

/// The Sony MakerNote tag that records the multi-frame noise reduction
/// (MultiFrameNoiseReduction): one LONG, 0 off and 1 on.
const MULTI_FRAME_NOISE_REDUCTION: u16 = 0x200B;

/// The Sony MakerNote tag that records the contrast of the picture style
/// (Contrast): one SLONG, the camera's steps from the style's own, 0.
const CONTRAST: u16 = 0x2004;

/// The Sony MakerNote tag that records the saturation of the picture style
/// (Saturation): one SLONG, as [`CONTRAST`].
const SATURATION: u16 = 0x2005;

/// The Sony MakerNote tag that records the sharpness of the picture style
/// (Sharpness): one SLONG, the camera's steps, 0 by default under a
/// Creative Style and 4 under a Creative Look.
const SHARPNESS: u16 = 0x2006;

/// The Sony MakerNote tag that records the shading compensation, one of
/// the menu's three lens compensations (0x2011, which ExifTool's
/// documentation calls VignettingCorrection): one LONG, 0 off and 2 auto;
/// 4294967295, "n/a", which the fixed-lens bodies write, records none.
const SHADING_COMPENSATION: u16 = 0x2011;

/// The Sony MakerNote tag that records the chromatic aberration
/// compensation (0x2012, which the documentation calls
/// LateralChromaticAberration): one LONG, with the codes of
/// [`SHADING_COMPENSATION`].
const CHROMATIC_ABERRATION_COMPENSATION: u16 = 0x2012;

/// The Sony MakerNote tag that records the distortion compensation
/// (0x2013, which the documentation calls DistortionCorrectionSetting):
/// one LONG, with the codes of [`SHADING_COMPENSATION`].
const DISTORTION_COMPENSATION: u16 = 0x2013;

/// The Sony MakerNote tags that record a Creative Look's five further
/// values, 0x2032 to 0x2036, which ExifTool's documentation names
/// Shadows, Highlights, Fade, SharpnessRange and Clarity. Their presence
/// marks the picture style as a Creative Look; their values are not read.
const CREATIVE_LOOK_VALUES: std::ops::RangeInclusive<u16> = 0x2032..=0x2036;

/// The Sony MakerNote tag that records the image quality on the ILCE-7RM3,
/// the RX100M6 and later bodies (0x202E, which ExifTool's documentation
/// calls Quality2): two SHORTs, the kind of raw file, then the quality step
/// of the JPEG written with it, such as 2 for fine, or 0 when none was.
const QUALITY2: u16 = 0x202E;

/// The Sony MakerNote tag that records the size of the focus area
/// (FocusFrameSize): six UNDEFINED bytes, the area's width and height as
/// 16-bit numbers in the MakerNote's byte order, then a third, 257 or 0,
/// whose meaning is unknown.
const FOCUS_FRAME_SIZE: u16 = 0x2037;

/// The Sony MakerNote tag that repeats FocusLocation on the newest bodies
/// (FocusLocation2): the same four SHORTs, with the same values.
const FOCUS_LOCATION2: u16 = 0x204A;

/// The Sony MakerNote tag that records the name of the picture style
/// (CreativeStyle): ASCII text, such as `Standard` or `Vivid`, 16 bytes
/// with the NUL on nearly every file.
const CREATIVE_STYLE: u16 = 0xB020;

/// The Sony MakerNote tag that records a color temperature, in kelvin
/// (ColorTemperature): one LONG, the one chosen under a chosen color
/// temperature and the custom white balance's own under custom, and 0 when
/// none was recorded.
const COLOR_TEMPERATURE: u16 = 0xB021;

/// The Sony MakerNote tag that records the Scene Selection (SceneMode):
/// one LONG, a code for the scene or the auto mode, such as 1 portrait and
/// 16 Intelligent Auto; 0, "Standard", which the files hold under the
/// program, priority and manual modes, records none.
const SCENE_MODE: u16 = 0xB023;

/// The Sony MakerNote tag that records the D-Range Optimizer
/// (DynamicRangeOptimizer): one LONG, a code for its step, such as 0 off,
/// 3 auto and 16 to 23 its levels 1 to 8.
const DYNAMIC_RANGE_OPTIMIZER: u16 = 0xB025;

/// The Sony MakerNote tag that records the mode the camera exposed in
/// (ExposureMode): one SHORT, a code for the program, priority and manual
/// modes, the auto modes and each scene, such as 0 Program AE, 6 Auto and
/// 15 Manual. Its code tells whether the camera chose the ISO where
/// 0x9401 records a 0 with no bounds ([`record_9401`]).
const EXPOSURE_MODE: u16 = 0xB041;

/// The Sony MakerNote tag that records the JPEG quality step the camera was
/// set to (JPEGQuality): one SHORT, 0 standard, 1 fine and 2 extra fine;
/// 65535, which every interchangeable-lens body that records it writes,
/// records none.
const JPEG_QUALITY: u16 = 0xB047;

/// The Sony MakerNote tag that records whether the image stabilization was
/// on (ImageStabilization): one LONG, 0 off and 1 on; 4294967295, "n/a",
/// records none.
pub(in crate::formats) const IMAGE_STABILIZATION: u16 = 0xB026;

/// The Sony MakerNote tag that names the lens by number (LensType): one
/// LONG, an A-mount lens's number, or 65535 for an E-mount lens.
const LENS_TYPE: u16 = 0xB027;

/// The Sony MakerNote tag that records how the shutter was released
/// (ReleaseMode): one SHORT, 0 for a normal release, one frame for each
/// press, 2 for continuous release, and 5, 6 and 8 for exposure, white
/// balance and DRO bracketing. 65535 records none.
pub(in crate::formats) const RELEASE_MODE: u16 = 0xB049;

/// The Sony MakerNote tag that numbers a picture's frame in its burst or
/// bracket (SequenceNumber): one SHORT, 1 for the first frame, 0 for a
/// picture taken alone; 65535, "n/a", records none.
const SEQUENCE_NUMBER: u16 = 0xB04A;

/// The rules of the tags this reader reads: each tag's number, from the
/// constants above, and the type and count Sony writes its value in on
/// every file checked (ADR011). [`Ifd::get`] and [`Ifd::held`] read them.
/// The fine-tuning's rule names SLONG alone, so that a negative value is
/// never read as a large one.
///
/// [`Ifd::get`]: crate::containers::tiff::Ifd::get
/// [`Ifd::held`]: crate::containers::tiff::Ifd::held
mod rules {
    use crate::containers::tiff::{FieldType, Held, Rule, Text};
    use crate::rational::SignedRational;

    const LONG: &[FieldType] = &[FieldType::Long];
    const SHORT: &[FieldType] = &[FieldType::Short];
    const SLONG: &[FieldType] = &[FieldType::SLong];

    pub(super) const WHITE_BALANCE: Held<[u32; 1]> = Held::new(super::WHITE_BALANCE, LONG);
    pub(super) const LENS_TYPE: Held<[u32; 1]> = Held::new(super::LENS_TYPE, LONG);
    pub(super) const FINE_TUNE: Rule<[i32; 2]> = Rule::new(super::FINE_TUNE, &[FieldType::SLong]);
    pub(super) const FLASH_EXPOSURE_COMP: Rule<[SignedRational; 1]> =
        Rule::new(super::FLASH_EXPOSURE_COMP, &[FieldType::SRational]);
    pub(super) const FLASH_ACTION: Held<[u32; 1]> = Held::new(super::FLASH_ACTION, LONG);
    pub(super) const ELECTRONIC_FRONT_CURTAIN: Held<[u32; 1]> =
        Held::new(super::ELECTRONIC_FRONT_CURTAIN, LONG);
    pub(super) const FOCUS_MODE: Held<[u8; 1]> = Held::new(super::FOCUS_MODE, &[FieldType::Byte]);
    pub(super) const AF_AREA_MODE: Held<[u8; 1]> =
        Held::new(super::AF_AREA_MODE, &[FieldType::Byte]);
    pub(super) const FOCUS_LOCATION: Rule<[u32; 4]> = Rule::new(super::FOCUS_LOCATION, SHORT);
    pub(super) const EXPOSURE_FINE_TUNE: Rule<[SignedRational; 1]> =
        Rule::new(super::EXPOSURE_FINE_TUNE, &[FieldType::SRational]);
    pub(super) const FOCUS_FRAME_SIZE: Rule<[u8; 6]> =
        Rule::new(super::FOCUS_FRAME_SIZE, &[FieldType::Undefined]);
    pub(super) const FOCUS_LOCATION2: Rule<[u32; 4]> = Rule::new(super::FOCUS_LOCATION2, SHORT);
    pub(super) const COLOR_TEMPERATURE: Held<[u32; 1]> = Held::new(super::COLOR_TEMPERATURE, LONG);
    pub(super) const DYNAMIC_RANGE_OPTIMIZER: Held<[u32; 1]> =
        Held::new(super::DYNAMIC_RANGE_OPTIMIZER, LONG);
    pub(super) const SCENE_MODE: Held<[u32; 1]> = Held::new(super::SCENE_MODE, LONG);
    pub(super) const AUTO_HDR: Held<[u32; 1]> = Held::new(super::AUTO_HDR, LONG);
    pub(super) const HIGH_ISO_NOISE_REDUCTION: Held<[u32; 1]> =
        Held::new(super::HIGH_ISO_NOISE_REDUCTION, SHORT);
    pub(super) const LONG_EXPOSURE_NOISE_REDUCTION: Held<[u32; 1]> =
        Held::new(super::LONG_EXPOSURE_NOISE_REDUCTION, LONG);
    /// The same tag as one SLONG, as eleven bodies from the DSLR-A450 to
    /// the NEX-C3 write it.
    pub(super) const SIGNED_LONG_EXPOSURE_NOISE_REDUCTION: Held<[i32; 1]> =
        Held::new(super::LONG_EXPOSURE_NOISE_REDUCTION, SLONG);
    pub(super) const MULTI_FRAME_NOISE_REDUCTION: Held<[u32; 1]> =
        Held::new(super::MULTI_FRAME_NOISE_REDUCTION, LONG);
    pub(super) const SHADING_COMPENSATION: Held<[u32; 1]> =
        Held::new(super::SHADING_COMPENSATION, LONG);
    pub(super) const CHROMATIC_ABERRATION_COMPENSATION: Held<[u32; 1]> =
        Held::new(super::CHROMATIC_ABERRATION_COMPENSATION, LONG);
    pub(super) const DISTORTION_COMPENSATION: Held<[u32; 1]> =
        Held::new(super::DISTORTION_COMPENSATION, LONG);
    pub(super) const IMAGE_STABILIZATION: Held<[u32; 1]> =
        Held::new(super::IMAGE_STABILIZATION, LONG);
    pub(super) const RELEASE_MODE: Held<[u32; 1]> = Held::new(super::RELEASE_MODE, SHORT);
    pub(super) const SEQUENCE_NUMBER: Held<[u32; 1]> = Held::new(super::SEQUENCE_NUMBER, SHORT);
    pub(super) const QUALITY: Held<[u32; 1]> = Held::new(super::QUALITY, LONG);
    pub(super) const QUALITY2: Held<[u32; 2]> = Held::new(super::QUALITY2, SHORT);
    pub(super) const JPEG_QUALITY: Held<[u32; 1]> = Held::new(super::JPEG_QUALITY, SHORT);
    pub(super) const EXPOSURE_MODE: Held<[u32; 1]> = Held::new(super::EXPOSURE_MODE, SHORT);
    pub(super) const CREATIVE_STYLE: Rule<Text> =
        Rule::new(super::CREATIVE_STYLE, &[FieldType::Ascii]);
    pub(super) const CONTRAST: Held<[i32; 1]> = Held::new(super::CONTRAST, SLONG);
    pub(super) const SATURATION: Held<[i32; 1]> = Held::new(super::SATURATION, SLONG);
    pub(super) const SHARPNESS: Held<[i32; 1]> = Held::new(super::SHARPNESS, SLONG);
}

/// The metadata of the file whose Sony MakerNote is `makernote`: the
/// metadata of `standard`, what the standard tags gave, with what the
/// MakerNote records that they lack, and what Sony's own codes say. It is
/// the same whatever the `picture`, raw or picture file, but for the JPEG
/// quality and the raw compression:
///
/// - **the camera settings** that only the MakerNote records, and the
///   white balance setting, in place of the Exif tags' mode, and the
///   AF-area mode by the family of the body the Model names
///   ([`camera_settings`]). Of them, the JPEG quality depends on the
///   `picture`: tag 0x0102 names a quality step only in a picture file;
/// - **the raw compression**, for a raw file's picture, from Sony's
///   codes in the raw data's Compression, which `standard.raw_storage`
///   gives with the bytes the data takes and SonyRawFileType
///   ([`raw_compression`]). Under TIFF's 1 it stays uncompressed, as the standard tags gave it;
/// - **the focus point**, as recorded ([`focus`]), always read, since
///   the standard tags never give one. It is a list of one point, the
///   primary. A shot whose focus mode, read with the settings, is
///   manual gives none;
/// - **the shutter count**, from the enciphered 0x9050, deciphered by
///   `cipher`, at the place the layout of the body the Model names
///   gives, where the record's exposure time agrees with Exif's
///   ([`record_9050::read`]). The newest layout counts the
///   mechanical shutter alone, and fills that count instead;
/// - **the shutter used**, from the same record's shutter words and
///   the electronic front curtain setting read with the settings
///   ([`shutter`]);
/// - **the APS-C capture setting**, from the same record, on the
///   full-frame bodies of its first layout;
/// - **whether auto ISO was on**, from the enciphered 0x9401, at the
///   place its version gives, on the bodies whose files write that
///   version, where the record agrees with Exif's ISO, or, for a 0
///   with no bounds, where the plain ExposureMode names a mode in which
///   the camera chooses the ISO ([`record_9401::read`]);
/// - **the lens's identifier and firmware**, an E-mount lens's from
///   0x940C where 0x9050's or 0x9416's lens number agrees, an
///   A-mount lens's identifier from 0xB027 ([`lens::read`]);
/// - **the temperature around the camera**, from the enciphered
///   0x9402, on the bodies whose files check it, where the record's
///   focus mode agrees with the plain one, and **the camera's own**,
///   from 0x9403, **the battery level**, from 0x9406, and **the shots
///   since power-up**, from 0x9400, on the ILCE-7M2
///   ([`state::read`]);
/// - **the picture's place in a burst or bracket**, from the plain
///   SequenceNumber ([`sequence_number`]).
///
/// The other values are the standard tags' alone.
///
/// # Errors
///
/// `Io` when the reader fails.
///
/// [`focus`]: focus::focus
fn metadata<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    standard: Standard,
    picture: Picture,
    cipher: Cipher,
) -> Result<Metadata> {
    let mut metadata = standard.metadata;
    let model = metadata.camera.recorded_model.as_deref();
    let exposure_time = metadata.exposure.exposure_time;
    let fields = record_9050::read(src, &makernote.ifd, model, exposure_time, cipher)?;
    match fields.count {
        Some(Count::Exposures(count)) => metadata.camera_state.shutter_count = Some(count),
        Some(Count::Mechanical(count)) => {
            metadata.camera_state.mechanical_shutter_count = Some(count);
        }
        None => {}
    }
    let family = metadata.camera.recorded_model.as_deref().map(family);
    metadata.camera_settings =
        camera_settings(src, makernote, metadata.camera_settings, family, picture)?;
    metadata.camera_settings.aps_c_capture_setting = fields.aps_c_capture;
    let exposure_mode = makernote.ifd.held(rules::EXPOSURE_MODE).map(|[code]| code);
    metadata.camera_settings.auto_iso = record_9401::read(
        src,
        &makernote.ifd,
        model,
        metadata.exposure.iso,
        exposure_mode,
        cipher,
    )?;
    let lens = lens::read(src, &makernote.ifd, cipher, fields.e_mount_lens)?;
    metadata.lens.identifier = lens.identifier;
    metadata.lens.firmware = lens.firmware;
    let state = state::read(src, &makernote.ifd, model, cipher)?;
    metadata.camera_state.ambient_temperature = state.ambient_temperature;
    metadata.camera_state.camera_temperature = state.camera_temperature;
    metadata.camera_state.battery_level = state.battery_level;
    metadata.camera_state.shots_since_power_up = state.shots_since_power_up;
    metadata.camera_state.sequence_number = makernote
        .ifd
        .held(rules::SEQUENCE_NUMBER)
        .and_then(|[number]| sequence_number(number));
    metadata.camera_settings.shutter = fields.electronic_release.and_then(|electronic| {
        shutter(
            electronic,
            metadata.camera_settings.electronic_front_curtain_setting,
        )
    });
    let compression = match picture {
        Picture::Raw => raw_compression(standard.raw_storage, metadata.raw_size),
        // A picture file has none, and a DNG says its own.
        Picture::Rendered | Picture::Converted => None,
    };
    if compression.is_some() {
        metadata.camera_settings.raw_compression = compression;
    }
    let manual = metadata.camera_settings.focus_mode == Some(FocusMode::Manual);
    metadata.focus_points = focus(src, makernote, manual)?.map(FocusPoints::from);
    Ok(metadata)
}

/// The picture's place in its burst or bracket that a SequenceNumber
/// `number` gives: the number as recorded, 1 for the first frame. `None`
/// for 0, which the camera writes for a picture taken alone, and for
/// 65535, "n/a", which the DSLR-A100 writes.
///
/// The number rises by one from frame to frame and starts again at 1 with
/// the next burst or bracket, along every run of the files measured; 0
/// comes with a ReleaseMode of 0, one frame for each press, on every one,
/// and a number with continuous release or a bracket (ARW notes, section
/// 9.10). Byte 18 of the enciphered 0x9400 repeats it, less one, and is
/// not read.
fn sequence_number(number: u32) -> Option<u32> {
    (number != 0 && number != 0xFFFF).then_some(number)
}

#[cfg(test)]
mod tests;
