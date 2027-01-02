// SPDX-License-Identifier: GPL-3.0-or-later

//! The metadata reader that the TIFF-based formats share: it reads what the
//! camera recorded about a picture from the standard TIFF and Exif tags.
//!
//! Cameras of every maker record the same facts in the same standard tags.
//! So [`read`] reads them once, over the tree, for every format, and a
//! format adds only what its own structures record and the standard tags
//! lack (ADR011). The JPEG reader shares it too, over the tree of a JPEG
//! file's Exif segment, and then decides the sizes itself (ADR014). A CR3 has no
//! tree. Its directories go to [`read_directories`], which reads the same tags.
//!
//! [`read`] reads, by IFD:
//!
//! - from IFD0, the camera's make and model, the software and the
//!   orientation;
//! - from the Exif IFD, the body's serial number and its owner, the capture
//!   time ([`capture_time`]), the digitized time ([`digitized_time`]), the
//!   exposure ([`exposure`]) and the lens ([`lens`]);
//! - from the Exif IFD, with the Interoperability IFD, the camera settings
//!   Exif records ([`camera_settings`]);
//! - from IFD0 and the Exif IFD, who made the picture ([`authorship`]);
//! - from the GPS IFD, where the picture was taken ([`location`]);
//! - from the IFD of the raw data, the raw size, the image size, the raw
//!   bit depth and, for an uncompressed raw, its compression; and for the
//!   MakerNote readers, how the raw data is stored ([`raw_data`],
//!   [`RawStorage`]).
//!
//! A DNG may keep the Exif IFD's tags in IFD0, and [`read_dng`] reads them in
//! both. For it, "the Exif IFD" stands for the two together, here and in the
//! files of the folder.
//!
//! Beside [`read`], [`exif_pixel_dimensions`] reads the Exif IFD's two
//! size tags. They go to the test that tells a TIFF picture from a raw
//! file, and into the metadata of a CR3 alone.
//!
//! Each tag's type and count are its rule, in [`rules`], checked before
//! anything is read ([`Ifd::get`]). Every name and serial number is read by
//! one rule ([`text`]); the description and the comment are free text,
//! without its 255-byte limit. A damaged value costs only itself. A tag that is missing,
//! breaks its rule or cannot be read, such as one over the cap on one
//! value, gives `None` for its own value. Every other value is still read,
//! and the file still opens. Only a failure of the reader is an error.
//! Every offset and length is checked before it is used, so no input makes
//! the reader panic ([`Source`], ADR008).
//!
//! What each tag is, and where its standard defines it, is in
//! `docs/formats/tag-names.md`, sections 3 to 6. What the cameras write in
//! it is in the format notes: `docs/formats/nef/makernote-and-metadata.md`,
//! section 8, `docs/formats/arw/makernote-and-metadata.md`, section 9, and
//! `docs/formats/jpeg/container-and-metadata.md`, section 4. A sample cited
//! here by number is the file of that number on raw.pixls.us.
//!
//! The parts in files of their own, in this module's folder:
//!
//! - [`times`]: the capture time and the digitized time;
//! - [`exposure`](mod@exposure): the exposure;
//! - [`lens`](mod@lens): the lens;
//! - [`settings`]: the camera settings;
//! - [`authorship`](mod@authorship): who made the picture, and what they
//!   wrote about it;
//! - [`location`](mod@location): where the picture was taken;
//! - [`raw_data`](mod@raw_data): the raw data's size, default crop, bit
//!   depth and storage.
//!
//! [`exposure`]: exposure::exposure
//! [`lens`]: lens::lens
//! [`authorship`]: authorship::authorship
//! [`location`]: location::location
//! [`raw_data`]: raw_data::raw_data

mod authorship;
mod exposure;
mod lens;
mod location;
mod raw_data;
mod settings;
#[cfg(test)]
mod testing;
mod times;

pub(crate) use lens::lens_model;
pub(crate) use raw_data::{Candidate, RawSize, active_area, crop, dng_crop, sized_raw_directory};

use std::borrow::Cow;
use std::io::{Read, Seek};

use authorship::authorship;
use exposure::exposure;
use lens::lens;
use location::location;
use raw_data::{RawData, dng_raw_data, raw_data};
use settings::camera_settings;
use times::{capture_time, digitized_time};

use crate::containers::tiff::tags::COLOR_SPACE;
use crate::containers::tiff::{Ifd, Link, Rule, Text, Tree};
use crate::error::Result;
use crate::formats::preview_finder;
use crate::formats::raw_decoder::RawDirectory;
use crate::geometry::{Rectangle, Size};
use crate::io::Source;
use crate::metadata::Metadata;
use crate::metadata::camera::Camera;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::image_quality::RawCompression;
use crate::metadata::camera_state::CameraState;
use crate::metadata::exposure::Exposure;
use crate::metadata::lens::Lens;
use crate::metadata::menu_settings::MenuSettings;
use crate::orientation::Orientation;
use crate::text::clean_lossy;

/// The rules of the standard tags this reader reads: each tag's number,
/// from [`tags`](crate::containers::tiff::tags), and the types and count its
/// value must have to be read (ADR011). [`Ifd::get`] and [`Ifd::held`] read
/// them.
///
/// A [`First`] rule reads a tag's first value alone, whatever the count:
/// the rules of the ISO, of the raw size and of the exposure's fractions.
/// IFD is a LONG under another name. The default crop's two tags each have
/// two rules, for the two forms the DNG specification allows them.
///
/// [`First`]: crate::containers::tiff::First
mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, First, Held, Rule, Text};
    use crate::rational::{Rational, SignedRational};

    /// Text Exif 3.1 gives as "ASCII or UTF-8".
    const ASCII_OR_UTF8: &[FieldType] = &[FieldType::Ascii, FieldType::Utf8];
    /// Text Exif gives as ASCII alone.
    const ASCII: &[FieldType] = &[FieldType::Ascii];
    /// One number of a tag Exif gives as SHORT or LONG, IFD taken as a LONG.
    const NUMBER: &[FieldType] = &[FieldType::Short, FieldType::Long, FieldType::Ifd];
    const SHORT: &[FieldType] = &[FieldType::Short];
    /// One number its standard gives as SHORT or LONG: a strip's byte
    /// count in TIFF 6.0, a pixel dimension in Exif.
    const SHORT_OR_LONG: &[FieldType] = &[FieldType::Short, FieldType::Long];
    const RATIONAL: &[FieldType] = &[FieldType::Rational];

    // IFD0.
    pub(super) const MAKE: Rule<Text> = Rule::new(tags::MAKE, ASCII_OR_UTF8);
    pub(super) const MODEL: Rule<Text> = Rule::new(tags::MODEL, ASCII_OR_UTF8);
    pub(super) const SOFTWARE: Rule<Text> = Rule::new(tags::SOFTWARE, ASCII_OR_UTF8);
    pub(super) const ARTIST: Rule<Text> = Rule::new(tags::ARTIST, ASCII_OR_UTF8);
    pub(super) const COPYRIGHT: Rule<Text> = Rule::new(tags::COPYRIGHT, ASCII_OR_UTF8);
    pub(super) const IMAGE_DESCRIPTION: Rule<Text> =
        Rule::new(tags::IMAGE_DESCRIPTION, ASCII_OR_UTF8);

    // The Exif IFD.
    pub(super) const BODY_SERIAL_NUMBER: Rule<Text> = Rule::new(tags::BODY_SERIAL_NUMBER, ASCII);
    pub(super) const CAMERA_OWNER_NAME: Rule<Text> =
        Rule::new(tags::CAMERA_OWNER_NAME, ASCII_OR_UTF8);
    pub(super) const PHOTOGRAPHER: Rule<Text> = Rule::new(tags::PHOTOGRAPHER, ASCII_OR_UTF8);
    pub(super) const IMAGE_EDITOR: Rule<Text> = Rule::new(tags::IMAGE_EDITOR, ASCII_OR_UTF8);
    pub(super) const IMAGE_TITLE: Rule<Text> = Rule::new(tags::IMAGE_TITLE, ASCII_OR_UTF8);
    pub(super) const USER_COMMENT: Rule<Vec<u8>> =
        Rule::new(tags::USER_COMMENT, &[FieldType::Undefined]);
    pub(super) const DATE_TIME_ORIGINAL: Rule<Text> = Rule::new(tags::DATE_TIME_ORIGINAL, ASCII);
    pub(super) const SUB_SEC_TIME_ORIGINAL: Rule<Text> =
        Rule::new(tags::SUB_SEC_TIME_ORIGINAL, ASCII);
    pub(super) const OFFSET_TIME_ORIGINAL: Rule<Text> =
        Rule::new(tags::OFFSET_TIME_ORIGINAL, ASCII);
    pub(super) const DATE_TIME_DIGITIZED: Rule<Text> = Rule::new(tags::DATE_TIME_DIGITIZED, ASCII);
    pub(super) const SUB_SEC_TIME_DIGITIZED: Rule<Text> =
        Rule::new(tags::SUB_SEC_TIME_DIGITIZED, ASCII);
    pub(super) const OFFSET_TIME_DIGITIZED: Rule<Text> =
        Rule::new(tags::OFFSET_TIME_DIGITIZED, ASCII);
    pub(super) const PHOTOGRAPHIC_SENSITIVITY: Rule<First<u32>> =
        Rule::new(tags::PHOTOGRAPHIC_SENSITIVITY, NUMBER);
    pub(super) const RECOMMENDED_EXPOSURE_INDEX: Rule<First<u32>> =
        Rule::new(tags::RECOMMENDED_EXPOSURE_INDEX, NUMBER);
    pub(super) const ISO_SPEED: Rule<First<u32>> = Rule::new(tags::ISO_SPEED, NUMBER);
    pub(super) const EXPOSURE_TIME: Rule<First<Rational>> =
        Rule::new(tags::EXPOSURE_TIME, RATIONAL);
    pub(super) const F_NUMBER: Rule<First<Rational>> = Rule::new(tags::F_NUMBER, RATIONAL);
    pub(super) const FOCAL_LENGTH: Rule<First<Rational>> = Rule::new(tags::FOCAL_LENGTH, RATIONAL);
    pub(super) const SUBJECT_DISTANCE: Rule<First<Rational>> =
        Rule::new(tags::SUBJECT_DISTANCE, RATIONAL);
    pub(super) const EXPOSURE_BIAS_VALUE: Rule<First<SignedRational>> =
        Rule::new(tags::EXPOSURE_BIAS_VALUE, &[FieldType::SRational]);
    pub(super) const FOCAL_LENGTH_IN_35MM_FILM: Held<[u32; 1]> =
        Held::new(tags::FOCAL_LENGTH_IN_35MM_FILM, SHORT);
    pub(super) const LENS_MAKE: Rule<Text> = Rule::new(tags::LENS_MAKE, ASCII_OR_UTF8);
    pub(super) const LENS_MODEL: Rule<Text> = Rule::new(tags::LENS_MODEL, ASCII_OR_UTF8);
    pub(super) const LENS_SERIAL_NUMBER: Rule<Text> = Rule::new(tags::LENS_SERIAL_NUMBER, ASCII);
    pub(super) const LENS_SPECIFICATION: Rule<[Rational; 4]> =
        Rule::new(tags::LENS_SPECIFICATION, RATIONAL);
    pub(super) const EXPOSURE_PROGRAM: Held<[u32; 1]> = Held::new(tags::EXPOSURE_PROGRAM, SHORT);
    pub(super) const METERING_MODE: Held<[u32; 1]> = Held::new(tags::METERING_MODE, SHORT);
    pub(super) const FLASH: Held<[u32; 1]> = Held::new(tags::FLASH, SHORT);
    pub(super) const EXPOSURE_MODE: Held<[u32; 1]> = Held::new(tags::EXPOSURE_MODE, SHORT);
    pub(super) const WHITE_BALANCE: Held<[u32; 1]> = Held::new(tags::WHITE_BALANCE, SHORT);
    pub(super) const LIGHT_SOURCE: Held<[u32; 1]> = Held::new(tags::LIGHT_SOURCE, SHORT);
    pub(super) const COLOR_SPACE: Held<[u32; 1]> = Held::new(tags::COLOR_SPACE, SHORT);
    pub(super) const CUSTOM_RENDERED: Held<[u32; 1]> = Held::new(tags::CUSTOM_RENDERED, SHORT);
    pub(super) const SCENE_CAPTURE_TYPE: Held<[u32; 1]> =
        Held::new(tags::SCENE_CAPTURE_TYPE, SHORT);
    pub(super) const GAIN_CONTROL: Held<[u32; 1]> = Held::new(tags::GAIN_CONTROL, SHORT);
    pub(super) const CONTRAST: Held<[u32; 1]> = Held::new(tags::CONTRAST, SHORT);
    pub(super) const SATURATION: Held<[u32; 1]> = Held::new(tags::SATURATION, SHORT);
    pub(super) const SHARPNESS: Held<[u32; 1]> = Held::new(tags::SHARPNESS, SHORT);
    pub(super) const PIXEL_X_DIMENSION: Held<[u32; 1]> =
        Held::new(tags::PIXEL_X_DIMENSION, SHORT_OR_LONG);
    pub(super) const PIXEL_Y_DIMENSION: Held<[u32; 1]> =
        Held::new(tags::PIXEL_Y_DIMENSION, SHORT_OR_LONG);

    // The Interoperability IFD.
    pub(super) const INTEROP_INDEX: Rule<Text> = Rule::new(tags::INTEROP_INDEX, ASCII);

    // The GPS IFD.
    pub(super) const GPS_LATITUDE_REF: Rule<Text> = Rule::new(tags::GPS_LATITUDE_REF, ASCII);
    pub(super) const GPS_LATITUDE: Rule<[Rational; 3]> = Rule::new(tags::GPS_LATITUDE, RATIONAL);
    pub(super) const GPS_LONGITUDE_REF: Rule<Text> = Rule::new(tags::GPS_LONGITUDE_REF, ASCII);
    pub(super) const GPS_LONGITUDE: Rule<[Rational; 3]> = Rule::new(tags::GPS_LONGITUDE, RATIONAL);
    pub(super) const GPS_ALTITUDE_REF: Held<[u8; 1]> =
        Held::new(tags::GPS_ALTITUDE_REF, &[FieldType::Byte]);
    pub(super) const GPS_ALTITUDE: Rule<[Rational; 1]> = Rule::new(tags::GPS_ALTITUDE, RATIONAL);
    pub(super) const GPS_DATE_STAMP: Rule<Text> = Rule::new(tags::GPS_DATE_STAMP, ASCII);
    pub(super) const GPS_TIME_STAMP: Rule<[Rational; 3]> =
        Rule::new(tags::GPS_TIME_STAMP, RATIONAL);
    pub(super) const GPS_IMG_DIRECTION_REF: Rule<Text> =
        Rule::new(tags::GPS_IMG_DIRECTION_REF, ASCII);
    pub(super) const GPS_IMG_DIRECTION: Rule<[Rational; 1]> =
        Rule::new(tags::GPS_IMG_DIRECTION, RATIONAL);
    pub(super) const GPS_MAP_DATUM: Rule<Text> = Rule::new(tags::GPS_MAP_DATUM, ASCII);

    // The IFD of the raw data.
    pub(super) const IMAGE_WIDTH: Rule<First<u32>> = Rule::new(tags::IMAGE_WIDTH, NUMBER);
    pub(super) const IMAGE_LENGTH: Rule<First<u32>> = Rule::new(tags::IMAGE_LENGTH, NUMBER);
    pub(super) const DEFAULT_CROP_ORIGIN: Rule<[u32; 2]> =
        Rule::new(tags::DEFAULT_CROP_ORIGIN, NUMBER);
    pub(super) const DEFAULT_CROP_ORIGIN_FRACTIONS: Rule<[Rational; 2]> =
        Rule::new(tags::DEFAULT_CROP_ORIGIN, RATIONAL);
    pub(super) const DEFAULT_CROP_SIZE: Rule<[u32; 2]> = Rule::new(tags::DEFAULT_CROP_SIZE, NUMBER);
    pub(super) const DEFAULT_CROP_SIZE_FRACTIONS: Rule<[Rational; 2]> =
        Rule::new(tags::DEFAULT_CROP_SIZE, RATIONAL);
    pub(super) const ACTIVE_AREA: Rule<[u32; 4]> = Rule::new(tags::ACTIVE_AREA, NUMBER);
    pub(super) const BITS_PER_SAMPLE: Held<[u32; 1]> = Held::new(tags::BITS_PER_SAMPLE, SHORT);
    pub(super) const COMPRESSION: Held<[u32; 1]> = Held::new(tags::COMPRESSION, SHORT_OR_LONG);
    pub(super) const STRIP_BYTE_COUNTS: Held<[u32; 1]> =
        Held::new(tags::STRIP_BYTE_COUNTS, SHORT_OR_LONG);
}

/// The longest text, in bytes as stored, that is taken for a value rather
/// than for damage.
///
/// The longest text value measured on the public sample files is 65 bytes,
/// a lens model. A text longer than this is not a name or a serial number
/// a camera wrote.
const MAX_TEXT_LEN: usize = 255;

/// What [`read`] reads from the standard tags: the metadata, and four
/// facts that a format's own structures need. They say which crop the
/// standard tags recorded, whether they recorded the color space, how the
/// raw data is stored, and which IFDs describe it.
///
/// The standard tags come first (ADR011). A format's own crop, such as
/// Nikon's crop area, may replace the raw size the image size otherwise
/// falls back on, but never a default crop. Comparing the image size with
/// the raw size cannot tell the two apart, since a default crop may cover
/// the whole raw. A format's own color space, such as the one in Nikon's
/// MakerNote, may stand in only where the Exif IFD holds no ColorSpace. A
/// ColorSpace that gives none, such as a program's "uncalibrated", is still
/// Exif's word, and a MakerNote the program left behind may describe a
/// picture that is no longer there. The color space `None` cannot tell the
/// two apart.
#[derive(Debug, Default)]
pub(crate) struct Standard {
    /// The metadata, every value of it from the standard tags.
    pub(crate) metadata: Metadata,
    /// The raw IFD's default crop, whose size the image size then is;
    /// `None` when the image size is the raw size, or there is none.
    pub(crate) default_crop: Option<Rectangle>,
    /// Whether the Exif IFD keeps a ColorSpace entry, of any known type and
    /// any count, whether or not it gives a color space. One in a DNG's IFD0
    /// counts too: it is Exif's word as well. `false` when there
    /// is no Exif IFD, and when the IFD's reader skipped the entry as
    /// damaged ([`Ifd::entry`]), so that the MakerNote may stand in.
    pub(crate) exif_records_color_space: bool,
    /// Whether Exif's ColorSpace says "uncalibrated", whether or not the
    /// Interoperability IFD says which color space that is. In a Canon raw file it
    /// does not, and Canon's MakerNote may.
    pub(crate) exif_is_uncalibrated: bool,
    /// How the raw data is stored, as the IFD that gives the raw size
    /// records it; empty when there is no raw size. A maker's MakerNote
    /// reader reads its raw compression from it, since the codes beyond
    /// TIFF 6.0's are each maker's own.
    pub(crate) raw_storage: RawStorage,
    /// The IFDs that describe the raw data, for its decoder: the one that
    /// gives the raw size, then those of a DNG's other raw frames. Empty when
    /// there is no raw size.
    pub(crate) raw_directories: Vec<RawDirectory>,
}

/// How a file's raw data is stored, as the IFD that holds it records it
/// it. The MakerNote readers read a raw compression from it: a code beyond
/// TIFF 6.0's 1, uncompressed, is a maker's own. Sony's 32767 holds three
/// layouts, which the size of the data and a tag of Sony's own tell apart
/// (`docs/formats/arw/raw-data.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RawStorage {
    /// The IFD's Compression, when it is one SHORT or LONG. TIFF 6.0 gives
    /// it the type SHORT, and the Coolpix A1000 writes a LONG.
    pub(crate) compression: Option<u32>,
    /// How many bytes the raw data takes when it is one strip: the IFD's
    /// StripByteCounts, when it is one SHORT or LONG. `None` for data in
    /// several strips or in tiles, whose counts may lie outside what
    /// opening a file reads: no maker's code needs them.
    pub(crate) strip_bytes: Option<u32>,
    /// The IFD's SonyRawFileType, when it is one SHORT. Only Sony's files have
    /// it, and only Sony's reader asks for it.
    pub(crate) sony_raw_file_type: Option<u32>,
}

/// The directories that hold the standard tags, wherever a file keeps them:
/// reached from IFD0 in a TIFF structure, or each in a box of its own in a CR3.
/// One that the file does not have, or that cannot be read, is `None`, and costs
/// its own values alone.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Directories<'a> {
    /// IFD0. A [`Tree`] always has one, and a damaged CR3 may not.
    pub(crate) ifd0: Option<&'a Ifd>,
    /// The Exif IFD, or what stands for it.
    pub(crate) exif: Option<&'a Ifd>,
    /// The Interoperability IFD.
    pub(crate) interop: Option<&'a Ifd>,
    /// The GPS IFD.
    pub(crate) gps: Option<&'a Ifd>,
}

impl<'a> Directories<'a> {
    /// Those of the TIFF structure `tree`.
    pub(crate) fn of_tree(tree: &'a Tree) -> Self {
        Self {
            ifd0: Some(tree.ifd0()),
            exif: tree.exif(),
            interop: tree.interop(),
            gps: tree.gps(),
        }
    }
}

/// Reads the metadata that `tree` records, the IFDs of a TIFF-based file
/// in `src` or of a JPEG file's Exif segment ([`Standard`]).
///
/// The software is IFD0's Software, as written and cleaned by [`text`]: a
/// camera's firmware version, or the name of the program that last wrote
/// the file. The
/// owner is the Exif CameraOwnerName, a fact of the camera beside its
/// serial number. The orientation is the preview finder's
/// ([`preview_finder::orientation`]). The raw bit depth, and the raw
/// compression when the data is uncompressed, are the raw data's
/// ([`raw_data`]). A file without an Exif IFD has no capture or digitized
/// time, serial number, owner, exposure, lens or camera settings other than
/// those two, and a file without a GPS IFD has no location.
///
/// # Errors
///
/// `Io` when the reader fails.
///
/// [`raw_data`]: raw_data::raw_data
pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<Standard> {
    read_raw(src, tree, None, None)
}

/// [`read`] of a raw file whose format has a rule of its own for the size of
/// its raw data, `raw_size`, or none, and whose private directory is `private`.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn read_raw<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    raw_size: Option<RawSize<R>>,
    private: Option<&Ifd>,
) -> Result<Standard> {
    read_with(src, Directories::of_tree(tree), |src| {
        raw_data(src, tree, raw_size, private)
    })
}

/// [`read`] of a DNG, whose own tags say which IFDs hold the raw data: `raw`,
/// in its order, each with how the walk reached it. One that gives no size is
/// passed over, so that a damaged one hides no other. The first of the others
/// gives the raw size and the crop, which counts from the corner of its active
/// area ([`dng_raw_data`]). Of those after it, only the size is read here. Their
/// crops are read with their raw data ([`dng_crop`]).
///
/// A DNG may keep Exif's tags in IFD0, where TIFF/EP has them. So a tag that
/// the Exif IFD does not hold is read from IFD0, each on its own (ADR011).
/// One that the Exif IFD holds is never read from IFD0, even where its type or
/// its value is wrong. An entry that the IFD's reader skipped as damaged
/// ([`Ifd::entry`]) is not held, so IFD0's stands in for it.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn read_dng<'t, R: Read + Seek>(
    src: &mut Source<R>,
    tree: &'t Tree,
    raw: impl Iterator<Item = (Link, &'t Ifd)>,
) -> Result<Standard> {
    let ifd0 = tree.ifd0();
    let exif = match tree.exif() {
        Some(exif) => exif.followed_by(ifd0),
        None => ifd0.clone(),
    };
    let directories = Directories {
        exif: Some(&exif),
        ..Directories::of_tree(tree)
    };
    let mut later = Vec::new();
    let mut standard = read_with(src, directories, |src| {
        let mut first = None;
        for (link, ifd) in raw {
            if first.is_none() {
                first = dng_raw_data(src, link, ifd)?;
            } else {
                later.extend(sized_raw_directory(src, link, ifd)?);
            }
        }
        Ok(first)
    })?;
    standard.raw_directories.append(&mut later);
    Ok(standard)
}

/// [`read`] of the tags in `directories` alone. It gives no size and nothing else of
/// raw data, for a format whose reader finds those itself:
///
/// - a CR3, whose directories no tree holds. Each lies in a box of its own, and none
///   describes raw data;
/// - a CR2, in which the signs that [`raw_data`](raw_data::raw_data) goes by are those
///   of a small picture, and not of the raw data.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn read_directories<R: Read + Seek>(
    src: &mut Source<R>,
    directories: Directories<'_>,
) -> Result<Standard> {
    read_with(src, directories, |_| Ok(None))
}

/// [`read`], with the tags from `directories`, and then with what `raw_data`
/// reads of the raw data.
///
/// # Errors
///
/// `Io` when the reader fails.
fn read_with<R: Read + Seek>(
    src: &mut Source<R>,
    directories: Directories<'_>,
    raw_data: impl FnOnce(&mut Source<R>) -> Result<Option<RawData>>,
) -> Result<Standard> {
    let Directories {
        ifd0,
        exif,
        interop,
        gps,
    } = directories;
    let (recorded_make, recorded_model, software) = match ifd0 {
        Some(ifd0) => (
            text(src, ifd0, rules::MAKE)?,
            recorded_model(src, ifd0)?,
            text(src, ifd0, rules::SOFTWARE)?,
        ),
        None => (None, None, None),
    };
    let (serial_number, owner_name, capture_time, digitized_time) = match exif {
        Some(exif) => (
            text(src, exif, rules::BODY_SERIAL_NUMBER)?,
            text(src, exif, rules::CAMERA_OWNER_NAME)?,
            capture_time(src, exif)?,
            digitized_time(src, exif)?,
        ),
        None => (None, None, None, None),
    };
    let (exposure, mut camera_settings, lens) = match exif {
        Some(exif) => (
            exposure(src, exif)?,
            camera_settings(src, exif, interop)?,
            lens(src, exif)?,
        ),
        None => (
            Exposure::default(),
            CameraSettings::default(),
            Lens::default(),
        ),
    };
    let raw = raw_data(src)?;
    let raw_size = raw.as_ref().map(|raw| raw.directory.size);
    let default_crop = raw.as_ref().and_then(|raw| raw.default_crop);
    camera_settings.raw_bit_depth = raw.as_ref().and_then(|raw| raw.bit_depth);
    let raw_storage = raw.as_ref().map(|raw| raw.storage).unwrap_or_default();
    camera_settings.raw_compression =
        (raw_storage.compression == Some(UNCOMPRESSED)).then_some(RawCompression::Uncompressed);
    let metadata = Metadata {
        camera: Camera {
            recorded_make,
            recorded_model,
            serial_number,
            owner_name,
        },
        software,
        authorship: authorship(src, ifd0, exif)?,
        location: match gps {
            Some(gps) => location(src, gps)?,
            None => None,
        },
        // The packet is read by the format: a NEF's or ARW's from IFD0,
        // a JPEG's from its segment, never from the Exif segment's tree.
        xmp: None,
        iim: None,
        capture_time,
        digitized_time,
        orientation: ifd0.map_or(Orientation::NoTransforms, preview_finder::orientation_of),
        exposure,
        camera_settings,
        // No standard tag records the camera's state.
        camera_state: CameraState::default(),
        // No standard tag records the menus' settings.
        menu_settings: MenuSettings::default(),
        lens,
        raw_size,
        image_size: default_crop.map(|crop| crop.size).or(raw_size),
        // Only a maker's MakerNote records the crop of an aspect ratio.
        aspect_crop: None,
        // No standard tag records where the camera focused.
        focus_points: None,
        // None of the standard tags holds a layout: the readers give one
        // only from a table of the body's points.
        focus_layout: None,
        placed_focus_layout: None,
    };
    Ok(Standard {
        metadata,
        default_crop,
        exif_records_color_space: exif.is_some_and(|exif| exif.entry(COLOR_SPACE).is_some()),
        exif_is_uncalibrated: exif.is_some_and(settings::is_uncalibrated),
        raw_storage,
        raw_directories: raw.map(|raw| raw.directory).into_iter().collect(),
    })
}

/// The camera's Model, as `ifd0` records it.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn recorded_model<R: Read + Seek>(
    src: &mut Source<R>,
    ifd0: &Ifd,
) -> Result<Option<String>> {
    text(src, ifd0, rules::MODEL)
}

/// The Compression of raw data stored uncompressed, by TIFF 6.0 (section 8,
/// p. 30): the one code whose meaning is the same whatever the maker.
const UNCOMPRESSED: u32 = 1;

/// The text of the tag `rule` names in `ifd`, by the one rule every text
/// value of the metadata is read by. A format's own tags use it too, such
/// as the serial number in Nikon's MakerNote.
///
/// The value must be of a type the rule names: ASCII or UTF-8 where Exif
/// 3.1 allows both, and ASCII alone otherwise and in every MakerNote
/// (ADR011). It ends at its first NUL, or
/// with the value when there is none. When what is before the NUL is longer
/// than [`MAX_TEXT_LEN`] bytes, counted as stored, before any trimming or
/// replacement, it is damage and `None`. Spaces at either end are padding
/// and are dropped, as in the DSLR-A100's Make, `SONY` and eleven spaces.
/// Spaces inside the text, and any other blank such as a tab, are kept, as
/// the capture time's reading and the formats' Make test keep them. Text
/// that is empty once trimmed, as a value of NULs or of spaces only, is
/// `None`. Bytes that are not UTF-8 become U+FFFD, whatever the type says.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn text<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    rule: Rule<Text>,
) -> Result<Option<String>> {
    Ok(short_text(ifd.get(src, rule)?))
}

/// The text `bytes` hold, up to their first NUL, cleaned by
/// [`clean_lossy`]; `None` when there are none, or when they are longer
/// than [`MAX_TEXT_LEN`].
fn short_text(bytes: Option<Vec<u8>>) -> Option<String> {
    bytes
        .filter(|bytes| bytes.len() <= MAX_TEXT_LEN)
        .and_then(|bytes| clean_lossy(&bytes).map(Cow::into_owned))
}

/// The size that the Exif IFD `exif` records for a compressed picture:
/// its PixelXDimension and PixelYDimension, each one SHORT or LONG, as
/// Exif gives them (CIPA DC-008-2026, 4.6.6.3.1 and 4.6.6.3.2). `None`
/// when it does not hold both in that shape.
///
/// Exif gives the two tags to a JPEG file, and says an uncompressed file
/// has neither. Two readers ask for them:
///
/// - the test for a TIFF picture ([`is_picture`](super::is_picture)), since
///   some raw files keep a small picture in IFD0, and the size of the real one
///   here;
/// - the CR3 reader, whose image size they are.
///
/// The metadata of every other format takes no size from them (ADR011, ADR014).
///
/// Both are held in their entries, so nothing is read from the file.
pub(super) fn exif_pixel_dimensions(exif: &Ifd) -> Option<Size> {
    let [width] = exif.held(rules::PIXEL_X_DIMENSION)?;
    let [height] = exif.held(rules::PIXEL_Y_DIMENSION)?;
    Some(Size { width, height })
}

#[cfg(test)]
mod tests;
