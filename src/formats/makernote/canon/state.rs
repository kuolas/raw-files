// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera's state that Canon's MakerNote records: the camera's temperature and the
//! picture's place in a burst.
//!
//! The CR3 notes say where each value lies, and what checks it on files
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 12). The places are
//! ExifTool's, read in its published tag documentation.

use super::record::Record;
use crate::metadata::camera_settings::shutter_release::ReleaseMode;
use crate::metadata::camera_state::CameraState;

/// The places in ShotInfo that this file reads.
mod shot_info_places {
    /// The picture's place in a burst.
    pub(super) const SEQUENCE_NUMBER: usize = 9;
    /// The camera's temperature.
    pub(super) const CAMERA_TEMPERATURE: usize = 12;
    /// The last place of a ShotInfo of 34 numbers.
    pub(super) const LAST: usize = 33;
}

/// The state the camera was in, from its record ShotInfo, `shot_info`, which its caller
/// has read. `release_mode` is the one that the same MakerNote gave:
///
/// - **the camera's temperature** ([`camera_temperature`]);
/// - **the place in a burst** ([`sequence_number`]).
pub(super) fn camera_state(
    shot_info: Option<&Record>,
    release_mode: Option<ReleaseMode>,
) -> CameraState {
    CameraState {
        camera_temperature: shot_info.and_then(camera_temperature),
        sequence_number: shot_info
            .filter(|_| release_mode == Some(ReleaseMode::Continuous))
            .and_then(sequence_number),
        ..CameraState::default()
    }
}

/// The camera's temperature in degrees Celsius: number 12 of `shot_info` less 128, where
/// it is from 1 to 255.
///
/// `None` for 0, which the oldest DSLRs write, and the compacts that write no CR3. It would be -128 degrees.
/// `None` too in a record of fewer than 34 numbers. The EOS-1D and EOS-1Ds have 27, and
/// their number 12 is no temperature.
fn camera_temperature(shot_info: &Record) -> Option<i32> {
    shot_info.number(shot_info_places::LAST)?;
    let number = shot_info.number(shot_info_places::CAMERA_TEMPERATURE)?;
    let number = u8::try_from(number).ok().filter(|&number| number != 0)?;
    Some(i32::from(number) - 128)
}

/// The picture's place in its burst: number 9 of `shot_info`, where it is above 0.
///
/// `None` for 0, which EOS bodies write in continuous drive too. The caller asks only
/// for a picture taken in continuous drive. In a drive mode that nothing names,
/// JPEGs of a PowerShot hold a 1, and most were taken alone.
fn sequence_number(shot_info: &Record) -> Option<u32> {
    let number = shot_info.signed_short(shot_info_places::SEQUENCE_NUMBER)?;
    u32::try_from(number).ok().filter(|&number| number != 0)
}

#[cfg(test)]
mod tests;
