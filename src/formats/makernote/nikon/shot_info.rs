// SPDX-License-Identifier: GPL-3.0-or-later

//! ShotInfo, the Nikon MakerNote record of how the picture was shot
//! ([`SHOT_INFO`]): what of it raw-files reads, the camera's roll, pitch
//! and yaw, through the file's key ([`cipher`](super::cipher)).
//!
//! The record starts with its version, four ASCII digits, and is
//! encrypted after them at most versions. Its layout goes with the body
//! and changes with the firmware, so its head holds offsets to its parts.
//! One of them points at the orientation record: three 32-bit
//! little-endian numbers, the camera's roll, pitch and yaw. Each is a
//! number of degrees from 0 up to 360, in fixed point with 16 bits after
//! the point.
//!
//! A wrong place gives a wrong value, never an error, so the angles are
//! read only on a body whose files single out the place of that offset
//! (ADR025). An upright file cannot: it holds a roll near 0 at more than
//! one place. A file turned a quarter turn can: its roll must be near 90
//! or 270 degrees, as its Exif orientation says. [`PLACES`] lists the
//! bodies whose turned files agree at one place, and at no other.
//!
//! Nothing in a file can check the angles as they are read. A file shot
//! with the camera's rotation setting off records an upright orientation
//! whatever its roll, so the orientation cannot. The record's version
//! stands in for the firmware instead (ADR025): the angles are read
//! where ShotInfo carries the version the body's measured files write,
//! on any firmware. The offset follows the orientation record as ShotInfo
//! grows from one firmware to the next, and its own place stays. A
//! firmware that kept the version and moved the offset's place would
//! give wrong angles.
//!
//! Only the bytes read are decrypted: the head through the offset, and
//! the twelve bytes it points at. The cipher's stream gives the byte for
//! any position ([`Key::apply_at`]), so the tens of kilobytes between
//! them are neither read nor decrypted.
//!
//! The NEF notes give the places, the check and the files behind them
//! (`docs/formats/nef/makernote-and-metadata.md`, section 7).

use std::io::{Read, Seek};

use super::SHOT_INFO;
use super::cipher::{Encryption, Key, encryption, version};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::rational::Rational;

/// Each body whose turned files single out the place of the offset to
/// the orientation record: the Model its Exif records, the version its
/// measured files' ShotInfo carries, as a number, and the place of the
/// offset, a 32-bit little-endian number.
const PLACES: &[(&str, u16, usize)] = &[
    ("NIKON D7200", 236, 132),
    ("NIKON Z 30", 807, 152),
    ("NIKON Z 9", 805, 132),
];

/// What one degree is in the numbers of the orientation record: 2^16.
const DEGREE: u32 = 65_536;

/// The first number that is no angle: 360 degrees.
const FULL_TURN: u32 = 360 * DEGREE;

/// How many bytes the orientation record holds: three 32-bit numbers.
const RECORD_LEN: u64 = 12;

/// The camera's angles as a ShotInfo records them, each in degrees, the
/// stored number over 2^16, and `None` where the file gives none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Angles {
    /// How far the camera was turned about the axis of its lens.
    pub(super) roll: Option<Rational>,
    /// How far the camera was tilted up or down.
    pub(super) pitch: Option<Rational>,
    /// The third angle, which the documentation calls the yaw.
    pub(super) yaw: Option<Rational>,
}

/// The camera's angles that the ShotInfo of `ifd`, a Nikon MakerNote
/// IFD, holds, decrypted with `key`, in the file of the body whose Model
/// is `model`.
///
/// None of them when the body is not one [`PLACES`] lists, or the file
/// records no Model; when the file gives no key; when there is no
/// ShotInfo of type UNDEFINED or BYTE, or it carries another version
/// than the body's measured files write; when the offset does not lie
/// after its own place, or the record it points at does not lie inside
/// ShotInfo; and when the three numbers are all zero, or the roll is no
/// angle. A pitch or a yaw that is no angle is `None` on its own: the
/// D7200 records the roll alone.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: Option<&str>,
    key: Option<Key>,
) -> Result<Angles> {
    Ok(angles(src, ifd, model, key)?.unwrap_or_default())
}

/// What [`read`] gives, `None` where it gives nothing.
fn angles<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: Option<&str>,
    key: Option<Key>,
) -> Result<Option<Angles>> {
    let (Some(model), Some(key)) = (model, key) else {
        return Ok(None);
    };
    let Some(&(_, listed, place)) = PLACES.iter().find(|&&(body, _, _)| body == model) else {
        return Ok(None);
    };
    // The head, through the offset.
    let Ok(head_len) = u64::try_from(place + 4) else {
        return Ok(None);
    };
    let Some(mut head) = ifd.head(src, SHOT_INFO, head_len)? else {
        return Ok(None);
    };
    if version(&head) != Some(listed) {
        return Ok(None);
    }
    let Some(Encryption::From(from)) = encryption(SHOT_INFO, &head) else {
        return Ok(None);
    };
    key.apply(&mut head, from);
    // An offset into the head points at no record: 0, as a ShotInfo
    // without the record holds, among them.
    let Some(offset) = le_u32(&head, place)
        .map(u64::from)
        .filter(|&offset| offset >= head_len)
    else {
        return Ok(None);
    };
    let Some(mut record) = ifd.part(src, SHOT_INFO, offset, RECORD_LEN)? else {
        return Ok(None);
    };
    let Ok(at) = usize::try_from(offset) else {
        return Ok(None);
    };
    key.apply_at(&mut record, from, at);
    let (Some(roll), Some(pitch), Some(yaw)) =
        (le_u32(&record, 0), le_u32(&record, 4), le_u32(&record, 8))
    else {
        return Ok(None);
    };
    if [roll, pitch, yaw] == [0; 3] {
        return Ok(None);
    }
    // The roll is the one angle the files check: a record whose roll is
    // no angle is not the orientation record.
    let Some(roll) = angle(roll) else {
        return Ok(None);
    };
    Ok(Some(Angles {
        roll: Some(roll),
        pitch: angle(pitch),
        yaw: angle(yaw),
    }))
}

/// The 32-bit little-endian number at byte `at` of `bytes`; `None` when
/// they end before it does.
pub(super) fn le_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let number = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(number.try_into().ok()?))
}

/// The angle that `stored`, a number of the orientation record, holds, in
/// degrees: the number over 2^16, as stored. `None` for 360 degrees or
/// more, which is no angle, as the `FFFFFFFF` the D7200 leaves where it
/// records no pitch and no yaw.
fn angle(stored: u32) -> Option<Rational> {
    (stored < FULL_TURN).then_some(Rational {
        numerator: stored,
        denominator: DEGREE,
    })
}

#[cfg(test)]
mod tests;
