// SPDX-License-Identifier: GPL-3.0-or-later

//! The Canon MakerNote reader: how its directory is found and checked, and
//! the values read from it: the camera, the lens, how the camera was set, where it
//! focused, how it processed the picture and the state it was in.
//!
//! The MakerNote is a directory of Canon's tags, an IFD like the file's own,
//! with no header before it. It lies in a file in three ways:
//!
//! - as the value of Exif's MakerNote tag, in a CR2, a JPEG or a TIFF
//!   picture. Its offsets count from the header of the TIFF structure that holds it;
//! - in the private data of a DNG, where Adobe's converters keep it. Its
//!   offsets count from the start of the original file;
//! - as a TIFF structure of its own, in the `CMT3` box of a CR3. The CR3 reader
//!   finds it, since no entry leads to it.
//!
//! Many of its tags are *records*: a run of numbers of one type, where the place
//! of a number says what it is. The first is the length of the record, so a record
//! says by itself whether it is where its offset leads ([`record`]).
//!
//! The parts, in the order a file is read:
//!
//! - [`MakerNote::lookup`] reads the IFD of the first two kinds, once, into a
//!   [`MakerNote`];
//! - [`metadata`](fn@metadata) reads the values, from a directory of any of the
//!   three;
//! - [`MakerNote::add_entries`] lists the entries in the raw view.
//!
//! Nothing the block holds is an error. A directory that does not hold together
//! costs the MakerNote, and a value that breaks its rule costs itself.
//!
//! The names of the tags and the meaning of the numbers are ExifTool's, read in its
//! published tag documentation, and checked on the public files. The CR3 notes say
//! what the files hold (`docs/formats/cr3/makernote-and-metadata.md`, sections 5
//! to 13).
//!
//! The parts in files of their own, in this module's folder:
//!
//! - [`block`]: the MakerNote's IFD, read into a [`MakerNote`];
//! - [`record`]: a record, checked by its length;
//! - [`clock`]: how the camera's clock was set;
//! - [`focus`]: the focus record, which has the AF-area mode and the focus points;
//! - [`lens`]: the lens's identifier and its focal lengths;
//! - [`settings`]: how the camera was set;
//! - [`processing`]: how the camera processed the picture;
//! - [`state`]: the state the camera was in;
//! - [`aspect`]: the camera's aspect ratio;
//! - [`sensor_info`]: the size of a CR2's raw data, and where the picture lies in it;
//! - [`raw_levels`]: what develops a CR2's raw data, from [`color_data`] and
//!   [`wb_info`].
//!
//! [`MakerNote::lookup`]: super::Reader::lookup
//! [`MakerNote::add_entries`]: super::Reader::add_entries

mod aspect;
mod block;
mod clock;
mod color_data;
mod focus;
mod lens;
mod processing;
mod raw_levels;
mod record;
mod sensor_info;
mod settings;
mod state;
#[cfg(test)]
mod testing;
mod wb_info;

pub(in crate::formats) use block::MakerNote;
pub(in crate::formats) use state::shutter_count;

use std::io::{Read, Seek};

use focus::FocusRecord;
use record::Record;

use crate::containers::tiff::Ifd;
#[cfg(any(test, fuzzing))]
use crate::containers::tiff::{Block, ifd_in};
#[cfg(any(test, fuzzing))]
use crate::datetime::DateTime;
use crate::error::Result;
use crate::formats::makernote::{Picture, fill_missing_offset};
use crate::formats::standard_tags::{self, Standard};
#[cfg(any(test, fuzzing))]
use crate::geometry::Size;
#[cfg(any(test, fuzzing))]
use crate::io::ByteOrder;
use crate::io::Source;
#[cfg(any(test, fuzzing))]
use crate::limits::Limits;
use crate::metadata::Metadata;
#[cfg(any(test, fuzzing))]
use crate::metadata::camera_settings::flash::Flash;
#[cfg(any(test, fuzzing))]
use crate::raw_image::black_levels::BlackLevels;
#[cfg(any(test, fuzzing))]
use crate::raw_image::cfa_pattern::{CfaColor, CfaPattern};
#[cfg(any(test, fuzzing))]
use crate::raw_image::mosaic::Mosaic;
#[cfg(any(test, fuzzing))]
use crate::raw_image::samples::Samples;

/// The Canon MakerNote tag of the record of the camera's settings
/// (CameraSettings): SHORTs, 46 to 73 of them. Every measured MakerNote has it.
const CAMERA_SETTINGS: u16 = 0x0001;

/// The Canon MakerNote tag of the record of the shot (ShotInfo): SHORTs, 34 of them.
/// It has the white balance, the bracketing, the flash compensation, the camera's
/// temperature and the place in a burst.
const SHOT_INFO: u16 = 0x0004;

/// The Canon MakerNote tag that records the owner's name (OwnerName): ASCII
/// text, 32 bytes on every file, empty or [`NO_OWNER`] where no name is set.
const OWNER_NAME: u16 = 0x0009;

/// The Canon MakerNote tag that records the body's serial number
/// (SerialNumber): one LONG. Older bodies write it, and most of them write none
/// in Exif's tag.
const SERIAL_NUMBER: u16 = 0x000C;

/// The Canon MakerNote tag of a record whose layout differs from body to body
/// (CameraInfo): UNDEFINED bytes in a CR3, 1,536 to 4,608 of them. There it is in the
/// timed metadata, and has the shutter count of some bodies.
const CAMERA_INFO: u16 = 0x000D;

/// The Canon MakerNote tag that says how the camera prints its serial number
/// (SerialNumberFormat): one LONG, [`DECIMAL`] on every raw file that has it.
const SERIAL_NUMBER_FORMAT: u16 = 0x0015;

/// The Canon MakerNote tag of the focus record of the oldest bodies (AFInfo): SHORTs, 24
/// to 119 of them, with no length in front.
const AF_INFO: u16 = 0x0012;

/// The Canon MakerNote tag of the focus record (AFInfo2): SHORTs, 40 to 4,419 of them.
/// It has the AF-area mode and the focus areas.
const AF_INFO_2: u16 = 0x0026;

/// The Canon MakerNote tag of the white balances of the PowerShot G9 (WBInfo): 2,048 BYTEs
/// that hold LONGs.
const WB_INFO: u16 = 0x0029;

/// The Canon MakerNote tag of the clock's settings (TimeInfo): four LONGs.
const TIME_INFO: u16 = 0x0035;

/// The Canon MakerNote tag of the focus record of some EOS M bodies and PowerShots
/// (AFInfo3): SHORTs, 49 to 218 of them, laid out as [`AF_INFO_2`] is.
const AF_INFO_3: u16 = 0x003C;

/// The Canon MakerNote tag of the record of the file (FileInfo): SHORTs, 14 to
/// 91 of them. It has the number of an RF lens, the shutter, the white balance
/// bracketing and anti-flicker shooting.
const FILE_INFO: u16 = 0x0093;

/// The Canon MakerNote tag that records the lens's model (LensModel): ASCII
/// text, 64 to 138 bytes with its NULs.
const LENS_MODEL: u16 = 0x0095;

/// The Canon MakerNote tag of the camera's aspect ratio (AspectInfo): five LONGs, with
/// no length in front.
const ASPECT_INFO: u16 = 0x009A;

/// The Canon MakerNote tag of the record of how the picture was processed
/// (ProcessingInfo): SHORTs, 14 to 19 of them. It has the color temperature, the
/// white balance correction, and the Picture Style with its sharpness.
const PROCESSING_INFO: u16 = 0x00A0;

/// The Canon MakerNote tag that records the color space (ColorSpace): one SHORT.
const COLOR_SPACE: u16 = 0x00B4;

/// The Canon MakerNote tag of the record of the sensor (SensorInfo): 17 SHORTs. It has the
/// size of the raw data, and the borders of the picture in it.
const SENSOR_INFO: u16 = 0x00E0;

/// The Canon MakerNote tag of the record of the colors (ColorData): 582 to 1,602 SHORTs in
/// a CR2, or 5,120 UNDEFINED bytes in those of compacts and of some EOS M bodies. It has
/// the levels and the white balance of the raw data, with a version and no length in front.
const COLOR_DATA: u16 = 0x4001;

/// The Canon MakerNote tag of the styles that the photographer's three Picture Styles
/// were made from (PictureStyleUserDef): three SHORTs, with no length in front.
const USER_PICTURE_STYLES: u16 = 0x4008;

/// The Canon MakerNote tag of AF Microadjustment (AFMicroAdj): 5 or 11 LONGs.
const AF_MICRO_ADJ: u16 = 0x4013;

/// The Canon MakerNote tag of the lens corrections that the camera made
/// (VignettingCorr2): LONGs, 6 to 11 of them.
const VIGNETTING_CORR_2: u16 = 0x4016;

/// The Canon MakerNote tag of the record of the light and the noise (LightingOpt):
/// LONGs, 3 to 16 of them. EOS bodies write it since the 7D. It has the Auto Lighting
/// Optimizer, Highlight tone priority, the noise reductions, the Digital Lens
/// Optimizer and Dual Pixel RAW.
const LIGHTING_OPT: u16 = 0x4018;

/// The Canon MakerNote tag of the multiple exposure (MultiExp): five LONGs.
const MULTI_EXP: u16 = 0x4021;

/// The Canon MakerNote tag of HDR Mode (HDRInfo): LONGs, 9 to 12 of them.
const HDR_INFO: u16 = 0x4025;

/// The Canon MakerNote tag of focus bracketing (FocusBracketingInfo): nine LONGs. Only
/// bodies that offer it write it.
const FOCUS_BRACKETING_INFO: u16 = 0x4053;

/// The Canon MakerNote tag of how the camera was held (LevelInfo): ten LONGs. Three
/// recent bodies write it.
const LEVEL_INFO: u16 = 0x4059;

/// What a body of the EOS 350D's and 400D's time writes as the owner's name where none
/// is set: five public CR2 files and a JPEG, of five model names, hold it.
const NO_OWNER: &str = "unknown";

/// What a body writes as the lens's model where it does not know the lens's range: one of
/// the 138 public CR2 files, of the EOS Kiss F, holds it.
const NO_LENS_MODEL: &str = "1-65535mm";

/// The code of [`SERIAL_NUMBER_FORMAT`] for a serial number printed as a
/// decimal number.
const DECIMAL: u32 = 0xA000_0000;

/// The rules of the tags this reader reads: each tag's number, from the
/// constants above, and the type and count that Canon writes its value in on every
/// file checked (ADR011). A record has any count, since a newer body writes more
/// numbers at its end.
mod rules {
    use crate::containers::tiff::{FieldType, Held, Rule, Text};

    const BYTE: &[FieldType] = &[FieldType::Byte];
    const SHORT: &[FieldType] = &[FieldType::Short];
    const LONG: &[FieldType] = &[FieldType::Long];
    const ASCII: &[FieldType] = &[FieldType::Ascii];
    const UNDEFINED: &[FieldType] = &[FieldType::Undefined];

    pub(super) const CAMERA_SETTINGS: Rule<Vec<u32>> = Rule::new(super::CAMERA_SETTINGS, SHORT);
    pub(super) const SHOT_INFO: Rule<Vec<u32>> = Rule::new(super::SHOT_INFO, SHORT);
    pub(super) const AF_INFO: Rule<Vec<u32>> = Rule::new(super::AF_INFO, SHORT);
    pub(super) const AF_INFO_2: Rule<Vec<u32>> = Rule::new(super::AF_INFO_2, SHORT);
    pub(super) const WB_INFO: Rule<Vec<u8>> = Rule::new(super::WB_INFO, BYTE);
    pub(super) const TIME_INFO: Rule<Vec<u32>> = Rule::new(super::TIME_INFO, LONG);
    pub(super) const AF_INFO_3: Rule<Vec<u32>> = Rule::new(super::AF_INFO_3, SHORT);
    pub(super) const FILE_INFO: Rule<Vec<u32>> = Rule::new(super::FILE_INFO, SHORT);
    pub(super) const ASPECT_INFO: Rule<[u32; 5]> = Rule::new(super::ASPECT_INFO, LONG);
    pub(super) const PROCESSING_INFO: Rule<Vec<u32>> = Rule::new(super::PROCESSING_INFO, SHORT);
    pub(super) const COLOR_SPACE: Held<[u32; 1]> = Held::new(super::COLOR_SPACE, SHORT);
    pub(super) const SENSOR_INFO: Rule<Vec<u32>> = Rule::new(super::SENSOR_INFO, SHORT);
    pub(super) const COLOR_DATA: Rule<Vec<u32>> = Rule::new(super::COLOR_DATA, SHORT);
    /// The same record, as the bodies write it that store it as bytes.
    pub(super) const COLOR_DATA_BYTES: Rule<Vec<u8>> = Rule::new(super::COLOR_DATA, UNDEFINED);
    pub(super) const USER_PICTURE_STYLES: Rule<[u32; 3]> =
        Rule::new(super::USER_PICTURE_STYLES, SHORT);
    pub(super) const AF_MICRO_ADJ: Rule<Vec<u32>> = Rule::new(super::AF_MICRO_ADJ, LONG);
    pub(super) const VIGNETTING_CORR_2: Rule<Vec<u32>> = Rule::new(super::VIGNETTING_CORR_2, LONG);
    pub(super) const LIGHTING_OPT: Rule<Vec<u32>> = Rule::new(super::LIGHTING_OPT, LONG);
    pub(super) const MULTI_EXP: Rule<Vec<u32>> = Rule::new(super::MULTI_EXP, LONG);
    pub(super) const HDR_INFO: Rule<Vec<u32>> = Rule::new(super::HDR_INFO, LONG);
    pub(super) const FOCUS_BRACKETING_INFO: Rule<Vec<u32>> =
        Rule::new(super::FOCUS_BRACKETING_INFO, LONG);
    pub(super) const LEVEL_INFO: Rule<Vec<u32>> = Rule::new(super::LEVEL_INFO, LONG);
    pub(super) const OWNER_NAME: Rule<Text> = Rule::new(super::OWNER_NAME, ASCII);
    pub(super) const LENS_MODEL: Rule<Text> = Rule::new(super::LENS_MODEL, ASCII);
    pub(super) const SERIAL_NUMBER: Held<[u32; 1]> = Held::new(super::SERIAL_NUMBER, LONG);
    pub(super) const SERIAL_NUMBER_FORMAT: Held<[u32; 1]> =
        Held::new(super::SERIAL_NUMBER_FORMAT, LONG);
}

/// The metadata of the file whose Canon MakerNote is the directory `ifd`: the
/// metadata of `standard`, what the standard tags gave, with what the MakerNote
/// records that they lack. `picture` says what kind of picture the file holds:
///
/// - **the serial number**, where Exif has none ([`serial_number`]);
/// - **the owner's name**, where Exif has none ([`owner_name`]);
/// - **the lens's model**, where Exif has none ([`lens_model`]);
/// - **the lens's focal lengths**, where Exif gives no value of its range
///   ([`lens::range`]);
/// - **the lens's identifier**, which no standard tag records
///   ([`lens::identifier`]);
/// - **how the camera was set** ([`settings::camera_settings`]). In a raw file, and in
///   a DNG made from one, the MakerNote names the color space that Exif calls
///   uncalibrated: a CR3 has no Interoperability IFD, and a CR2's has the index of
///   sRGB whatever the color space. In a picture file Exif's word stands, since a
///   program that changed the picture may have written it;
/// - **the raw size**, in a raw file and in a DNG made from one
///   ([`settings::raw_image_size`]), and **the JPEG quality**, in a picture file
///   ([`settings::jpeg_quality`]);
/// - **daylight saving time** ([`clock::daylight_saving_time`]), and **the offset from
///   UTC** of the capture time and of the digitized time, each where Exif has none
///   ([`clock::offset`]);
/// - **the AF-area mode**, from the focus record ([`FocusRecord::area_mode`]). The oldest
///   bodies' has none;
/// - **the focus points**, from the same record ([`FocusRecord::focus_points`]);
/// - **how the camera processed the picture** ([`processing::processing`]);
/// - **the state the camera was in** ([`state::camera_state`]), such as its
///   temperature;
/// - **the image area** ([`aspect::image_area`]). A MakerNote with no AspectInfo is of a
///   body with no ratio to set, whose picture has the format of the sensor. One that
///   cannot be read may have named a crop, and gives none;
/// - **the crop of the aspect ratio** ([`aspect::crop`]), in a raw file alone. The
///   camera cuts a JPEG to the ratio itself, and a DNG's own tags say what a
///   converter kept.
///
/// The MakerNote gives nothing when it has no sound [`CAMERA_SETTINGS`]
/// ([`Record::read`]). Every measured MakerNote that is where the camera wrote it has a
/// sound one. A program had moved that of one JPEG of mine and left the offsets as they
/// were, so they lead to other bytes, and the owner's name is not text. The check keeps such
/// values out. It also keeps out what another maker's MakerNote would give under
/// Canon's Make.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn metadata<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    standard: Standard,
    picture: Picture,
) -> Result<Metadata> {
    let Standard {
        mut metadata,
        exif_is_uncalibrated,
        ..
    } = standard;
    let Some(settings) = Record::read(src, ifd, rules::CAMERA_SETTINGS)? else {
        return Ok(metadata);
    };
    let file_info = Record::read(src, ifd, rules::FILE_INFO)?;
    let shot_info = Record::read(src, ifd, rules::SHOT_INFO)?;
    let camera = &mut metadata.camera;
    if camera.serial_number.is_none() {
        camera.serial_number = serial_number(ifd);
    }
    if camera.owner_name.is_none() {
        camera.owner_name = owner_name(src, ifd)?;
    }
    if metadata.lens.recorded_model.is_none() {
        metadata.lens.recorded_model = lens_model(src, ifd)?;
    }
    if !metadata.lens.has_range() {
        metadata.lens.set_range(lens::range(&settings));
    }
    metadata.lens.identifier = lens::identifier(&settings, file_info.as_ref());
    // In a picture file, a program may have written Exif's word.
    let unnamed_color_space = exif_is_uncalibrated
        && metadata.camera_settings.color_space.is_none()
        && picture != Picture::Rendered;
    metadata.camera_settings = settings::camera_settings(
        src,
        ifd,
        metadata.camera_settings,
        &settings,
        shot_info.as_ref(),
        file_info.as_ref(),
        unnamed_color_space,
    )?;
    metadata.camera_settings.raw_image_size = settings::raw_image_size(&settings, picture);
    metadata.camera_settings.jpeg_quality = settings::jpeg_quality(&settings, picture);
    if let Some(time_info) = Record::read(src, ifd, rules::TIME_INFO)? {
        metadata.camera_settings.daylight_saving_time = clock::daylight_saving_time(&time_info);
        if let Some(offset) = clock::offset(&time_info) {
            fill_missing_offset(&mut metadata, offset);
        }
    }
    let focus_record = FocusRecord::read(src, ifd)?;
    if let Some(record) = focus_record {
        metadata.camera_settings.focus_area_mode = record.area_mode();
        metadata.focus_points = record.focus_points(shot_info.as_ref(), metadata.image_size);
    }
    let release_mode = metadata.camera_settings.release_mode;
    metadata.camera_state = state::camera_state(src, ifd, shot_info.as_ref(), release_mode)?;
    metadata.camera_settings = processing::processing(
        src,
        ifd,
        metadata.camera_settings,
        &settings,
        file_info.as_ref(),
        metadata.camera.recorded_model.as_deref(),
    )?;
    let sensor = metadata.camera.body_facts().sensor;
    if let Some(info) = ifd.get(src, rules::ASPECT_INFO)? {
        metadata.camera_settings.image_area = aspect::image_area(info, sensor, picture);
        metadata.aspect_crop = metadata
            .image_size
            .filter(|_| picture == Picture::Raw)
            .and_then(|image_size| aspect::crop(info, image_size));
    } else if !ifd.records(ASPECT_INFO) {
        // A body with no ratio to set, whose pictures are of the whole sensor.
        metadata.camera_settings.image_area = sensor;
    }
    Ok(metadata)
}

/// The owner's name that `ifd` records, read by the rule of every text
/// ([`standard_tags::text`]). `None` for [`NO_OWNER`].
///
/// # Errors
///
/// `Io` when the reader fails.
fn owner_name<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<String>> {
    let name = standard_tags::text(src, ifd, rules::OWNER_NAME)?;
    Ok(name.filter(|name| name != NO_OWNER))
}

/// The lens's model that `ifd` records, read by the rule of every lens model
/// ([`standard_tags::lens_model`]). `None` for [`NO_LENS_MODEL`].
///
/// # Errors
///
/// `Io` when the reader fails.
fn lens_model<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<String>> {
    let model = standard_tags::lens_model(src, ifd, rules::LENS_MODEL)?;
    Ok(model.filter(|model| model != NO_LENS_MODEL))
}

/// The body's serial number that `ifd` records, as a decimal number with no zeros
/// in front: the file does not say how many digits the body's own has.
///
/// `None` when the tag is missing or breaks its rule, for 0, and where
/// [`SERIAL_NUMBER_FORMAT`] does not say [`DECIMAL`]. It does on every public raw file
/// whose serial number is in the MakerNote alone, so a file without it is not known to
/// print the number so.
fn serial_number(ifd: &Ifd) -> Option<String> {
    let [number] = ifd.held(rules::SERIAL_NUMBER)?;
    let decimal = ifd.held(rules::SERIAL_NUMBER_FORMAT) == Some([DECIMAL]);
    (decimal && number != 0).then(|| number.to_string())
}

/// Reads `data` as the fuzz target of this reader does: as what follows the header
/// in a CR3's `CMT3` box, the directory and its values, little-endian, with offsets
/// that count from the header. The standard tags gave a flash, the size of a
/// picture and a capture time with no offset from UTC, so that what depends on them is read
/// too. `None` when `data` holds no directory.
///
/// What a CR2's MakerNote says of its raw data is read as well: the size, and the levels and
/// the gains of two small mosaics, one of each pattern that Canon has, of 12 and of 14 bits.
///
/// Reading bytes in memory never fails.
#[cfg(any(test, fuzzing))]
pub(in crate::formats) fn fuzz(data: &[u8]) -> Option<Metadata> {
    /// The length of the header, where the first byte of `data` stood.
    const HEADER: u64 = 8;
    let mut src = Source::new(std::io::Cursor::new(data)).expect("bytes in memory have a length");
    let block = Block::moved(HEADER, 0..src.len());
    let limits = Limits::default();
    let ifd = ifd_in(&mut src, &block, HEADER, ByteOrder::Little, &limits)
        .expect("bytes in memory are read")
        .ok()?;
    let mut standard = Standard {
        exif_is_uncalibrated: true,
        ..Standard::default()
    };
    standard.metadata.camera_settings.flash = Some(Flash::not_fired());
    standard.metadata.image_size = Some(Size {
        width: 6000,
        height: 4000,
    });
    standard.metadata.capture_time = DateTime::new(2024, 5, 1, 10, 20, 30).ok();
    let info = sensor_info::read(&mut src, &ifd).expect("bytes in memory are read");
    if let Some((size, picture)) = info.and_then(|info| Some((info.size, info.picture?))) {
        assert!(picture.fits_inside(size));
    }
    let patterns = {
        use CfaColor::{Blue, Green, Red};
        [
            (12, [Red, Green, Green, Blue]),
            (14, [Green, Blue, Red, Green]),
        ]
    };
    for (bit_depth, colors) in patterns {
        let size = Size {
            width: 2,
            height: 2,
        };
        let pattern = CfaPattern::new(size, &colors).expect("a pattern of 2 by 2");
        let mut mosaic = Mosaic::new(size, Samples::U16(vec![0; 4]), bit_depth, pattern)
            .expect("four samples of zero");
        raw_levels::set_levels(&mut src, &ifd, &mut mosaic).expect("bytes in memory are read");
        let largest = f32::from((1_u16 << bit_depth) - 1);
        let levels = mosaic.black_levels().map_or(&[][..], BlackLevels::levels);
        assert!(levels.iter().all(|&level| level <= largest));
    }
    let metadata = metadata(&mut src, &ifd, standard, Picture::Raw);
    Some(metadata.expect("bytes in memory are read"))
}

#[cfg(test)]
mod tests;
