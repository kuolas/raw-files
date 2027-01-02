// SPDX-License-Identifier: GPL-3.0-or-later

//! The white balance as shot of the PowerShot G9, from Canon's WBInfo.
//!
//! The G9 is the one body of the public CR2 files that writes no ColorData. Its WBInfo is
//! 2,048 bytes of 32-bit numbers, after the first two of which lie two sets of four for each
//! of ten settings. Of each setting the first set is read. ShotInfo's code of the white
//! balance says which setting is the one of the photo.
//!
//! The CR2 notes say what the one file shows (`docs/formats/cr2/raw-data.md`, section 7,
//! "The PowerShot G9").

use std::io::{Read, Seek};

use super::record::Record;
use super::{rules, settings};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;

/// How many bytes the record has.
const LEN: usize = 2048;

/// How many 32-bit numbers lie before the sets, and how many the two sets of a setting
/// take.
const SETS_AT: usize = 2;
const SETTING_LEN: usize = 8;

/// The levels of the white balance as shot that the WBInfo of the MakerNote `ifd` records,
/// red, green and blue, read from `src`. `None` when the record is missing or has
/// another length or type, and when ShotInfo names no setting of it ([`setting`]).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn as_shot<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<[f64; 3]>> {
    let Some(record) = ifd.get(src, rules::WB_INFO)? else {
        return Ok(None);
    };
    let shot_info = Record::read(src, ifd, rules::SHOT_INFO)?;
    let code = shot_info.and_then(|info| settings::white_balance_code(&info));
    let Some(setting) = code.and_then(setting).filter(|_| record.len() == LEN) else {
        return Ok(None);
    };
    let (numbers, _) = record.as_chunks();
    // The order is green, red, blue and green.
    let first = SETS_AT + setting * SETTING_LEN;
    let [green, red, blue] = [0, 1, 2].map(|place| {
        let number = numbers.get(first + place)?;
        Some(f64::from(ifd.order().u32(*number).cast_signed()))
    });
    Ok(red
        .zip(green)
        .zip(blue)
        .map(|((red, green), blue)| [red, green, blue]))
}

/// The place among the settings of WBInfo of the one that ShotInfo's `code` of the white
/// balance names: 15, a custom white balance, which the one file holds. The others are
/// documented only, and are those whose name is the same in both records.
///
/// - 0 is auto here. The metadata takes Exif's word where a file holds 0
///   ([`settings::camera_settings`]), since it does not always name the setting. Here it
///   names the set of auto, as the documentation has it. No file shows that.
/// - 6, custom, and 14, daylight fluorescent, have no set of that name.
fn setting(code: u32) -> Option<usize> {
    Some(match code {
        // Auto, daylight, cloudy, tungsten and fluorescent.
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        // Flash and underwater, after one for a fluorescent lamp of high color temperature.
        5 => 6,
        17 => 7,
        // The two custom ones.
        15 => 8,
        16 => 9,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
