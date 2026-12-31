// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera's state that Canon's MakerNote records: the camera's temperature, the
//! picture's place in a burst, how the camera was held and, in a CR3, how many times the
//! shutter was released.
//!
//! The CR3 notes say where each value lies, and what checks it on files
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 12). The places are
//! ExifTool's, read in its published tag documentation. I measured four more on the public
//! files: those of the temperature in CameraInfo, on seven of the bodies in
//! [`COUNT_PLACES`].

use std::io::{Read, Seek};

use super::record::Record;
use super::{CAMERA_INFO, rules};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::metadata::Metadata;
use crate::metadata::camera_settings::shutter_release::ReleaseMode;
use crate::metadata::camera_state::CameraState;
use crate::rational::Rational;

/// The places in ShotInfo that this file reads.
mod shot_info_places {
    /// The picture's place in a burst.
    pub(super) const SEQUENCE_NUMBER: usize = 9;
    /// The camera's temperature.
    pub(super) const CAMERA_TEMPERATURE: usize = 12;
    /// The last place of a ShotInfo of 34 numbers.
    pub(super) const LAST: usize = 33;
}

/// The places in LevelInfo that this file reads.
mod level_info_places {
    /// The camera's roll.
    pub(super) const ROLL: usize = 4;
    /// Its pitch.
    pub(super) const PITCH: usize = 5;
}

/// The number that stands for 0 degrees: what Canon adds to a temperature in degrees Celsius, so that it stores no negative
/// number.
const TEMPERATURE_OF_0: i32 = 128;

/// Where the record CameraInfo of some bodies holds the shutter count, and the byte that
/// checks it.
struct CountPlace {
    /// The models, by the name their files record.
    models: &'static [&'static str],
    /// The byte that holds the camera's temperature plus 128, as number 12 of ShotInfo
    /// does.
    temperature_at: u64,
    /// The first byte of the count, 32 bits long.
    count_at: u64,
}

/// The bodies whose shutter count is read.
///
/// A body is listed where the count rises from picture to picture, over three files or
/// more of one camera, and where one byte alone equals ShotInfo's temperature on every
/// file. The documentation has a place for two more, the EOS R3 and R100, and there are
/// too few files of them.
const COUNT_PLACES: [CountPlace; 5] = [
    CountPlace {
        models: &["Canon EOS R5", "Canon EOS R6"],
        temperature_at: 2522,
        count_at: 2801,
    },
    CountPlace {
        models: &["Canon EOS R6m2", "Canon EOS R8", "Canon EOS R50"],
        temperature_at: 3058,
        count_at: 3369,
    },
    CountPlace {
        models: &["Canon EOS R7", "Canon EOS R10"],
        temperature_at: 2912,
        count_at: 3219,
    },
    CountPlace {
        models: &["Canon EOS RP"],
        temperature_at: 83,
        count_at: 2400,
    },
    CountPlace {
        models: &["Canon PowerShot G5 X Mark II"],
        temperature_at: 2438,
        count_at: 2709,
    },
];

/// What stands for no count. The documentation says so of the EOS R7, for pictures merged
/// from several, such as panoramas. No measured CR3 holds either. A camera whose count is
/// 65,535 gives none for that one picture.
const NO_COUNT: [u32; 2] = [0, 65_535];

/// How many times the camera had released its shutter, from the record CameraInfo of
/// `ifd`, a directory of the timed metadata of a CR3. `metadata` is what the rest of the
/// file gave: the camera's model, which says where the count lies ([`COUNT_PLACES`]), and
/// its temperature.
///
/// The record says nothing of its own layout, which differs from body to body. So the
/// file has to check it: the temperature in CameraInfo has to equal ShotInfo's. A
/// firmware that moved the count and not the temperature would still give a wrong count.
///
/// `None` for another model, where the two differ or ShotInfo has none, where the
/// record is missing or ends before the count, and for the numbers of [`NO_COUNT`].
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn shutter_count<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    metadata: &Metadata,
) -> Result<Option<u32>> {
    let Some(model) = metadata.camera.recorded_model.as_deref() else {
        return Ok(None);
    };
    let place = COUNT_PLACES.iter().find(|of| of.models.contains(&model));
    let (Some(place), Some(temperature)) = (place, metadata.camera_state.camera_temperature) else {
        return Ok(None);
    };
    let copy = ifd.part(src, CAMERA_INFO, place.temperature_at, 1)?;
    let copy = copy.and_then(|copy| copy.first().copied());
    if copy.map(|copy| i32::from(copy) - TEMPERATURE_OF_0) != Some(temperature) {
        return Ok(None);
    }
    let count = ifd.part(src, CAMERA_INFO, place.count_at, 4)?;
    let count = count.and_then(|count| <[u8; 4]>::try_from(count).ok());
    let count = count.map(|count| ifd.order().u32(count));
    Ok(count.filter(|count| !NO_COUNT.contains(count)))
}

/// The state the camera was in, from what the MakerNote's directory `ifd` records.
/// `shot_info` is its record ShotInfo, which its caller has read, and `release_mode` the
/// one that the same MakerNote gave:
///
/// - **the camera's temperature** ([`camera_temperature`]);
/// - **the place in a burst** ([`sequence_number`]);
/// - **the roll and the pitch** ([`angles`]).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn camera_state<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    shot_info: Option<&Record>,
    release_mode: Option<ReleaseMode>,
) -> Result<CameraState> {
    let level_info = Record::read(src, ifd, rules::LEVEL_INFO)?;
    let (roll, pitch) = level_info.as_ref().and_then(angles).unzip();
    Ok(CameraState {
        camera_temperature: shot_info.and_then(camera_temperature),
        sequence_number: shot_info
            .filter(|_| release_mode == Some(ReleaseMode::Continuous))
            .and_then(sequence_number),
        roll,
        pitch,
        ..CameraState::default()
    })
}

/// The camera's roll and its pitch in degrees, from LevelInfo, `level_info`, which
/// stores each in tenths of a degree, from 0 up to 3,600. Both are given as stored,
/// over 10.
///
/// `None` where either is a full turn or more, or where the record ends before them.
fn angles(level_info: &Record) -> Option<(Rational, Rational)> {
    let angle = |place| {
        let tenths = level_info.number(place)?;
        (tenths < 3600).then_some(Rational {
            numerator: tenths,
            denominator: 10,
        })
    };
    angle(level_info_places::ROLL).zip(angle(level_info_places::PITCH))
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
    Some(i32::from(number) - TEMPERATURE_OF_0)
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
