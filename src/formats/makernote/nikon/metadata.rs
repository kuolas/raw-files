// SPDX-License-Identifier: GPL-3.0-or-later

//! What the Nikon MakerNote records of the picture beside the standard
//! tags. Each function reads one tag of the MakerNote IFD:
//!
//! - [`crop_area`] reads CropArea, the visible image of a raw file;
//! - [`serial_number`] reads SerialNumber, the body's serial number;
//! - [`iso`] reads ISO;
//! - [`lens_range`] reads Lens, the lens's range;
//! - [`world_time`] reads WorldTime, the offset of the camera's clock
//!   from UTC;
//! - [`sequence_number`] reads the picture's place in its burst from
//!   tag 0x0056.
//!
//! A function says what its tag gives and when it gives nothing. It does
//! not decide when the value is used: [`metadata`](fn@super::metadata)
//! does, and the standard tags come first (ADR011).
//!
//! What each tag records is on its constant in the parent module, such
//! as [`CROP_AREA`]. Its type and count are its rule ([`rules`]). Nothing
//! the block holds is an error: a tag that is missing or breaks its rule
//! gives no value.
//!
//! The NEF notes say which bodies write each tag, and what they write
//! (`docs/formats/nef/makernote-and-metadata.md`, sections 8.2, 8.4,
//! 8.5 and 8.10). A sample cited here by number is the file of that number on
//! raw.pixls.us.

use std::io::{Read, Seek};

use super::block::MakerNote;
use super::{CROP_AREA, rules};
use crate::error::Result;
use crate::formats::standard_tags;
use crate::geometry::{Rectangle, Size};
use crate::io::Source;
use crate::rational::Rational;

/// What `makernote`'s CropArea gives, as [`crop_area`] reads it: where the
/// visible image lies in the raw data, or why there is none. The image size
/// takes only a rectangle's. On a crop, the focus point tells the other two
/// apart ([`in_crop`]).
///
/// [`in_crop`]: super::crop::in_crop
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CropArea {
    /// There is no CropArea tag, as on the D810 (sample 2036).
    Absent,
    /// There is a CropArea tag, but its value cannot be used, or there is
    /// no raw size to check it against.
    Unusable,
    /// Where CropArea says the visible image lies in the raw data.
    Rectangle(Rectangle),
}

impl CropArea {
    /// The rectangle, when CropArea gives one.
    pub(super) fn rectangle(self) -> Option<Rectangle> {
        match self {
            Self::Rectangle(rectangle) => Some(rectangle),
            Self::Absent | Self::Unusable => None,
        }
    }
}

/// Where `makernote`'s CropArea ([`CROP_AREA`]) says the visible image lies
/// in raw data of size `raw`:
///
/// - [`CropArea::Absent`] when the tag is missing, or stores its value
///   outside the block, where the reading of the block drops it;
/// - [`CropArea::Unusable`] when there is no raw size, whatever the tag
///   holds;
/// - [`CropArea::Unusable`] when the tag breaks its rule
///   ([`rules::CROP_AREA`]);
/// - [`CropArea::Unusable`] when its rectangle has a side of zero, or
///   does not lie inside the raw data ([`standard_tags::crop`]);
/// - [`CropArea::Rectangle`] otherwise.
///
/// A JPEG has no raw size, so CropArea never gives a JPEG's image size
/// (ADR014).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn crop_area<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    raw: Option<Size>,
) -> Result<CropArea> {
    let Some(ifd) = makernote.tagged() else {
        return Ok(CropArea::Absent);
    };
    if ifd.entry(CROP_AREA).is_none() {
        return Ok(CropArea::Absent);
    }
    // Without a raw size, the rectangle has nothing to lie inside.
    let Some(raw) = raw else {
        return Ok(CropArea::Unusable);
    };
    let Some([left, top, width, height]) = ifd.get(src, rules::CROP_AREA)? else {
        return Ok(CropArea::Unusable);
    };
    Ok(standard_tags::crop([left, top], [width, height], raw)
        .map_or(CropArea::Unusable, CropArea::Rectangle))
}

/// The camera body's serial number that `makernote`'s SerialNumber
/// ([`SERIAL_NUMBER`](super::SERIAL_NUMBER)) records, read by the rule
/// every text value of the metadata is read by ([`standard_tags::text`]).
///
/// `None` when the tag is missing, breaks its rule, stores its value
/// outside the block, or holds text that the text rule gives none for.
/// The D200 writes seven spaces, which are none (sample 8079). A serial
/// number that is not all digits is returned as written.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn serial_number<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
) -> Result<Option<String>> {
    let Some(ifd) = makernote.tagged() else {
        return Ok(None);
    };
    standard_tags::text(src, ifd, rules::SERIAL_NUMBER)
}

/// The ISO that `makernote`'s ISO tag ([`ISO`](super::ISO)) records: the
/// second of its two values, when it is above zero. `None` when the tag
/// is missing or breaks its rule.
///
/// A zero is no ISO: the Coolpix E5700 writes `[0, 0]` (sample 4456).
pub(super) fn iso(makernote: &MakerNote) -> Option<u32> {
    let [_, iso] = makernote.tagged()?.held(rules::ISO)?;
    (iso > 0).then_some(iso)
}

/// The lens's range that `makernote`'s Lens tag ([`LENS`](super::LENS))
/// records: its shortest and longest focal length, then the f-number at
/// each, as [`Lens::set_range`](crate::metadata::lens::Lens::set_range) takes
/// them.
///
/// All four are `None` when the tag is missing, breaks its rule, or
/// stores its values outside the block. Each value is `None` when its
/// numerator or its denominator is zero, as in the Exif tag
/// ([`Rational::known`]).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn lens_range<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
) -> Result<[Option<Rational>; 4]> {
    let Some(ifd) = makernote.tagged() else {
        return Ok([None; 4]);
    };
    let Some(values) = ifd.get(src, rules::LENS)? else {
        return Ok([None; 4]);
    };
    Ok(values.map(Rational::known))
}

/// The offset of the camera's clock that `makernote`'s WorldTime
/// ([`WORLD_TIME`](super::WORLD_TIME)) records, in minutes east of UTC.
/// It is the time zone, plus 60 minutes when the daylight-saving byte is
/// 1.
///
/// `None` when the tag is missing or breaks its rule, or when the
/// daylight-saving byte is neither 0 nor 1. The zone is read in the
/// MakerNote's byte order.
///
/// The offset is not bounded here.
/// [`DateTime::with_offset_minutes`](crate::datetime::DateTime::with_offset_minutes),
/// which takes it, refuses one beyond 14 hours. Editing software can
/// rewrite the zone in the wrong byte order, and 60 minutes then read as
/// 15360 (`docs/formats/nef/makernote-and-metadata.md`, section 8.2).
pub(super) fn world_time(makernote: &MakerNote) -> Option<i16> {
    let ifd = makernote.tagged()?;
    let [zone0, zone1, daylight_saving, _date_format] = ifd.held(rules::WORLD_TIME)?;
    let zone = i32::from(ifd.order().u16([zone0, zone1]).cast_signed());
    let offset = match daylight_saving {
        0 => zone,
        1 => zone + 60,
        _ => return None,
    };
    // A zone near the end of the 16-bit range, plus the daylight hour, may
    // not fit. It is far beyond any offset in use anyway.
    i16::try_from(offset).ok()
}

/// The time zone that `makernote`'s WorldTime
/// ([`WORLD_TIME`](super::WORLD_TIME)) records, in minutes east of UTC,
/// without its daylight-saving hour: the zone set in the camera's menu,
/// which a Z body's menu block keeps a copy of. `None` when the tag is
/// missing or breaks its rule. The zone is read in the MakerNote's byte
/// order.
pub(super) fn world_zone(makernote: &MakerNote) -> Option<i16> {
    let ifd = makernote.tagged()?;
    let [zone0, zone1, _daylight_saving, _date_format] = ifd.held(rules::WORLD_TIME)?;
    Some(ifd.order().u16([zone0, zone1]).cast_signed())
}

/// The version text that tag 0x0056 starts with on every measured file.
const BURST_RECORD_VERSION: &[u8; 4] = b"0100";

/// The picture's place in its burst that `makernote`'s tag 0x0056
/// ([`BURST_RECORD`](super::BURST_RECORD)) records: the 32-bit number at
/// bytes 8 to 11, in the MakerNote's byte order, 1 for the first frame.
///
/// On 2,544 of my Z 9 files the number is 0 on every picture taken in
/// single release and 1 or more on every one in continuous release.
/// Along those files in capture order it rises by one from frame to
/// frame, or starts again at 1 with the next burst, and does nothing
/// else (NEF notes, section 8.10).
///
/// `None` when the tag is missing or is not UNDEFINED, when it does not
/// hold 16 bytes or starts with another version than `0100`, the length
/// and the version every measured file holds, and for 0, which the camera
/// writes for a picture taken alone. The tag's count is checked before
/// anything is read, so one that claims a longer value costs no read.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn sequence_number<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
) -> Result<Option<u32>> {
    let Some(ifd) = makernote.tagged() else {
        return Ok(None);
    };
    let Some(record) = ifd.get(src, rules::BURST_RECORD)? else {
        return Ok(None);
    };
    if !record.starts_with(BURST_RECORD_VERSION) {
        return Ok(None);
    }
    let number = ifd
        .order()
        .u32([record[8], record[9], record[10], record[11]]);
    Ok((number != 0).then_some(number))
}

#[cfg(test)]
mod tests;
