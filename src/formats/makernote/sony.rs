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

pub(in crate::formats) mod cipher;
mod lens;
mod record_9050;
mod record_9401;
mod state;
#[cfg(test)]
mod testing;

use std::io::{Read, Seek};

use record_9050::Count;

use super::{Cipher, MakerNoteBlock, Picture, Reader, checked_color_temperature};
use crate::containers::tiff::{Ifd, Rule, Tree};
use crate::entries::{Directory, Entries, Lookup};
use crate::error::Result;
use crate::formats::standard_tags::{self, RawStorage, Standard};
use crate::geometry::{Point, Size};
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::metadata::Metadata;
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
    DistortionCorrection, LensCompensation, VignettingCorrection,
};
use crate::metadata::camera_settings::noise_reduction::HighIsoNoiseReduction;
use crate::metadata::camera_settings::picture_style::{CreativeLook, CreativeStyle, PictureStyle};
use crate::metadata::camera_settings::scene::{Scene, SceneSelection};
use crate::metadata::camera_settings::shutter_release::{Bracketing, ReleaseMode, Shutter};
use crate::metadata::camera_settings::stabilization::Stabilization;
use crate::metadata::camera_settings::white_balance::{WhiteBalanceFineTune, WhiteBalanceMode};
use crate::metadata::focus::{Focus, FocusOrigin, FocusPoints};
use crate::rational::{Rational, SignedRational};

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

/// The header of the DSLR-A100's MakerNote (`SONY DSC `, then three NULs),
/// which ExifTool's documentation also lists for the DSC compacts' JPEG
/// files.
const SONY_DSC: &[u8; 12] = b"SONY DSC \0\0\0";

/// A header ExifTool's documentation lists for Sony files (`SONY CAM `,
/// then three NULs), seen in no sample.
const SONY_CAM: &[u8; 12] = b"SONY CAM \0\0\0";

/// A header ExifTool's documentation lists for Sony files (`SONY MOBILE`),
/// seen in no sample; the twelfth byte is not looked at.
const SONY_MOBILE: &[u8; 11] = b"SONY MOBILE";

/// A header ExifTool's documentation lists for Sony files (two NULs, then
/// `SONY PIC` and a NUL), seen in no sample; the twelfth byte is not looked
/// at.
const SONY_PIC_HEADER: &[u8; 11] = b"\0\0SONY PIC\0";

/// A header ExifTool's documentation lists for Sony files (`VHAB`, five
/// spaces and a NUL), seen in no sample; the last two of the twelve bytes
/// are not looked at.
const VHAB: &[u8; 10] = b"VHAB     \0";

/// The headers that put the MakerNote IFD [`HEADER_LEN`] bytes into the
/// block.
const HEADERS: [&[u8]; 5] = [SONY_DSC, SONY_CAM, SONY_MOBILE, SONY_PIC_HEADER, VHAB];

/// How far into the block the MakerNote IFD starts after a header.
const HEADER_LEN: u64 = 12;

/// The start of an Olympus-format MakerNote from a Sony compact's JPEG
/// file (`SONY PI` and a NUL), with Olympus's tags.
const SONY_PI: &[u8; 8] = b"SONY PI\0";

/// The start of another Olympus-format MakerNote from a Sony compact's
/// JPEG file (`PREMI` and a NUL), with Olympus's tags.
const PREMI: &[u8; 6] = b"PREMI\0";

/// The start of a MakerNote of text from a Sony compact's JPEG file
/// (`SONY PIC` and a NUL).
const SONY_PIC: &[u8; 9] = b"SONY PIC\0";

/// The starts of the blocks that hold no Sony directory.
const NOT_SONY: [&[u8]; 3] = [SONY_PI, PREMI, SONY_PIC];

/// A Sony MakerNote, its block found and its IFD read: what every use of
/// the MakerNote starts from.
#[derive(Debug)]
pub(in crate::formats) struct MakerNote {
    /// The MakerNote IFD, which holds Sony's tags: at the block's start, or
    /// 12 bytes in after a header. It was read inside the block, so every
    /// value read from it lies inside the block.
    ///
    /// Its block, [`Ifd::block`], has the MakerNote's bytes as bounds, and
    /// the Exif IFD's base.
    ifd: Ifd,
}

/// The Sony reader's MakerNote. It keeps the default
/// [`preview_candidate`](Reader::preview_candidate), none: Sony's MakerNote
/// points at no preview that the file's IFDs do not list.
impl Reader for MakerNote {
    /// `SONY`, the manufacturer's name that a Sony camera's Make starts
    /// with. The ARW claim and the JPEG reader look for it in IFD0's Make
    /// before they take a file for a Sony one.
    const MAKE: &'static [u8] = b"SONY";

    /// The Sony MakerNote of the file in `src`, whose IFDs are `tree`, read
    /// within `limits`.
    ///
    /// [`Lookup::Absent`] when the file has no Exif IFD or no MakerNote, or
    /// when the MakerNote is not bytes stored out of line or holds no Sony
    /// directory. [`Lookup::Skipped`] when its IFD does not hold together
    /// inside the block: the raw view lists it as skipped.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn lookup<R: Read + Seek>(
        src: &mut Source<R>,
        tree: &Tree,
        limits: &Limits,
    ) -> Result<Lookup<MakerNote>> {
        let Some(block) = MakerNoteBlock::find(tree) else {
            return Ok(Lookup::Absent);
        };
        let head = block.first_bytes(src, HEADER_LEN)?;
        let Some(skip) = ifd_start(&head) else {
            return Ok(Lookup::Absent);
        };
        // The Exif IFD's base and byte order.
        let ifd = block.makernote_ifd_at(src, skip, limits)?;
        Ok(ifd.map(|ifd| MakerNote { ifd }))
    }

    /// The metadata of the file whose Sony MakerNote this is: the metadata of
    /// `standard`, what the standard tags gave, with what the MakerNote
    /// records that they lack, and what Sony's own codes say. It is the same
    /// whatever the `picture`, raw or picture file, but for the JPEG quality
    /// and the raw compression:
    ///
    /// - **the camera settings** that only the MakerNote records, and the
    ///   white balance setting, in place of the Exif tags' mode, and the
    ///   AF-area mode by the family of the body the Model names
    ///   ([`camera_settings`]). Of them, the JPEG quality depends on the
    ///   `picture`: tag 0x0102 names a quality step only in a picture file;
    /// - **the raw compression**, for a raw file's picture, from Sony's
    ///   codes in the raw data's Compression, which `standard.raw_storage`
    ///   gives with the bytes the data takes ([`raw_compression`]). Under
    ///   TIFF's 1 it stays uncompressed, as the standard tags gave it;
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
    fn metadata<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        standard: Standard,
        picture: Picture,
        cipher: Cipher,
    ) -> Result<Metadata> {
        let mut metadata = standard.metadata;
        let model = metadata.camera.recorded_model.as_deref();
        let exposure_time = metadata.exposure.exposure_time;
        let fields = record_9050::read(src, &self.ifd, model, exposure_time, cipher)?;
        match fields.count {
            Some(Count::Exposures(count)) => metadata.camera_state.shutter_count = Some(count),
            Some(Count::Mechanical(count)) => {
                metadata.camera_state.mechanical_shutter_count = Some(count);
            }
            None => {}
        }
        let family = metadata.camera.recorded_model.as_deref().map(family);
        metadata.camera_settings =
            camera_settings(src, self, metadata.camera_settings, family, picture)?;
        metadata.camera_settings.aps_c_capture_setting = fields.aps_c_capture;
        let exposure_mode = self.ifd.held(rules::EXPOSURE_MODE).map(|[code]| code);
        metadata.camera_settings.auto_iso = record_9401::read(
            src,
            &self.ifd,
            model,
            metadata.exposure.iso,
            exposure_mode,
            cipher,
        )?;
        let lens = lens::read(src, &self.ifd, cipher, fields.e_mount_lens)?;
        metadata.lens.identifier = lens.identifier;
        metadata.lens.firmware = lens.firmware;
        let state = state::read(src, &self.ifd, model, cipher)?;
        metadata.camera_state.ambient_temperature = state.ambient_temperature;
        metadata.camera_state.camera_temperature = state.camera_temperature;
        metadata.camera_state.battery_level = state.battery_level;
        metadata.camera_state.shots_since_power_up = state.shots_since_power_up;
        metadata.camera_state.sequence_number = self
            .ifd
            .held(rules::SEQUENCE_NUMBER)
            .and_then(|[number]| sequence_number(number));
        metadata.camera_settings.shutter = fields.electronic_release.and_then(|electronic| {
            shutter(
                electronic,
                metadata.camera_settings.electronic_front_curtain_setting,
            )
        });
        if picture == Picture::Raw
            && let Some(compression) = raw_compression(standard.raw_storage, metadata.raw_size)
        {
            metadata.camera_settings.raw_compression = Some(compression);
        }
        let manual = metadata.camera_settings.focus_mode == Some(FocusMode::Manual);
        metadata.focus_points = focus(src, self, manual)?.map(FocusPoints::from);
        Ok(metadata)
    }

    /// Adds the MakerNote IFD to `entries`, as the directory `MakerNote`.
    /// Its next-IFD pointer is never followed: on most files the slot holds
    /// the first value instead, and an SRF file's chain is enciphered.
    ///
    /// The records Sony enciphers, such as 0x2010 and 0x9050, are plain
    /// UNDEFINED entries, listed as recorded, neither marked nor deciphered
    /// (ADR023).
    fn add_entries(&self, entries: &mut Entries) {
        entries.push(Directory::MakerNote, &self.ifd);
    }

    /// Sony's cipher, which needs nothing from the file: it has no key.
    fn cipher<R: Read + Seek>(&self, _: &mut Source<R>, _: &Metadata) -> Result<Cipher> {
        Ok(Cipher::Sony)
    }
}

/// The Sony MakerNote of the file in `src`, as
/// [`lookup`](Reader::lookup) finds it; `None` when it gives none.
///
/// # Errors
///
/// As for [`lookup`](Reader::lookup).
#[cfg(test)]
pub(in crate::formats) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
) -> Result<Option<MakerNote>> {
    Ok(MakerNote::lookup(src, tree, limits)?.found())
}

/// How far into the block the MakerNote IFD starts, from `head`, the
/// block's first [`HEADER_LEN`] bytes at most. It is [`HEADER_LEN`] after
/// one of [`HEADERS`], and 0 without one. `None` when the block starts as
/// one of [`NOT_SONY`], and holds no Sony directory.
fn ifd_start(head: &[u8]) -> Option<u64> {
    if HEADERS.iter().any(|header| head.starts_with(header)) {
        Some(HEADER_LEN)
    } else if NOT_SONY.iter().any(|start| head.starts_with(start)) {
        None
    } else {
        Some(0)
    }
}

/// Where the camera focused, as `makernote` records it: the frame and the
/// center of the focus area from FocusLocation ([`location`]), and the
/// area's size from FocusFrameSize when it records one ([`area`]).
///
/// The point is given as recorded, in the frame as the camera framed it,
/// which is not always the image size raw-files reports. Whether focus
/// was confirmed is never set: no plain tag records it.
///
/// FocusLocation2 is read only when FocusLocation gives no location,
/// missing or of another shape. No sample has FocusLocation2 alone, so
/// such a file is unchecked.
///
/// `None` when `manual` says that the shot is in manual focus, or when
/// neither tag gives a location. A shot in manual focus still records a
/// location, the frame's exact center, with FocusMode 0 (samples 1310 and
/// 1311). The camera did not focus on that point, so manual focus gives
/// none, whatever FocusLocation holds (ADR012). Nothing else in the plain
/// tags says that no autofocus took place, so any other focus mode, or
/// none, keeps the point. `None` too when [`Focus::new`] refuses the
/// location, for a frame with a zero side or a center off the frame, or
/// when [`Focus::with_size`] refuses an area that does not fit inside the
/// frame around the center.
///
/// # Errors
///
/// `Io` when the reader fails.
fn focus<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    manual: bool,
) -> Result<Option<Focus>> {
    if manual {
        return Ok(None);
    }
    let mut found = location(src, makernote, rules::FOCUS_LOCATION)?;
    if found.is_none() {
        found = location(src, makernote, rules::FOCUS_LOCATION2)?;
    }
    let Some(focus) =
        found.and_then(|(frame, center)| Focus::new(frame, center, FocusOrigin::Recorded).ok())
    else {
        return Ok(None);
    };
    // An area that `with_size` refuses costs the whole point. Such a
    // record cannot be used, and gives no focus on every format (ADR012).
    Ok(match area(src, makernote)? {
        Some(size) => focus.with_size(size).ok(),
        None => Some(focus),
    })
}

/// The frame and the center that `makernote`'s tag `tag`, FocusLocation or
/// FocusLocation2, records: its four SHORTs, the frame's width and height,
/// then the center's x and y. `None` when the tag is missing or breaks its
/// rule. The values are checked by [`Focus::new`].
///
/// # Errors
///
/// `Io` when the reader fails.
fn location<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    rule: Rule<[u32; 4]>,
) -> Result<Option<(Size, Point)>> {
    let Some([width, height, x, y]) = makernote.ifd.get(src, rule)? else {
        return Ok(None);
    };
    Ok(Some((Size { width, height }, Point { x, y })))
}

/// The size of the focus area that `makernote`'s FocusFrameSize records:
/// the first two of its three 16-bit numbers, the area's width and height,
/// in the MakerNote's byte order. The third is not read.
///
/// `None` when the tag is missing or breaks its rule, and when it records a
/// width or a height of zero, which on Sony says only that no size is
/// recorded (ADR012). The point is then kept without a size.
///
/// # Errors
///
/// `Io` when the reader fails.
fn area<R: Read + Seek>(src: &mut Source<R>, makernote: &MakerNote) -> Result<Option<Size>> {
    let Some([width0, width1, height0, height1, ..]) =
        makernote.ifd.get(src, rules::FOCUS_FRAME_SIZE)?
    else {
        return Ok(None);
    };
    let order = makernote.ifd.order();
    let width = u32::from(order.u16([width0, width1]));
    let height = u32::from(order.u16([height0, height1]));
    Ok((width != 0 && height != 0).then_some(Size { width, height }))
}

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
fn camera_settings<R: Read + Seek>(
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
        .map(DynamicRangeOptimization::DRangeOptimizer);
    settings.high_dynamic_range = ifd
        .held(rules::AUTO_HDR)
        .and_then(|[value]| auto_hdr(first_half(value, ifd.order())))
        .map(HighDynamicRange::AutoHdr);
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
        .map(VignettingCorrection::ShadingCompensation);
    settings.chromatic_aberration_compensation = ifd
        .held(rules::CHROMATIC_ABERRATION_COMPENSATION)
        .and_then(|[code]| lens_compensation(code));
    settings.distortion_correction = ifd
        .held(rules::DISTORTION_COMPENSATION)
        .and_then(|[code]| lens_compensation(code))
        .map(DistortionCorrection::DistortionCompensation);
    settings.scene = ifd
        .held(rules::SCENE_MODE)
        .and_then(|[code]| scene_selection(code))
        .map(Scene::SceneSelection);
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
    Ok(Some(if look {
        PictureStyle::CreativeLook(CreativeLook {
            name,
            contrast,
            saturation,
            sharpness,
        })
    } else {
        PictureStyle::CreativeStyle(CreativeStyle {
            name,
            contrast,
            saturation,
            sharpness,
        })
    }))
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
        0 if picture == Picture::Rendered => HighIsoNoiseReduction::Off,
        1 => HighIsoNoiseReduction::Low,
        2 => HighIsoNoiseReduction::Normal,
        3 => HighIsoNoiseReduction::High,
        256 => HighIsoNoiseReduction::Auto,
        _ => return None,
    })
}

/// Whether the long exposure noise reduction was on, as the low 16 bits
/// of a LongExposureNoiseReduction `value` record it: 0 off and 1 on
/// (ARW notes, section 9.11).
///
/// ExifTool's published documentation names whole values: 0 "Off", 1 "On
/// (unused)", 0x00010001 "On (dark subtracted)", and 0xFFFF0000 and
/// 0xFFFF0001, which eight older DSLRs write, "Off (65535)" and "On
/// (65535)". Their low half is the setting, and the files agree: every
/// file whose high half says the dark frame was taken is an exposure of
/// 1 s or longer. The high half is not read. `None` for any other low
/// half, as in 0xFFFFFFFF, "n/a".
fn long_exposure_noise_reduction(value: u32) -> Option<bool> {
    match value & 0xFFFF {
        0 => Some(false),
        1 => Some(true),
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
    if let Some([_, code]) = ifd.held(rules::QUALITY2) {
        if let Some(step) = quality2_step(code) {
            return Some(step);
        }
        if code == NO_JPEG && picture == Picture::Raw {
            return None;
        }
    }
    let quality = ifd.held(rules::QUALITY).map(|[code]| code);
    if picture == Picture::Rendered
        && let Some(step) = quality.and_then(quality_step)
    {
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
/// - 32767, Sony's compressed raw, [`Lossy`](RawCompression::Lossy), only
///   where the data is one strip of one byte a pixel: the strip's bytes are
///   as many as the raw size's pixels. The code also holds two layouts that
///   are not compressed so, the 12-bit packed data of the DSLR-A850 and
///   A900 and the stream of the DSLR-A200 to A390, which the data's size
///   tells apart and which give none (`docs/formats/arw/raw-data.md`);
/// - 32766, the ILCE-7M5's compressed and compressed HQ raws,
///   [`Lossy`](RawCompression::Lossy): the body writes its lossless raws
///   under 7, so these two lose data, an inference the notes mark.
///
/// `None` for every other code, 1 among them, which the standard tags
/// already give as uncompressed, and for 32767 without a raw size or the
/// byte count of one strip. 0x2029, RAWFileType, repeats the Compression on
/// every file that has both, and is not read.
fn raw_compression(storage: RawStorage, raw_size: Option<Size>) -> Option<RawCompression> {
    match storage.compression? {
        LOSSLESS => Some(RawCompression::Lossless),
        COMPRESSED_7M5 => Some(RawCompression::Lossy),
        COMPRESSED => {
            let raw_size = raw_size?;
            let pixels = u64::from(raw_size.width) * u64::from(raw_size.height);
            (u64::from(storage.strip_bytes?) == pixels).then_some(RawCompression::Lossy)
        }
        _ => None,
    }
}

/// The Compression of Sony's lossless compressed raw data.
const LOSSLESS: u32 = 7;

/// The Compression of Sony's compressed raw data, cRAW, and of two older
/// layouts that are not compressed so ([`raw_compression`]).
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
    Ok(SignedRational::new(value.numerator, value.denominator).ok())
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
fn shutter(electronic: bool, setting: Option<bool>) -> Option<Shutter> {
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
enum Family {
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
fn family(model: &str) -> Family {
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
    Ok(SignedRational::new(value.numerator, value.denominator).ok())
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

/// The focus mode `makernote`'s FocusMode records, by its code
/// ([`focus_mode`]). `None` when the tag is missing or breaks its rule,
/// one BYTE.
fn recorded_focus_mode(makernote: &MakerNote) -> Option<FocusMode> {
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
