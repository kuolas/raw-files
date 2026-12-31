// SPDX-License-Identifier: GPL-3.0-or-later

//! The record in which Canon's MakerNote says how and where the camera focused: the
//! AF-area mode.
//!
//! The CR3 notes say how the record is laid out and which codes files hold
//! (`docs/formats/cr3/makernote-and-metadata.md`, sections 10 and 13). The places and
//! the codes are ExifTool's, read in its published tag documentation.

use std::io::{Read, Seek};

use super::record::Record;
use super::{AF_INFO_2, rules};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::metadata::camera_settings::focusing::FocusAreaMode;

/// The place in AFInfo2 and in AFInfo3 of the AF-area mode.
const AREA_MODE: usize = 1;

/// The focus record of a file: AFInfo2, or on a few bodies AFInfo3, which is laid out
/// the same.
#[derive(Debug)]
pub(super) struct FocusRecord(Record);

impl FocusRecord {
    /// The focus record of the MakerNote's directory `ifd`: AFInfo2 where the tag is
    /// there, and else AFInfo3. No measured file has both.
    ///
    /// `None` when the one it takes is not sound ([`Record::read`]).
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(super) fn read<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<Self>> {
        let record = match ifd.entry(AF_INFO_2) {
            Some(_) => Record::read(src, ifd, rules::AF_INFO_2)?,
            None => Record::read(src, ifd, rules::AF_INFO_3)?,
        };
        Ok(record.map(Self))
    }

    /// The AF-area mode that the record names ([`area_mode`]).
    pub(super) fn area_mode(&self) -> Option<FocusAreaMode> {
        self.0.number(AREA_MODE).and_then(area_mode)
    }
}

/// The AF-area mode that a `code` of AFInfo2 or AFInfo3 names:
///
/// - 2, one point, and 13, one point in live view, [`Single`](FocusAreaMode::Single);
/// - 9, spot AF, a point smaller than one point, [`Pinpoint`](FocusAreaMode::Pinpoint);
/// - 1, 8 and 10, a point expanded to those around it,
///   [`Dynamic`](FocusAreaMode::Dynamic);
/// - 4, automatic, 22, the whole area, and 11, live view's 49 points, among which the
///   camera chooses, [`Auto`](FocusAreaMode::Auto). So is 6, face and tracking: where
///   the camera finds no face, it chooses in the whole area;
/// - 7, zone, 12, the 9 zones of live view, 14, 16 and 17, the large zones, and 19 to
///   21, the flexible zones, [`Zone`](FocusAreaMode::Zone).
///
/// 1, 12, 16, 17 and 19 to 21 are documented only. `None` for 0, which the camera
/// writes under manual focus, and 5, face detection, which no neutral word fits, as
/// Nikon's face priority. `None` too for 15 and 18, which nothing names, and for every
/// other code.
fn area_mode(code: u32) -> Option<FocusAreaMode> {
    Some(match code {
        2 | 13 => FocusAreaMode::Single,
        9 => FocusAreaMode::Pinpoint,
        1 | 8 | 10 => FocusAreaMode::Dynamic,
        4 | 6 | 11 | 22 => FocusAreaMode::Auto,
        7 | 12 | 14 | 16 | 17 | 19..=21 => FocusAreaMode::Zone,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
