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
mod tests {
    use super::*;
    use crate::containers::tiff::tags::{MAKE, MAKER_NOTE};
    use crate::containers::tiff::{Block, ifd_in, walk};
    use crate::error::ErrorKind;
    use crate::formats::testing::{Src, byte_order};
    use crate::metadata::camera::Camera;
    use crate::metadata::camera_settings::exposure_control::{ExposureProgram, MeteringMode};
    use crate::metadata::camera_settings::flash::{Flash, FlashMode};
    use crate::metadata::camera_settings::image_area::ApsCCapture;
    use crate::metadata::camera_settings::image_quality::ColorSpace;
    use crate::metadata::camera_settings::white_balance::{FluorescentLamp, WhiteBalance};
    use crate::metadata::camera_state::CameraState;
    use crate::metadata::exposure::Exposure;
    use crate::metadata::focus::FocusOrigin;
    use crate::metadata::lens::{FirmwareVersion, Lens, LensIdentifier};
    use crate::testing::{FAR, FailsFar};
    use crate::tiff_builder::{
        ASCII, Built, IfdId, ORDERS, Order, RawValue, SHORT, SSHORT, TiffBuilder, UNDEFINED,
    };
    use std::io::Cursor;

    // Tags that mean nothing here, for entries the tests read back by tag,
    // in the order an IFD sorts them in.
    const FIRST: u16 = 0x0101;
    const SECOND: u16 = 0x0102;
    const THIRD: u16 = 0x0103;
    const FOURTH: u16 = 0x0104;

    /// The Exif tag UserComment, UNDEFINED like the MakerNote: a tag that
    /// may hold any bytes and is not the MakerNote.
    const USER_COMMENT: u16 = 0x9286;

    /// The four SHORTs of the sound MakerNote's second entry, stored out of
    /// line.
    const SHORTS: [u16; 4] = [10, 20, 30, 40];

    /// A Sony file in byte order `order`, as a builder: IFD0 holds Make and
    /// points at an Exif IFD, which holds ExifVersion; and IFD0 and the
    /// Exif IFD.
    fn sony(order: Order) -> (TiffBuilder, IfdId, IfdId) {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = builder.ifd();
        let exif = builder.ifd();
        builder.ascii(ifd0, MAKE, "SONY").exif(ifd0, exif);
        builder.undefined(exif, 0x9000, b"0231");
        (builder, ifd0, exif)
    }

    /// Adds to `builder` a MakerNote IFD after `prefix`, that nothing points
    /// at, holding a SHORT under [`FIRST`], which the entry holds, and
    /// [`SHORTS`] under [`SECOND`], stored out of line; and returns it.
    fn sound_ifd(builder: &mut TiffBuilder, prefix: &[u8]) -> IfdId {
        let makernote = builder.ifd();
        builder
            .prefix(makernote, prefix)
            .short(makernote, FIRST, &[7])
            .short(makernote, SECOND, &SHORTS);
        makernote
    }

    /// A Sony file in byte order `order` whose MakerNote is a sound IFD
    /// after `prefix`; the file, and the MakerNote IFD.
    fn sound_file(order: Order, prefix: &[u8]) -> (Built, IfdId) {
        let (mut builder, _, exif) = sony(order);
        let makernote = sound_ifd(&mut builder, prefix);
        builder.undefined_ifd(exif, MAKER_NOTE, makernote);
        (builder.build(), makernote)
    }

    /// Adds to `exif` a MakerNote of type `typ` and `count` values, whose
    /// value field holds `at`.
    fn makernote_at(builder: &mut TiffBuilder, exif: IfdId, typ: u16, count: u64, at: u64) {
        let count = u32::try_from(count).unwrap();
        let at = u32::try_from(at).unwrap();
        builder.raw(exif, MAKER_NOTE, typ, count, RawValue::Offset(at));
    }

    /// The file `bytes`, read into a source and a tree as opening a file
    /// reads it.
    fn opened(bytes: Vec<u8>) -> (Src, Tree) {
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        (src, tree)
    }

    /// What [`read`] gives for the file `bytes` under `limits`, which must
    /// not be an error, and the source to read its values through.
    fn read_with(bytes: Vec<u8>, limits: &Limits) -> (Src, Option<MakerNote>) {
        let (mut src, tree) = opened(bytes);
        let makernote = read(&mut src, &tree, limits).unwrap();
        (src, makernote)
    }

    /// As [`read_with`], under the default limits.
    fn read_file(bytes: Vec<u8>) -> (Src, Option<MakerNote>) {
        read_with(bytes, &Limits::default())
    }

    /// Checks that `makernote` is the sound MakerNote of `built`, whose
    /// IFD is `ifd`, in byte order `order`, with both its entries.
    fn assert_sound(src: &mut Src, makernote: &MakerNote, built: &Built, ifd: IfdId, order: Order) {
        let found = &makernote.ifd;
        assert_eq!(found.block().bounds(), &built.ifd_block(ifd), "{order:?}");
        assert_eq!(found.order(), byte_order(order), "{order:?}");
        assert_eq!(found.offset(), built.ifd_offset(ifd), "{order:?}");
        assert_eq!(found.block().base(), 0, "{order:?}");
        assert_eq!(found.len(), 2, "{order:?}");
        assert_eq!(found.invalid_entries(), 0, "{order:?}");
        assert_eq!(found.u32(src, FIRST).unwrap(), Some(7), "{order:?}");
        assert_eq!(
            found.u32s(src, SECOND).unwrap(),
            Some(SHORTS.map(u32::from).to_vec()),
            "{order:?}"
        );
    }

    /// `start`, filled with NULs up to `len` bytes.
    fn padded(start: &[u8], len: usize) -> Vec<u8> {
        let mut bytes = start.to_vec();
        bytes.resize(len, 0);
        bytes
    }

    #[test]
    fn a_headerless_makernote_is_read_with_its_entries() {
        for order in ORDERS {
            let (built, ifd) = sound_file(order, b"");
            // The block starts with the IFD.
            assert_eq!(built.ifd_block(ifd).start, built.ifd_offset(ifd));
            let (mut src, found) = read_file(built.bytes.clone());
            let found = found.expect("a MakerNote");
            assert_sound(&mut src, &found, &built, ifd, order);
        }
    }

    #[test]
    fn each_of_sonys_headers_puts_the_ifd_12_bytes_in() {
        // The headers shorter than 12 bytes are followed by bytes that are
        // not looked at, here not NULs.
        let headers: [&[u8; 12]; 5] = [
            b"SONY DSC \0\0\0",
            b"SONY CAM \0\0\0",
            b"SONY MOBILE?",
            b"\0\0SONY PIC\0?",
            b"VHAB     \0??",
        ];
        for header in headers {
            for order in ORDERS {
                let (built, ifd) = sound_file(order, header);
                assert_eq!(
                    built.ifd_offset(ifd),
                    built.ifd_block(ifd).start + 12,
                    "{header:?}"
                );
                let (mut src, found) = read_file(built.bytes.clone());
                let found = found.expect("a MakerNote");
                assert_sound(&mut src, &found, &built, ifd, order);
            }
        }
    }

    /// The entries `makernote` adds to the raw view, alone.
    fn view_of(makernote: &MakerNote) -> Entries {
        let mut entries = Entries::new();
        makernote.add_entries(&mut entries);
        entries
    }

    /// The tags `entries` lists in the MakerNote, in order.
    fn makernote_tags(entries: &Entries) -> Vec<u16> {
        entries
            .in_directory(Directory::MakerNote)
            .iter()
            .map(crate::Entry::tag)
            .collect()
    }

    #[test]
    fn the_view_lists_the_makernote_ifd_in_every_layout() {
        // At the block's start, and 12 bytes in after each header; the
        // value stored out of line counted from the file's header.
        let layouts: [&[u8]; 6] = [
            b"",
            b"SONY DSC \0\0\0",
            b"SONY CAM \0\0\0",
            b"SONY MOBILE?",
            b"\0\0SONY PIC\0?",
            b"VHAB     \0??",
        ];
        for prefix in layouts {
            for order in ORDERS {
                let (built, _) = sound_file(order, prefix);
                let (mut src, found) = read_file(built.bytes);
                let view = view_of(&found.expect("a MakerNote"));
                let what = format!("{prefix:?}, {order:?}");
                let directories: Vec<Directory> = view.directories().to_vec();
                assert_eq!(directories, [Directory::MakerNote], "{what}");
                assert_eq!(makernote_tags(&view), [FIRST, SECOND], "{what}");
                assert_eq!(view.skipped_entries(Directory::MakerNote), 0, "{what}");
                let second = view.entry(Directory::MakerNote, SECOND).unwrap();
                assert_eq!(
                    second.read(&mut src, 64).unwrap(),
                    crate::Value::Short(SHORTS.to_vec()),
                    "{what}"
                );
            }
        }
    }

    #[test]
    fn a_makernote_value_past_its_declared_length_is_skipped_and_counted() {
        // SHORTS, stored out of line, are the block's last 8 bytes: a
        // MakerNote declared one byte short leaves them out, as the
        // DSLR-A200 to A900 leave five of their values.
        for order in ORDERS {
            let (whole, makernote) = sound_file(order, b"");
            let len =
                u32::try_from(whole.ifd_block(makernote).end - whole.ifd_block(makernote).start)
                    .unwrap();
            for (count, skipped) in [(len - 1, 1), (len, 0)] {
                let (mut builder, _, exif) = sony(order);
                let ifd = sound_ifd(&mut builder, b"");
                builder.undefined_ifd_declaring(exif, MAKER_NOTE, ifd, count);
                let (_, found) = read_file(builder.build().bytes);
                let view = view_of(&found.expect("a MakerNote"));
                let what = format!("{order:?}, declared {count} bytes");
                assert_eq!(
                    view.skipped_entries(Directory::MakerNote),
                    skipped,
                    "{what}"
                );
                let listed = if skipped == 0 {
                    vec![FIRST, SECOND]
                } else {
                    vec![FIRST]
                };
                assert_eq!(makernote_tags(&view), listed, "{what}");
            }
        }
    }

    #[test]
    fn the_makernotes_next_ifd_pointer_is_never_followed() {
        // A next-IFD pointer that leads to a sound IFD after the block.
        for order in ORDERS {
            let (mut builder, _, exif) = sony(order);
            let makernote = sound_ifd(&mut builder, b"");
            let next = builder.ifd();
            builder.short(next, THIRD, &[3]).short(next, FOURTH, &[4]);
            builder
                .next(makernote, Some(next))
                .undefined_ifd(exif, MAKER_NOTE, makernote);
            let (_, found) = read_file(builder.build().bytes);
            let view = view_of(&found.expect("a MakerNote"));
            assert_eq!(view.directories().len(), 1, "{order:?}");
            assert_eq!(makernote_tags(&view), [FIRST, SECOND], "{order:?}");
        }
    }

    #[test]
    fn a_block_that_holds_no_sony_directory_gives_none() {
        // Each start with a sound IFD right after it, inside a block long
        // enough that the start's first two bytes, read as an IFD's entry
        // count, would announce a table that fits in it: so neither a
        // header's 12 bytes nor the headerless rule may read it, and the
        // limits do not stop it.
        const LEN: u64 = 256 * 1024;
        let starts: [(&[u8], usize); 3] = [(b"SONY PI\0", 12), (b"PREMI\0", 8), (b"SONY PIC\0", 9)];
        for (start, ifd_at) in starts {
            for order in ORDERS {
                let (mut builder, _, exif) = sony(order);
                let ifd = sound_ifd(&mut builder, &padded(start, ifd_at));
                // Offsets written into entries move nothing, so a copy with
                // a stand-in one gives where the block starts.
                let mut probe = builder.clone();
                makernote_at(&mut probe, exif, UNDEFINED, LEN, 0);
                let at = probe.build().ifd_block(ifd).start;
                makernote_at(&mut builder, exif, UNDEFINED, LEN, at);
                builder.pad_to(at + LEN);
                let built = builder.build();
                assert_eq!(built.ifd_offset(ifd), at + u64::try_from(ifd_at).unwrap());

                let offset = u32::try_from(built.ifd_offset(ifd)).unwrap();
                let (mut src, found) = read_with(built.bytes, &Limits::unlimited());
                assert!(found.is_none(), "{start:?}, {order:?}");

                // The IFD after the start is sound, and so ignored on
                // purpose.
                let block = Block::new(0, at..at + LEN);
                let limits = Limits::unlimited();
                let sound = ifd_in(&mut src, &block, offset, byte_order(order), &limits);
                assert_eq!(
                    sound.unwrap().ok().map(|ifd| ifd.len()),
                    Some(2),
                    "{start:?}"
                );
            }
        }
    }

    #[test]
    fn a_file_without_an_exif_ifd_gives_none() {
        // A sound MakerNote, but in IFD0, where no MakerNote belongs.
        for order in ORDERS {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            builder.ascii(ifd0, MAKE, "SONY");
            let ifd = sound_ifd(&mut builder, b"");
            builder.undefined_ifd(ifd0, MAKER_NOTE, ifd);
            assert!(read_file(builder.build().bytes).1.is_none(), "{order:?}");
        }
    }

    #[test]
    fn an_exif_ifd_without_a_makernote_gives_none() {
        // A sound block, but under another tag.
        for order in ORDERS {
            let (mut builder, _, exif) = sony(order);
            let ifd = sound_ifd(&mut builder, b"");
            builder.undefined_ifd(exif, USER_COMMENT, ifd);
            assert!(read_file(builder.build().bytes).1.is_none(), "{order:?}");
        }
    }

    #[test]
    fn a_makernote_that_is_not_bytes_gives_none() {
        // The bytes of a sound block, declared as text and as SHORTs.
        for order in ORDERS {
            let (built, ifd) = sound_file(order, b"");
            let block = built.ifd_block(ifd);
            let len = block.end - block.start;
            for (typ, count) in [(ASCII, len), (SHORT, len / 2)] {
                let (mut builder, _, exif) = sony(order);
                sound_ifd(&mut builder, b"");
                makernote_at(&mut builder, exif, typ, count, block.start);
                let bytes = builder.build().bytes;
                assert!(read_file(bytes).1.is_none(), "{order:?}, {typ}");
            }
        }
    }

    #[test]
    fn a_block_too_short_for_its_ifds_count_gives_none() {
        // Each block the last bytes of the file, so that a read past its end
        // would fail: a header alone, a header and one byte of a count, the
        // shortest block stored out of line, which holds an IFD's count of
        // 1 and no entry, and a header of 11 bytes alone.
        for order in ORDERS {
            let mut count_of_one = order.u16(1).to_vec();
            count_of_one.extend_from_slice(&[0; 3]);
            let blocks: [&[u8]; 4] = [
                b"SONY DSC \0\0\0",
                b"SONY DSC \0\0\0\x01",
                &count_of_one,
                b"SONY MOBILE",
            ];
            for block in blocks {
                let (mut builder, _, exif) = sony(order);
                let blob = builder.blob(block);
                builder.undefined_blob(exif, MAKER_NOTE, blob);
                let bytes = builder.build().bytes;
                assert!(read_file(bytes).1.is_none(), "{block:?}, {order:?}");
            }

            // One byte, which the entry holds: not a block at all.
            let (mut builder, _, exif) = sony(order);
            builder.undefined(exif, MAKER_NOTE, &[1]);
            assert!(read_file(builder.build().bytes).1.is_none(), "{order:?}");
        }
    }

    #[test]
    fn an_entry_table_that_runs_past_the_block_gives_none() {
        for order in ORDERS {
            // Two entries whose values the entries hold: the table ends
            // 2 + 24 bytes into the IFD. The file goes on past it.
            let (mut builder, _, exif) = sony(order);
            let ifd = builder.ifd();
            builder.short(ifd, FIRST, &[7]).long(ifd, SECOND, &[8]);
            let mut probe = builder.clone();
            makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
            let at = probe.build().ifd_offset(ifd);
            let table = 2 + 24;

            // The block ends one byte before the table does.
            let mut cut = builder.clone();
            makernote_at(&mut cut, exif, UNDEFINED, table - 1, at);
            assert!(read_file(cut.build().bytes).1.is_none(), "{order:?}");

            // The control: a block that ends with the table, before the
            // next-IFD pointer, gives the IFD.
            makernote_at(&mut builder, exif, UNDEFINED, table, at);
            let (mut src, found) = read_file(builder.build().bytes);
            let found = found.expect("a MakerNote");
            assert_eq!(found.ifd.block().bounds(), &(at..at + table), "{order:?}");
            assert_eq!(found.ifd.u32(&mut src, SECOND).unwrap(), Some(8));
        }
    }

    #[test]
    fn an_entry_whose_value_runs_past_the_block_is_dropped() {
        for order in ORDERS {
            // The sound block's last value is its four SHORTs: a block one
            // byte shorter cuts it.
            let (mut builder, _, exif) = sony(order);
            let ifd = sound_ifd(&mut builder, b"");
            let mut probe = builder.clone();
            makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
            let block = probe.build().ifd_block(ifd);
            let len = block.end - block.start;

            let mut cut = builder.clone();
            makernote_at(&mut cut, exif, UNDEFINED, len - 1, block.start);
            let (mut src, found) = read_file(cut.build().bytes);
            let found = found.expect("a MakerNote");
            assert_eq!(found.ifd.u32(&mut src, FIRST).unwrap(), Some(7));
            assert!(found.ifd.entry(SECOND).is_none(), "{order:?}");
            assert_eq!(found.ifd.invalid_entries(), 1, "{order:?}");

            // The control: the whole block keeps it.
            makernote_at(&mut builder, exif, UNDEFINED, len, block.start);
            let (mut src, found) = read_file(builder.build().bytes);
            let found = found.expect("a MakerNote");
            assert_eq!(found.ifd.len(), 2, "{order:?}");
            assert_eq!(found.ifd.invalid_entries(), 0, "{order:?}");
            assert_eq!(
                found.ifd.u32s(&mut src, SECOND).unwrap(),
                Some(SHORTS.map(u32::from).to_vec())
            );
        }
    }

    #[test]
    fn the_four_bytes_after_the_entries_do_not_matter() {
        // A third entry's four SHORTs are the four bytes after the entries
        // and the first four of the second entry's values, which follow
        // them: so those four bytes are values, as on the newer bodies.
        // Written there: a zero pointer, one to nowhere, and two SHORTs.
        for order in ORDERS {
            let two_shorts = match order {
                Order::Little => 0x0002_0001,
                Order::Big => 0x0001_0002,
            };
            for (next, first) in [
                (0, [0, 0]),
                (0xFFFF_FFFF, [0xFFFF, 0xFFFF]),
                (two_shorts, [1, 2]),
            ] {
                let (mut builder, _, exif) = sony(order);
                let ifd = sound_ifd(&mut builder, b"");
                builder.undefined_ifd(exif, MAKER_NOTE, ifd);
                builder.next_raw(ifd, next);
                let mut probe = builder.clone();
                probe.raw(ifd, THIRD, SHORT, 4, RawValue::Offset(0));
                let after = probe.build().ifd_offset(ifd) + 2 + 3 * 12;
                let after = u32::try_from(after).unwrap();
                builder.raw(ifd, THIRD, SHORT, 4, RawValue::Offset(after));
                let built = builder.build();

                let (mut src, found) = read_file(built.bytes);
                let found = found.expect("a MakerNote");
                let ifd = &found.ifd;
                assert_eq!(ifd.len(), 3, "{order:?}, {next:#X}");
                assert_eq!(ifd.invalid_entries(), 0, "{order:?}, {next:#X}");
                assert_eq!(ifd.u32(&mut src, FIRST).unwrap(), Some(7));
                assert_eq!(
                    ifd.u32s(&mut src, SECOND).unwrap(),
                    Some(SHORTS.map(u32::from).to_vec())
                );
                let [a, b] = first;
                let [c, d, ..] = SHORTS;
                assert_eq!(
                    ifd.u32s(&mut src, THIRD).unwrap(),
                    Some([a, b, c, d].map(u32::from).to_vec()),
                    "{order:?}, {next:#X}"
                );
            }
        }
    }

    #[test]
    fn unsorted_tags_are_each_found() {
        for order in ORDERS {
            let (mut builder, _, exif) = sony(order);
            let ifd = builder.ifd();
            builder
                .unsorted(ifd)
                .short(ifd, FOURTH, &[4])
                .short(ifd, THIRD, &[3])
                .short(ifd, SECOND, &[2])
                .short(ifd, FIRST, &[1]);
            builder.undefined_ifd(exif, MAKER_NOTE, ifd);
            let (mut src, found) = read_file(builder.build().bytes);
            let found = found.expect("a MakerNote");
            let tags: Vec<u16> = found.ifd.tags().collect();
            assert_eq!(tags, [FOURTH, THIRD, SECOND, FIRST], "{order:?}");
            for (tag, value) in [(FIRST, 1), (SECOND, 2), (THIRD, 3), (FOURTH, 4)] {
                assert_eq!(
                    found.ifd.u32(&mut src, tag).unwrap(),
                    Some(value),
                    "{order:?}, {tag:#06X}"
                );
            }
        }
    }

    #[test]
    fn a_makernote_ifd_with_more_entries_than_the_limit_gives_none() {
        // The sound IFD holds two entries; the walk is not limited.
        for order in ORDERS {
            let (built, _) = sound_file(order, b"");
            let limits = Limits::default().with_max_ifd_entries(2);
            assert!(read_with(built.bytes.clone(), &limits).1.is_some());
            let limits = Limits::default().with_max_ifd_entries(1);
            assert!(read_with(built.bytes, &limits).1.is_none(), "{order:?}");
        }
    }

    #[test]
    fn a_makernote_ifd_that_cannot_be_read_is_listed_as_skipped() {
        // The two entries of the sound IFD, over a cap of one, with no
        // header and after Sony's first.
        for order in ORDERS {
            for prefix in [&b""[..], HEADERS[0]] {
                let (built, ifd) = sound_file(order, prefix);
                let (mut src, tree) = opened(built.bytes.clone());
                let limits = Limits::default().with_max_ifd_entries(1);
                let Lookup::Skipped(skipped) = MakerNote::lookup(&mut src, &tree, &limits).unwrap()
                else {
                    panic!("{order:?}, {prefix:?}: the IFD holds two entries");
                };
                let what = format!("{order:?}, {prefix:?}");
                assert_eq!(skipped.parent(), Directory::Exif, "{what}");
                assert_eq!(skipped.tag(), Some(MAKER_NOTE), "{what}");
                assert_eq!(skipped.offset(), Some(built.ifd_offset(ifd)), "{what}");
                assert_eq!(skipped.kind(), ErrorKind::LimitExceeded, "{what}");
            }
        }
    }

    #[test]
    fn the_first_ifd_of_an_srf_chain_is_read_alone() {
        // An SRF's MakerNote: an IFD of one LONG under tag 0x0003, whose
        // next-IFD pointer leads to the next IFD of the chain, inside the
        // block.
        for order in ORDERS {
            let (mut builder, _, exif) = sony(order);
            let srf0 = builder.ifd();
            let srf1 = builder.ifd();
            builder.long(srf0, 0x0003, &[1234]).next(srf0, Some(srf1));
            builder.short(srf1, FIRST, &[1]).short(srf1, SECOND, &[2]);
            let mut probe = builder.clone();
            makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
            let probe = probe.build();
            let block = probe.ifd_block(srf0).start..probe.ifd_block(srf1).end;
            makernote_at(
                &mut builder,
                exif,
                UNDEFINED,
                block.end - block.start,
                block.start,
            );

            let (mut src, found) = read_file(builder.build().bytes);
            let found = found.expect("a MakerNote");
            assert_eq!(found.ifd.block().bounds(), &block, "{order:?}");
            assert_eq!(found.ifd.len(), 1, "{order:?}");
            assert_eq!(found.ifd.u32(&mut src, 0x0003).unwrap(), Some(1234));
            assert!(found.ifd.entry(FIRST).is_none(), "{order:?}");
        }
    }

    /// A Sony file in byte order `order` whose MakerNote, a sound IFD after
    /// the `SONY DSC` header, starts at `start`, an even offset: an IFD
    /// that nothing points at, before the MakerNote, holds bytes that push
    /// it there.
    fn far_file(order: Order, start: u64) -> (Built, IfdId) {
        far_file_with(order, start, |builder| {
            sound_ifd(builder, b"SONY DSC \0\0\0")
        })
    }

    /// As [`far_file`], with the MakerNote IFD that `makernote` adds to the
    /// builder and returns, after its prefix, if it has one.
    fn far_file_with(
        order: Order,
        start: u64,
        makernote: impl FnOnce(&mut TiffBuilder) -> IfdId,
    ) -> (Built, IfdId) {
        let filler_entry = |builder: &mut TiffBuilder, filler: IfdId, len: u64| {
            let len = usize::try_from(len).unwrap();
            builder.undefined(filler, FIRST, &vec![0; len]);
        };
        let (mut builder, _, exif) = sony(order);
        let filler = builder.ifd();
        let ifd = makernote(&mut builder);
        builder.undefined_ifd(exif, MAKER_NOTE, ifd);
        let mut probe = builder.clone();
        filler_entry(&mut probe, filler, 8);
        // The filler's bytes start after its one entry, at an even offset,
        // and the MakerNote's block right after them.
        let bytes_at = probe.build().ifd_offset(filler) + 2 + 12 + 4;
        filler_entry(&mut builder, filler, start - bytes_at);
        let built = builder.build();
        assert_eq!(built.ifd_block(ifd).start, start);
        (built, ifd)
    }

    #[test]
    fn a_failure_of_the_reader_is_an_error() {
        // The block at FAR and past it, so that reading its header fails;
        // and its header just before FAR, its IFD at FAR, so that reading
        // the IFD fails.
        for start in [FAR, 2 * FAR, FAR - 12] {
            let order = Order::Little;
            let (built, ifd) = far_file(order, start);
            // The file is sound, for a reader that does not fail.
            let (mut src, found) = read_file(built.bytes.clone());
            assert_sound(&mut src, &found.expect("a MakerNote"), &built, ifd, order);

            let mut src = Source::new(FailsFar(Cursor::new(built.bytes))).unwrap();
            let file_block = Block::file(src.len());
            let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
            let err = read(&mut src, &tree, &Limits::default()).expect_err("the read fails");
            assert_eq!(err.kind(), ErrorKind::Io, "{start}: {err:?}");
        }
    }

    /// What a test adds to a MakerNote IFD, one of several cases.
    type Tags<'a> = &'a dyn Fn(&mut TiffBuilder, IfdId);

    /// The frame that the ILCE-7M4's FocusLocation records, its width and
    /// height (public sample 6929).
    const FRAME_7M4: [u16; 2] = [7008, 4672];

    /// The center that the ILCE-7M4's FocusLocation records in
    /// [`FRAME_7M4`], its x and y (sample 6929).
    const CENTER_7M4: [u16; 2] = [3832, 2102];

    /// The area that the ILCE-7M4's FocusFrameSize records, its width and
    /// height (sample 6929).
    const AREA_7M4: [u16; 2] = [350, 351];

    /// FocusFrameSize's six bytes for an area of `width` by `height`, then
    /// `third`, as 16-bit numbers in byte order `order`.
    fn frame_size(order: Order, [width, height]: [u16; 2], third: u16) -> Vec<u8> {
        [order.u16(width), order.u16(height), order.u16(third)].concat()
    }

    /// FocusLocation's four SHORTs for a frame `frame` and a center
    /// `center`.
    fn location_of([width, height]: [u16; 2], [x, y]: [u16; 2]) -> [u16; 4] {
        [width, height, x, y]
    }

    /// Adds to `makernote`, in a file of byte order `order`, the ILCE-7M4's
    /// tags as the sample 6929 has them: FocusMode 3 (AF-C), FocusLocation,
    /// FocusFrameSize with 257 as its third number, FileFormat and
    /// SonyModelID.
    fn tags_7m4(builder: &mut TiffBuilder, makernote: IfdId, order: Order) {
        tags_7m4_with(builder, makernote, order, Some(3), AREA_7M4);
    }

    /// As [`tags_7m4`], with FocusMode `mode`, or none, and an area of
    /// `area` in FocusFrameSize. An IFD keeps every entry it is given, so a
    /// test that wants another value of a tag writes it here, never a
    /// second entry of the same tag.
    fn tags_7m4_with(
        builder: &mut TiffBuilder,
        makernote: IfdId,
        order: Order,
        mode: Option<u8>,
        area: [u16; 2],
    ) {
        if let Some(mode) = mode {
            builder.byte(makernote, FOCUS_MODE, &[mode]);
        }
        builder
            .short(
                makernote,
                FOCUS_LOCATION,
                &location_of(FRAME_7M4, CENTER_7M4),
            )
            .undefined(makernote, FOCUS_FRAME_SIZE, &frame_size(order, area, 257))
            // FileFormat and SonyModelID, which are not read.
            .byte(makernote, 0xB000, &[4, 0, 1, 0])
            .short(makernote, 0xB001, &[388]);
    }

    /// A Sony file in byte order `order` whose MakerNote, after `prefix`,
    /// holds what `tags` adds to its IFD: the file, read into a source, and
    /// its MakerNote, which must be one.
    fn focus_file(
        order: Order,
        prefix: &[u8],
        tags: impl FnOnce(&mut TiffBuilder, IfdId),
    ) -> (Src, MakerNote) {
        let (mut builder, _, exif) = sony(order);
        let makernote = builder.ifd();
        builder.prefix(makernote, prefix);
        tags(&mut builder, makernote);
        builder.undefined_ifd(exif, MAKER_NOTE, makernote);
        let (src, found) = read_file(builder.build().bytes);
        (src, found.expect("a MakerNote"))
    }

    /// Whether `makernote` records manual focus, as the reader's
    /// [`metadata`](Reader::metadata) tells it from the focus mode it
    /// reads.
    fn manual(makernote: &MakerNote) -> bool {
        recorded_focus_mode(makernote) == Some(FocusMode::Manual)
    }

    /// What [`focus`] gives for a Sony file in byte order `order` whose
    /// headerless MakerNote holds what `tags` adds to its IFD.
    fn focus_of(order: Order, tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<Focus> {
        let (mut src, makernote) = focus_file(order, b"", tags);
        focus(&mut src, &makernote, manual(&makernote)).unwrap()
    }

    /// The focus centered at `center` in `frame`, with an area of `area`
    /// when there is one, and nothing said about whether focus was
    /// confirmed.
    fn expected(frame: [u16; 2], center: [u16; 2], area: Option<[u16; 2]>) -> Focus {
        let [width, height] = frame.map(u32::from);
        let [x, y] = center.map(u32::from);
        let focus = Focus::new(
            Size { width, height },
            Point { x, y },
            FocusOrigin::Recorded,
        )
        .expect("a usable center");
        match area.map(|area| area.map(u32::from)) {
            Some([width, height]) => focus
                .with_size(Size { width, height })
                .expect("a usable area"),
            None => focus,
        }
    }

    /// The ILCE-7M4's focus point: [`FRAME_7M4`], [`CENTER_7M4`] and
    /// [`AREA_7M4`].
    fn focus_7m4() -> Focus {
        expected(FRAME_7M4, CENTER_7M4, Some(AREA_7M4))
    }

    #[test]
    fn the_7m4s_tags_give_its_focus_point() {
        // Headerless, as on the ILCE-7M4, and after the A100's header, as
        // no body with FocusLocation writes it.
        for order in ORDERS {
            for prefix in [&b""[..], b"SONY DSC \0\0\0"] {
                let (mut src, makernote) = focus_file(order, prefix, |builder, ifd| {
                    tags_7m4(builder, ifd, order);
                });
                let found = focus(&mut src, &makernote, manual(&makernote)).unwrap();
                let found = found.unwrap_or_else(|| panic!("{order:?}, {prefix:?}"));
                let label = format!("{order:?}, {prefix:?}");
                let size = |width, height| Size { width, height };
                assert_eq!(found.frame(), size(7008, 4672), "{label}");
                assert_eq!(found.center(), Point { x: 3832, y: 2102 }, "{label}");
                assert_eq!(found.size(), Some(size(350, 351)), "{label}");
                assert_eq!(found.in_focus(), None, "{label}");
            }
        }
    }

    /// Where the tests of a TIFF structure inside a larger file place its
    /// header, as a JPEG file holds the structure of its Exif segment.
    const POS: u64 = 1000;

    #[test]
    fn a_makernote_inside_a_file_counts_from_its_structures_header() {
        // The Sony file's structure at POS in a larger file, walked with its
        // header as the base and its bytes as the bounds. Counted from the
        // start of the file, the offsets of the values stored out of line,
        // FocusLocation's among them, would lie before the block.
        for order in ORDERS {
            for prefix in [&b""[..], b"SONY DSC \0\0\0"] {
                let (mut builder, _, exif) = sony(order);
                let ifd = builder.ifd();
                builder.prefix(ifd, prefix);
                tags_7m4(&mut builder, ifd, order);
                builder.undefined_ifd(exif, MAKER_NOTE, ifd);
                let built = builder.build();
                let mut bytes = vec![0; usize::try_from(POS).unwrap()];
                bytes.extend_from_slice(&built.bytes);

                let mut src = Source::new(Cursor::new(bytes)).unwrap();
                let block = Block::new(POS, POS..src.len());
                let tree = walk(&mut src, &block, &Limits::default()).unwrap();
                let makernote = read(&mut src, &tree, &Limits::default())
                    .unwrap()
                    .unwrap_or_else(|| panic!("a MakerNote ({order:?}, {prefix:?})"));
                let label = format!("{order:?}, {prefix:?}");
                let found = &makernote.ifd;
                assert_eq!(found.offset(), POS + built.ifd_offset(ifd), "{label}");
                assert_eq!(found.block().base(), POS, "{label}");
                let range = built.ifd_block(ifd);
                assert_eq!(
                    found.block().bounds(),
                    &(POS + range.start..POS + range.end),
                    "{label}"
                );
                assert_eq!(found.invalid_entries(), 0, "{label}");
                let focus = focus(&mut src, &makernote, manual(&makernote)).unwrap();
                assert_eq!(focus, Some(focus_7m4()), "{label}");
            }
        }
    }

    #[test]
    fn focus_mode_0_gives_none() {
        // As the ILCE-9M3 writes a manual-focus shot: the frame's exact
        // center and an area of zeros (public sample 7361).
        for order in ORDERS {
            let manual = focus_of(order, |builder, ifd| {
                builder
                    .byte(ifd, FOCUS_MODE, &[0])
                    .short(
                        ifd,
                        FOCUS_LOCATION,
                        &location_of([6000, 4000], [3000, 2000]),
                    )
                    .undefined(ifd, FOCUS_FRAME_SIZE, &[0; 6]);
            });
            assert_eq!(manual, None, "{order:?}");
            // With the ILCE-7M4's location and area too.
            let manual = focus_of(order, |builder, ifd| {
                tags_7m4_with(builder, ifd, order, Some(0), AREA_7M4);
            });
            assert_eq!(manual, None, "{order:?}");
        }
    }

    #[test]
    fn every_other_focus_mode_or_none_keeps_the_point() {
        // AF-S, AF-C, AF-A, DMF and AF-D, and values no mode has.
        for order in ORDERS {
            for mode in [2, 3, 4, 6, 7, 1, 5, 255] {
                let found = focus_of(order, |builder, ifd| {
                    tags_7m4_with(builder, ifd, order, Some(mode), AREA_7M4);
                });
                assert_eq!(found, Some(focus_7m4()), "{order:?}, {mode}");
            }
            let found = focus_of(order, |builder, ifd| {
                tags_7m4_with(builder, ifd, order, None, AREA_7M4);
            });
            assert_eq!(found, Some(focus_7m4()), "{order:?}, no FocusMode");
        }
    }

    #[test]
    fn a_focus_mode_of_another_shape_is_not_read() {
        // A 0 that is not one BYTE says nothing of manual focus: a SHORT,
        // two BYTEs, and one UNDEFINED byte.
        for order in ORDERS {
            for (what, mode) in [
                (
                    "a SHORT",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.short(ifd, FOCUS_MODE, &[0]);
                    }) as Tags,
                ),
                ("two BYTEs", &|builder, ifd| {
                    builder.byte(ifd, FOCUS_MODE, &[0, 0]);
                }),
                ("UNDEFINED", &|builder, ifd| {
                    builder.undefined(ifd, FOCUS_MODE, &[0]);
                }),
            ] {
                let found = focus_of(order, |builder, ifd| {
                    tags_7m4_with(builder, ifd, order, None, AREA_7M4);
                    mode(builder, ifd);
                });
                assert_eq!(found, Some(focus_7m4()), "{order:?}, {what}");
            }
        }
    }

    #[test]
    fn a_focus_location_of_another_shape_gives_none() {
        // Three values, five, and four LONGs, with no FocusLocation2.
        for order in ORDERS {
            let [width, height, x, y] = location_of(FRAME_7M4, CENTER_7M4);
            for (what, location) in [
                (
                    "three SHORTs",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.short(ifd, FOCUS_LOCATION, &[width, height, x]);
                    }) as Tags,
                ),
                ("five SHORTs", &|builder, ifd| {
                    builder.short(ifd, FOCUS_LOCATION, &[width, height, x, y, 0]);
                }),
                ("four LONGs", &|builder, ifd| {
                    let longs = [width, height, x, y].map(u32::from);
                    builder.long(ifd, FOCUS_LOCATION, &longs);
                }),
            ] {
                let found = focus_of(order, |builder, ifd| {
                    builder.byte(ifd, FOCUS_MODE, &[3]);
                    location(builder, ifd);
                });
                assert_eq!(found, None, "{order:?}, {what}");
            }
        }
    }

    #[test]
    fn without_focus_location_focus_location2_gives_the_point() {
        for order in ORDERS {
            let found = focus_of(order, |builder, ifd| {
                builder
                    .byte(ifd, FOCUS_MODE, &[3])
                    .short(ifd, FOCUS_LOCATION2, &location_of(FRAME_7M4, CENTER_7M4))
                    .undefined(ifd, FOCUS_FRAME_SIZE, &frame_size(order, AREA_7M4, 257));
            });
            assert_eq!(found, Some(focus_7m4()), "{order:?}");
        }
    }

    #[test]
    fn focus_location_wins_over_focus_location2() {
        for order in ORDERS {
            let found = focus_of(order, |builder, ifd| {
                tags_7m4(builder, ifd, order);
                builder.short(ifd, FOCUS_LOCATION2, &location_of(FRAME_7M4, [3504, 2336]));
            });
            assert_eq!(found, Some(focus_7m4()), "{order:?}");
        }
    }

    #[test]
    fn a_focus_location_that_cannot_be_used_does_not_give_way_to_focus_location2() {
        // FocusLocation of the right shape but with a zero frame is the
        // location, refused as a whole: a sound FocusLocation2 beside it
        // does not stand in.
        for order in ORDERS {
            let found = focus_of(order, |builder, ifd| {
                builder
                    .short(ifd, FOCUS_LOCATION, &location_of([0, 4672], [0, 0]))
                    .short(ifd, FOCUS_LOCATION2, &location_of(FRAME_7M4, CENTER_7M4));
            });
            assert_eq!(found, None, "{order:?}");
        }
    }

    #[test]
    fn a_focus_location_of_another_shape_gives_way_to_focus_location2() {
        // FocusLocation read as missing: three SHORTs, and four LONGs.
        for order in ORDERS {
            let [width, height, x, y] = location_of(FRAME_7M4, [3504, 2336]);
            for (what, location) in [
                (
                    "three SHORTs",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.short(ifd, FOCUS_LOCATION, &[width, height, x]);
                    }) as Tags,
                ),
                ("four LONGs", &|builder, ifd| {
                    let longs = [width, height, x, y].map(u32::from);
                    builder.long(ifd, FOCUS_LOCATION, &longs);
                }),
            ] {
                let found = focus_of(order, |builder, ifd| {
                    builder
                        .byte(ifd, FOCUS_MODE, &[3])
                        .short(ifd, FOCUS_LOCATION2, &location_of(FRAME_7M4, CENTER_7M4))
                        .undefined(ifd, FOCUS_FRAME_SIZE, &frame_size(order, AREA_7M4, 257));
                    location(builder, ifd);
                });
                assert_eq!(found, Some(focus_7m4()), "{order:?}, {what}");
            }
        }
    }

    /// What [`focus`] gives for a Sony file in byte order `order` whose
    /// MakerNote holds FocusMode 3 and a FocusLocation of `frame` and
    /// `center`, and no FocusFrameSize, so that no area is checked.
    fn location_focus(order: Order, frame: [u16; 2], center: [u16; 2]) -> Option<Focus> {
        focus_of(order, |builder, ifd| {
            builder.byte(ifd, FOCUS_MODE, &[3]).short(
                ifd,
                FOCUS_LOCATION,
                &location_of(frame, center),
            );
        })
    }

    #[test]
    fn a_frame_with_a_zero_side_gives_none() {
        for order in ORDERS {
            for frame in [[0, 4672], [7008, 0], [0, 0]] {
                let found = location_focus(order, frame, [0, 0]);
                assert_eq!(found, None, "{order:?}, {frame:?}");
            }
        }
    }

    #[test]
    fn a_center_on_the_far_edge_is_kept_and_one_past_it_gives_none() {
        for order in ORDERS {
            for center in [[7008, 2102], [3832, 4672], [7008, 4672], [0, 0]] {
                assert_eq!(
                    location_focus(order, FRAME_7M4, center),
                    Some(expected(FRAME_7M4, center, None)),
                    "{order:?}, {center:?}"
                );
            }
            for center in [[7009, 2102], [3832, 4673]] {
                let found = location_focus(order, FRAME_7M4, center);
                assert_eq!(found, None, "{order:?}, {center:?}");
            }
        }
    }

    #[test]
    fn a_focus_frame_size_that_gives_no_area_keeps_the_point_without_one() {
        // Missing; all zeros, as on the ILCE-9M3's manual-focus files; a
        // zero side, either one; four or eight bytes; and three SHORTs or
        // six BYTEs, holding the area as numbers or as bytes.
        for order in ORDERS {
            let [width, height] = AREA_7M4;
            let sound = frame_size(order, AREA_7M4, 257);
            let cases: [(&str, Tags); 8] = [
                ("missing", &|_, _| {}),
                ("all zeros", &|builder, ifd| {
                    builder.undefined(ifd, FOCUS_FRAME_SIZE, &[0; 6]);
                }),
                ("a zero width", &|builder, ifd| {
                    let value = frame_size(order, [0, height], 257);
                    builder.undefined(ifd, FOCUS_FRAME_SIZE, &value);
                }),
                ("a zero height", &|builder, ifd| {
                    let value = frame_size(order, [width, 0], 257);
                    builder.undefined(ifd, FOCUS_FRAME_SIZE, &value);
                }),
                ("four bytes", &|builder, ifd| {
                    builder.undefined(ifd, FOCUS_FRAME_SIZE, &sound[..4]);
                }),
                ("eight bytes", &|builder, ifd| {
                    let value = [&sound[..], &[0, 0]].concat();
                    builder.undefined(ifd, FOCUS_FRAME_SIZE, &value);
                }),
                ("three SHORTs", &|builder, ifd| {
                    builder.short(ifd, FOCUS_FRAME_SIZE, &[width, height, 257]);
                }),
                ("six BYTEs", &|builder, ifd| {
                    builder.byte(ifd, FOCUS_FRAME_SIZE, &sound);
                }),
            ];
            for (what, frame_size) in cases {
                let found = focus_of(order, |builder, ifd| {
                    builder.byte(ifd, FOCUS_MODE, &[3]).short(
                        ifd,
                        FOCUS_LOCATION,
                        &location_of(FRAME_7M4, CENTER_7M4),
                    );
                    frame_size(builder, ifd);
                });
                assert_eq!(
                    found,
                    Some(expected(FRAME_7M4, CENTER_7M4, None)),
                    "{order:?}, {what}"
                );
            }
        }
    }

    #[test]
    fn an_area_that_does_not_fit_around_the_center_gives_none() {
        // At (3832, 2102) in 7008 by 4672, an area fits up to twice the
        // distance to the nearer edge: 2 × (7008 - 3832) = 6352 wide and
        // 2 × 2102 = 4204 high.
        for order in ORDERS {
            let with_area = |area: [u16; 2]| {
                focus_of(order, |builder, ifd| {
                    tags_7m4_with(builder, ifd, order, Some(3), area);
                })
            };
            for area in [[6352, 351], [350, 4204], [6352, 4204]] {
                assert_eq!(
                    with_area(area),
                    Some(expected(FRAME_7M4, CENTER_7M4, Some(area))),
                    "{order:?}, {area:?}"
                );
            }
            for area in [[6353, 351], [350, 4205]] {
                assert_eq!(with_area(area), None, "{order:?}, {area:?}");
            }
        }
    }

    #[test]
    fn focus_frame_sizes_numbers_are_read_in_the_files_byte_order() {
        // The same area gives other bytes in each order: 5E 01 5F 01 01 01
        // little-endian, 01 5E 01 5F 01 01 big-endian.
        let mut stored = Vec::new();
        for order in ORDERS {
            let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
                tags_7m4(builder, ifd, order);
            });
            let bytes = makernote
                .ifd
                .get(&mut src, rules::FOCUS_FRAME_SIZE)
                .unwrap();
            stored.push(bytes.expect("FocusFrameSize").to_vec());
            let found = focus(&mut src, &makernote, manual(&makernote)).unwrap();
            assert_eq!(found, Some(focus_7m4()), "{order:?}");
        }
        assert_eq!(
            stored,
            [
                vec![0x5E, 0x01, 0x5F, 0x01, 0x01, 0x01],
                vec![0x01, 0x5E, 0x01, 0x5F, 0x01, 0x01]
            ]
        );
    }

    #[test]
    fn a_focus_location_whose_value_runs_past_the_block_gives_none() {
        // FocusLocation's eight bytes are the block's last: a block one
        // byte shorter drops the entry.
        for order in ORDERS {
            let (mut builder, _, exif) = sony(order);
            let ifd = builder.ifd();
            builder.byte(ifd, FOCUS_MODE, &[3]).short(
                ifd,
                FOCUS_LOCATION,
                &location_of(FRAME_7M4, CENTER_7M4),
            );
            let mut probe = builder.clone();
            makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
            let block = probe.build().ifd_block(ifd);
            let len = block.end - block.start;

            let mut cut = builder.clone();
            makernote_at(&mut cut, exif, UNDEFINED, len - 1, block.start);
            let (mut src, found) = read_file(cut.build().bytes);
            let found = found.expect("a MakerNote");
            assert!(found.ifd.entry(FOCUS_LOCATION).is_none(), "{order:?}");
            assert_eq!(
                focus(&mut src, &found, manual(&found)).unwrap(),
                None,
                "{order:?}"
            );

            // The control: the whole block gives the point.
            makernote_at(&mut builder, exif, UNDEFINED, len, block.start);
            let (mut src, found) = read_file(builder.build().bytes);
            let found = found.expect("a MakerNote");
            assert_eq!(
                focus(&mut src, &found, manual(&found)).unwrap(),
                Some(expected(FRAME_7M4, CENTER_7M4, None)),
                "{order:?}"
            );
        }
    }

    #[test]
    fn a_failure_of_the_reader_while_reading_the_focus_is_an_error() {
        // A headerless MakerNote of two entries whose table ends just
        // before FAR, so that the MakerNote is read, and FocusLocation's
        // value, stored out of line, starts at FAR, so that reading it
        // fails.
        let order = Order::Little;
        let start = FAR - (2 + 2 * 12 + 4);
        let (built, ifd) = far_file_with(order, start, |builder| {
            let ifd = builder.ifd();
            builder.byte(ifd, FOCUS_MODE, &[3]).short(
                ifd,
                FOCUS_LOCATION,
                &location_of(FRAME_7M4, CENTER_7M4),
            );
            ifd
        });
        assert_eq!(built.ifd_block(ifd), start..FAR + 8);
        // The file is sound, for a reader that does not fail.
        let (mut src, found) = read_file(built.bytes.clone());
        let found = found.expect("a MakerNote");
        assert_eq!(
            focus(&mut src, &found, manual(&found)).unwrap(),
            Some(expected(FRAME_7M4, CENTER_7M4, None))
        );

        let limits = Limits::default();
        let mut src = Source::new(FailsFar(Cursor::new(built.bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &limits).unwrap();
        let makernote = read(&mut src, &tree, &limits)
            .unwrap()
            .expect("a MakerNote");
        let err = focus(&mut src, &makernote, manual(&makernote)).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    }

    // The camera settings the MakerNote records. Each test starts from the
    // settings the standard tags gave, empty unless it says so, so that a
    // value it reads comes from the MakerNote.

    /// The Sony MakerNote tag that ExifTool's documentation also calls
    /// WhiteBalance (0xB054): one SHORT, which says auto on files set to
    /// shade, and is never read.
    const SECOND_WHITE_BALANCE: u16 = 0xB054;

    /// The Sony MakerNote tag that ExifTool's documentation calls
    /// WhiteBalanceFineTune (0x0112): one LONG, which holds the kind of
    /// fluorescent lamp, not the fine-tuning, and is never read.
    const FLUORESCENT_LAMP: u16 = 0x0112;

    /// The settings that the standard tags of a file set to daylight might
    /// give: Exif's daylight white balance, aperture priority,
    /// multi-segment metering, a flash that did not fire, set off, and
    /// sRGB.
    fn exif_settings() -> CameraSettings {
        CameraSettings::default()
            .with_white_balance(WhiteBalance::default().with_mode(WhiteBalanceMode::Daylight))
            .with_exposure_program(ExposureProgram::AperturePriority)
            .with_metering_mode(MeteringMode::MultiSegment)
            .with_flash(Flash::not_fired().with_mode(FlashMode::Off))
            .with_color_space(ColorSpace::Srgb)
    }

    /// What [`camera_settings`] gives, from `settings`, for a Sony file in
    /// byte order `order` whose headerless MakerNote holds what `tags` adds
    /// to its IFD.
    fn settings_from(
        order: Order,
        settings: CameraSettings,
        tags: impl FnOnce(&mut TiffBuilder, IfdId),
    ) -> CameraSettings {
        let (mut src, makernote) = focus_file(order, b"", tags);
        camera_settings(
            &mut src,
            &makernote,
            settings,
            Some(Family::EMount),
            Picture::Raw,
        )
        .unwrap()
    }

    /// As [`settings_from`], from the empty settings.
    fn settings_of(order: Order, tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> CameraSettings {
        settings_from(order, CameraSettings::default(), tags)
    }

    /// The fine-tuning of `amber_blue` and `green_magenta` whole steps,
    /// each over 1, as Sony's are read.
    fn steps(amber_blue: i32, green_magenta: i32) -> WhiteBalanceFineTune {
        let step = |n| SignedRational::new(n, 1).expect("a denominator of 1");
        WhiteBalanceFineTune::new(step(amber_blue), step(green_magenta))
    }

    #[test]
    fn each_white_balance_code_a_file_shows_gives_its_mode() {
        // As the frames shot on the ILCE-7M2 record each setting.
        let codes = [
            (0, WhiteBalanceMode::Auto),
            (1, WhiteBalanceMode::ColorTemperature),
            (16, WhiteBalanceMode::Daylight),
            (32, WhiteBalanceMode::Cloudy),
            (48, WhiteBalanceMode::Shade),
            (64, WhiteBalanceMode::Tungsten),
            (80, WhiteBalanceMode::Flash),
            (96, WhiteBalanceMode::Fluorescent),
            (112, WhiteBalanceMode::Custom),
            (128, WhiteBalanceMode::Underwater),
        ];
        for order in ORDERS {
            for (code, mode) in codes {
                let settings = settings_of(order, |builder, ifd| {
                    builder.long(ifd, WHITE_BALANCE, &[code]);
                });
                assert_eq!(settings.white_balance.mode, Some(mode), "{order:?}, {code}");
            }
        }
    }

    #[test]
    fn the_makernotes_white_balance_mode_takes_the_place_of_exifs() {
        // Exif calls Sony's underwater setting auto; and a MakerNote's auto
        // stands too.
        for order in ORDERS {
            for (exif, code, mode) in [
                (WhiteBalanceMode::Auto, 128, WhiteBalanceMode::Underwater),
                (WhiteBalanceMode::Daylight, 0, WhiteBalanceMode::Auto),
                (WhiteBalanceMode::Daylight, 112, WhiteBalanceMode::Custom),
            ] {
                let exif_settings = CameraSettings::default()
                    .with_white_balance(WhiteBalance::default().with_mode(exif));
                let settings = settings_from(order, exif_settings, |builder, ifd| {
                    builder.long(ifd, WHITE_BALANCE, &[code]);
                });
                assert_eq!(settings.white_balance.mode, Some(mode), "{order:?}, {code}");
            }
        }
    }

    #[test]
    fn a_white_balance_code_no_file_shows_leaves_exifs_mode() {
        // Codes between those named, past them, and the largest.
        for order in ORDERS {
            for code in [2, 15, 17, 113, 144, u32::MAX] {
                let settings = settings_from(order, exif_settings(), |builder, ifd| {
                    builder.long(ifd, WHITE_BALANCE, &[code]);
                });
                assert_eq!(settings, exif_settings(), "{order:?}, {code}");
                let settings = settings_of(order, |builder, ifd| {
                    builder.long(ifd, WHITE_BALANCE, &[code]);
                });
                assert_eq!(settings.white_balance.mode, None, "{order:?}, {code}");
            }
        }
    }

    #[test]
    fn a_white_balance_other_than_fluorescent_drops_exifs_lamp() {
        // Exif's manual white balance for a cool white lamp, beside each
        // of Sony's codes: the lamp stays under 96, fluorescent, and goes
        // under a code that names another mode. Under a code no mode
        // stands for, Exif's fluorescent mode and lamp stay.
        let exif = CameraSettings::default().with_white_balance(
            WhiteBalance::default()
                .with_mode(WhiteBalanceMode::Fluorescent)
                .with_fluorescent_lamp(FluorescentLamp::CoolWhite),
        );
        for order in ORDERS {
            for (code, lamp) in [
                (96, Some(FluorescentLamp::CoolWhite)),
                (16, None),
                (112, None),
                (2, Some(FluorescentLamp::CoolWhite)),
            ] {
                let read = settings_from(order, exif.clone(), |builder, ifd| {
                    builder.long(ifd, WHITE_BALANCE, &[code]);
                });
                assert_eq!(
                    read.white_balance.fluorescent_lamp, lamp,
                    "{order:?}, {code}"
                );
            }
        }
    }

    #[test]
    fn a_white_balance_of_another_shape_leaves_exifs_mode() {
        // Shade as a SHORT, as an SLONG, and as two LONGs; and no tag.
        for order in ORDERS {
            for (what, white_balance) in [
                (
                    "a SHORT",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.short(ifd, WHITE_BALANCE, &[48]);
                    }) as Tags,
                ),
                ("an SLONG", &|builder, ifd| {
                    builder.slong(ifd, WHITE_BALANCE, &[48]);
                }),
                ("two LONGs", &|builder, ifd| {
                    builder.long(ifd, WHITE_BALANCE, &[48, 48]);
                }),
                // A MakerNote IFD of no entries is none, so a tag that
                // means nothing here.
                ("missing", &|builder, ifd| {
                    builder.short(ifd, FIRST, &[48]);
                }),
            ] {
                let settings = settings_from(order, exif_settings(), white_balance);
                assert_eq!(settings, exif_settings(), "{order:?}, {what}");
            }
        }
    }

    #[test]
    fn the_color_temperature_is_read_under_any_white_balance_setting() {
        // 3200 under a chosen color temperature, as on the ILCE-7M2's
        // later frames; 5500 and 6300 under custom, as on its custom
        // frames; and a value above 0 under auto, shade, a code no file
        // shows, or with no white balance tag at all, which no file
        // checked holds but the rule reads all the same.
        for order in ORDERS {
            for (code, temperature) in [
                (Some(1), 3200),
                (Some(112), 5500),
                (Some(112), 6300),
                (Some(0), 4000),
                (Some(48), 7500),
                (Some(2), 3200),
                (None, 3200),
            ] {
                let settings = settings_of(order, |builder, ifd| {
                    if let Some(code) = code {
                        builder.long(ifd, WHITE_BALANCE, &[code]);
                    }
                    builder.long(ifd, COLOR_TEMPERATURE, &[temperature]);
                });
                let found = settings.white_balance.color_temperature;
                assert_eq!(
                    found,
                    Some(temperature),
                    "{order:?}, {code:?}, {temperature}"
                );
            }
        }
    }

    #[test]
    fn a_color_temperature_of_zero_or_of_another_shape_gives_none() {
        // Under a chosen color temperature: 0, which records none, as
        // every other setting holds on every file checked; a SHORT; an
        // SLONG; and two LONGs.
        for order in ORDERS {
            for (what, tag) in [
                (
                    "zero",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.long(ifd, COLOR_TEMPERATURE, &[0]);
                    }) as Tags,
                ),
                ("a SHORT", &|builder, ifd| {
                    builder.short(ifd, COLOR_TEMPERATURE, &[3200]);
                }),
                ("an SLONG", &|builder, ifd| {
                    builder.slong(ifd, COLOR_TEMPERATURE, &[3200]);
                }),
                ("two LONGs", &|builder, ifd| {
                    builder.long(ifd, COLOR_TEMPERATURE, &[3200, 3200]);
                }),
            ] {
                let settings = settings_of(order, |builder, ifd| {
                    builder.long(ifd, WHITE_BALANCE, &[1]);
                    tag(builder, ifd);
                });
                assert_eq!(
                    settings.white_balance.color_temperature, None,
                    "{order:?}, {what}"
                );
                let mode = settings.white_balance.mode;
                assert_eq!(
                    mode,
                    Some(WhiteBalanceMode::ColorTemperature),
                    "{order:?}, {what}"
                );
            }
        }
    }

    #[test]
    fn a_color_temperature_past_99_999_kelvin_gives_none() {
        // 99,999 K, the bound, is given; past it, numbers no camera is set
        // to, up to the largest LONG, give none.
        for order in ORDERS {
            for (temperature, found) in [(99_999, Some(99_999)), (100_000, None), (u32::MAX, None)]
            {
                let settings = settings_of(order, |builder, ifd| {
                    builder.long(ifd, WHITE_BALANCE, &[1]).long(
                        ifd,
                        COLOR_TEMPERATURE,
                        &[temperature],
                    );
                });
                assert_eq!(
                    settings.white_balance.color_temperature, found,
                    "{order:?}, {temperature}"
                );
            }
        }
    }

    #[test]
    fn the_fine_tunings_first_value_is_turned_around_and_its_second_kept() {
        // As the ILCE-7M2's frames record a shift of three steps towards
        // amber, blue, green and magenta, and one along both axes.
        for order in ORDERS {
            for (stored, expected) in [
                ([3, 0], steps(-3, 0)),
                ([-3, 0], steps(3, 0)),
                ([0, -3], steps(0, -3)),
                ([0, 3], steps(0, 3)),
                ([-7, 5], steps(7, 5)),
            ] {
                let settings = settings_of(order, |builder, ifd| {
                    builder.slong(ifd, FINE_TUNE, &stored);
                });
                let fine_tune = settings.white_balance.fine_tune;
                assert_eq!(fine_tune, Some(expected), "{order:?}, {stored:?}");
            }
        }
    }

    #[test]
    fn a_recorded_zero_fine_tuning_is_a_fine_tuning() {
        // As every public sample that writes the tag records it.
        for order in ORDERS {
            let settings = settings_of(order, |builder, ifd| {
                builder.slong(ifd, FINE_TUNE, &[0, 0]);
            });
            assert_eq!(settings.white_balance.fine_tune, Some(steps(0, 0)));
        }
    }

    #[test]
    fn a_first_fine_tuning_value_that_cannot_be_turned_around_gives_none() {
        // i32::MIN has no negation; the second value, kept as stored, may
        // be anything.
        for order in ORDERS {
            let settings = settings_of(order, |builder, ifd| {
                builder.slong(ifd, FINE_TUNE, &[i32::MIN, 0]);
            });
            assert_eq!(settings.white_balance.fine_tune, None, "{order:?}");
            let settings = settings_of(order, |builder, ifd| {
                builder.slong(ifd, FINE_TUNE, &[i32::MAX, i32::MIN]);
            });
            let expected = steps(-i32::MAX, i32::MIN);
            assert_eq!(settings.white_balance.fine_tune, Some(expected));
        }
    }

    #[test]
    fn a_fine_tuning_of_another_shape_gives_none() {
        // One SLONG, three, two LONGs, two SRATIONALs and two SSHORTs; and
        // no tag, as on the bodies that write none.
        for order in ORDERS {
            let two_sshorts = [order.u16(3), order.u16(0)].concat();
            let two_sshorts: [u8; 4] = two_sshorts.try_into().unwrap();
            for (what, fine_tune) in [
                (
                    "one SLONG",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.slong(ifd, FINE_TUNE, &[3]);
                    }) as Tags,
                ),
                ("three SLONGs", &|builder, ifd| {
                    builder.slong(ifd, FINE_TUNE, &[3, 0, 0]);
                }),
                ("two LONGs", &|builder, ifd| {
                    builder.long(ifd, FINE_TUNE, &[3, 0]);
                }),
                ("two SRATIONALs", &|builder, ifd| {
                    builder.srational(ifd, FINE_TUNE, &[(3, 1), (0, 1)]);
                }),
                ("two SSHORTs", &|builder, ifd| {
                    let field = RawValue::Inline(two_sshorts);
                    builder.raw(ifd, FINE_TUNE, SSHORT, 2, field);
                }),
                ("missing", &|builder, ifd| {
                    builder.short(ifd, FIRST, &[3]);
                }),
            ] {
                let settings = settings_of(order, fine_tune);
                assert_eq!(settings.white_balance.fine_tune, None, "{order:?}, {what}");
            }
        }
    }

    #[test]
    fn the_electronic_front_curtain_setting_is_off_at_0_and_on_at_1() {
        for order in ORDERS {
            for (code, setting) in [
                (0, Some(false)),
                (1, Some(true)),
                (2, None),
                (u32::MAX, None),
            ] {
                let settings = settings_of(order, |builder, ifd| {
                    builder.long(ifd, ELECTRONIC_FRONT_CURTAIN, &[code]);
                });
                let found = settings.electronic_front_curtain_setting;
                assert_eq!(found, setting, "{order:?}, {code}");
            }
        }
    }

    #[test]
    fn an_electronic_front_curtain_setting_of_another_shape_gives_none() {
        // On as a SHORT, a BYTE, an SLONG and two LONGs.
        for order in ORDERS {
            for (what, setting) in [
                (
                    "a SHORT",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.short(ifd, ELECTRONIC_FRONT_CURTAIN, &[1]);
                    }) as Tags,
                ),
                ("a BYTE", &|builder, ifd| {
                    builder.byte(ifd, ELECTRONIC_FRONT_CURTAIN, &[1]);
                }),
                ("an SLONG", &|builder, ifd| {
                    builder.slong(ifd, ELECTRONIC_FRONT_CURTAIN, &[1]);
                }),
                ("two LONGs", &|builder, ifd| {
                    builder.long(ifd, ELECTRONIC_FRONT_CURTAIN, &[1, 1]);
                }),
            ] {
                let settings = settings_of(order, setting);
                let found = settings.electronic_front_curtain_setting;
                assert_eq!(found, None, "{order:?}, {what}");
            }
        }
    }

    #[test]
    fn each_focus_mode_code_named_gives_its_mode() {
        // The whole list: 0 manual focus, 2 AF-S, 3 AF-C, 4 AF-A, 6 DMF
        // and 7 AF-D, continuous AF with Sony's depth map assisting, which
        // no file holds; codes nothing names give none.
        for order in ORDERS {
            for (code, mode) in [
                (0, Some(FocusMode::Manual)),
                (2, Some(FocusMode::Single)),
                (3, Some(FocusMode::Continuous)),
                (4, Some(FocusMode::Automatic)),
                (6, Some(FocusMode::DirectManual)),
                (7, Some(FocusMode::Continuous)),
                (1, None),
                (5, None),
                (8, None),
                (255, None),
            ] {
                let settings = settings_of(order, |builder, ifd| {
                    builder.byte(ifd, FOCUS_MODE, &[code]);
                });
                assert_eq!(settings.focus_mode, mode, "{order:?}, {code}");
            }
        }
    }

    #[test]
    fn each_body_family_names_its_own_area_mode_codes() {
        // Each family's whole list, as the ARW notes' table of section
        // 9.10 gives it: on an E-mount body wide 0, center 1, flexible
        // spot 3, the A-mount adapter's flexible spot 4 and center 9, zone
        // 11, expanded flexible spot 12, a custom AF area 13; on an ILCA
        // body wide 0, flexible spot 4, zone 8, center 9, expanded
        // flexible spot 12; on an SLT body wide 0, local 4, zone 8, spot
        // 9. Codes a family's list does not hold give none, such as 1 and
        // 11 on an A-mount body and 12 on an SLT body.
        use FocusAreaMode::{Auto, Dynamic, Single, Zone};
        let cases = [
            (Family::EMount, 0, Some(Auto)),
            (Family::EMount, 1, Some(Single)),
            (Family::EMount, 3, Some(Single)),
            (Family::EMount, 4, Some(Single)),
            (Family::EMount, 9, Some(Single)),
            (Family::EMount, 11, Some(Zone)),
            (Family::EMount, 12, Some(Dynamic)),
            (Family::EMount, 13, Some(Zone)),
            (Family::EMount, 2, None),
            (Family::EMount, 8, None),
            (Family::EMount, 14, None),
            (Family::Ilca, 0, Some(Auto)),
            (Family::Ilca, 4, Some(Single)),
            (Family::Ilca, 8, Some(Zone)),
            (Family::Ilca, 9, Some(Single)),
            (Family::Ilca, 12, Some(Dynamic)),
            (Family::Ilca, 1, None),
            (Family::Ilca, 11, None),
            (Family::Ilca, 13, None),
            (Family::Slt, 0, Some(Auto)),
            (Family::Slt, 4, Some(Single)),
            (Family::Slt, 8, Some(Zone)),
            (Family::Slt, 9, Some(Single)),
            (Family::Slt, 1, None),
            (Family::Slt, 11, None),
            (Family::Slt, 12, None),
            (Family::Slt, 255, None),
        ];
        for order in ORDERS {
            for (family, code, mode) in cases {
                let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
                    builder.byte(ifd, AF_AREA_MODE, &[code]);
                });
                let settings = camera_settings(
                    &mut src,
                    &makernote,
                    CameraSettings::default(),
                    Some(family),
                    Picture::Raw,
                )
                .unwrap();
                let label = format!("{order:?}, {family:?}, {code}");
                assert_eq!(settings.focus_area_mode, mode, "{label}");
            }
        }
    }

    #[test]
    fn the_model_tells_the_family_and_without_a_model_no_area_mode_is_given() {
        for (model, expected) in [
            ("SLT-A99V", Family::Slt),
            ("ILCA-77M2", Family::Ilca),
            ("ILCE-7M2", Family::EMount),
            ("NEX-5", Family::EMount),
            ("ILME-FX3", Family::EMount),
            ("ZV-E10", Family::EMount),
            ("DSC-RX100M6", Family::EMount),
            ("UMC-R10C", Family::EMount),
            ("slt-a99v", Family::EMount),
            // A start without its dash is no SLT or ILCA body's.
            ("SLTA99V", Family::EMount),
            ("ILCA77M2", Family::EMount),
            ("", Family::EMount),
        ] {
            assert_eq!(family(model), expected, "{model:?}");
        }
        // Wide, 0, which every family names, gives none without a family,
        // as in a file with no Model.
        for order in ORDERS {
            let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
                builder.byte(ifd, AF_AREA_MODE, &[0]);
            });
            let settings = camera_settings(
                &mut src,
                &makernote,
                CameraSettings::default(),
                None,
                Picture::Raw,
            )
            .unwrap();
            assert_eq!(settings.focus_area_mode, None, "{order:?}");
        }
    }

    #[test]
    fn an_area_mode_of_another_shape_gives_none() {
        // Zone as a SHORT, an UNDEFINED byte and two BYTEs.
        for order in ORDERS {
            for (what, setting) in [
                (
                    "a SHORT",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.short(ifd, AF_AREA_MODE, &[11]);
                    }) as Tags,
                ),
                ("an UNDEFINED byte", &|builder, ifd| {
                    builder.undefined(ifd, AF_AREA_MODE, &[11]);
                }),
                ("two BYTEs", &|builder, ifd| {
                    builder.byte(ifd, AF_AREA_MODE, &[11, 11]);
                }),
            ] {
                let settings = settings_of(order, setting);
                assert_eq!(settings.focus_area_mode, None, "{order:?}, {what}");
            }
        }
    }

    #[test]
    fn the_area_mode_is_given_under_manual_focus_from_the_model() {
        // Zone on an ILCE-7M2 in manual focus, read through `metadata`:
        // the mode, from the family the Model names, and no point.
        for order in ORDERS {
            let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
                builder
                    .byte(ifd, FOCUS_MODE, &[0])
                    .byte(ifd, AF_AREA_MODE, &[11])
                    .short(ifd, FOCUS_LOCATION, &[6000, 4000, 3000, 2000]);
            });
            let standard = Standard {
                metadata: Metadata::default().with_camera(
                    Camera::default()
                        .with_recorded_make("SONY")
                        .with_recorded_model("ILCE-7M2"),
                ),
                ..Standard::default()
            };
            let found = makernote
                .metadata(&mut src, standard, Picture::Raw, Cipher::Sony)
                .unwrap();
            assert_eq!(
                found.camera_settings.focus_area_mode,
                Some(FocusAreaMode::Zone),
                "{order:?}"
            );
            assert_eq!(found.focus_points, None, "{order:?}");
        }
    }

    #[test]
    fn a_focus_mode_of_another_shape_gives_none() {
        // AF-C as a SHORT, an UNDEFINED byte and two BYTEs.
        for order in ORDERS {
            for (what, setting) in [
                (
                    "a SHORT",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.short(ifd, FOCUS_MODE, &[3]);
                    }) as Tags,
                ),
                ("an UNDEFINED byte", &|builder, ifd| {
                    builder.undefined(ifd, FOCUS_MODE, &[3]);
                }),
                ("two BYTEs", &|builder, ifd| {
                    builder.byte(ifd, FOCUS_MODE, &[3, 3]);
                }),
            ] {
                let settings = settings_of(order, setting);
                assert_eq!(settings.focus_mode, None, "{order:?}, {what}");
            }
        }
    }

    #[test]
    fn manual_focus_gives_the_focus_mode_and_no_point() {
        // The ILCE-7M4's focus tags with FocusMode 0, as a manual-focus
        // shot records them: the focus mode, read once, and no point.
        for order in ORDERS {
            let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
                builder.byte(ifd, FOCUS_MODE, &[0]).short(
                    ifd,
                    FOCUS_LOCATION,
                    &[7008, 4672, 3504, 2336],
                );
            });
            let standard = Standard {
                metadata: Metadata::default()
                    .with_camera(Camera::default().with_recorded_make("SONY")),
                ..Standard::default()
            };
            let found = makernote
                .metadata(&mut src, standard, Picture::Raw, Cipher::Sony)
                .unwrap();
            assert_eq!(
                found.camera_settings.focus_mode,
                Some(FocusMode::Manual),
                "{order:?}"
            );
            assert_eq!(found.focus_points, None, "{order:?}");
        }
    }

    #[test]
    fn flash_action_gives_an_external_flash_source() {
        // The flash of the ILCE-3500's file, which fired: Exif's 15.
        let fired = Flash::fired()
            .with_mode(FlashMode::Fill)
            .with_return_light(true);
        let exif = CameraSettings::default().with_flash(fired);
        for order in ORDERS {
            for (code, expected) in [
                // 0, did not fire, and 1, fired, which files hold.
                (0, fired),
                (1, fired),
                // 2 an external flash, 3 a wirelessly controlled one.
                (2, fired.with_source(FlashSource::External)),
                (3, fired.with_source(FlashSource::External)),
                (4, fired),
                (u32::MAX, fired),
            ] {
                let settings = settings_from(order, exif.clone(), |builder, ifd| {
                    builder.long(ifd, FLASH_ACTION, &[code]);
                });
                assert_eq!(settings.flash, Some(expected), "{order:?}, {code}");
            }
            // One SHORT, and two LONGs, leave the Exif tags' flash.
            let short = settings_from(order, exif.clone(), |builder, ifd| {
                builder.short(ifd, FLASH_ACTION, &[2]);
            });
            let two = settings_from(order, exif.clone(), |builder, ifd| {
                builder.long(ifd, FLASH_ACTION, &[2, 2]);
            });
            assert_eq!(short.flash, Some(fired), "{order:?}, SHORT");
            assert_eq!(two.flash, Some(fired), "{order:?}, two");
            // Without Exif's Flash, the MakerNote gives no flash.
            let without = settings_of(order, |builder, ifd| {
                builder.long(ifd, FLASH_ACTION, &[2]);
            });
            assert_eq!(without.flash, None, "{order:?}, no Exif Flash");
        }
    }

    #[test]
    fn the_flash_compensation_is_its_srational_as_stored() {
        let fired = Flash::fired().with_mode(FlashMode::Fill);
        let exif = CameraSettings::default().with_flash(fired);
        let signed = |n, d| SignedRational::new(n, d).expect("a denominator");
        for order in ORDERS {
            // As the files hold it: zero over 10 and over 1, -1, -2 and
            // -0.7 EV; and a positive one.
            for (numerator, denominator) in
                [(0, 10), (0, 1), (-10, 10), (-20, 10), (-7, 10), (3, 10)]
            {
                let settings = settings_from(order, exif.clone(), |builder, ifd| {
                    builder.srational(ifd, FLASH_EXPOSURE_COMP, &[(numerator, denominator)]);
                });
                assert_eq!(
                    settings.flash,
                    Some(fired.with_compensation(signed(numerator, denominator))),
                    "{order:?}, {numerator}/{denominator}"
                );
            }
            // A zero denominator, two values, and a RATIONAL leave the
            // Exif tags' flash.
            let zero = settings_from(order, exif.clone(), |builder, ifd| {
                builder.srational(ifd, FLASH_EXPOSURE_COMP, &[(-7, 0)]);
            });
            let two = settings_from(order, exif.clone(), |builder, ifd| {
                builder.srational(ifd, FLASH_EXPOSURE_COMP, &[(-7, 10), (0, 10)]);
            });
            let unsigned = settings_from(order, exif.clone(), |builder, ifd| {
                builder.rational(ifd, FLASH_EXPOSURE_COMP, &[(7, 10)]);
            });
            assert_eq!(zero.flash, Some(fired), "{order:?}, zero denominator");
            assert_eq!(two.flash, Some(fired), "{order:?}, two");
            assert_eq!(unsigned.flash, Some(fired), "{order:?}, RATIONAL");
            // Without Exif's Flash, none.
            let without = settings_of(order, |builder, ifd| {
                builder.srational(ifd, FLASH_EXPOSURE_COMP, &[(-7, 10)]);
            });
            assert_eq!(without.flash, None, "{order:?}, no Exif Flash");
        }
    }

    #[test]
    fn image_stabilization_gives_on_or_off_with_no_mode() {
        for order in ORDERS {
            for (code, expected) in [
                (1, Some(Stabilization::on())),
                (0, Some(Stabilization::off())),
                (2, None),
                (u32::MAX, None),
            ] {
                let settings = settings_of(order, |builder, ifd| {
                    builder.long(ifd, IMAGE_STABILIZATION, &[code]);
                });
                assert_eq!(settings.stabilization, expected, "{order:?}, {code}");
            }
            // One SHORT, and two LONGs.
            let short = settings_of(order, |builder, ifd| {
                builder.short(ifd, IMAGE_STABILIZATION, &[1]);
            });
            let two = settings_of(order, |builder, ifd| {
                builder.long(ifd, IMAGE_STABILIZATION, &[1, 1]);
            });
            assert_eq!(short.stabilization, None, "{order:?}, SHORT");
            assert_eq!(two.stabilization, None, "{order:?}, two");
        }
    }

    #[test]
    fn the_exposure_fine_tuning_is_its_srational_as_stored() {
        // `0/6`, on every file that holds it; a value of each sign; a
        // denominator of its own.
        for order in ORDERS {
            for (numerator, denominator) in [(0, 6), (-3, 6), (2, 6), (-1, 3)] {
                let settings = settings_of(order, |builder, ifd| {
                    builder.srational(ifd, EXPOSURE_FINE_TUNE, &[(numerator, denominator)]);
                });
                assert_eq!(
                    settings.exposure_fine_tune,
                    Some(SignedRational {
                        numerator,
                        denominator
                    }),
                    "{order:?}, {numerator}/{denominator}"
                );
            }
        }
    }

    #[test]
    fn an_exposure_fine_tuning_of_zero_denominator_or_another_shape_is_none() {
        for order in ORDERS {
            for (what, setting) in [
                (
                    "a zero denominator",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.srational(ifd, EXPOSURE_FINE_TUNE, &[(-3, 0)]);
                    }) as Tags,
                ),
                ("two SRATIONALs", &|builder, ifd| {
                    builder.srational(ifd, EXPOSURE_FINE_TUNE, &[(0, 6), (0, 6)]);
                }),
                ("a RATIONAL", &|builder, ifd| {
                    builder.rational(ifd, EXPOSURE_FINE_TUNE, &[(0, 6)]);
                }),
            ] {
                let settings = settings_of(order, setting);
                assert_eq!(settings.exposure_fine_tune, None, "{order:?}, {what}");
            }
        }
    }

    /// The release mode and the bracketing a Sony file in byte order
    /// `order` gives from `settings`, the standard tags' settings, when its
    /// MakerNote holds what `tags` adds.
    fn drive_from(
        order: Order,
        settings: CameraSettings,
        tags: impl FnOnce(&mut TiffBuilder, IfdId),
    ) -> (Option<ReleaseMode>, Option<Bracketing>) {
        let settings = settings_from(order, settings, tags);
        (settings.release_mode, settings.bracketing)
    }

    #[test]
    fn each_release_mode_code_gives_its_release_and_bracketing() {
        let cases = [
            (0, Some(ReleaseMode::Single), Some(Bracketing::Off)),
            (2, Some(ReleaseMode::Continuous), Some(Bracketing::Off)),
            (6, None, Some(Bracketing::WhiteBalance)),
            (8, None, Some(Bracketing::DynamicRange)),
            // 5, which files contradict; 65535, "n/a"; codes the list
            // lacks.
            (5, None, None),
            (65535, None, None),
            (1, None, None),
            (3, None, None),
            (7, None, None),
        ];
        for order in ORDERS {
            for (code, release, bracketing) in cases {
                let drive = drive_from(order, CameraSettings::default(), |builder, ifd| {
                    builder.short(ifd, RELEASE_MODE, &[code]);
                });
                assert_eq!(drive, (release, bracketing), "{order:?}, {code}");
            }
        }
    }

    #[test]
    fn a_release_mode_that_names_no_bracketing_leaves_the_exif_tags() {
        // Exif's auto bracket, as the RX100M3 records it beside 5: it stays
        // under 5 and any code that gives no bracketing, and gives way to
        // a code that names one.
        let exif = CameraSettings::default().with_bracketing(Bracketing::Exposure);
        for order in ORDERS {
            for (code, expected) in [
                (5, Bracketing::Exposure),
                (65535, Bracketing::Exposure),
                (0, Bracketing::Off),
                (6, Bracketing::WhiteBalance),
            ] {
                let (_, bracketing) = drive_from(order, exif.clone(), |builder, ifd| {
                    builder.short(ifd, RELEASE_MODE, &[code]);
                });
                assert_eq!(bracketing, Some(expected), "{order:?}, {code}");
            }
        }
    }

    #[test]
    fn a_release_mode_of_another_shape_gives_neither() {
        for order in ORDERS {
            for (what, setting) in [
                (
                    "a LONG",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.long(ifd, RELEASE_MODE, &[2]);
                    }) as Tags,
                ),
                ("a BYTE", &|builder, ifd| {
                    builder.byte(ifd, RELEASE_MODE, &[2]);
                }),
                ("two SHORTs", &|builder, ifd| {
                    builder.short(ifd, RELEASE_MODE, &[2, 2]);
                }),
            ] {
                let settings = settings_of(order, setting);
                assert_eq!(
                    (settings.release_mode, settings.bracketing),
                    (None, None),
                    "{order:?}, {what}"
                );
            }
        }
    }

    /// Adds to `ifd` every settings tag the reader reads that the ILCE-7M2
    /// records, as one of its frames might record them: shot under a
    /// chosen color temperature of 3200 K, shifted three steps towards
    /// amber, with the electronic front curtain on, in AF-C with the
    /// flexible spot, the stabilization on, one frame for each press, the
    /// flash not fired and its compensation at zero, as a raw file written
    /// with a JPEG beside it, whose JPEG quality the body records in no
    /// plain tag, under a Creative Style with its contrast, saturation and
    /// sharpness at 0, with the shading and chromatic aberration
    /// compensations on auto and the distortion compensation off, as most
    /// of its files hold them, and with no scene, in one of the program,
    /// priority and manual modes.
    ///
    /// The ILCE-7M2 records no ExposureStandardAdjustment and no Quality2,
    /// so neither is added: the tests of the exposure fine-tuning and the
    /// JPEG quality add them. CreativeStyle's text, which the body records,
    /// is not added either: its value would lie after the fine-tuning's,
    /// which a test needs to be the block's last. The tests of the picture
    /// style add it.
    fn settings_tags(builder: &mut TiffBuilder, ifd: IfdId) {
        builder
            .long(ifd, QUALITY, &[6])
            .srational(ifd, FLASH_EXPOSURE_COMP, &[(0, 10)])
            .long(ifd, WHITE_BALANCE, &[1])
            .slong(ifd, FINE_TUNE, &[3, 0])
            .long(ifd, FLASH_ACTION, &[0])
            .long(ifd, ELECTRONIC_FRONT_CURTAIN, &[1])
            .byte(ifd, FOCUS_MODE, &[3])
            .byte(ifd, AF_AREA_MODE, &[1])
            .long(ifd, COLOR_TEMPERATURE, &[3200])
            .long(ifd, IMAGE_STABILIZATION, &[1])
            .short(ifd, JPEG_QUALITY, &[65535])
            .short(ifd, RELEASE_MODE, &[0])
            .slong(ifd, CONTRAST, &[0])
            .slong(ifd, SATURATION, &[0])
            .slong(ifd, SHARPNESS, &[0])
            .long(ifd, DYNAMIC_RANGE_OPTIMIZER, &[3])
            .long(ifd, AUTO_HDR, &[0])
            .short(ifd, HIGH_ISO_NOISE_REDUCTION, &[0])
            .long(ifd, LONG_EXPOSURE_NOISE_REDUCTION, &[1])
            .long(ifd, MULTI_FRAME_NOISE_REDUCTION, &[0])
            .long(ifd, SHADING_COMPENSATION, &[2])
            .long(ifd, CHROMATIC_ABERRATION_COMPENSATION, &[2])
            .long(ifd, DISTORTION_COMPENSATION, &[0])
            .long(ifd, SCENE_MODE, &[0]);
    }

    /// What [`settings_tags`] gives, from `settings`, for an E-mount body
    /// such as the ILCE-7M2: AF-C, the flexible spot as a single point,
    /// the stabilization on, a single frame and no bracketing, and, where
    /// `settings` holds a flash, a compensation of zero, a Creative Style
    /// at 0, with no name, the D-Range Optimizer on auto and Auto HDR off.
    /// The high ISO noise reduction's 0, which a raw file holds where its
    /// JPEG holds the step, gives none. The long exposure noise reduction
    /// is on, as the ILCE-7M2's 1 records it, and the multi-frame one
    /// off. The shading and chromatic aberration compensations are auto,
    /// and the distortion compensation off. FlashAction's 0 names no
    /// source, Quality's 6 and JPEGQuality's 65535 no JPEG quality, and
    /// SceneMode's 0 no scene.
    fn with_settings_tags(settings: CameraSettings) -> CameraSettings {
        let white_balance = WhiteBalance::default()
            .with_mode(WhiteBalanceMode::ColorTemperature)
            .with_color_temperature(3200)
            .with_fine_tune(steps(-3, 0));
        let mut settings = settings
            .with_white_balance(white_balance)
            .with_electronic_front_curtain_setting(true)
            .with_focus_mode(FocusMode::Continuous)
            .with_focus_area_mode(FocusAreaMode::Single)
            .with_stabilization(Stabilization::on())
            .with_release_mode(ReleaseMode::Single)
            .with_bracketing(Bracketing::Off)
            .with_picture_style(PictureStyle::CreativeStyle(CreativeStyle {
                name: None,
                contrast: Some(0),
                saturation: Some(0),
                sharpness: Some(0),
            }))
            .with_dynamic_range_optimization(DRangeOptimizer::Auto.into())
            .with_high_dynamic_range(AutoHdr::off().into())
            .with_long_exposure_noise_reduction(true)
            .with_multi_frame_noise_reduction(false)
            .with_vignetting_correction(LensCompensation::Auto.into())
            .with_chromatic_aberration_compensation(LensCompensation::Auto)
            .with_distortion_correction(LensCompensation::Off.into());
        if let Some(flash) = settings.flash {
            let zero = SignedRational::new(0, 10).expect("a denominator of 10");
            settings = settings.with_flash(flash.with_compensation(zero));
        }
        settings
    }

    #[test]
    fn the_settings_the_makernote_does_not_record_are_the_standard_tags() {
        // The exposure program, the metering mode, the flash and the
        // color space stay as Exif gave them; and with no 0x9050 the
        // shutter, and the image area and the raw image size, stay
        // `None`, whatever Quality2 says:
        // its first value gives an APS-C raw the code of a medium one, and
        // only its second, the JPEG's step, is read.
        for order in ORDERS {
            let settings = settings_from(order, exif_settings(), |builder, ifd| {
                settings_tags(builder, ifd);
                builder.short(ifd, QUALITY2, &[3, 2]);
            });
            assert_eq!(
                settings,
                with_settings_tags(exif_settings()).with_jpeg_quality(JpegQuality::Fine),
                "{order:?}"
            );
            assert_eq!(settings.shutter, None);
            assert_eq!(settings.image_area, None);
            assert_eq!(settings.raw_image_size, None);
        }
    }

    #[test]
    fn tags_0xb054_and_0x0112_are_never_read() {
        // 0xB054 saying custom (4) and 0x0112 holding a fluorescent lamp
        // (1) change nothing, whether WhiteBalance gives a mode or not.
        for order in ORDERS {
            let unread = |builder: &mut TiffBuilder, ifd| {
                builder
                    .short(ifd, SECOND_WHITE_BALANCE, &[4])
                    .long(ifd, FLUORESCENT_LAMP, &[1]);
            };
            let settings = settings_from(order, exif_settings(), unread);
            assert_eq!(settings, exif_settings(), "{order:?}");
            let settings = settings_from(order, exif_settings(), |builder, ifd| {
                settings_tags(builder, ifd);
                unread(builder, ifd);
            });
            assert_eq!(settings, with_settings_tags(exif_settings()), "{order:?}");
        }
    }

    #[test]
    fn a_fine_tuning_whose_value_runs_past_the_block_gives_none() {
        // The fine-tuning's eight bytes are the block's last: a block one
        // byte shorter drops the entry, and the values the entries hold
        // are still read.
        for order in ORDERS {
            let (mut builder, _, exif) = sony(order);
            let ifd = builder.ifd();
            settings_tags(&mut builder, ifd);
            let mut probe = builder.clone();
            makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
            let block = probe.build().ifd_block(ifd);
            let len = block.end - block.start;

            let mut cut = builder.clone();
            makernote_at(&mut cut, exif, UNDEFINED, len - 1, block.start);
            let (mut src, found) = read_file(cut.build().bytes);
            let found = found.expect("a MakerNote");
            assert!(found.ifd.entry(FINE_TUNE).is_none(), "{order:?}");
            let settings = camera_settings(
                &mut src,
                &found,
                exif_settings(),
                Some(Family::EMount),
                Picture::Raw,
            )
            .unwrap();
            let mut expected = with_settings_tags(exif_settings());
            expected.white_balance.fine_tune = None;
            assert_eq!(settings, expected, "{order:?}");

            // The control: the whole block gives it.
            makernote_at(&mut builder, exif, UNDEFINED, len, block.start);
            let (mut src, found) = read_file(builder.build().bytes);
            let found = found.expect("a MakerNote");
            let settings = camera_settings(
                &mut src,
                &found,
                exif_settings(),
                Some(Family::EMount),
                Picture::Raw,
            )
            .unwrap();
            assert_eq!(settings, with_settings_tags(exif_settings()), "{order:?}");
        }
    }

    #[test]
    fn metadata_gives_the_makernotes_settings_and_focus_point() {
        // The ILCE-7M4's focus tags beside the settings tags, read into
        // metadata whose other values stay as the standard tags gave them.
        // The settings tags hold the FocusMode, so the focus tags hold
        // none; the Model gives the family that names the AF-area mode.
        for order in ORDERS {
            let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
                tags_7m4_with(builder, ifd, order, None, AREA_7M4);
                settings_tags(builder, ifd);
            });
            let standard = Metadata::default()
                .with_camera(
                    Camera::default()
                        .with_recorded_make("SONY")
                        .with_recorded_model("ILCE-7M4"),
                )
                .with_camera_settings(exif_settings());
            let read = |src: &mut Src, picture| {
                let standard = Standard {
                    metadata: standard.clone(),
                    ..Standard::default()
                };
                makernote
                    .metadata(src, standard, picture, Cipher::Sony)
                    .unwrap()
            };
            let found = read(&mut src, Picture::Raw);
            // The same for a JPEG's picture, but for the high ISO noise
            // reduction's 0, which a JPEG gives as off and a raw file as
            // none.
            let jpeg_settings = found
                .camera_settings()
                .clone()
                .with_high_iso_noise_reduction(HighIsoNoiseReduction::Off);
            assert_eq!(
                read(&mut src, Picture::Rendered),
                found.clone().with_camera_settings(jpeg_settings),
                "{order:?}"
            );
            let expected = standard
                .with_camera_settings(with_settings_tags(exif_settings()))
                .with_focus(focus_7m4());
            assert_eq!(found, expected, "{order:?}");
            // The point as a list of one, its primary, recorded.
            let points = found.focus_points().expect("a list");
            assert_eq!(points.points().len(), 1, "{order:?}");
            assert_eq!(
                points.primary(),
                points.points().first().copied(),
                "{order:?}"
            );
            assert_eq!(points.primary().unwrap().number(), None, "{order:?}");
            assert_eq!(points.origin(), FocusOrigin::Recorded, "{order:?}");
            assert_eq!(found.focus(), Some(focus_7m4()), "{order:?}");
        }
    }

    /// The exposure time 1/256 s as 0x9050 stores it, 6144 little-endian:
    /// 2^(16 − 6144/256) seconds. Exif's nominal 1/250 s, [`EXIF_TIME`],
    /// agrees with it.
    const STORED_TIME: [u8; 2] = [0x00, 0x18];

    /// The exposure time Exif records for the records below: 10/2500 s.
    const EXIF_TIME: Rational = Rational {
        numerator: 10,
        denominator: 2500,
    };

    /// 12,345 in the low 24 bits, little-endian, under a high byte of 7,
    /// which is not part of the count.
    const COUNT: [u8; 4] = [0x39, 0x30, 0x00, 0x07];

    /// A plain 0x9050 record of 300 bytes, all 0x11, so that a count
    /// read at a wrong place is 0x111111, but [`STORED_TIME`] at
    /// `time_at` and `count`'s four bytes at `count_at`.
    fn plain_9050(time_at: usize, count_at: usize, count: [u8; 4]) -> Vec<u8> {
        let mut plain = vec![0x11; 300];
        plain[time_at..time_at + 2].copy_from_slice(&STORED_TIME);
        plain[count_at..count_at + 4].copy_from_slice(&count);
        plain
    }

    /// [`plain_9050`]'s record, enciphered as a camera writes it.
    fn record_9050(time_at: usize, count_at: usize, count: [u8; 4]) -> Vec<u8> {
        cipher::encipher(&plain_9050(time_at, count_at, count))
    }

    /// The camera's state that [`MakerNote::metadata`] gives for a Sony
    /// file in byte order `order` of the body `model` whose Exif records
    /// the exposure time `exposure_time` and whose MakerNote holds
    /// `record` as its 0x9050, read under `cipher`.
    fn state_of(
        order: Order,
        model: Option<&str>,
        exposure_time: Option<Rational>,
        record: &[u8],
        cipher: Cipher,
    ) -> CameraState {
        let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
            builder.undefined(ifd, 0x9050, record);
        });
        let camera = match model {
            Some(model) => Camera::default().with_recorded_model(model),
            None => Camera::default(),
        };
        let exposure = match exposure_time {
            Some(time) => Exposure::default().with_exposure_time(time),
            None => Exposure::default(),
        };
        let standard = Standard {
            metadata: Metadata::default()
                .with_camera(camera)
                .with_exposure(exposure),
            ..Standard::default()
        };
        makernote
            .metadata(&mut src, standard, Picture::Raw, cipher)
            .unwrap()
            .camera_state()
            .clone()
    }

    /// [`state_of`] a little-endian file whose Exif records [`EXIF_TIME`],
    /// read under Sony's cipher.
    fn sony_state_of(model: &str, record: &[u8]) -> CameraState {
        state_of(
            Order::Little,
            Some(model),
            Some(EXIF_TIME),
            record,
            Cipher::Sony,
        )
    }

    #[test]
    fn the_shutter_count_is_read_at_the_place_of_the_bodys_layout() {
        // Layout a: the exposure time at byte 58, the count at 50; b or c,
        // as documented and on a body the documentation gives a: 70 and
        // 58; d: 26 and 10, the mechanical shutter's count. Each record
        // holds 0x11 at the other places.
        let exposures = CameraState::default().with_shutter_count(12_345);
        let mechanical = CameraState::default().with_mechanical_shutter_count(12_345);
        for order in ORDERS {
            for (model, time_at, count_at, expected) in [
                ("ILCE-7M2", 58, 50, &exposures),
                ("SLT-A99V", 58, 50, &exposures),
                ("ILCE-9", 70, 58, &exposures),
                ("ILCE-7M4", 70, 58, &exposures),
                ("ILCE-6700", 26, 10, &mechanical),
            ] {
                let record = record_9050(time_at, count_at, COUNT);
                assert_eq!(
                    &state_of(order, Some(model), Some(EXIF_TIME), &record, Cipher::Sony),
                    expected,
                    "{order:?}, {model}"
                );
            }
        }
    }

    #[test]
    fn a_body_with_no_checked_layout_gives_no_count() {
        // The exposure time and the count at every layout's places, on
        // bodies whose files pass no layout, a body not measured, and a
        // file with no Model.
        let mut plain = vec![0x11; 300];
        for at in [26, 58, 70] {
            plain[at..at + 2].copy_from_slice(&STORED_TIME);
        }
        for at in [10, 50] {
            plain[at..at + 4].copy_from_slice(&COUNT);
        }
        let record = cipher::encipher(&plain);
        for model in [
            Some("ILCE-9M3"),
            Some("ILCE-7M5"),
            Some("DSC-RX100M7"),
            Some("ILCE-7M9"),
            None,
        ] {
            assert_eq!(
                state_of(Order::Little, model, Some(EXIF_TIME), &record, Cipher::Sony),
                CameraState::default(),
                "{model:?}"
            );
        }
    }

    #[test]
    fn a_record_whose_exposure_time_disagrees_with_exifs_gives_no_count() {
        let record = record_9050(70, 58, COUNT);
        // Within a third of a stop of 1/256 s, and just past it.
        for (exif, read) in [
            ((10, 2500), true),
            ((1, 320), true),
            ((1, 205), true),
            ((1, 330), false),
            ((1, 200), false),
            ((1, 125), false),
            ((1, 0), false),
            ((0, 1), false),
        ] {
            let exif = Rational::new(exif.0, exif.1).unwrap_or(Rational {
                numerator: exif.0,
                denominator: exif.1,
            });
            let expected = if read {
                CameraState::default().with_shutter_count(12_345)
            } else {
                CameraState::default()
            };
            assert_eq!(
                state_of(
                    Order::Little,
                    Some("ILCE-7M4"),
                    Some(exif),
                    &record,
                    Cipher::Sony
                ),
                expected,
                "{exif:?}"
            );
        }
        // No exposure time in Exif: nothing to check the record with.
        assert_eq!(
            state_of(Order::Little, Some("ILCE-7M4"), None, &record, Cipher::Sony),
            CameraState::default()
        );
    }

    #[test]
    fn a_record_enciphered_twice_gives_no_count() {
        // As ExifTool 9.04 to 9.10 rewrote a file: deciphered once, the
        // record is still enciphered, and its exposure time disagrees.
        let twice = cipher::encipher(&record_9050(70, 58, COUNT));
        assert_eq!(sony_state_of("ILCE-7M4", &twice), CameraState::default());
    }

    #[test]
    fn a_count_of_ff_bytes_gives_none() {
        // As in a record mostly filled with FF, which the cipher leaves
        // as it is; a high byte of FF alone does not matter.
        let none = record_9050(70, 58, [0xFF; 4]);
        assert_eq!(sony_state_of("ILCE-7M4", &none), CameraState::default());
        let some = record_9050(70, 58, [0xFE, 0xFF, 0xFF, 0xFF]);
        assert_eq!(
            sony_state_of("ILCE-7M4", &some),
            CameraState::default().with_shutter_count(0xFF_FFFE)
        );
    }

    #[test]
    fn a_record_too_short_for_its_fields_gives_none() {
        // Layout b or c's exposure time ends at byte 72.
        let whole = record_9050(70, 58, COUNT);
        assert_eq!(
            sony_state_of("ILCE-7M4", &whole[..72]),
            CameraState::default().with_shutter_count(12_345)
        );
        assert_eq!(
            sony_state_of("ILCE-7M4", &whole[..71]),
            CameraState::default()
        );
    }

    #[test]
    fn a_record_read_under_no_cipher_gives_no_count() {
        let record = record_9050(70, 58, COUNT);
        assert_eq!(
            state_of(
                Order::Little,
                Some("ILCE-7M4"),
                Some(EXIF_TIME),
                &record,
                Cipher::None
            ),
            CameraState::default()
        );
    }

    /// [`plain_9050`]'s record for a body of layout a, b or c, with
    /// `words` as the shutter's three words, at byte 32 in layout a and
    /// 38 in b and c, enciphered as a camera writes it.
    fn shutter_9050(layout_a: bool, words: [u8; 6]) -> Vec<u8> {
        let (time_at, count_at, words_at) = if layout_a { (58, 50, 32) } else { (70, 58, 38) };
        let mut plain = plain_9050(time_at, count_at, COUNT);
        plain[words_at..words_at + 6].copy_from_slice(&words);
        cipher::encipher(&plain)
    }

    /// The shutter that [`MakerNote::metadata`] gives for a little-endian
    /// file of the body `model` whose Exif records [`EXIF_TIME`], and whose
    /// MakerNote holds `record` as its 0x9050 and, if any, `setting` as its
    /// ElectronicFrontCurtainShutter.
    fn shutter_of(model: &str, record: &[u8], setting: Option<u32>) -> Option<Shutter> {
        settings_9050_of(model, record, setting).shutter()
    }

    /// The camera settings that [`MakerNote::metadata`] gives for the file
    /// [`shutter_of`] describes.
    fn settings_9050_of(model: &str, record: &[u8], setting: Option<u32>) -> CameraSettings {
        let (mut src, makernote) = focus_file(Order::Little, b"", |builder, ifd| {
            builder.undefined(ifd, 0x9050, record);
            if let Some(code) = setting {
                builder.long(ifd, ELECTRONIC_FRONT_CURTAIN, &[code]);
            }
        });
        let standard = Standard {
            metadata: Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_exposure(Exposure::default().with_exposure_time(EXIF_TIME)),
            ..Standard::default()
        };
        makernote
            .metadata(&mut src, standard, Picture::Raw, Cipher::Sony)
            .unwrap()
            .camera_settings()
            .clone()
    }

    /// Three zero words: a silent, electronic release.
    const ZERO_WORDS: [u8; 6] = [0; 6];

    /// Three words of a release that was not electronic, as an ILCE-7M2
    /// records them.
    const SET_WORDS: [u8; 6] = [0x5A, 0x0B, 0xDA, 0x14, 0xDF, 0x19];

    #[test]
    fn three_zero_words_are_the_electronic_shutter_whatever_the_setting() {
        // Layout a, b as documented, and b or c on a body documented as a.
        for (model, layout_a) in [("ILCE-7M2", true), ("ILCE-9", false), ("ILCE-7M4", false)] {
            let record = shutter_9050(layout_a, ZERO_WORDS);
            for setting in [Some(1), Some(0), None] {
                assert_eq!(
                    shutter_of(model, &record, setting),
                    Some(Shutter::Electronic),
                    "{model}, {setting:?}"
                );
            }
        }
    }

    #[test]
    fn other_words_are_the_front_curtain_or_the_mechanical_shutter_by_the_setting() {
        for (model, layout_a) in [("ILCE-7M2", true), ("ILCE-9", false), ("ILCE-7M4", false)] {
            let record = shutter_9050(layout_a, SET_WORDS);
            for (setting, expected) in [
                (Some(1), Some(Shutter::ElectronicFrontCurtain)),
                (Some(0), Some(Shutter::Mechanical)),
                // No setting recorded, or one of a code no file holds.
                (None, None),
                (Some(2), None),
            ] {
                assert_eq!(
                    shutter_of(model, &record, setting),
                    expected,
                    "{model}, {setting:?}"
                );
            }
        }
    }

    #[test]
    fn the_words_are_read_at_the_place_of_the_bodys_layout() {
        // Zero words at the other layout's place, set ones at the body's.
        let mut plain = plain_9050(58, 50, COUNT);
        plain[32..38].copy_from_slice(&SET_WORDS);
        plain[38..44].copy_from_slice(&ZERO_WORDS);
        let record = cipher::encipher(&plain);
        assert_eq!(
            shutter_of("ILCE-7M2", &record, Some(0)),
            Some(Shutter::Mechanical)
        );
        let mut plain = plain_9050(70, 58, COUNT);
        plain[32..38].copy_from_slice(&ZERO_WORDS);
        plain[38..44].copy_from_slice(&SET_WORDS);
        let record = cipher::encipher(&plain);
        assert_eq!(
            shutter_of("ILCE-9", &record, Some(0)),
            Some(Shutter::Mechanical)
        );
    }

    #[test]
    fn layout_d_and_a_record_that_does_not_check_give_no_shutter() {
        // Layout d holds no words: zeros where a, b and c hold them change
        // nothing.
        let mut plain = plain_9050(26, 10, COUNT);
        plain[32..44].fill(0);
        let record = cipher::encipher(&plain);
        assert_eq!(shutter_of("ILCE-6700", &record, Some(1)), None);
        // A record whose exposure time disagrees with Exif's, a body with
        // no checked layout, and words all FF.
        let mut plain = plain_9050(70, 58, COUNT);
        plain[38..44].fill(0);
        plain[70..72].copy_from_slice(&[0x00, 0x10]);
        assert_eq!(
            shutter_of("ILCE-9", &cipher::encipher(&plain), Some(1)),
            None
        );
        let record = shutter_9050(false, ZERO_WORDS);
        assert_eq!(shutter_of("ILCE-9M3", &record, Some(1)), None);
        let record = shutter_9050(false, [0xFF; 6]);
        assert_eq!(shutter_of("ILCE-9", &record, Some(1)), None);
    }

    /// [`plain_9050`]'s record for a body of layout `a` or of b or c,
    /// with `byte` at 276, enciphered as a camera writes it.
    fn aps_c_9050(layout_a: bool, byte: u8) -> Vec<u8> {
        let (time_at, count_at) = if layout_a { (58, 50) } else { (70, 58) };
        let mut plain = plain_9050(time_at, count_at, COUNT);
        plain[276] = byte;
        cipher::encipher(&plain)
    }

    /// The APS-C capture setting the file [`settings_9050_of`] describes
    /// gives.
    fn aps_c_of(model: &str, record: &[u8]) -> Option<ApsCCapture> {
        settings_9050_of(model, record, None).aps_c_capture_setting()
    }

    #[test]
    fn byte_276_is_the_aps_c_capture_setting_of_the_full_frame_bodies_of_layout_a() {
        for model in ["ILCE-7", "ILCE-7M2", "ILCE-7R", "ILCE-7S", "SLT-A99V"] {
            for (byte, expected) in [
                (0, Some(ApsCCapture::Off)),
                (1, Some(ApsCCapture::On)),
                (2, None),
                (0x11, None),
            ] {
                assert_eq!(
                    aps_c_of(model, &aps_c_9050(true, byte)),
                    expected,
                    "{model}, {byte}"
                );
            }
        }
    }

    #[test]
    fn other_bodies_give_no_aps_c_capture_setting() {
        // An APS-C body of layout a, a body of layout b as documented, one
        // of layout c, one documented as a that passes b or c, one of
        // layout d, and a body with no checked layout.
        for (model, layout_a) in [
            ("ILCE-6000", true),
            ("SLT-A77V", true),
            ("ILCE-7M3", false),
            ("ILCE-1", false),
            ("ILCE-7M4", false),
            ("ILCE-9M3", false),
        ] {
            assert_eq!(aps_c_of(model, &aps_c_9050(layout_a, 1)), None, "{model}");
        }
        let mut plain = plain_9050(26, 10, COUNT);
        plain[276] = 1;
        assert_eq!(aps_c_of("ILCE-6700", &cipher::encipher(&plain)), None);
    }

    #[test]
    fn a_record_too_short_or_that_does_not_check_gives_no_aps_c_capture_setting() {
        // A record that ends before byte 276 still gives its count.
        let record = aps_c_9050(true, 1);
        let settings = settings_9050_of("ILCE-7M2", &record[..276], None);
        assert_eq!(settings.aps_c_capture_setting(), None);
        assert_eq!(aps_c_of("ILCE-7M2", &record[..277]), Some(ApsCCapture::On));
        assert_eq!(
            sony_state_of("ILCE-7M2", &record[..276]),
            CameraState::default().with_shutter_count(12_345)
        );
        // An exposure time that disagrees with Exif's.
        let mut plain = plain_9050(58, 50, COUNT);
        plain[276] = 1;
        plain[58..60].copy_from_slice(&[0x00, 0x10]);
        assert_eq!(aps_c_of("ILCE-7M2", &cipher::encipher(&plain)), None);
    }

    /// A 0x9401 record of 4,096 bytes, all 0x11 but `setting` at `at`
    /// and `bounds` two and four bytes on, enciphered, whose first byte
    /// as stored is `version`.
    fn record_9401(version: u8, at: usize, setting: u8, bounds: [u8; 2]) -> Vec<u8> {
        let mut plain = vec![0x11; 4096];
        plain[at] = setting;
        plain[at + 2] = bounds[0];
        plain[at + 4] = bounds[1];
        let mut record = cipher::encipher(&plain);
        record[0] = version;
        record
    }

    /// Whether auto ISO was on, as [`MakerNote::metadata`] gives it for a
    /// little-endian file of the body `model` whose Exif records the ISO
    /// `iso`, if any, and whose MakerNote holds `record` as its 0x9401,
    /// read under `cipher`.
    fn auto_iso_of(model: &str, iso: Option<u32>, record: &[u8], cipher: Cipher) -> Option<bool> {
        auto_iso_with(model, iso, record, cipher, |_, _| {})
    }

    /// Whether auto ISO was on, as [`auto_iso_of`] gives it for a file
    /// whose MakerNote also holds `mode` as its plain ExposureMode, one
    /// SHORT, if any.
    fn auto_iso_in(model: &str, iso: u32, record: &[u8], mode: Option<u16>) -> Option<bool> {
        auto_iso_with(model, Some(iso), record, Cipher::Sony, |builder, ifd| {
            if let Some(code) = mode {
                builder.short(ifd, EXPOSURE_MODE, &[code]);
            }
        })
    }

    /// Whether auto ISO was on, as [`auto_iso_of`] gives it for a file
    /// whose MakerNote also holds what `tags` writes.
    fn auto_iso_with(
        model: &str,
        iso: Option<u32>,
        record: &[u8],
        cipher: Cipher,
        tags: impl FnOnce(&mut TiffBuilder, IfdId),
    ) -> Option<bool> {
        let (mut src, makernote) = focus_file(Order::Little, b"", |builder, ifd| {
            builder.undefined(ifd, 0x9401, record);
            tags(builder, ifd);
        });
        let mut exposure = Exposure::default();
        if let Some(iso) = iso {
            exposure = exposure.with_iso(iso);
        }
        let standard = Standard {
            metadata: Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_exposure(exposure),
            ..Standard::default()
        };
        makernote
            .metadata(&mut src, standard, Picture::Raw, cipher)
            .unwrap()
            .camera_settings()
            .auto_iso()
    }

    /// Each version 0x9401 is read at, the place of its setting byte, and
    /// a body that writes it.
    const ISO_VERSIONS: [(u8, usize, &str); 5] = [
        (0x37, 994, "ILCE-6700"),
        (0x4a, 1767, "ILCE-7M3"),
        (0x65, 1590, "ILCE-7S"),
        (0x86, 1437, "ILCE-6400"),
        (0xcf, 1612, "ILCE-7M2"),
    ];

    #[test]
    fn the_iso_setting_at_its_versions_place_says_whether_auto_iso_was_on() {
        for (version, at, model) in ISO_VERSIONS {
            // ISO 400 set, with bounds left behind from auto ISO.
            let set = record_9401(version, at, 17, [11, 29]);
            assert_eq!(
                auto_iso_of(model, Some(400), &set, Cipher::Sony),
                Some(false),
                "{model}"
            );
            // Auto ISO between ISO 100 and 6400, which chose ISO 800.
            let auto = record_9401(version, at, 0, [11, 29]);
            assert_eq!(
                auto_iso_of(model, Some(800), &auto, Cipher::Sony),
                Some(true),
                "{model}"
            );
        }
    }

    #[test]
    fn a_version_is_read_only_on_the_bodies_that_write_it() {
        // An ILCE-7M2's record, read on a body that writes another
        // version, on one no measured file shows, and on a Model of no
        // Sony body.
        let record = record_9401(0xcf, 1612, 17, [0, 0]);
        for model in ["ILCE-7M3", "ILCE-9M3", "?"] {
            assert_eq!(
                auto_iso_of(model, Some(400), &record, Cipher::Sony),
                None,
                "{model}"
            );
        }
        // Each version's place, on a body of another version.
        let record = record_9401(0x65, 1590, 17, [0, 0]);
        assert_eq!(
            auto_iso_of("ILCE-7M2", Some(400), &record, Cipher::Sony),
            None
        );
    }

    #[test]
    fn a_0x4a_record_enciphered_twice_gives_no_auto_iso() {
        // An ILCE-7M3's record as the camera stores it, holding at 0x65's
        // place bytes that would pass 0x65's check once deciphered: auto
        // ISO between ISO 100 and 6400.
        let mut stored = cipher::encipher(&[0x11; 4096]);
        stored[0] = 0x4a;
        stored[1590] = 0;
        stored[1592] = 11;
        stored[1594] = 29;
        // Enciphered again, 0x4a reads as 0x65, a version of other bodies.
        let twice = cipher::encipher(&stored);
        assert_eq!(twice[0], 0x65);
        for model in ["ILCE-7M3", "ILCE-7RM3", "ILCE-7RM3A"] {
            assert_eq!(
                auto_iso_of(model, Some(400), &twice, Cipher::Sony),
                None,
                "{model}"
            );
        }
        // On a body that writes 0x65, the same bytes pass.
        assert_eq!(
            auto_iso_of("ILCE-7S", Some(400), &twice, Cipher::Sony),
            Some(true)
        );
    }

    #[test]
    fn a_0x9401_that_does_not_check_gives_no_auto_iso() {
        let (version, at, model) = ISO_VERSIONS[4];
        let set = record_9401(version, at, 17, [0, 0]);
        let auto = record_9401(version, at, 0, [11, 29]);
        for (label, iso, record) in [
            // A set ISO that disagrees with Exif's, and auto ISO whose
            // bounds Exif's ISO lies outside.
            ("set, disagrees", Some(200), set.clone()),
            ("auto, outside", Some(12_800), auto.clone()),
            // A 0 with no bounds, as the camera's auto modes record it, in
            // a file with no ExposureMode.
            ("no bounds", Some(400), record_9401(version, at, 0, [0, 0])),
            // Exif records no ISO, or 0.
            ("no Exif ISO", None, set.clone()),
            ("Exif ISO 0", Some(0), set.clone()),
            // A version not listed, as the ILCE-7M4's 0xa7, and a record
            // enciphered twice, whose first byte becomes 0x72.
            ("version a7", Some(400), record_9401(0xa7, at, 17, [0, 0])),
            ("enciphered twice", Some(400), cipher::encipher(&set)),
            // A record that ends before the upper bound.
            ("short", Some(400), set[..at + 4].to_vec()),
        ] {
            assert_eq!(
                auto_iso_of(model, iso, &record, Cipher::Sony),
                None,
                "{label}"
            );
        }
        // Under any cipher but Sony's, even where the stored bytes,
        // read as they are, would pass: ISO 400 set.
        let mut stored = record_9401(version, at, 17, [0, 0]);
        stored[at] = 17;
        assert_eq!(auto_iso_of(model, Some(400), &stored, Cipher::None), None);
        // A record that holds the upper bound is enough.
        assert_eq!(
            auto_iso_of(model, Some(800), &auto[..at + 5], Cipher::Sony),
            Some(true)
        );
    }

    /// ExposureMode's codes for Program AE, Aperture-priority AE, Shutter
    /// speed priority AE and Manual.
    const PASM: [u16; 4] = [0, 7, 8, 15];

    #[test]
    fn a_zero_with_no_bounds_is_on_in_the_auto_and_scene_modes() {
        for (version, at, model) in ISO_VERSIONS {
            let record = record_9401(version, at, 0, [0, 0]);
            // Auto, as Intelligent Auto records it, Landscape and Twilight
            // Portrait, the three the measured files hold.
            for code in [6, 5, 11] {
                assert_eq!(
                    auto_iso_in(model, 400, &record, Some(code)),
                    Some(true),
                    "{model} {code}"
                );
            }
            // The program, priority and manual modes, and no ExposureMode.
            for mode in PASM.map(Some).into_iter().chain([None]) {
                assert_eq!(
                    auto_iso_in(model, 400, &record, mode),
                    None,
                    "{model} {mode:?}"
                );
            }
        }
    }

    #[test]
    fn an_exposure_mode_that_breaks_its_rule_gives_no_auto_iso() {
        let (version, at, model) = ISO_VERSIONS[4];
        let record = record_9401(version, at, 0, [0, 0]);
        let modes: [fn(&mut TiffBuilder, IfdId); 3] = [
            // Auto as one LONG, as two SHORTs, and as one BYTE.
            |builder, ifd| {
                builder.long(ifd, EXPOSURE_MODE, &[6]);
            },
            |builder, ifd| {
                builder.short(ifd, EXPOSURE_MODE, &[6, 6]);
            },
            |builder, ifd| {
                builder.byte(ifd, EXPOSURE_MODE, &[6]);
            },
        ];
        for (index, mode) in modes.into_iter().enumerate() {
            assert_eq!(
                auto_iso_with(model, Some(400), &record, Cipher::Sony, mode),
                None,
                "{index}"
            );
        }
    }

    #[test]
    fn the_exposure_mode_leaves_a_set_byte_and_a_zero_with_bounds_as_they_are() {
        for (version, at, model) in ISO_VERSIONS {
            let set = record_9401(version, at, 17, [0, 0]);
            let auto = record_9401(version, at, 0, [11, 29]);
            for mode in [Some(6), Some(15), Some(2), None] {
                assert_eq!(auto_iso_in(model, 400, &set, mode), Some(false));
                assert_eq!(auto_iso_in(model, 800, &auto, mode), Some(true));
                // And where they do not check, none, whatever the mode.
                assert_eq!(auto_iso_in(model, 200, &set, mode), None);
                assert_eq!(auto_iso_in(model, 12_800, &auto, mode), None);
            }
        }
    }

    #[test]
    fn a_wrong_place_holding_zeros_gives_no_auto_iso_in_the_program_priority_and_manual_modes() {
        for (version, at, model) in ISO_VERSIONS {
            for shift in [-2, -1, 1, 2] {
                // The ISO bytes one or two places off, ISO 400 set, then
                // zeros where the reader looks, as a firmware that moved
                // them could leave. Two places off, the zeros overwrite the
                // setting byte or the bounds of the moved bytes.
                let real = at.checked_add_signed(shift).unwrap();
                let mut plain = vec![0x11; 4096];
                plain[real] = 17;
                plain[real + 2] = 11;
                plain[real + 4] = 29;
                for byte in [at, at + 2, at + 4] {
                    plain[byte] = 0;
                }
                let mut record = cipher::encipher(&plain);
                record[0] = version;
                for code in PASM {
                    assert_eq!(
                        auto_iso_in(model, 400, &record, Some(code)),
                        None,
                        "{model} {shift} {code}"
                    );
                }
                // What the rule cannot catch: in an auto mode the same
                // record reads as on.
                assert_eq!(
                    auto_iso_in(model, 400, &record, Some(6)),
                    Some(true),
                    "{model} {shift}"
                );
            }
        }
    }

    /// A 0x9402 record of 400 bytes, all 0x11 but 1 at byte 1, `ambient`
    /// at byte 4 and `focus` at byte 22, enciphered, whose first byte as
    /// stored is `first`.
    fn record_9402(first: u8, ambient: u8, focus: u8) -> Vec<u8> {
        let mut plain = vec![0x11; 400];
        plain[1] = 1;
        plain[4] = ambient;
        plain[22] = focus;
        let mut record = cipher::encipher(&plain);
        record[0] = first;
        record
    }

    /// A 0x9403 record of 1,000 bytes, all 0x11 but `camera` at byte 5,
    /// enciphered, whose first byte as stored is `first`.
    fn record_9403(first: u8, camera: u8) -> Vec<u8> {
        let mut plain = vec![0x11; 1000];
        plain[5] = camera;
        let mut record = cipher::encipher(&plain);
        record[0] = first;
        record
    }

    /// The camera's state that [`MakerNote::metadata`] gives for a
    /// little-endian file of the body `model` whose MakerNote holds
    /// `focus_mode` as its plain 0x201B, if any, and each of `records`
    /// under its tag, read under `cipher`.
    fn records_state_of(
        model: &str,
        focus_mode: Option<u8>,
        records: &[(u16, &[u8])],
        cipher: Cipher,
    ) -> CameraState {
        let (mut src, makernote) = focus_file(Order::Little, b"", |builder, ifd| {
            if let Some(mode) = focus_mode {
                builder.byte(ifd, FOCUS_MODE, &[mode]);
            }
            for &(tag, record) in records {
                builder.undefined(ifd, tag, record);
            }
        });
        let standard = Standard {
            metadata: Metadata::default().with_camera(Camera::default().with_recorded_model(model)),
            ..Standard::default()
        };
        makernote
            .metadata(&mut src, standard, Picture::Raw, cipher)
            .unwrap()
            .camera_state()
            .clone()
    }

    /// The ambient temperature of a file of the body `model` whose plain
    /// focus mode is `focus_mode` and whose 0x9402 is `record`, read
    /// under Sony's cipher.
    fn ambient_of(model: &str, focus_mode: Option<u8>, record: &[u8]) -> Option<i32> {
        records_state_of(model, focus_mode, &[(0x9402, record)], Cipher::Sony).ambient_temperature()
    }

    #[test]
    fn the_ambient_temperature_is_read_where_the_focus_mode_agrees() {
        // Three listed bodies, each with the first byte its files store.
        for (model, first) in [("ILCE-7M2", 0xd7), ("ILCE-7M3", 0x6c), ("ZV-E10M2", 0xc5)] {
            // 25 degrees, in AF-C, with and without the high bit that is
            // not part of the focus mode.
            for focus in [3, 0x83] {
                assert_eq!(
                    ambient_of(model, Some(3), &record_9402(first, 25, focus)),
                    Some(25),
                    "{model}, {focus:#04x}"
                );
            }
            // A signed byte: 10 degrees below zero.
            assert_eq!(
                ambient_of(model, Some(2), &record_9402(first, 0xF6, 2)),
                Some(-10),
                "{model}"
            );
            // In manual focus, where both modes are 0.
            assert_eq!(
                ambient_of(model, Some(0), &record_9402(first, 30, 0)),
                Some(30),
                "{model}"
            );
        }
        // The record gives the ambient temperature alone.
        assert_eq!(
            records_state_of(
                "ILCE-7M3",
                Some(3),
                &[(0x9402, &record_9402(0x6c, 25, 3))],
                Cipher::Sony
            ),
            CameraState::default().with_ambient_temperature(25)
        );
    }

    #[test]
    fn a_body_not_listed_gives_no_ambient_temperature() {
        // A-mount bodies, whose 0x9402 is another record; bodies whose
        // measured files are all in manual focus; a compact whose focus
        // mode differs; a body not measured, and a Model of no body.
        for model in [
            "SLT-A99V",
            "ILCA-99M2",
            "ILCE-7CR",
            "ILCE-9M3",
            "DSC-RX100M3",
            "ILCE-7M9",
            "?",
        ] {
            for first in [0xd7, 0x13, 0x39, 0x07] {
                assert_eq!(
                    ambient_of(model, Some(3), &record_9402(first, 25, 3)),
                    None,
                    "{model}, {first:#04x}"
                );
            }
        }
    }

    #[test]
    fn a_0x9402_that_does_not_check_gives_no_ambient_temperature() {
        let (model, first) = ("ILCE-7M2", 0xd7);
        let sound = record_9402(first, 25, 3);
        assert_eq!(ambient_of(model, Some(3), &sound), Some(25));
        // The record's focus mode is not the file's, and the file
        // records none.
        assert_eq!(ambient_of(model, Some(2), &sound), None);
        assert_eq!(ambient_of(model, None, &sound), None);
        // The second byte is not 1.
        let mut plain = vec![0x11; 400];
        (plain[4], plain[22]) = (25, 3);
        let mut other_shape = cipher::encipher(&plain);
        other_shape[0] = first;
        assert_eq!(ambient_of(model, Some(3), &other_shape), None);
        // A first byte the body does not write: another body's, here the
        // ILCE-7M3's.
        assert_eq!(ambient_of(model, Some(3), &record_9402(0x6c, 25, 3)), None);
        // No reading.
        assert_eq!(ambient_of(model, Some(3), &record_9402(first, 0, 3)), None);
        // A record that ends before the focus mode, and one that holds it.
        assert_eq!(ambient_of(model, Some(3), &sound[..22]), None);
        assert_eq!(ambient_of(model, Some(3), &sound[..23]), Some(25));
        // Under any cipher but Sony's, even where the stored bytes, read
        // as they are, would pass.
        let mut stored = sound.clone();
        (stored[1], stored[4], stored[22]) = (1, 25, 3);
        assert_eq!(
            records_state_of(model, Some(3), &[(0x9402, &stored)], Cipher::None),
            CameraState::default()
        );
    }

    #[test]
    fn a_0x9402_enciphered_twice_gives_no_ambient_temperature() {
        // As ExifTool 9.04 to 9.10 rewrote a file. In manual focus the
        // record's focus mode is 0, which the cipher leaves as it is, as
        // it leaves the 1 before it: only the first byte shows the second
        // encipherment, and the temperature would read as another.
        let once = record_9402(0xd7, 25, 0);
        assert_eq!(ambient_of("ILCE-7M2", Some(0), &once), Some(25));
        let twice = cipher::encipher(&once);
        assert_ne!(twice[0], 0xd7);
        assert_eq!((twice[1], twice[22]), (once[1], once[22]));
        assert_eq!(ambient_of("ILCE-7M2", Some(0), &twice), None);
    }

    /// The camera's temperature of a file of the body `model` whose
    /// 0x9403 is `record`, read under Sony's cipher.
    fn camera_temperature_of(model: &str, record: &[u8]) -> Option<i32> {
        records_state_of(model, None, &[(0x9403, record)], Cipher::Sony).camera_temperature()
    }

    #[test]
    fn the_cameras_temperature_is_read_on_the_ilce_7m2() {
        // 31 degrees; 5 below zero, a signed byte; and 0, as recorded.
        for (stored, expected) in [(31, 31), (0xFB, -5), (0, 0)] {
            assert_eq!(
                camera_temperature_of("ILCE-7M2", &record_9403(0x1b, stored)),
                Some(expected),
                "{stored}"
            );
        }
        // The record gives the camera's temperature alone.
        assert_eq!(
            records_state_of(
                "ILCE-7M2",
                None,
                &[(0x9403, &record_9403(0x1b, 31))],
                Cipher::Sony
            ),
            CameraState::default().with_camera_temperature(31)
        );
    }

    #[test]
    fn a_0x9403_of_another_body_or_shape_gives_no_temperature() {
        let sound = record_9403(0x1b, 31);
        // Bodies that write the same first byte, and hold a temperature
        // or another number there.
        for model in ["ILCE-7M3", "ILCE-7C", "ILCE-9M2", "DSC-HX95", "?"] {
            assert_eq!(camera_temperature_of(model, &sound), None, "{model}");
        }
        // Another first byte, as the older bodies write, and a record
        // enciphered twice.
        assert_eq!(
            camera_temperature_of("ILCE-7M2", &record_9403(0x01, 31)),
            None
        );
        assert_eq!(
            camera_temperature_of("ILCE-7M2", &cipher::encipher(&sound)),
            None
        );
        // A record that ends before the temperature, and one that holds
        // it.
        assert_eq!(camera_temperature_of("ILCE-7M2", &sound[..5]), None);
        assert_eq!(camera_temperature_of("ILCE-7M2", &sound[..6]), Some(31));
        // Under any cipher but Sony's, even where the stored byte, read
        // as it is, is a temperature.
        let mut stored = sound.clone();
        stored[5] = 31;
        assert_eq!(
            records_state_of("ILCE-7M2", None, &[(0x9403, &stored)], Cipher::None),
            CameraState::default()
        );
    }

    /// A 0x9406 record of 64 bytes, all 0x11 but `level` at byte 7,
    /// enciphered, whose first byte as stored is `first`.
    fn record_9406(first: u8, level: u8) -> Vec<u8> {
        let mut plain = vec![0x11; 64];
        plain[7] = level;
        let mut record = cipher::encipher(&plain);
        record[0] = first;
        record
    }

    /// The battery level of a file of the body `model` whose 0x9406 is
    /// `record`, read under Sony's cipher.
    fn battery_level_of(model: &str, record: &[u8]) -> Option<u32> {
        records_state_of(model, None, &[(0x9406, record)], Cipher::Sony).battery_level()
    }

    #[test]
    fn the_battery_level_is_read_on_the_ilce_7m2_as_stored() {
        // A level, an empty battery, and one above 100, which is kept.
        for level in [57, 0, 108, 255] {
            assert_eq!(
                battery_level_of("ILCE-7M2", &record_9406(0x08, level)),
                Some(u32::from(level)),
                "{level}"
            );
        }
        // The record gives the battery level alone.
        assert_eq!(
            records_state_of(
                "ILCE-7M2",
                None,
                &[(0x9406, &record_9406(0x08, 57))],
                Cipher::Sony
            ),
            CameraState::default().with_battery_level(57)
        );
    }

    #[test]
    fn a_0x9406_of_another_body_or_layout_gives_no_battery_level() {
        let sound = record_9406(0x08, 57);
        // Bodies that write the same first byte, or another.
        for model in ["ILCE-7", "ILCE-7S", "ILCE-7M3", "ILCE-6700", "?"] {
            assert_eq!(battery_level_of(model, &sound), None, "{model}");
        }
        // The first bytes of the later bodies' records, the second of
        // them the other layout's, and a record enciphered twice.
        for first in [0x1b, 0x40] {
            assert_eq!(
                battery_level_of("ILCE-7M2", &record_9406(first, 57)),
                None,
                "{first:#04x}"
            );
        }
        assert_eq!(
            battery_level_of("ILCE-7M2", &cipher::encipher(&sound)),
            None
        );
        // A record that ends before the level, and one that holds it.
        assert_eq!(battery_level_of("ILCE-7M2", &sound[..7]), None);
        assert_eq!(battery_level_of("ILCE-7M2", &sound[..8]), Some(57));
        // Under any cipher but Sony's, even where the stored byte, read
        // as it is, is a level.
        let mut stored = sound.clone();
        stored[7] = 57;
        assert_eq!(
            records_state_of("ILCE-7M2", None, &[(0x9406, &stored)], Cipher::None),
            CameraState::default()
        );
    }

    /// A 0x9400 record of 556 bytes, all 0x11 but the shots since
    /// power-up `count` at bytes 10 to 13 in byte order `order`,
    /// enciphered, whose first byte as stored is `first`.
    fn record_9400(order: Order, first: u8, count: u32) -> Vec<u8> {
        let mut plain = vec![0x11; 556];
        plain[10..14].copy_from_slice(&order.u32(count));
        let mut record = cipher::encipher(&plain);
        record[0] = first;
        record
    }

    /// The shots since power-up of a little-endian file of the body
    /// `model` whose 0x9400 is `record`, read under Sony's cipher.
    fn shots_of(model: &str, record: &[u8]) -> Option<u32> {
        records_state_of(model, None, &[(0x9400, record)], Cipher::Sony).shots_since_power_up()
    }

    #[test]
    fn the_shots_since_power_up_are_read_on_the_ilce_7m2_but_0() {
        for count in [1, 2, 123, 0x0102_0304] {
            assert_eq!(
                shots_of("ILCE-7M2", &record_9400(Order::Little, 0x24, count)),
                Some(count),
                "{count}"
            );
        }
        // A count that includes the picture cannot be 0.
        assert_eq!(
            shots_of("ILCE-7M2", &record_9400(Order::Little, 0x24, 0)),
            None
        );
        // The record gives the shots since power-up alone.
        assert_eq!(
            records_state_of(
                "ILCE-7M2",
                None,
                &[(0x9400, &record_9400(Order::Little, 0x24, 5))],
                Cipher::Sony
            ),
            CameraState::default().with_shots_since_power_up(5)
        );
    }

    #[test]
    fn a_big_endian_file_gives_the_shots_since_power_up_in_its_order() {
        let (mut src, makernote) = focus_file(Order::Big, b"", |builder, ifd| {
            builder.undefined(ifd, 0x9400, &record_9400(Order::Big, 0x24, 0x0102_0304));
        });
        let standard = Standard {
            metadata: Metadata::default()
                .with_camera(Camera::default().with_recorded_model("ILCE-7M2")),
            ..Standard::default()
        };
        let state = makernote
            .metadata(&mut src, standard, Picture::Raw, Cipher::Sony)
            .unwrap()
            .camera_state()
            .clone();
        assert_eq!(state.shots_since_power_up(), Some(0x0102_0304));
    }

    #[test]
    fn a_0x9400_of_another_body_or_first_byte_gives_no_shots_since_power_up() {
        let sound = record_9400(Order::Little, 0x24, 5);
        // Bodies that store the same first byte, and others.
        for model in ["ILCE-7S", "ILCE-7RM2", "ILCE-7M3", "ILCE-9", "?"] {
            assert_eq!(shots_of(model, &sound), None, "{model}");
        }
        // Other bodies' first bytes, and a record enciphered twice.
        for first in [0x26, 0x31, 0x0a] {
            assert_eq!(
                shots_of("ILCE-7M2", &record_9400(Order::Little, first, 5)),
                None,
                "{first:#04x}"
            );
        }
        assert_eq!(shots_of("ILCE-7M2", &cipher::encipher(&sound)), None);
        // A record that ends inside the number, and one that ends with it.
        assert_eq!(shots_of("ILCE-7M2", &sound[..13]), None);
        assert_eq!(shots_of("ILCE-7M2", &sound[..14]), Some(5));
        // Under any cipher but Sony's, even where the stored bytes, read
        // as they are, are a count.
        let mut stored = sound.clone();
        stored[10..14].copy_from_slice(&5_u32.to_le_bytes());
        assert_eq!(
            records_state_of("ILCE-7M2", None, &[(0x9400, &stored)], Cipher::None),
            CameraState::default()
        );
    }

    /// The picture's place in a burst that [`MakerNote::metadata`] gives
    /// for a Sony file in byte order `order` whose MakerNote holds what
    /// `tags` adds.
    fn sequence_number_of(order: Order, tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<u32> {
        let (mut src, makernote) = focus_file(order, b"", tags);
        makernote
            .metadata(&mut src, Standard::default(), Picture::Raw, Cipher::Sony)
            .unwrap()
            .camera_state()
            .sequence_number()
    }

    #[test]
    fn the_sequence_number_gives_the_frame_and_none_for_a_picture_alone() {
        // A frame of a burst or bracket, as recorded; a picture taken
        // alone; "n/a".
        let cases = [
            (1, Some(1)),
            (3, Some(3)),
            (154, Some(154)),
            (65_534, Some(65_534)),
            (0, None),
            (65_535, None),
        ];
        for order in ORDERS {
            for (stored, expected) in cases {
                let number = sequence_number_of(order, |builder, ifd| {
                    builder.short(ifd, SEQUENCE_NUMBER, &[stored]);
                });
                assert_eq!(number, expected, "{order:?}, {stored}");
            }
            // A file that records no SequenceNumber, in continuous
            // release.
            let number = sequence_number_of(order, |builder, ifd| {
                builder.short(ifd, RELEASE_MODE, &[2]);
            });
            assert_eq!(number, None, "{order:?}");
        }
    }

    #[test]
    fn a_sequence_number_of_another_shape_gives_none() {
        for order in ORDERS {
            for (what, tags) in [
                (
                    "a LONG",
                    &(|builder: &mut TiffBuilder, ifd| {
                        builder.long(ifd, SEQUENCE_NUMBER, &[2]);
                    }) as Tags,
                ),
                ("a BYTE", &|builder, ifd| {
                    builder.byte(ifd, SEQUENCE_NUMBER, &[2]);
                }),
                ("two SHORTs", &|builder, ifd| {
                    builder.short(ifd, SEQUENCE_NUMBER, &[2, 2]);
                }),
            ] {
                assert_eq!(sequence_number_of(order, tags), None, "{order:?}, {what}");
            }
        }
    }

    /// An E-mount lens number, and the firmware 0x940C records beside it,
    /// 2.01 as stored.
    const LENS: u16 = 32_868;
    const FIRMWARE: u16 = 0x0201;

    /// [`plain_9050`]'s record for a body of layout a, or of b or c,
    /// naming the lens `number` of the mount `mount` at bytes 261 and
    /// 263, with the lens's format, 2, between them; enciphered.
    fn lens_9050(layout_a: bool, mount: u8, number: u16) -> Vec<u8> {
        let (time_at, count_at) = if layout_a { (58, 50) } else { (70, 58) };
        let mut plain = plain_9050(time_at, count_at, COUNT);
        let [low, high] = number.to_le_bytes();
        plain[261..265].copy_from_slice(&[mount, 2, low, high]);
        cipher::encipher(&plain)
    }

    /// A 0x940C record of 64 bytes, all 0x11, but the lens `number` at
    /// byte 9 and `firmware` at byte 20; enciphered.
    fn record_940c(number: u16, firmware: u16) -> Vec<u8> {
        let mut plain = vec![0x11; 64];
        plain[9..11].copy_from_slice(&number.to_le_bytes());
        plain[20..22].copy_from_slice(&firmware.to_le_bytes());
        cipher::encipher(&plain)
    }

    /// A 0x9416 record of 128 bytes, all 0x11, but the lens's `mount` at
    /// byte 74 and its `number` at 75; enciphered.
    fn record_9416(mount: u8, number: u16) -> Vec<u8> {
        let mut plain = vec![0x11; 128];
        plain[74] = mount;
        plain[75..77].copy_from_slice(&number.to_le_bytes());
        cipher::encipher(&plain)
    }

    /// The lens that [`MakerNote::metadata`] gives for a little-endian
    /// file of the body `model` whose Exif records [`EXIF_TIME`], whose
    /// MakerNote holds `records`, each tag with its UNDEFINED bytes, and,
    /// if any, `lens_type` as its 0xB027, read under `cipher`.
    fn lens_of(
        model: &str,
        records: &[(u16, Vec<u8>)],
        lens_type: Option<u32>,
        cipher: Cipher,
    ) -> Lens {
        let (mut src, makernote) = focus_file(Order::Little, b"", |builder, ifd| {
            for (tag, bytes) in records {
                builder.undefined(ifd, *tag, bytes);
            }
            if let Some(number) = lens_type {
                builder.long(ifd, LENS_TYPE, &[number]);
            }
        });
        let standard = Standard {
            metadata: Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_exposure(Exposure::default().with_exposure_time(EXIF_TIME)),
            ..Standard::default()
        };
        makernote
            .metadata(&mut src, standard, Picture::Raw, cipher)
            .unwrap()
            .lens()
            .clone()
    }

    /// The identifier and the firmware of [`lens_of`]'s lens, under Sony's
    /// cipher.
    fn identity_of(
        model: &str,
        records: &[(u16, Vec<u8>)],
        lens_type: Option<u32>,
    ) -> (Option<LensIdentifier>, Option<FirmwareVersion>) {
        let lens = lens_of(model, records, lens_type, Cipher::Sony);
        (lens.identifier, lens.firmware())
    }

    /// An E-mount lens of number [`LENS`] and firmware 2.01.
    const E_LENS: (Option<LensIdentifier>, Option<FirmwareVersion>) = (
        Some(LensIdentifier::SonyE(LENS)),
        Some(FirmwareVersion { major: 2, minor: 1 }),
    );

    #[test]
    fn an_e_mount_lens_is_read_where_0x9050_agrees_with_0x940c() {
        // Layout a and layout b as documented; the lens type an E-mount
        // body records beside it changes nothing.
        for (model, layout_a) in [("ILCE-7M2", true), ("ILCE-9", false)] {
            let records = [
                (0x9050, lens_9050(layout_a, 2, LENS)),
                (0x940C, record_940c(LENS, FIRMWARE)),
            ];
            assert_eq!(identity_of(model, &records, Some(65535)), E_LENS, "{model}");
        }
    }

    #[test]
    fn an_e_mount_lens_is_read_where_0x9416_agrees_with_0x940c() {
        // A body of layout c, one documented as a that passes b or c, one
        // of layout d, and one with no checked layout of 0x9050.
        for model in ["ILCE-1", "ILCE-7M4", "ILCE-6700", "ILCE-9M3"] {
            let records = [
                (0x940C, record_940c(LENS, FIRMWARE)),
                (0x9416, record_9416(2, LENS)),
            ];
            assert_eq!(identity_of(model, &records, None), E_LENS, "{model}");
        }
    }

    #[test]
    fn a_lens_number_no_second_record_confirms_gives_none() {
        let records_of = |second: Vec<(u16, Vec<u8>)>| {
            let mut records = vec![(0x940C, record_940c(LENS, FIRMWARE))];
            records.extend(second);
            records
        };
        for (model, second) in [
            // 0x940C alone.
            ("ILCE-9", vec![]),
            // 0x9050 or 0x9416 naming another lens.
            ("ILCE-9", vec![(0x9050, lens_9050(false, 2, LENS + 1))]),
            ("ILCE-7M4", vec![(0x9416, record_9416(2, LENS + 1))]),
            // The same number for an A-mount lens.
            ("ILCE-9", vec![(0x9050, lens_9050(false, 1, LENS))]),
            ("ILCE-7M4", vec![(0x9416, record_9416(1, LENS))]),
            // Layout c, and a body documented as a that passes b or c,
            // hold no lens in 0x9050, whatever bytes 261 to 264 hold.
            ("ILCE-1", vec![(0x9050, lens_9050(false, 2, LENS))]),
            ("ILCE-7M4", vec![(0x9050, lens_9050(false, 2, LENS))]),
            // A body with no checked layout.
            ("ILCE-9M3", vec![(0x9050, lens_9050(false, 2, LENS))]),
        ] {
            assert_eq!(
                identity_of(model, &records_of(second.clone()), Some(65535)),
                (None, None),
                "{model}, {:?}",
                second.iter().map(|(tag, _)| tag).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn a_lens_number_of_0_gives_none() {
        // As behind a manual lens: every record holds 0.
        let records = [
            (0x9050, lens_9050(true, 2, 0)),
            (0x940C, record_940c(0, 0)),
            (0x9416, record_9416(2, 0)),
        ];
        assert_eq!(identity_of("ILCE-7M2", &records, Some(65535)), (None, None));
    }

    #[test]
    fn a_0x9050_that_does_not_check_confirms_no_lens() {
        let mut plain = plain_9050(58, 50, COUNT);
        let [low, high] = LENS.to_le_bytes();
        plain[261..265].copy_from_slice(&[2, 2, low, high]);
        plain[58..60].copy_from_slice(&[0x00, 0x10]);
        let records = [
            (0x9050, cipher::encipher(&plain)),
            (0x940C, record_940c(LENS, FIRMWARE)),
        ];
        assert_eq!(identity_of("ILCE-7M2", &records, None), (None, None));
    }

    #[test]
    fn a_firmware_of_0_gives_the_lens_alone() {
        let records = [
            (0x9050, lens_9050(true, 2, LENS)),
            (0x940C, record_940c(LENS, 0)),
        ];
        assert_eq!(
            identity_of("ILCE-7M2", &records, None),
            (Some(LensIdentifier::SonyE(LENS)), None)
        );
    }

    #[test]
    fn a_lens_type_other_than_65535_is_an_a_mount_lens() {
        // An A-mount lens on an A-mount body, and on an E-mount body
        // behind an adapter, where 0x9050 says A-mount; 0 is a number too.
        let a_mount = [(0x9050, lens_9050(true, 1, 0))];
        for (model, records) in [
            ("SLT-A99V", &a_mount[..]),
            ("ILCE-7M2", &a_mount[..]),
            ("DSLR-A700", &[][..]),
        ] {
            for number in [45, 0, 0xEF00] {
                assert_eq!(
                    identity_of(model, records, Some(number)),
                    (Some(LensIdentifier::SonyA(number)), None),
                    "{model}, {number}"
                );
            }
        }
        assert_eq!(identity_of("DSLR-A700", &[], Some(65535)), (None, None));
        let unrelated = [(0x940C, record_940c(0, 0))];
        assert_eq!(identity_of("DSLR-A700", &unrelated, None), (None, None));
    }

    #[test]
    fn an_e_mount_lens_is_taken_before_a_lens_type() {
        let records = [
            (0x9050, lens_9050(true, 2, LENS)),
            (0x940C, record_940c(LENS, FIRMWARE)),
        ];
        assert_eq!(identity_of("ILCE-7M2", &records, Some(45)), E_LENS);
    }

    #[test]
    fn under_no_cipher_only_the_plain_lens_type_is_read() {
        let records = [
            (0x9050, lens_9050(true, 2, LENS)),
            (0x940C, record_940c(LENS, FIRMWARE)),
        ];
        let lens = lens_of("ILCE-7M2", &records, Some(45), Cipher::None);
        assert_eq!(lens.identifier, Some(LensIdentifier::SonyA(45)));
        assert_eq!(lens.firmware(), None);
    }

    #[test]
    fn a_record_too_short_for_a_field_gives_none_of_it() {
        // 0x940C ending before its firmware's high byte gives the lens
        // alone, and before its number's, nothing; 0x9416 ending before its
        // number's high byte confirms nothing.
        let lens_940c = |len: usize| {
            let records = [
                (0x9050, lens_9050(true, 2, LENS)),
                (0x940C, record_940c(LENS, FIRMWARE)[..len].to_vec()),
            ];
            identity_of("ILCE-7M2", &records, None)
        };
        assert_eq!(lens_940c(22), E_LENS);
        assert_eq!(lens_940c(21), (Some(LensIdentifier::SonyE(LENS)), None));
        assert_eq!(lens_940c(11), (Some(LensIdentifier::SonyE(LENS)), None));
        assert_eq!(lens_940c(10), (None, None));
        let records = [
            (0x940C, record_940c(LENS, FIRMWARE)),
            (0x9416, record_9416(2, LENS)[..76].to_vec()),
        ];
        assert_eq!(identity_of("ILCE-7M4", &records, None), (None, None));
    }

    /// The storage of raw data compressed under `compression`, in one
    /// strip of `bytes` bytes.
    fn stored(compression: u32, bytes: u32) -> RawStorage {
        RawStorage {
            compression: Some(compression),
            strip_bytes: Some(bytes),
        }
    }

    #[test]
    fn each_sony_compression_code_gives_its_compression() {
        // The ILCE-7M4's 7008 by 4672 crop, as a raw size, and the bytes of
        // each layout the ARW notes measure: one a pixel for cRAW, one and a
        // half for the 12-bit packed data, 2 for 16-bit words and a stream
        // of H + 8 rows of another length for the A200's.
        let size = Size {
            width: 7008,
            height: 4672,
        };
        let pixels = 7008 * 4672;
        let cases = [
            (stored(7, 2 * pixels), Some(RawCompression::Lossless)),
            (stored(32766, pixels / 2), Some(RawCompression::Lossy)),
            (stored(32767, pixels), Some(RawCompression::Lossy)),
            (stored(32767, pixels * 3 / 2), None),
            (stored(32767, 2 * pixels), None),
            (stored(32767, pixels + 7008), None),
            // TIFF's 1 is the standard tags' to give, and the others no
            // one names.
            (stored(1, 2 * pixels), None),
            (stored(34713, pixels), None),
            (stored(32765, pixels), None),
            (RawStorage::default(), None),
        ];
        for (storage, expected) in cases {
            assert_eq!(
                raw_compression(storage, Some(size)),
                expected,
                "{storage:?}"
            );
        }
        // cRAW is told by its size: without the raw size or the bytes, the
        // layout is unknown. The other codes need neither.
        let unknown = [
            (stored(32767, pixels), None),
            (
                RawStorage {
                    strip_bytes: None,
                    ..stored(32767, pixels)
                },
                Some(size),
            ),
        ];
        for (storage, size) in unknown {
            assert_eq!(
                raw_compression(storage, size),
                None,
                "{storage:?}, {size:?}"
            );
        }
        assert_eq!(
            raw_compression(stored(7, 0), None),
            Some(RawCompression::Lossless)
        );
    }

    /// The JPEG quality of a Sony file in byte order `order`, read for
    /// `picture`, whose MakerNote holds what `tags` adds to its IFD.
    fn jpeg_quality_of(
        order: Order,
        picture: Picture,
        tags: impl FnOnce(&mut TiffBuilder, IfdId),
    ) -> Option<JpegQuality> {
        let (mut src, makernote) = focus_file(order, b"", tags);
        camera_settings(
            &mut src,
            &makernote,
            CameraSettings::default(),
            Some(Family::EMount),
            picture,
        )
        .unwrap()
        .jpeg_quality
    }

    #[test]
    fn each_quality2_code_gives_its_step_in_either_picture() {
        // Its first value, the kind of raw file, is not read.
        let cases = [
            (1, Some(JpegQuality::Standard)),
            (2, Some(JpegQuality::Fine)),
            (3, Some(JpegQuality::ExtraFine)),
            (4, Some(JpegQuality::Light)),
            (0, None),
            (5, None),
        ];
        for order in ORDERS {
            for picture in [Picture::Raw, Picture::Rendered] {
                for (code, expected) in cases {
                    let read = jpeg_quality_of(order, picture, |builder, ifd| {
                        builder.short(ifd, QUALITY2, &[3, code]);
                    });
                    assert_eq!(read, expected, "{order:?}, {picture:?}, {code}");
                }
            }
        }
    }

    #[test]
    fn each_quality_code_gives_its_step_in_a_jpeg_alone() {
        let cases = [
            (1, Some(JpegQuality::SuperFine)),
            (2, Some(JpegQuality::Fine)),
            (3, Some(JpegQuality::Standard)),
            (4, Some(JpegQuality::Economy)),
            (5, Some(JpegQuality::ExtraFine)),
            (9, Some(JpegQuality::Light)),
            // What files were written, not a step.
            (0, None),
            (6, None),
            (7, None),
            (8, None),
            (10, None),
        ];
        for order in ORDERS {
            for (code, expected) in cases {
                let tags = |builder: &mut TiffBuilder, ifd| {
                    builder.long(ifd, QUALITY, &[code]);
                };
                let read = jpeg_quality_of(order, Picture::Rendered, tags);
                assert_eq!(read, expected, "{order:?}, {code}");
                let read = jpeg_quality_of(order, Picture::Raw, tags);
                assert_eq!(read, None, "{order:?}, {code} in a raw file");
            }
        }
    }

    #[test]
    fn jpeg_quality_gives_the_step_unless_quality_says_raw_alone() {
        let steps = [
            (0, Some(JpegQuality::Standard)),
            (1, Some(JpegQuality::Fine)),
            (2, Some(JpegQuality::ExtraFine)),
            (65535, None),
            (3, None),
        ];
        for order in ORDERS {
            for picture in [Picture::Raw, Picture::Rendered] {
                for (code, expected) in steps {
                    // Without Quality, as on the DSC-R1, and beside a
                    // Quality of 6, a raw file with a JPEG, as on the
                    // RX100.
                    let read = jpeg_quality_of(order, picture, |builder, ifd| {
                        builder.short(ifd, JPEG_QUALITY, &[code]);
                    });
                    assert_eq!(read, expected, "{order:?}, {picture:?}, {code}");
                    let read = jpeg_quality_of(order, picture, |builder, ifd| {
                        builder
                            .long(ifd, QUALITY, &[6])
                            .short(ifd, JPEG_QUALITY, &[code]);
                    });
                    assert_eq!(read, expected, "{order:?}, {picture:?}, {code}, beside 6");
                }
                // Beside a Quality of 0 or 7, a raw file alone, as on the
                // RX1's file 2647, it is the menu's step, not a JPEG's.
                for raw_alone in [0, 7] {
                    let read = jpeg_quality_of(order, picture, |builder, ifd| {
                        builder
                            .long(ifd, QUALITY, &[raw_alone])
                            .short(ifd, JPEG_QUALITY, &[1]);
                    });
                    assert_eq!(read, None, "{order:?}, {picture:?}, beside {raw_alone}");
                }
            }
        }
    }

    #[test]
    fn the_first_tag_that_names_a_step_gives_the_jpeg_quality() {
        for order in ORDERS {
            // Quality2 before Quality and JPEGQuality.
            let read = jpeg_quality_of(order, Picture::Rendered, |builder, ifd| {
                builder
                    .long(ifd, QUALITY, &[2])
                    .short(ifd, QUALITY2, &[1, 3])
                    .short(ifd, JPEG_QUALITY, &[0]);
            });
            assert_eq!(read, Some(JpegQuality::ExtraFine), "{order:?}");
            // A Quality2 of 0, no JPEG, gives way to Quality in a JPEG.
            let read = jpeg_quality_of(order, Picture::Rendered, |builder, ifd| {
                builder
                    .long(ifd, QUALITY, &[5])
                    .short(ifd, QUALITY2, &[1, 0])
                    .short(ifd, JPEG_QUALITY, &[0]);
            });
            assert_eq!(read, Some(JpegQuality::ExtraFine), "{order:?}");
            // Quality before JPEGQuality in a JPEG.
            let read = jpeg_quality_of(order, Picture::Rendered, |builder, ifd| {
                builder
                    .long(ifd, QUALITY, &[9])
                    .short(ifd, JPEG_QUALITY, &[2]);
            });
            assert_eq!(read, Some(JpegQuality::Light), "{order:?}");
            // In a raw file, a Quality2 of 0, no JPEG written, ends the
            // search: JPEGQuality would give the menu's step.
            let read = jpeg_quality_of(order, Picture::Raw, |builder, ifd| {
                builder
                    .short(ifd, QUALITY2, &[1, 0])
                    .short(ifd, JPEG_QUALITY, &[1]);
            });
            assert_eq!(read, None, "{order:?}");
            // Without the 0, or under a code the list lacks, JPEGQuality
            // gives the step.
            for quality2 in [None, Some(5)] {
                let read = jpeg_quality_of(order, Picture::Raw, |builder, ifd| {
                    if let Some(code) = quality2 {
                        builder.short(ifd, QUALITY2, &[1, code]);
                    }
                    builder.short(ifd, JPEG_QUALITY, &[1]);
                });
                assert_eq!(read, Some(JpegQuality::Fine), "{order:?}, {quality2:?}");
            }
            // The ILCE-7M2's tags: no Quality2, Quality 6, JPEGQuality
            // 65535.
            let read = jpeg_quality_of(order, Picture::Raw, |builder, ifd| {
                builder
                    .long(ifd, QUALITY, &[6])
                    .short(ifd, JPEG_QUALITY, &[65535]);
            });
            assert_eq!(read, None, "{order:?}");
        }
    }

    #[test]
    fn a_quality_tag_of_another_shape_gives_no_step() {
        for order in ORDERS {
            type Tags = fn(&mut TiffBuilder, IfdId);
            let cases: [(&str, Tags); 3] = [
                ("Quality2 of one value", |builder, ifd| {
                    builder.short(ifd, QUALITY2, &[2]);
                }),
                ("Quality as a SHORT", |builder, ifd| {
                    builder.short(ifd, QUALITY, &[2]);
                }),
                ("JPEGQuality as a LONG", |builder, ifd| {
                    builder.long(ifd, JPEG_QUALITY, &[1]);
                }),
            ];
            for (case, tags) in cases {
                assert_eq!(
                    jpeg_quality_of(order, Picture::Rendered, tags),
                    None,
                    "{order:?}, {case}"
                );
            }
        }
    }

    #[test]
    fn only_a_raw_files_picture_gives_a_raw_compression() {
        // Lossless storage beside the MakerNote's settings tags, read for a
        // raw file's picture and for a JPEG's.
        for order in ORDERS {
            let (mut src, makernote) = focus_file(order, b"", settings_tags);
            let read = |src: &mut Src, picture| {
                let standard = Standard {
                    metadata: Metadata::default().with_raw_size(Size {
                        width: 6000,
                        height: 4000,
                    }),
                    raw_storage: stored(7, 1_000_000),
                    ..Standard::default()
                };
                makernote
                    .metadata(src, standard, picture, Cipher::Sony)
                    .unwrap()
            };
            assert_eq!(
                read(&mut src, Picture::Raw).camera_settings.raw_compression,
                Some(RawCompression::Lossless),
                "{order:?}"
            );
            assert_eq!(
                read(&mut src, Picture::Rendered)
                    .camera_settings
                    .raw_compression,
                None,
                "{order:?}"
            );
        }
    }

    #[test]
    fn a_failure_of_the_reader_while_reading_the_settings_is_an_error() {
        // A headerless MakerNote of two entries whose table ends just
        // before FAR, so that the MakerNote is read, and the fine-tuning's
        // value, stored out of line, starts at FAR, so that reading it
        // fails.
        let order = Order::Little;
        let start = FAR - (2 + 2 * 12 + 4);
        let (built, ifd) = far_file_with(order, start, |builder| {
            let ifd = builder.ifd();
            builder
                .long(ifd, WHITE_BALANCE, &[0])
                .slong(ifd, FINE_TUNE, &[3, 0]);
            ifd
        });
        assert_eq!(built.ifd_block(ifd), start..FAR + 8);
        // The file is sound, for a reader that does not fail.
        let (mut src, found) = read_file(built.bytes.clone());
        let found = found.expect("a MakerNote");
        let settings = camera_settings(
            &mut src,
            &found,
            CameraSettings::default(),
            Some(Family::EMount),
            Picture::Raw,
        )
        .unwrap();
        assert_eq!(settings.white_balance.fine_tune, Some(steps(-3, 0)));

        let limits = Limits::default();
        let mut src = Source::new(FailsFar(Cursor::new(built.bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &limits).unwrap();
        let makernote = read(&mut src, &tree, &limits)
            .unwrap()
            .expect("a MakerNote");
        let err = camera_settings(
            &mut src,
            &makernote,
            CameraSettings::default(),
            Some(Family::EMount),
            Picture::Raw,
        )
        .expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    }

    // The picture style.

    /// A Creative Style of `name` and the three values.
    fn creative_style(
        name: Option<&str>,
        [contrast, saturation, sharpness]: [Option<i32>; 3],
    ) -> Option<PictureStyle> {
        Some(PictureStyle::CreativeStyle(CreativeStyle {
            name: name.map(Into::into),
            contrast,
            saturation,
            sharpness,
        }))
    }

    #[test]
    fn the_four_tags_give_a_creative_style_in_both_byte_orders() {
        for order in ORDERS {
            let settings = settings_of(order, |builder, ifd| {
                builder
                    .ascii(ifd, CREATIVE_STYLE, "Vivid")
                    .slong(ifd, CONTRAST, &[-3])
                    .slong(ifd, SATURATION, &[2])
                    .slong(ifd, SHARPNESS, &[1]);
            });
            assert_eq!(
                settings.picture_style,
                creative_style(Some("Vivid"), [Some(-3), Some(2), Some(1)]),
                "{order:?}"
            );
        }
    }

    #[test]
    fn each_of_the_four_tags_alone_gives_a_creative_style() {
        type Add = fn(&mut TiffBuilder, IfdId);
        let cases: [(Add, Option<PictureStyle>); 4] = [
            (
                |builder, ifd| {
                    builder.ascii(ifd, CREATIVE_STYLE, "Real");
                },
                creative_style(Some("Real"), [None; 3]),
            ),
            (
                |builder, ifd| {
                    builder.slong(ifd, CONTRAST, &[1]);
                },
                creative_style(None, [Some(1), None, None]),
            ),
            (
                |builder, ifd| {
                    builder.slong(ifd, SATURATION, &[-2]);
                },
                creative_style(None, [None, Some(-2), None]),
            ),
            (
                |builder, ifd| {
                    builder.slong(ifd, SHARPNESS, &[3]);
                },
                creative_style(None, [None, None, Some(3)]),
            ),
        ];
        for order in ORDERS {
            for (place, (add, expected)) in cases.iter().enumerate() {
                let settings = settings_of(order, add);
                assert_eq!(&settings.picture_style, expected, "{order:?}, case {place}");
            }
        }
    }

    #[test]
    fn a_name_is_kept_as_recorded_whatever_its_letters() {
        for order in ORDERS {
            for (text, name) in [
                ("Standard", "Standard"),
                ("None", "None"),
                ("Off", "Off"),
                ("BW", "BW"),
                ("vIvId 2", "vIvId 2"),
                ("  Clear  ", "Clear"),
            ] {
                let settings = settings_of(order, |builder, ifd| {
                    builder.ascii(ifd, CREATIVE_STYLE, text);
                });
                assert_eq!(
                    settings.picture_style.as_ref().and_then(PictureStyle::name),
                    Some(name),
                    "{order:?}, {text:?}"
                );
            }
        }
    }

    #[test]
    fn a_part_of_another_type_gives_none_and_costs_only_itself() {
        for order in ORDERS {
            // A LONG for an SLONG, and the name as UNDEFINED bytes.
            let settings = settings_of(order, |builder, ifd| {
                builder
                    .undefined(ifd, CREATIVE_STYLE, b"Vivid\0")
                    .long(ifd, CONTRAST, &[1])
                    .slong(ifd, SATURATION, &[2])
                    .slong(ifd, SHARPNESS, &[1, 2]);
            });
            assert_eq!(
                settings.picture_style,
                creative_style(None, [None, Some(2), None]),
                "{order:?}"
            );
            // Nothing that can be read gives no style.
            let settings = settings_of(order, |builder, ifd| {
                builder
                    .ascii(ifd, CREATIVE_STYLE, "   ")
                    .long(ifd, CONTRAST, &[1]);
            });
            assert_eq!(settings.picture_style, None, "{order:?}");
        }
    }

    #[test]
    fn any_of_a_looks_further_values_makes_it_a_creative_look() {
        for order in ORDERS {
            // Named here, not taken from the reader's constant, so that a
            // range cut short is caught.
            for tag in [0x2032, 0x2033, 0x2034, 0x2035, 0x2036] {
                let settings = settings_of(order, |builder, ifd| {
                    builder
                        .ascii(ifd, CREATIVE_STYLE, "Standard")
                        .slong(ifd, CONTRAST, &[0])
                        .slong(ifd, SATURATION, &[-3])
                        .slong(ifd, SHARPNESS, &[4])
                        .slong(ifd, tag, &[0]);
                });
                assert_eq!(
                    settings.picture_style,
                    Some(PictureStyle::CreativeLook(CreativeLook {
                        name: Some("Standard".into()),
                        contrast: Some(0),
                        saturation: Some(-3),
                        sharpness: Some(4),
                    })),
                    "{order:?}, {tag:#06x}"
                );
            }
            // Its further values alone give no style, and a tag beside
            // them, 0x2031 or 0x2037, does not make a look.
            let alone = settings_of(order, |builder, ifd| {
                builder.slong(ifd, 0x2032, &[0]);
            });
            assert_eq!(alone.picture_style, None, "{order:?}");
            for tag in [0x2031, 0x2037] {
                let settings = settings_of(order, |builder, ifd| {
                    builder.slong(ifd, SHARPNESS, &[0]).slong(ifd, tag, &[0]);
                });
                assert_eq!(
                    settings.picture_style,
                    creative_style(None, [None, None, Some(0)]),
                    "{order:?}, {tag:#06x}"
                );
            }
        }
    }

    #[test]
    fn a_file_with_no_style_tag_gives_no_style() {
        for order in ORDERS {
            let settings = settings_of(order, |builder, ifd| {
                builder.long(ifd, WHITE_BALANCE, &[0]);
            });
            assert_eq!(settings.picture_style, None, "{order:?}");
        }
    }

    /// What [`camera_settings`] gives, from the empty settings, for a Sony
    /// file in byte order `order` that `picture` says is a raw file or a
    /// JPEG, whose headerless MakerNote holds what `tags` adds to its IFD.
    fn picture_settings_of(
        order: Order,
        picture: Picture,
        tags: impl FnOnce(&mut TiffBuilder, IfdId),
    ) -> CameraSettings {
        let (mut src, makernote) = focus_file(order, b"", tags);
        camera_settings(
            &mut src,
            &makernote,
            CameraSettings::default(),
            Some(Family::EMount),
            picture,
        )
        .unwrap()
    }

    // The D-Range Optimizer.

    /// Each code of DynamicRangeOptimizer's list with the step it names,
    /// and codes the list lacks.
    const D_RANGE_OPTIMIZERS: [(u32, Option<DRangeOptimizer>); 25] = [
        (0, Some(DRangeOptimizer::Off)),
        (1, Some(DRangeOptimizer::Standard)),
        (2, Some(DRangeOptimizer::AdvancedAuto)),
        (3, Some(DRangeOptimizer::Auto)),
        (8, Some(DRangeOptimizer::AdvancedLevel1)),
        (9, Some(DRangeOptimizer::AdvancedLevel2)),
        (10, Some(DRangeOptimizer::AdvancedLevel3)),
        (11, Some(DRangeOptimizer::AdvancedLevel4)),
        (12, Some(DRangeOptimizer::AdvancedLevel5)),
        (16, Some(DRangeOptimizer::Level1)),
        (17, Some(DRangeOptimizer::Level2)),
        (18, Some(DRangeOptimizer::Level3)),
        (19, Some(DRangeOptimizer::Level4)),
        (20, Some(DRangeOptimizer::Level5)),
        (21, Some(DRangeOptimizer::Level6)),
        (22, Some(DRangeOptimizer::Level7)),
        (23, Some(DRangeOptimizer::Level8)),
        (4, None),
        (7, None),
        (13, None),
        (15, None),
        (24, None),
        (65535, None),
        (0xFFFF_FFFF, None),
        (0x0001_0003, None),
    ];

    #[test]
    fn each_d_range_optimizer_code_gives_its_step_in_a_raw_file_and_a_jpeg() {
        for order in ORDERS {
            for picture in [Picture::Raw, Picture::Rendered] {
                for (code, step) in D_RANGE_OPTIMIZERS {
                    let settings = picture_settings_of(order, picture, |builder, ifd| {
                        builder.long(ifd, DYNAMIC_RANGE_OPTIMIZER, &[code]);
                    });
                    assert_eq!(
                        settings.dynamic_range_optimization,
                        step.map(DynamicRangeOptimization::DRangeOptimizer),
                        "{order:?}, {picture:?}, {code}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_d_range_optimizer_of_another_shape_gives_none_and_costs_nothing_else() {
        for order in ORDERS {
            // One SHORT, two LONGs, and one SLONG.
            for place in 0..3 {
                let settings = settings_of(order, |builder, ifd| {
                    match place {
                        0 => builder.short(ifd, DYNAMIC_RANGE_OPTIMIZER, &[3]),
                        1 => builder.long(ifd, DYNAMIC_RANGE_OPTIMIZER, &[3, 3]),
                        _ => builder.slong(ifd, DYNAMIC_RANGE_OPTIMIZER, &[3]),
                    };
                    builder.long(ifd, WHITE_BALANCE, &[16]);
                });
                assert_eq!(
                    settings.dynamic_range_optimization, None,
                    "{order:?}, {place}"
                );
                assert_eq!(
                    settings.white_balance.mode,
                    Some(WhiteBalanceMode::Daylight),
                    "{order:?}, {place}"
                );
            }
        }
    }

    // Auto HDR.

    /// The LONG whose first two bytes, in byte order `order`, hold the
    /// 16-bit number `first`, and whose last two hold `second`.
    fn halves(order: Order, first: u16, second: u16) -> u32 {
        match order {
            Order::Little => u32::from(second) << 16 | u32::from(first),
            Order::Big => u32::from(first) << 16 | u32::from(second),
        }
    }

    fn half_steps(numerator: u32) -> Option<AutoHdr> {
        Some(
            AutoHdr::on().with_exposure_difference(AutoHdrExposureDifference::Ev(Rational {
                numerator,
                denominator: 2,
            })),
        )
    }

    #[test]
    fn each_auto_hdr_code_gives_its_setting_in_a_raw_file_and_a_jpeg() {
        let mut cases = vec![
            (0, Some(AutoHdr::off())),
            (
                1,
                Some(AutoHdr::on().with_exposure_difference(AutoHdrExposureDifference::Auto)),
            ),
            // 1.0 EV, 1.5 EV and 6.0 EV, the ends of the list and a half
            // step between.
            (0x10, half_steps(2)),
            (0x11, half_steps(3)),
            (0x1A, half_steps(12)),
            // Codes the list lacks.
            (2, None),
            (0x0F, None),
            (0x1B, None),
            (0xFFFF, None),
        ];
        // Every half step between, 2.0 EV to 5.5 EV.
        cases.extend((0x12..=0x19).map(|code| (code, half_steps(u32::from(code) - 0x10 + 2))));
        for order in ORDERS {
            for picture in [Picture::Raw, Picture::Rendered] {
                for &(code, expected) in &cases {
                    // The second number, whether the camera made the HDR
                    // picture, is not read: 0, 1 "good", and 2 and 3, two
                    // kinds of failure.
                    for second in [0, 1, 2, 3] {
                        let settings = picture_settings_of(order, picture, |builder, ifd| {
                            builder.long(ifd, AUTO_HDR, &[halves(order, code, second)]);
                        });
                        assert_eq!(
                            settings.high_dynamic_range,
                            expected.map(HighDynamicRange::AutoHdr),
                            "{order:?}, {picture:?}, {code:#x}, {second}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn auto_hdr_is_the_first_number_as_stored_in_either_byte_order() {
        // A first number of 0 beside a second that would name a step reads
        // as off, and the reverse as that step.
        for order in ORDERS {
            let off = settings_of(order, |builder, ifd| {
                builder.long(ifd, AUTO_HDR, &[halves(order, 0, 0x10)]);
            });
            assert_eq!(
                off.high_dynamic_range,
                Some(HighDynamicRange::AutoHdr(AutoHdr::off())),
                "{order:?}"
            );
            let on = settings_of(order, |builder, ifd| {
                builder.long(ifd, AUTO_HDR, &[halves(order, 0x10, 0)]);
            });
            assert_eq!(
                on.high_dynamic_range,
                half_steps(2).map(HighDynamicRange::AutoHdr),
                "{order:?}"
            );
        }
    }

    #[test]
    fn an_auto_hdr_of_another_shape_gives_none_and_costs_nothing_else() {
        for order in ORDERS {
            // One SHORT, two LONGs, and one SLONG.
            for place in 0..3 {
                let settings = settings_of(order, |builder, ifd| {
                    match place {
                        0 => builder.short(ifd, AUTO_HDR, &[0]),
                        1 => builder.long(ifd, AUTO_HDR, &[0, 0]),
                        _ => builder.slong(ifd, AUTO_HDR, &[0]),
                    };
                    builder.long(ifd, WHITE_BALANCE, &[16]);
                });
                assert_eq!(settings.high_dynamic_range, None, "{order:?}, {place}");
                assert_eq!(
                    settings.white_balance.mode,
                    Some(WhiteBalanceMode::Daylight),
                    "{order:?}, {place}"
                );
            }
        }
    }

    // The high ISO noise reduction.

    #[test]
    fn each_high_iso_noise_reduction_code_gives_its_step_and_a_raw_files_0_none() {
        use HighIsoNoiseReduction::{Auto, High, Low, Normal, Off};
        let cases = [
            (0, None, Some(Off)),
            (1, Some(Low), Some(Low)),
            (2, Some(Normal), Some(Normal)),
            (3, Some(High), Some(High)),
            (256, Some(Auto), Some(Auto)),
            // Codes the list lacks, and 65535, "n/a".
            (4, None, None),
            (255, None, None),
            (257, None, None),
            (65535, None, None),
        ];
        for order in ORDERS {
            for (code, raw, jpeg) in cases {
                for (picture, expected) in [(Picture::Raw, raw), (Picture::Rendered, jpeg)] {
                    let settings = picture_settings_of(order, picture, |builder, ifd| {
                        builder.short(ifd, HIGH_ISO_NOISE_REDUCTION, &[code]);
                    });
                    assert_eq!(
                        settings.high_iso_noise_reduction, expected,
                        "{order:?}, {picture:?}, {code}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_high_iso_noise_reduction_of_another_shape_gives_none_and_costs_nothing_else() {
        for order in ORDERS {
            // One LONG, two SHORTs, and one SSHORT.
            for place in 0..3 {
                let settings = picture_settings_of(order, Picture::Rendered, |builder, ifd| {
                    match place {
                        0 => builder.long(ifd, HIGH_ISO_NOISE_REDUCTION, &[2]),
                        1 => builder.short(ifd, HIGH_ISO_NOISE_REDUCTION, &[2, 2]),
                        _ => {
                            let [first, second] = order.u16(2);
                            builder.raw(
                                ifd,
                                HIGH_ISO_NOISE_REDUCTION,
                                SSHORT,
                                1,
                                RawValue::Inline([first, second, 0, 0]),
                            )
                        }
                    };
                    builder.long(ifd, WHITE_BALANCE, &[16]);
                });
                assert_eq!(
                    settings.high_iso_noise_reduction, None,
                    "{order:?}, {place}"
                );
                assert_eq!(
                    settings.white_balance.mode,
                    Some(WhiteBalanceMode::Daylight),
                    "{order:?}, {place}"
                );
            }
        }
    }

    // The long exposure and multi-frame noise reductions.

    #[test]
    fn the_long_exposure_noise_reduction_is_the_low_half_from_a_long_or_an_slong() {
        let cases = [
            // The whole values the documentation names: off, on (unused),
            // on (dark subtracted), and the older DSLRs' off and on with
            // 0xFFFF in the high half; then "n/a".
            (0x0000_0000, Some(false)),
            (0x0000_0001, Some(true)),
            (0x0001_0001, Some(true)),
            (0xFFFF_0000, Some(false)),
            (0xFFFF_0001, Some(true)),
            (0xFFFF_FFFF, None),
            // Low halves the list lacks.
            (0x0000_0002, None),
            (0x0001_0002, None),
            (0x0000_FFFF, None),
        ];
        for order in ORDERS {
            for picture in [Picture::Raw, Picture::Rendered] {
                for (value, expected) in cases {
                    let long = picture_settings_of(order, picture, |builder, ifd| {
                        builder.long(ifd, LONG_EXPOSURE_NOISE_REDUCTION, &[value]);
                    });
                    assert_eq!(
                        long.long_exposure_noise_reduction, expected,
                        "{order:?}, {picture:?}, LONG {value:#x}"
                    );
                    let slong = picture_settings_of(order, picture, |builder, ifd| {
                        builder.slong(ifd, LONG_EXPOSURE_NOISE_REDUCTION, &[value.cast_signed()]);
                    });
                    assert_eq!(
                        slong.long_exposure_noise_reduction, expected,
                        "{order:?}, {picture:?}, SLONG {value:#x}"
                    );
                }
            }
        }
    }

    #[test]
    fn each_multi_frame_noise_reduction_code_gives_on_or_off() {
        let cases = [(0, Some(false)), (1, Some(true)), (2, None), (255, None)];
        for order in ORDERS {
            for picture in [Picture::Raw, Picture::Rendered] {
                for (code, expected) in cases {
                    let settings = picture_settings_of(order, picture, |builder, ifd| {
                        builder.long(ifd, MULTI_FRAME_NOISE_REDUCTION, &[code]);
                    });
                    assert_eq!(
                        settings.multi_frame_noise_reduction, expected,
                        "{order:?}, {picture:?}, {code}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_noise_reduction_of_another_shape_gives_none_and_costs_nothing_else() {
        for order in ORDERS {
            // One SHORT, and two LONGs, of each tag; and the multi-frame
            // one as one SLONG, which only the long exposure one may be.
            for place in 0..3 {
                let settings = settings_of(order, |builder, ifd| {
                    match place {
                        0 => builder
                            .short(ifd, LONG_EXPOSURE_NOISE_REDUCTION, &[1])
                            .short(ifd, MULTI_FRAME_NOISE_REDUCTION, &[1]),
                        1 => builder
                            .long(ifd, LONG_EXPOSURE_NOISE_REDUCTION, &[1, 1])
                            .long(ifd, MULTI_FRAME_NOISE_REDUCTION, &[1, 1]),
                        _ => builder.slong(ifd, MULTI_FRAME_NOISE_REDUCTION, &[1]),
                    };
                    builder.long(ifd, WHITE_BALANCE, &[16]);
                });
                assert_eq!(
                    settings.long_exposure_noise_reduction, None,
                    "{order:?}, {place}"
                );
                assert_eq!(
                    settings.multi_frame_noise_reduction, None,
                    "{order:?}, {place}"
                );
                assert_eq!(
                    settings.white_balance.mode,
                    Some(WhiteBalanceMode::Daylight),
                    "{order:?}, {place}"
                );
            }
        }
    }

    // The lens compensations.

    /// Each code of the lens compensations' list with what it gives, and
    /// codes the list lacks, the fixed-lens bodies' "n/a" among them.
    const LENS_COMPENSATIONS: [(u32, Option<LensCompensation>); 5] = [
        (0, Some(LensCompensation::Off)),
        (2, Some(LensCompensation::Auto)),
        (1, None),
        (3, None),
        (4294967295, None),
    ];

    #[test]
    fn each_lens_compensation_code_gives_its_value_in_a_raw_file_and_a_jpeg() {
        for order in ORDERS {
            for picture in [Picture::Raw, Picture::Rendered] {
                for (code, expected) in LENS_COMPENSATIONS {
                    // Each tag on its own, so that a tag read for another
                    // is caught.
                    let shading = picture_settings_of(order, picture, |builder, ifd| {
                        builder.long(ifd, SHADING_COMPENSATION, &[code]);
                    });
                    assert_eq!(
                        (
                            shading.vignetting_correction,
                            shading.chromatic_aberration_compensation,
                            shading.distortion_correction
                        ),
                        (
                            expected.map(VignettingCorrection::ShadingCompensation),
                            None,
                            None
                        ),
                        "{order:?}, {picture:?}, shading {code}"
                    );
                    let chromatic = picture_settings_of(order, picture, |builder, ifd| {
                        builder.long(ifd, CHROMATIC_ABERRATION_COMPENSATION, &[code]);
                    });
                    assert_eq!(
                        (
                            chromatic.vignetting_correction,
                            chromatic.chromatic_aberration_compensation,
                            chromatic.distortion_correction
                        ),
                        (None, expected, None),
                        "{order:?}, {picture:?}, chromatic aberration {code}"
                    );
                    let distortion = picture_settings_of(order, picture, |builder, ifd| {
                        builder.long(ifd, DISTORTION_COMPENSATION, &[code]);
                    });
                    assert_eq!(
                        (
                            distortion.vignetting_correction,
                            distortion.chromatic_aberration_compensation,
                            distortion.distortion_correction
                        ),
                        (
                            None,
                            None,
                            expected.map(DistortionCorrection::DistortionCompensation)
                        ),
                        "{order:?}, {picture:?}, distortion {code}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_lens_compensation_of_another_shape_gives_none_and_costs_nothing_else() {
        let tags = [
            SHADING_COMPENSATION,
            CHROMATIC_ABERRATION_COMPENSATION,
            DISTORTION_COMPENSATION,
        ];
        for order in ORDERS {
            // One SHORT, two LONGs, and one SLONG, of each tag.
            for place in 0..3 {
                let settings = settings_of(order, |builder, ifd| {
                    for tag in tags {
                        match place {
                            0 => builder.short(ifd, tag, &[2]),
                            1 => builder.long(ifd, tag, &[2, 2]),
                            _ => builder.slong(ifd, tag, &[2]),
                        };
                    }
                    builder.long(ifd, WHITE_BALANCE, &[16]);
                });
                assert_eq!(
                    (
                        settings.vignetting_correction,
                        settings.chromatic_aberration_compensation,
                        settings.distortion_correction
                    ),
                    (None, None, None),
                    "{order:?}, {place}"
                );
                assert_eq!(
                    settings.white_balance.mode,
                    Some(WhiteBalanceMode::Daylight),
                    "{order:?}, {place}"
                );
            }
        }
    }

    // The Scene Selection.

    /// Each code of SceneMode's list with the scene it names, and codes
    /// that name none.
    const SCENE_SELECTIONS: [(u32, Option<SceneSelection>); 31] = [
        (1, Some(SceneSelection::Portrait)),
        (2, Some(SceneSelection::Text)),
        (3, Some(SceneSelection::NightScene)),
        (4, Some(SceneSelection::Sunset)),
        (5, Some(SceneSelection::SportsAction)),
        (6, Some(SceneSelection::Landscape)),
        (7, Some(SceneSelection::NightPortrait)),
        (8, Some(SceneSelection::Macro)),
        (9, Some(SceneSelection::SuperMacro)),
        (16, Some(SceneSelection::IntelligentAuto)),
        (17, Some(SceneSelection::NightViewPortrait)),
        (18, Some(SceneSelection::SweepPanorama)),
        (19, Some(SceneSelection::HandHeldTwilight)),
        (20, Some(SceneSelection::AntiMotionBlur)),
        (21, Some(SceneSelection::ContinuousPriorityAe)),
        (22, Some(SceneSelection::AutoPlus)),
        (23, Some(SceneSelection::SweepPanorama3d)),
        (24, Some(SceneSelection::SuperiorAuto)),
        (25, Some(SceneSelection::HighSensitivity)),
        (26, Some(SceneSelection::Fireworks)),
        (27, Some(SceneSelection::Food)),
        (28, Some(SceneSelection::Pet)),
        (33, Some(SceneSelection::Hdr)),
        // "Standard", under the program, priority and manual modes.
        (0, None),
        (10, None),
        (15, None),
        (29, None),
        (32, None),
        (34, None),
        (65535, None),
        (4294967295, None),
    ];

    #[test]
    fn each_scene_mode_code_gives_its_scene_in_a_raw_file_and_a_jpeg() {
        for order in ORDERS {
            for picture in [Picture::Raw, Picture::Rendered] {
                for (code, expected) in SCENE_SELECTIONS {
                    let settings = picture_settings_of(order, picture, |builder, ifd| {
                        builder.long(ifd, SCENE_MODE, &[code]);
                    });
                    assert_eq!(
                        settings.scene,
                        expected.map(Scene::SceneSelection),
                        "{order:?}, {picture:?}, {code}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_scene_mode_of_another_shape_gives_none_and_costs_nothing_else() {
        for order in ORDERS {
            // One SHORT, two LONGs, and one SLONG.
            for place in 0..3 {
                let settings = settings_of(order, |builder, ifd| {
                    match place {
                        0 => builder.short(ifd, SCENE_MODE, &[1]),
                        1 => builder.long(ifd, SCENE_MODE, &[1, 1]),
                        _ => builder.slong(ifd, SCENE_MODE, &[1]),
                    };
                    builder.long(ifd, WHITE_BALANCE, &[16]);
                });
                assert_eq!(settings.scene, None, "{order:?}, {place}");
                assert_eq!(
                    settings.white_balance.mode,
                    Some(WhiteBalanceMode::Daylight),
                    "{order:?}, {place}"
                );
            }
        }
    }
}
