// SPDX-License-Identifier: GPL-3.0-or-later

//! The metadata reader that the TIFF-based formats share: it reads what the
//! camera recorded about a picture from the standard TIFF and Exif tags.
//!
//! Cameras of every maker record the same facts in the same standard tags.
//! So [`read`] reads them once, over the tree, for every format, and a
//! format adds only what its own structures record and the standard tags
//! lack (ADR011). The JPEG reader shares it too, over the tree of a JPEG
//! file's Exif segment, and then decides the sizes itself (ADR014).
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
//! Beside [`read`], [`exif_pixel_dimensions`] reads the Exif IFD's two
//! size tags. They go to the test that tells a TIFF picture from a raw
//! file, and never into the metadata.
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

#[cfg(test)]
mod testing;

use std::io::{Read, Seek};

use crate::containers::tiff::tags::COLOR_SPACE;
use crate::containers::tiff::{First, Ifd, Rule, Text, Tree};
use crate::datetime::DateTime;
use crate::error::{Result, skip_damage};
use crate::formats::preview_finder;
use crate::geometry::Size;
use crate::io::Source;
use crate::metadata::Metadata;
use crate::metadata::authorship::Authorship;
use crate::metadata::camera::Camera;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::exif_processing::{
    Contrast, GainControl, Saturation, SceneCaptureType, Sharpness,
};
use crate::metadata::camera_settings::exposure_control::{ExposureProgram, MeteringMode};
use crate::metadata::camera_settings::flash::{Flash, FlashMode};
use crate::metadata::camera_settings::image_quality::{ColorSpace, RawCompression};
use crate::metadata::camera_settings::shutter_release::Bracketing;
use crate::metadata::camera_settings::white_balance::{
    FluorescentLamp, WhiteBalance, WhiteBalanceMode,
};
use crate::metadata::camera_state::CameraState;
use crate::metadata::exposure::{Exposure, SubjectDistance};
use crate::metadata::lens::Lens;
use crate::metadata::location::{Altitude, Direction, Latitude, Location, Longitude, North};
use crate::metadata::menu_settings::MenuSettings;
use crate::rational::{Rational, SignedRational};
use crate::text::clean_lossy;

/// The rules of the standard tags this reader reads: each tag's number,
/// from [`tags`](crate::containers::tiff::tags), and the types and count its
/// value must have to be read (ADR011). [`Ifd::get`] and [`Ifd::held`] read
/// them.
///
/// A [`First`] rule reads a tag's first value alone, whatever the count:
/// the ISO's three tags, the raw size's two and the exposure's four
/// fractions. IFD is a LONG under another name. The default crop's two
/// tags each have two rules, for the two forms the DNG specification allows
/// them.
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
    pub(super) const BITS_PER_SAMPLE: Held<[u32; 1]> = Held::new(tags::BITS_PER_SAMPLE, SHORT);
    pub(super) const COMPRESSION: Held<[u32; 1]> = Held::new(tags::COMPRESSION, SHORT);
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

/// The texts that cameras write in ImageDescription by themselves, whatever
/// the picture shows, each as the whole text once cleaned: none is a
/// description.
///
/// Only a text measured files show a camera writes joins the list. Older
/// Sony bodies write `SONY DSC`, in ARW files and in JPEGs
/// (`docs/formats/arw/makernote-and-metadata.md`, section 9.8, and
/// `docs/formats/jpeg/container-and-metadata.md`, section 4).
const PLACEHOLDER_DESCRIPTIONS: [&str; 1] = ["SONY DSC"];

/// The 8 bytes that start a UserComment whose text is ASCII: the code
/// `ASCII` and three NULs (Exif 3.1, 4.6.4 and Table 4).
const ASCII_CODE: &[u8; 8] = b"ASCII\0\0\0";

/// The PhotographicSensitivity that Exif writes for a sensitivity of 65535
/// or more. It is a least value, which a RecommendedExposureIndex or an
/// ISOSpeed replaces when the file records one.
const ISO_65535_OR_MORE: u32 = 65535;

/// What [`read`] reads from the standard tags: the metadata, and three
/// facts that a format's own structures need. They say whether the
/// standard tags recorded the image size as a crop, and the color space,
/// and how the raw data is stored.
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
    /// Whether the image size is the raw IFD's default crop; `false` when
    /// it is the raw size, or there is no image size.
    pub(crate) from_default_crop: bool,
    /// Whether the Exif IFD keeps a ColorSpace entry, of any known type and
    /// any count, whether or not it gives a color space. `false` when there
    /// is no Exif IFD, and when the IFD's reader skipped the entry as
    /// damaged ([`Ifd::entry`]), so that the MakerNote may stand in.
    pub(crate) exif_records_color_space: bool,
    /// How the raw data is stored, as the IFD that gives the raw size
    /// records it; empty when there is no raw size. A maker's MakerNote
    /// reader reads its raw compression from it, since the codes beyond
    /// TIFF 6.0's are each maker's own.
    pub(crate) raw_storage: RawStorage,
}

/// How a file's raw data is stored, as the IFD that holds it records it
/// in its standard tags. The MakerNote readers read a raw compression from
/// it: a code beyond TIFF 6.0's 1, uncompressed, is a maker's own, and
/// Sony's 32767 holds three layouts that only the data's size tells apart
/// (`docs/formats/arw/raw-data.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RawStorage {
    /// The IFD's Compression, when it is one SHORT.
    pub(crate) compression: Option<u32>,
    /// How many bytes the raw data takes when it is one strip: the IFD's
    /// StripByteCounts, when it is one SHORT or LONG. `None` for data in
    /// several strips or in tiles, whose counts may lie outside what
    /// opening a file reads: no maker's code needs them.
    pub(crate) strip_bytes: Option<u32>,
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
pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<Standard> {
    let ifd0 = tree.ifd0();
    let (serial_number, owner_name, capture_time, digitized_time) = match tree.exif() {
        Some(exif) => (
            text(src, exif, rules::BODY_SERIAL_NUMBER)?,
            text(src, exif, rules::CAMERA_OWNER_NAME)?,
            capture_time(src, exif)?,
            digitized_time(src, exif)?,
        ),
        None => (None, None, None, None),
    };
    let (exposure, mut camera_settings, lens) = match tree.exif() {
        Some(exif) => (
            exposure(src, exif)?,
            camera_settings(src, exif, tree.interop())?,
            lens(src, exif)?,
        ),
        None => (
            Exposure::default(),
            CameraSettings::default(),
            Lens::default(),
        ),
    };
    let raw = raw_data(src, tree)?;
    let raw_size = raw.as_ref().map(|raw| raw.size);
    let default_crop = raw.as_ref().and_then(|raw| raw.default_crop);
    camera_settings.raw_bit_depth = raw.as_ref().and_then(|raw| raw.bit_depth);
    let raw_storage = raw.as_ref().map(|raw| raw.storage).unwrap_or_default();
    camera_settings.raw_compression =
        (raw_storage.compression == Some(UNCOMPRESSED)).then_some(RawCompression::Uncompressed);
    let metadata = Metadata {
        camera: Camera {
            recorded_make: text(src, ifd0, rules::MAKE)?,
            recorded_model: text(src, ifd0, rules::MODEL)?,
            serial_number,
            owner_name,
        },
        software: text(src, ifd0, rules::SOFTWARE)?,
        authorship: authorship(src, tree)?,
        location: match tree.gps() {
            Some(gps) => location(src, gps)?,
            None => None,
        },
        // The packet is read by the format: a NEF's or ARW's from IFD0,
        // a JPEG's from its segment, never from the Exif segment's tree.
        xmp: None,
        iim: None,
        capture_time,
        digitized_time,
        orientation: preview_finder::orientation(tree),
        exposure,
        camera_settings,
        // No standard tag records the camera's state.
        camera_state: CameraState::default(),
        // No standard tag records the menus' settings.
        menu_settings: MenuSettings::default(),
        lens,
        raw_size,
        image_size: default_crop.or(raw_size),
        // No standard tag records where the camera focused.
        focus_points: None,
        // None of the standard tags holds a layout: the readers give one
        // only from a table of the body's points.
        focus_layout: None,
        placed_focus_layout: None,
    };
    Ok(Standard {
        metadata,
        from_default_crop: default_crop.is_some(),
        exif_records_color_space: tree
            .exif()
            .is_some_and(|exif| exif.entry(COLOR_SPACE).is_some()),
        raw_storage,
    })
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
        .and_then(|bytes| clean_lossy(&bytes))
}

/// Who made the picture and what they wrote about it, from `tree`. The
/// artist, the copyright notice and the description are IFD0's, and the
/// photographer, the editor, the title and the comment the Exif IFD's.
///
/// IFD0's texts are read from IFD0 alone: the copies Sony writes in IFD1
/// and IFD2 are not read. The description ([`description`]) and the comment
/// ([`comment`]) are free text, and the others are read by [`text`]. A file
/// without an Exif IFD gives no photographer, editor, title or comment.
/// Nothing is read from a MakerNote.
///
/// # Errors
///
/// `Io` when the reader fails.
fn authorship<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<Authorship> {
    let ifd0 = tree.ifd0();
    let mut authorship = Authorship {
        artist: text(src, ifd0, rules::ARTIST)?,
        copyright: text(src, ifd0, rules::COPYRIGHT)?,
        description: description(src, ifd0)?,
        ..Authorship::default()
    };
    if let Some(exif) = tree.exif() {
        authorship.photographer = text(src, exif, rules::PHOTOGRAPHER)?;
        authorship.editor = text(src, exif, rules::IMAGE_EDITOR)?;
        authorship.title = text(src, exif, rules::IMAGE_TITLE)?;
        authorship.comment = comment(src, exif)?;
    }
    Ok(authorship)
}

/// What the picture shows, from IFD0 `ifd0`'s ImageDescription, of type
/// ASCII or UTF-8. It is free text, cut at its first NUL and cleaned as
/// every text is, with its line breaks kept. It has no limit of 255 bytes,
/// only the cap on any one value.
///
/// `None` when the cleaned text is one of [`PLACEHOLDER_DESCRIPTIONS`],
/// whole, whatever the camera's Make: a text a camera writes by itself is
/// no description. A longer text that holds one, such as `SONY DSC` and a
/// caption, is a description.
///
/// # Errors
///
/// `Io` when the reader fails.
fn description<R: Read + Seek>(src: &mut Source<R>, ifd0: &Ifd) -> Result<Option<String>> {
    let Some(bytes) = ifd0.get(src, rules::IMAGE_DESCRIPTION)? else {
        return Ok(None);
    };
    Ok(clean_lossy(&bytes).filter(|text| !PLACEHOLDER_DESCRIPTIONS.contains(&text.as_str())))
}

/// A comment on the picture, from the Exif IFD `exif`'s UserComment, of
/// type UNDEFINED: the text after its 8-byte code, when the code is
/// [`ASCII_CODE`]. It is cut at its first NUL and cleaned as every text is,
/// with its line breaks kept. It has no limit of 255 bytes, only the cap on
/// any one value.
///
/// `None` under any other code: the undefined code of eight NULs, `JIS`,
/// `UNICODE`, which Exif defines as UTF-8, or a code Exif does not list.
/// `None` too when the value is no longer than its code, or of another
/// type.
///
/// # Errors
///
/// `Io` when the reader fails.
fn comment<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Option<String>> {
    let Some(bytes) = exif.get(src, rules::USER_COMMENT)? else {
        return Ok(None);
    };
    Ok(bytes.strip_prefix(ASCII_CODE).and_then(clean_lossy))
}

/// Where the picture was taken, from the GPS IFD `gps`: its position, with
/// the altitude, the GPS time, the image direction and the map datum.
///
/// The position needs GPSLatitudeRef `N` or `S` and GPSLongitudeRef `E` or
/// `W`, each read by [`text`], and GPSLatitude and GPSLongitude, each
/// exactly three RATIONALs that [`Latitude`] or [`Longitude`] accepts.
/// Without one there is no location, and no other GPS value is read. The
/// other parts each need both their tags, and a part whose tags are missing
/// or damaged is `None` alone:
///
/// - the altitude, GPSAltitude, exactly one RATIONAL with a denominator
///   above zero. It is above its reference for a GPSAltitudeRef, exactly
///   one BYTE, of 0 or 2, and below it for 1 or 3 ([`Altitude`]);
/// - the time, GPSDateStamp, of type ASCII, and GPSTimeStamp, exactly
///   three RATIONALs, as [`DateTime::from_gps`] reads them;
/// - the image direction, GPSImgDirection, exactly one RATIONAL that
///   [`Direction`] accepts, below 360°, from the north GPSImgDirectionRef
///   names, read by [`text`]: `T` true, `M` magnetic, and no default;
/// - the map datum, GPSMapDatum, read by [`text`]; blank is `None`.
///
/// GPSVersionID, GPSStatus and the other GPS tags are not read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn location<R: Read + Seek>(src: &mut Source<R>, gps: &Ifd) -> Result<Option<Location>> {
    let latitude = match text(src, gps, rules::GPS_LATITUDE_REF)?.as_deref() {
        Some("N") => Latitude::north,
        Some("S") => Latitude::south,
        _ => return Ok(None),
    };
    let Some(latitude) = gps
        .get(src, rules::GPS_LATITUDE)?
        .and_then(|[degrees, minutes, seconds]| latitude(degrees, minutes, seconds).ok())
    else {
        return Ok(None);
    };
    let longitude = match text(src, gps, rules::GPS_LONGITUDE_REF)?.as_deref() {
        Some("E") => Longitude::east,
        Some("W") => Longitude::west,
        _ => return Ok(None),
    };
    let Some(longitude) = gps
        .get(src, rules::GPS_LONGITUDE)?
        .and_then(|[degrees, minutes, seconds]| longitude(degrees, minutes, seconds).ok())
    else {
        return Ok(None);
    };

    let altitude = match gps.held(rules::GPS_ALTITUDE_REF) {
        Some([0 | 2]) => gps
            .get(src, rules::GPS_ALTITUDE)?
            .and_then(|[m]| Altitude::above(m).ok()),
        Some([1 | 3]) => gps
            .get(src, rules::GPS_ALTITUDE)?
            .and_then(|[m]| Altitude::below(m).ok()),
        _ => None,
    };
    let time = match gps.get(src, rules::GPS_DATE_STAMP)? {
        Some(date) => gps.get(src, rules::GPS_TIME_STAMP)?.and_then(|time| {
            DateTime::from_gps(
                &date,
                time.map(|fraction| (fraction.numerator, fraction.denominator)),
            )
        }),
        None => None,
    };
    let north = match text(src, gps, rules::GPS_IMG_DIRECTION_REF)?.as_deref() {
        Some("T") => Some(North::True),
        Some("M") => Some(North::Magnetic),
        _ => None,
    };
    let image_direction = match north {
        Some(north) => gps
            .get(src, rules::GPS_IMG_DIRECTION)?
            .and_then(|[degrees]| Direction::new(degrees, north).ok()),
        None => None,
    };
    Ok(Some(Location {
        altitude,
        time,
        image_direction,
        map_datum: text(src, gps, rules::GPS_MAP_DATUM)?,
        ..Location::new(latitude, longitude)
    }))
}

/// When the picture was taken, from the Exif IFD `exif`: its
/// DateTimeOriginal, with its SubSecTimeOriginal and OffsetTimeOriginal
/// when the file records them, read by [`exif_time`]. The time is never
/// taken from DateTimeDigitized or from IFD0's DateTime, which editors
/// change.
///
/// # Errors
///
/// `Io` when the reader fails.
fn capture_time<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Option<DateTime>> {
    exif_time(
        src,
        exif,
        [
            rules::DATE_TIME_ORIGINAL,
            rules::SUB_SEC_TIME_ORIGINAL,
            rules::OFFSET_TIME_ORIGINAL,
        ],
    )
}

/// When the picture was stored as digital data, from the Exif IFD
/// `exif`: its DateTimeDigitized, with its SubSecTimeDigitized and
/// OffsetTimeDigitized when the file records them, read by [`exif_time`],
/// as the capture time is. Each part comes from its own tag alone: a
/// digitized time without its own offset has none, whatever
/// OffsetTimeOriginal says, and without DateTimeDigitized there is no
/// digitized time.
///
/// # Errors
///
/// `Io` when the reader fails.
fn digitized_time<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Option<DateTime>> {
    exif_time(
        src,
        exif,
        [
            rules::DATE_TIME_DIGITIZED,
            rules::SUB_SEC_TIME_DIGITIZED,
            rules::OFFSET_TIME_DIGITIZED,
        ],
    )
}

/// A time from the Exif IFD `exif`, as three tags record it: the date and
/// time, the fraction of a second and the offset from UTC, `date`,
/// `subsec` and `offset`. All three are of type ASCII, as
/// [`DateTime::from_exif`] reads them.
///
/// `None` when the date and time cannot be read, or name no real date and
/// time, such as an unset clock. A fraction of a second or an offset that
/// cannot be read is left out, and the time stands without it. The other
/// two tags are read only when the date and time are there.
///
/// # Errors
///
/// `Io` when the reader fails.
fn exif_time<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
    [date, subsec, offset]: [Rule<Text>; 3],
) -> Result<Option<DateTime>> {
    let Some(date) = exif.get(src, date)? else {
        return Ok(None);
    };
    let subsec = exif.get(src, subsec)?;
    let offset = exif.get(src, offset)?;
    Ok(DateTime::from_exif(
        &date,
        subsec.as_deref(),
        offset.as_deref(),
    ))
}

/// The exposure the picture was taken with, from the Exif IFD `exif`:
///
/// - the ISO, as [`iso`] reads it;
/// - the exposure time, the f-number and the focal length, as [`rational`]
///   reads them, and the exposure bias, as [`signed_rational`] reads it;
/// - the focal length in 35 mm terms, as [`focal_length_in_35mm_film`]
///   reads it;
/// - the subject distance, as [`subject_distance`] reads it.
///
/// # Errors
///
/// `Io` when the reader fails.
fn exposure<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Exposure> {
    Ok(Exposure {
        iso: iso(src, exif)?,
        exposure_time: rational(src, exif, rules::EXPOSURE_TIME)?,
        f_number: rational(src, exif, rules::F_NUMBER)?,
        focal_length: rational(src, exif, rules::FOCAL_LENGTH)?,
        focal_length_in_35mm_film: focal_length_in_35mm_film(exif),
        exposure_bias: signed_rational(src, exif, rules::EXPOSURE_BIAS_VALUE)?,
        subject_distance: subject_distance(src, exif)?,
    })
}

/// How far away the subject was, from the Exif IFD `exif`'s
/// SubjectDistance, of type RATIONAL, its first fraction read whatever
/// the count, as the exposure's other fractions are
/// ([`SubjectDistance::from_exif`]). Its numerator alone says infinity,
/// so it is not read through [`rational`], which drops a zero
/// denominator first.
///
/// # Errors
///
/// `Io` when the reader fails.
fn subject_distance<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
) -> Result<Option<SubjectDistance>> {
    let recorded = exif.get(src, rules::SUBJECT_DISTANCE)?;
    Ok(recorded.and_then(SubjectDistance::from_exif))
}

/// The focal length in 35 mm terms, in whole millimeters, from the Exif
/// IFD `exif`'s FocalLengthIn35mmFilm. The tag must be exactly one SHORT,
/// the type and count the standard gives it. `None` when the value is
/// zero, which Exif writes for a focal length the camera did not know, as
/// the ILCE-7S does with a manual lens (sample 1582).
fn focal_length_in_35mm_film(exif: &Ifd) -> Option<u32> {
    let [millimeters] = exif.held(rules::FOCAL_LENGTH_IN_35MM_FILM)?;
    (millimeters > 0).then_some(millimeters)
}

/// The ISO the picture was taken at, from the Exif IFD `exif`.
///
/// It is the first value of the PhotographicSensitivity, of type SHORT,
/// LONG or IFD, read alone whatever the count ([`First`]). Exif gives two
/// of its values a meaning of their own: zero, a sensitivity the camera did
/// not know, and 65535 ([`ISO_65535_OR_MORE`]), one of 65535 or more. For
/// those, and when the tag is missing or cannot be read, the ISO is the
/// first value of the RecommendedExposureIndex, or else of the ISOSpeed.
/// Each is read the same way, and taken only when above zero. The two are
/// read only then. When neither gives one, a 65535 stands, since the
/// sensitivity was at least that, and anything else is `None`.
///
/// # Errors
///
/// `Io` when the reader fails.
fn iso<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Option<u32>> {
    let sensitivity = exif.get(src, rules::PHOTOGRAPHIC_SENSITIVITY)?;
    if let Some(iso) = sensitivity.filter(|&iso| iso != 0 && iso != ISO_65535_OR_MORE) {
        return Ok(Some(iso));
    }
    for rule in [rules::RECOMMENDED_EXPOSURE_INDEX, rules::ISO_SPEED] {
        if let Some(iso) = exif.get(src, rule)?.filter(|&iso| iso > 0) {
            return Ok(Some(iso));
        }
    }
    Ok(sensitivity.filter(|&iso| iso == ISO_65535_OR_MORE))
}

/// The first fraction of the tag `rule` names in `ifd`, which must be of
/// type RATIONAL, as stored, read alone whatever the count. `None` when its
/// numerator or its denominator is zero ([`Rational::known`]): Exif writes
/// a zero for a value the camera did not know.
///
/// # Errors
///
/// `Io` when the reader fails.
fn rational<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    rule: Rule<First<Rational>>,
) -> Result<Option<Rational>> {
    let first = ifd.get(src, rule)?;
    Ok(first.and_then(|first| Rational::known(first.numerator, first.denominator)))
}

/// The first fraction of the tag `rule` names in `ifd`, which must be of
/// type SRATIONAL, as stored, read alone whatever the count. `None` only
/// when its denominator is zero ([`SignedRational::new`]): a zero bias,
/// such as 0/6, is a real value, no compensation.
///
/// # Errors
///
/// `Io` when the reader fails.
fn signed_rational<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    rule: Rule<First<SignedRational>>,
) -> Result<Option<SignedRational>> {
    let first = ifd.get(src, rule)?;
    Ok(first.and_then(|first| SignedRational::new(first.numerator, first.denominator).ok()))
}

/// The lens the picture was taken with, from the Exif IFD `exif`: its
/// LensMake, LensModel and LensSerialNumber, each read by [`text`], and its
/// range ([`lens_specification`]). A file with none of these tags, or none
/// that can be read, gives a lens with every value `None`.
///
/// A LensModel made only of `-` characters is `None`: Sony writes `----`
/// for a manual lens, as the ILCE-7S does (sample 1582), and that names no
/// lens. Only the model is read this way; a model with dashes among other
/// characters, such as `FE 24-70mm F2.8 GM`, is kept.
///
/// # Errors
///
/// `Io` when the reader fails.
fn lens<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Lens> {
    let recorded_make = text(src, exif, rules::LENS_MAKE)?;
    let recorded_model =
        text(src, exif, rules::LENS_MODEL)?.filter(|model| !model.chars().all(|c| c == '-'));
    let serial_number = text(src, exif, rules::LENS_SERIAL_NUMBER)?;
    let mut lens = Lens {
        recorded_make,
        recorded_model,
        serial_number,
        ..Lens::default()
    };
    lens.set_range(lens_specification(src, exif)?);
    Ok(lens)
}

/// The lens's range, from the Exif IFD `exif`'s LensSpecification: its
/// shortest and longest focal length, then the f-number at each, in the
/// order the tag stores them.
///
/// The tag must be of type RATIONAL and hold exactly four values. With any
/// other count it describes no range the reader can trust, and all four
/// are `None`, without a read. Each value is `None` when its numerator or
/// its denominator is zero ([`Rational::known`]). Exif writes 0/0 for a
/// value the camera did not know, such as the apertures of a lens that does
/// not report them.
///
/// # Errors
///
/// `Io` when the reader fails.
fn lens_specification<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
) -> Result<[Option<Rational>; 4]> {
    let values = exif.get(src, rules::LENS_SPECIFICATION)?;
    Ok(values.map_or([None; 4], |values| {
        values.map(|value| Rational::known(value.numerator, value.denominator))
    }))
}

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
fn camera_settings<R: Read + Seek>(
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
        chromatic_aberration_compensation: None,
        // Only Nikon's menu block records it.
        diffraction_compensation: None,
        // Only a maker's MakerNote records the scene in the maker's own
        // words; Exif's scene capture type is a value of its own.
        scene: None,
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

/// The size that the Exif IFD of `tree` records for a compressed picture:
/// its PixelXDimension and PixelYDimension, each one SHORT or LONG, as
/// Exif gives them (CIPA DC-008-2026, 4.6.6.3.1 and 4.6.6.3.2). `None`
/// when there is no Exif IFD, and when it does not hold both in that
/// shape.
///
/// Exif gives the two tags to a JPEG file, and says an uncompressed file
/// has neither. The metadata takes no size from them (ADR011, ADR014).
/// The test for a TIFF picture reads them
/// ([`is_picture`](super::is_picture)): some raw files keep a small
/// picture in IFD0, and the size of the real one here.
///
/// Both are held in their entries, so nothing is read from the file.
pub(super) fn exif_pixel_dimensions(tree: &Tree) -> Option<Size> {
    let exif = tree.exif()?;
    let [width] = exif.held(rules::PIXEL_X_DIMENSION)?;
    let [height] = exif.held(rules::PIXEL_Y_DIMENSION)?;
    Some(Size { width, height })
}

/// What the IFD of the raw data records, as [`raw_data`] reads it.
#[derive(Debug)]
struct RawData {
    /// The raw size: the IFD's ImageWidth and ImageLength ([`raw_size`]).
    size: Size,
    /// The visible image, when the IFD records a default crop that can be
    /// trusted ([`default_crop`]).
    default_crop: Option<Size>,
    /// The bits each sample holds: the IFD's BitsPerSample, when it is one
    /// SHORT above zero. Sony's YCbCr medium and small raws record three
    /// values, one a sample, and have none.
    bit_depth: Option<u32>,
    /// How the data is stored ([`RawStorage`]).
    storage: RawStorage,
}

/// What the raw data of the file whose IFDs are `tree` records
/// ([`RawData`]). It all comes from the largest IFD that holds raw data
/// and says how large it is, and it is `None` when no IFD does.
///
/// The IFDs are asked in the tree's order, but the Exif, GPS and
/// Interoperability IFDs, which never hold an image
/// ([`Link::holds_no_image`](crate::containers::tiff::Link::holds_no_image)).
/// An IFD counts as raw data when the preview finder says so
/// ([`preview_finder::is_raw`]). One whose tags that test reads cannot be
/// read is passed over, as the finder passes over it. A raw IFD counts only
/// when [`raw_size`] reads a size from it. Of those, the one with the most
/// pixels gives the raw size, the first on a tie. The Coolpix E5700 writes
/// a 656 by 484 raw image before its 2576 by 1924 one, both full-resolution
/// (sample 4456). The crop is then that IFD's [`default_crop`], `None` when
/// it has none, the bit depth its BitsPerSample and the storage its
/// Compression and byte counts ([`raw_storage`]).
///
/// # Errors
///
/// `Io` when the reader fails.
fn raw_data<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<Option<RawData>> {
    let mut largest: Option<(&Ifd, Size)> = None;
    for (link, ifd) in tree.iter() {
        if link.holds_no_image() {
            continue;
        }
        if skip_damage(preview_finder::is_raw(src, ifd))? != Some(true) {
            continue;
        }
        let Some(raw) = raw_size(src, ifd)? else {
            continue;
        };
        // Only a larger one replaces it, so the first wins a tie.
        if largest.is_none_or(|(_, best)| raw.area() > best.area()) {
            largest = Some((ifd, raw));
        }
    }
    let Some((ifd, size)) = largest else {
        return Ok(None);
    };
    Ok(Some(RawData {
        size,
        default_crop: default_crop(src, ifd, size)?,
        bit_depth: ifd
            .held(rules::BITS_PER_SAMPLE)
            .and_then(|[bits]| (bits > 0).then_some(bits)),
        storage: raw_storage(ifd),
    }))
}

/// How the raw data `ifd` describes is stored ([`RawStorage`]): its
/// Compression, and the byte count of its one strip. Both are held in
/// their entries, so nothing more is read from the file: the counts of an
/// uncompressed raw stored a row to a strip lie far into the file.
fn raw_storage(ifd: &Ifd) -> RawStorage {
    RawStorage {
        compression: ifd.held(rules::COMPRESSION).map(|[code]| code),
        strip_bytes: ifd.held(rules::STRIP_BYTE_COUNTS).map(|[bytes]| bytes),
    }
}

/// The size of the raw data `ifd` describes: its ImageWidth and
/// ImageLength, each of type SHORT, LONG or IFD, each its first value, read
/// alone whatever the count. `None` when either is missing, cannot be read
/// or is zero.
///
/// # Errors
///
/// `Io` when the reader fails.
fn raw_size<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<Size>> {
    let width = ifd.get(src, rules::IMAGE_WIDTH)?;
    let height = ifd.get(src, rules::IMAGE_LENGTH)?;
    Ok(width
        .zip(height)
        .filter(|&(width, height)| width > 0 && height > 0)
        .map(|(width, height)| Size { width, height }))
}

/// The visible image of the raw data `ifd` describes, whose size is `raw`:
/// the size its DefaultCropSize gives, when the crop can be trusted.
///
/// The crop needs both its DefaultCropOrigin, the column and the row where
/// it starts, and its DefaultCropSize, its width and height. Each must be
/// exactly two whole numbers, as [`whole_pair`] reads them, and the crop
/// one that [`crop`] accepts. `None` otherwise, for the caller to take the
/// raw size.
///
/// # Errors
///
/// `Io` when the reader fails.
fn default_crop<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd, raw: Size) -> Result<Option<Size>> {
    let origin = (
        rules::DEFAULT_CROP_ORIGIN,
        rules::DEFAULT_CROP_ORIGIN_FRACTIONS,
    );
    let Some([x, y]) = whole_pair(src, ifd, origin)? else {
        return Ok(None);
    };
    let size = (rules::DEFAULT_CROP_SIZE, rules::DEFAULT_CROP_SIZE_FRACTIONS);
    let Some(size) = whole_pair(src, ifd, size)? else {
        return Ok(None);
    };
    Ok(crop([x, y], size, raw))
}

/// The size of the crop at column `x` and row `y`, of `width` by `height`,
/// in raw data of size `raw`, when the crop can be trusted. It can when its
/// size is above zero and it lies inside the raw data. In each direction,
/// the start plus the size is then at most the raw size, and a sum that
/// overflows is outside. `None` otherwise.
///
/// The one test for every crop a file records, the DNG default crop here
/// and a format's own, such as Nikon's crop area.
pub(crate) fn crop([x, y]: [u32; 2], [width, height]: [u32; 2], raw: Size) -> Option<Size> {
    let inside = |start: u32, length: u32, raw: u32| {
        length > 0 && start.checked_add(length).is_some_and(|end| end <= raw)
    };
    (inside(x, width, raw.width) && inside(y, height, raw.height)).then_some(Size { width, height })
}

/// The two whole numbers a tag of `ifd` holds, in either form the DNG
/// specification allows its crop tags, each with its rule:
///
/// - two integers of type SHORT, LONG or IFD, by the first rule of `rules`;
/// - two fractions of type RATIONAL whose every denominator is 1, by the
///   second.
///
/// `None` when the tag is missing, cannot be read, holds a fraction with
/// another denominator, or holds other than two values, which is not read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn whole_pair<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    (integers, fractions): (Rule<[u32; 2]>, Rule<[Rational; 2]>),
) -> Result<Option<[u32; 2]>> {
    if let Some(integers) = ifd.get(src, integers)? {
        return Ok(Some(integers));
    }
    let Some([first, second]) = ifd.get(src, fractions)? else {
        return Ok(None);
    };
    let whole = |fraction: Rational| (fraction.denominator == 1).then_some(fraction.numerator);
    Ok(whole(first)
        .zip(whole(second))
        .map(|(first, second)| [first, second]))
}

#[cfg(test)]
mod tests;
