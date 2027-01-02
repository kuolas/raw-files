// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera's clock was set, from Canon's TimeInfo: its offset from UTC, and
//! whether daylight saving time was on.
//!
//! TimeInfo is four LONGs: the length of the record, the time zone in minutes, a code for
//! a city, and the minutes that daylight saving time adds.
//!
//! The CR3 notes say what the files hold
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 10).

use super::record::Record;

/// The place in TimeInfo of the time zone, in minutes east of UTC.
const TIME_ZONE: usize = 1;

/// The place in TimeInfo of daylight saving time, in minutes.
const DAYLIGHT_SAVING: usize = 3;

/// The offset of the camera's clock from UTC that `time_info` records, in minutes east
/// of UTC. It is the time zone alone, which has the hour of daylight saving time in it
/// already, unlike Nikon's.
///
/// The city is not asked for. Many PowerShots and some EOS M bodies name none. The time
/// zone is that of the clock all the same, as PowerShot files with a GPS time show.
///
/// `None` past the record's end, and for a number that 16 bits do not hold. The offset is
/// not bounded here:
/// [`fill_missing_offset`](crate::formats::makernote::fill_missing_offset) refuses one
/// that no clock has.
pub(super) fn offset(time_info: &Record) -> Option<i16> {
    i16::try_from(time_info.signed_long(TIME_ZONE)?).ok()
}

/// Whether daylight saving time was on, from the minutes that `time_info` records for
/// it: 0 off and 60 on. `None` for any other number.
pub(super) fn daylight_saving_time(time_info: &Record) -> Option<bool> {
    match time_info.number(DAYLIGHT_SAVING)? {
        0 => Some(false),
        60 => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
