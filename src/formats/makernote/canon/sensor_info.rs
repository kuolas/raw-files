// SPDX-License-Identifier: GPL-3.0-or-later

//! The size of the raw data, and where the picture lies in it, from Canon's
//! SensorInfo.
//!
//! SensorInfo is a record of 17 SHORTs. Numbers 1 and 2 are the width and the height of
//! the stored image. Numbers 5 to 8 are the picture's first column and row, and its last
//! ones, which belong to it. On a small raw all of them are the small image's.
//!
//! Only the CR2 reader asks for it. In a JPEG, a TIFF picture and a converted DNG it
//! describes the raw data of another file.
//!
//! The CR2 notes say what the files hold
//! (`docs/formats/cr2/makernote-and-metadata.md`, section 5).

use std::io::{Read, Seek};

use super::block::MakerNote;
use super::record::Record;
use super::rules;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::standard_tags;
use crate::geometry::{Rectangle, Size};
use crate::io::Source;

/// What SensorInfo says of a file's raw data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) struct SensorInfo {
    /// The size of the stored image: neither side is zero.
    pub(in crate::formats) size: Size,
    /// Where the picture lies in it. `None` when the record gives no rectangle that
    /// lies inside the image ([`standard_tags::crop`]).
    pub(in crate::formats) picture: Option<Rectangle>,
}

impl MakerNote {
    /// What this MakerNote's SensorInfo says, as [`read`] reads it from `src`.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(in crate::formats) fn sensor_info<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
    ) -> Result<Option<SensorInfo>> {
        read(src, self.ifd())
    }
}

/// What the SensorInfo of the MakerNote `ifd` says, read from `src`. `None` when the record
/// is missing, is not as long as it says ([`Record::read`]), or gives an image without a
/// width or a height.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<SensorInfo>> {
    let Some(record) = Record::read(src, ifd, rules::SENSOR_INFO)? else {
        return Ok(None);
    };
    let numbers = [1, 2, 5, 6, 7, 8].map(|place| record.number(place));
    let [
        Some(width),
        Some(height),
        Some(left),
        Some(top),
        Some(right),
        Some(bottom),
    ] = numbers
    else {
        return Ok(None);
    };
    if width == 0 || height == 0 {
        return Ok(None);
    }
    let size = Size { width, height };
    // Each number is a SHORT, so the last column and row can be counted in.
    let sides = (right + 1)
        .checked_sub(left)
        .zip((bottom + 1).checked_sub(top));
    let picture =
        sides.and_then(|(width, height)| standard_tags::crop([left, top], [width, height], size));
    Ok(Some(SensorInfo { size, picture }))
}

#[cfg(test)]
mod tests;
