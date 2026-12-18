// SPDX-License-Identifier: GPL-3.0-or-later

//! When the picture was taken and when it was stored as digital data, from
//! the Exif IFD. Each time comes from its own three tags alone: the date
//! and time, the fraction of a second and the offset from UTC (ADR011).
//!
//! What the cameras write in these tags is in the format notes:
//! `docs/formats/nef/makernote-and-metadata.md`, section 8.2, and
//! `docs/formats/arw/makernote-and-metadata.md`, section 9.2.

use std::io::{Read, Seek};

use super::rules;
use crate::containers::tiff::{Ifd, Rule, Text};
use crate::datetime::DateTime;
use crate::error::Result;
use crate::io::Source;

/// When the picture was taken, from the Exif IFD `exif`: its
/// DateTimeOriginal, with its SubSecTimeOriginal and OffsetTimeOriginal
/// when the file records them, read by [`exif_time`]. The time is never
/// taken from DateTimeDigitized or from IFD0's DateTime, which editors
/// change.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn capture_time<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
) -> Result<Option<DateTime>> {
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
pub(super) fn digitized_time<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
) -> Result<Option<DateTime>> {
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

#[cfg(test)]
mod tests;
