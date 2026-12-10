// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera's state that Sony's enciphered records hold: the
//! temperature around the camera, from 0x9402, the camera's own, from
//! 0x9403, the battery level, from 0x9406, and the shots taken since the
//! camera was switched on, from 0x9400.
//!
//! All four are MakerNote records Sony enciphers ([`cipher`]). Each
//! value is one byte but the shots since power-up, a 32-bit number, each
//! at a place the documentation gives for every body.
//! A wrong place gives a wrong value, never an error, so a value is read
//! only on a body whose files check it (ADR025):
//!
//! - **the ambient temperature**, byte 4 of 0x9402, signed. The record
//!   also holds the focus mode, at byte 22, which the plain tag 0x201B
//!   repeats. A body passes when the two agree on every measured file,
//!   on at least one of them at a mode other than 0: a zero equal to a
//!   zero singles out no place. [`AMBIENT`] lists the bodies that pass;
//! - **the camera's temperature**, byte 5 of 0x9403, signed. Nothing in
//!   the file repeats it, so it is read only where the files show how it
//!   behaves: on the ILCE-7M2, where it never moves by more than 2
//!   within a minute over 5,135 files of one camera;
//! - **the battery level**, byte 7 of 0x9406. Nothing repeats it
//!   either. On the same files it falls from picture to picture, rises
//!   when the battery is changed, and never moves by more than 1 within
//!   a minute. It reaches 108, so it is given as stored, not as a
//!   percentage. The newest bodies write another layout, which the
//!   documentation gives no body for;
//! - **the shots since power-up**, bytes 10 to 13 of 0x9400, a 32-bit
//!   number. Nothing repeats it, and the documentation says it is valid
//!   "only for some models". On the ILCE-7M2's files it rises by one
//!   from shot to shot and starts again at 1 when the camera is switched
//!   on, and does nothing else; other bodies hold numbers from 18,197 to
//!   106,457 there.
//!
//! Each record is read only where its first byte, as stored, is the one
//! the body's measured files write. That byte stands in for the
//! firmware, which no table here names (ADR025): a firmware that kept
//! the byte and moved a value would still give a wrong one. A record
//! enciphered twice, as ExifTool 9.04 to 9.10 rewrote some, shows
//! another first byte, and gives nothing.
//!
//! A 0x9402 checks itself too, as it is read: its second byte must be 1,
//! as on every measured file of the bodies listed, and its focus mode
//! must equal the file's own 0x201B.
//!
//! The ARW notes give the places, the checks and the files behind them
//! (`docs/formats/arw/makernote-and-metadata.md`, section 4).
//!
//! [`cipher`]: super::cipher

use std::io::{Read, Seek};

use super::rules;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::Cipher;
use crate::io::Source;

/// The Sony MakerNote tag of the record that holds the ambient
/// temperature and a copy of the focus mode: UNDEFINED bytes, enciphered.
const TAG_9402: u16 = 0x9402;

/// The Sony MakerNote tag of the record that holds the camera's
/// temperature: UNDEFINED bytes, enciphered.
const TAG_9403: u16 = 0x9403;

/// Each first byte of a 0x9402 that is read, as stored, with the bodies
/// whose measured files write it, by the Model their Exif records, in
/// the order of the ARW notes' table (section 4).
///
/// A body is listed when 0x9402's focus mode equals the plain 0x201B on
/// every measured file, on one at least at a mode other than 0, and the
/// record's second byte is 1 on each. A body not listed gives no ambient
/// temperature: the A-mount bodies and most of the DSC compacts, whose
/// focus mode differs or whose record has another shape; the bodies that
/// record no 0x201B; and the bodies whose measured files are all in
/// manual focus.
const AMBIENT: &[(u8, &[&str])] = &[
    (0x20, &["ILCE-6000", "ILCE-6001"]),
    (0x24, &["ILCE-7M5"]),
    (0x28, &["ILCE-9"]),
    (0x30, &["ILCE-7", "ILCE-7R"]),
    (0x39, &["ILCE-6700", "ILCE-7CM2", "ZV-E1"]),
    (0x4c, &["ILME-FX2"]),
    (0x51, &["ILCE-7C", "ZV-1", "ZV-1M2", "ZV-E10"]),
    (0x5c, &["ILCE-7RM5", "ILME-FX30"]),
    (0x5d, &["ILCE-1"]),
    (0x6a, &["ILCE-7M4"]),
    (
        0x6c,
        &[
            "DSC-RX100M5A",
            "DSC-RX100M6",
            "ILCE-7M3",
            "ILCE-7RM3",
            "ILCE-7RM3A",
        ],
    ),
    (0x70, &["ILCE-3000", "NEX-3N", "NEX-5R", "NEX-5T", "NEX-6"]),
    (0x87, &["DSC-RX1RM3"]),
    (0x88, &["ILCE-5000"]),
    (0x92, &["ILCE-6500"]),
    (
        0x95,
        &[
            "DSC-RX0M2",
            "DSC-RX100M7",
            "DSC-RX100M7A",
            "ILCE-6100",
            "ILCE-6400",
            "ILCE-6400A",
            "ILCE-6600",
            "ILCE-7RM4",
            "ILCE-7RM4A",
            "ILCE-9M2",
        ],
    ),
    (0xa0, &["DSC-HX95", "DSC-HX99"]),
    (0xbb, &["ILCE-6300", "ILCE-7RM2"]),
    (0xc5, &["ILCE-1M2", "ZV-E10M2"]),
    (0xd3, &["ILCE-7SM3", "ILME-FX3"]),
    (0xd7, &["ILCE-5100", "ILCE-7M2", "ILCE-QX1", "UMC-R10C"]),
    (0xec, &["DSC-RX10M4"]),
];

/// The first byte of 0x9402, as stored, that the measured files of the
/// body whose Model is `model` write; `None` for a body [`AMBIENT`] does
/// not list.
fn ambient_first_byte(model: &str) -> Option<u8> {
    AMBIENT
        .iter()
        .find(|&&(_, bodies)| bodies.contains(&model))
        .map(|&(first, _)| first)
}

/// The Sony MakerNote tag of the record that holds the battery level:
/// UNDEFINED bytes, enciphered.
const TAG_9406: u16 = 0x9406;

/// The Sony MakerNote tag of the record that holds the shots since
/// power-up: UNDEFINED bytes, enciphered.
const TAG_9400: u16 = 0x9400;

/// The one body whose files show how the camera's temperature, the
/// battery level and the shots since power-up behave, by the Model its
/// Exif records.
const ILCE_7M2: &str = "ILCE-7M2";

/// The first byte of the ILCE-7M2's 0x9403, as its measured files store
/// it, at firmware 1.21, 2.00 and 4.01.
const FIRST_9403: u8 = 0x1b;

/// Where 0x9402 holds the byte that is 1 on every measured file of the
/// bodies [`AMBIENT`] lists.
const SHAPE_AT: usize = 1;

/// Where 0x9402 holds the ambient temperature, a signed byte.
const AMBIENT_AT: usize = 4;

/// Where 0x9402 holds its copy of the focus mode, under a high bit that
/// is not part of it.
const FOCUS_MODE_AT: usize = 22;

/// How many bytes of 0x9402 are read: through its copy of the focus
/// mode. Every measured record holds 400 bytes.
const HEAD_9402: u32 = 23;

/// Where 0x9403 holds the camera's temperature, a signed byte.
const CAMERA_AT: usize = 5;

/// How many bytes of 0x9403 are read: through the camera's temperature.
/// Every measured record of the ILCE-7M2 holds 1,000 bytes.
const HEAD_9403: u32 = 6;

/// The first byte of the ILCE-7M2's 0x9406, as its measured files store
/// it, at firmware 1.21, 2.00 and 4.01. The newest bodies' other layout
/// starts with another.
const FIRST_9406: u8 = 0x08;

/// Where 0x9406 holds the battery level.
const BATTERY_AT: usize = 7;

/// How many bytes of 0x9406 are read: through the battery level. Every
/// measured record holds 64 bytes.
const HEAD_9406: u32 = 8;

/// The first byte of the ILCE-7M2's 0x9400, as its measured files store
/// it, at firmware 1.21, 2.00 and 4.01. The ILCE-7S and ILCE-7RM2 store
/// it too.
const FIRST_9400: u8 = 0x24;

/// Where 0x9400 holds the shots since power-up, a 32-bit number in the
/// MakerNote's byte order.
const POWER_UP_AT: usize = 10;

/// How many bytes of 0x9400 are read: through the shots since power-up.
/// Every measured record of the ILCE-7M2 holds 556 bytes.
const HEAD_9400: u32 = 14;

/// The values read from a file's records, each `None` where the file
/// gives none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct State {
    /// The temperature around the camera, in degrees Celsius.
    pub(super) ambient_temperature: Option<i32>,
    /// The camera's own temperature, in degrees Celsius.
    pub(super) camera_temperature: Option<i32>,
    /// The battery level, as stored.
    pub(super) battery_level: Option<u32>,
    /// The shots taken since the camera was switched on.
    pub(super) shots_since_power_up: Option<u32>,
}

/// The camera's state that the enciphered records of `ifd`, a Sony
/// MakerNote IFD, hold, deciphered by `cipher`, in the file of the body
/// whose Model is `model`.
///
/// Each value is `None` when the body is not one its record is read on,
/// or the file records no Model; when the record is missing, is not of
/// type UNDEFINED or BYTE, starts with another byte than the body's
/// measured files write, or is too short for the value; and when
/// `cipher` is not Sony's. The ambient temperature is `None` too when
/// the record does not check itself, as the module says, or holds 0.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: Option<&str>,
    cipher: Cipher,
) -> Result<State> {
    let Some(model) = model else {
        return Ok(State::default());
    };
    Ok(State {
        ambient_temperature: ambient_temperature(src, ifd, model, cipher)?,
        camera_temperature: camera_temperature(src, ifd, model, cipher)?,
        battery_level: battery_level(src, ifd, model, cipher)?,
        shots_since_power_up: shots_since_power_up(src, ifd, model, cipher)?,
    })
}

/// The first `len` bytes of the record of tag `tag` that `ifd` holds,
/// deciphered by `cipher`, when its first byte as stored is `first`.
/// `None` when there is no such record of type UNDEFINED or BYTE, when it
/// starts with another byte, and when `cipher` is not Sony's.
fn record<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    tag: u16,
    len: u32,
    first: u8,
    cipher: Cipher,
) -> Result<Option<Vec<u8>>> {
    let Some(mut record) = ifd.head(src, tag, len)? else {
        return Ok(None);
    };
    if record.first() != Some(&first) {
        return Ok(None);
    }
    Ok(cipher.decipher(tag, &mut record)?.then_some(record))
}

/// The ambient temperature that `ifd`'s 0x9402 holds, on a body
/// [`AMBIENT`] lists, where the record checks itself: its second byte is
/// 1, and its focus mode, the low seven bits of byte 22, equals the one
/// 0x201B records. `None` otherwise, when the file records no 0x201B,
/// and for a temperature of 0, which the camera writes where it has no
/// reading.
fn ambient_temperature<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: &str,
    cipher: Cipher,
) -> Result<Option<i32>> {
    let Some(first) = ambient_first_byte(model) else {
        return Ok(None);
    };
    let Some([focus_mode]) = ifd.held(rules::FOCUS_MODE) else {
        return Ok(None);
    };
    let Some(record) = record(src, ifd, TAG_9402, HEAD_9402, first, cipher)? else {
        return Ok(None);
    };
    let (Some(&shape), Some(&stored), Some(&copy)) = (
        record.get(SHAPE_AT),
        record.get(AMBIENT_AT),
        record.get(FOCUS_MODE_AT),
    ) else {
        return Ok(None);
    };
    if shape != 1 || copy & 0x7F != focus_mode {
        return Ok(None);
    }
    let temperature = i8::from_le_bytes([stored]);
    Ok((temperature != 0).then_some(i32::from(temperature)))
}

/// The camera's temperature that `ifd`'s 0x9403 holds, on the ILCE-7M2.
fn camera_temperature<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: &str,
    cipher: Cipher,
) -> Result<Option<i32>> {
    if model != ILCE_7M2 {
        return Ok(None);
    }
    let Some(record) = record(src, ifd, TAG_9403, HEAD_9403, FIRST_9403, cipher)? else {
        return Ok(None);
    };
    Ok(record
        .get(CAMERA_AT)
        .map(|&stored| i32::from(i8::from_le_bytes([stored]))))
}

/// The battery level that `ifd`'s 0x9406 holds, on the ILCE-7M2, as
/// stored.
fn battery_level<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: &str,
    cipher: Cipher,
) -> Result<Option<u32>> {
    if model != ILCE_7M2 {
        return Ok(None);
    }
    let Some(record) = record(src, ifd, TAG_9406, HEAD_9406, FIRST_9406, cipher)? else {
        return Ok(None);
    };
    Ok(record.get(BATTERY_AT).map(|&level| u32::from(level)))
}

/// The shots since power-up that `ifd`'s 0x9400 holds, on the ILCE-7M2,
/// as stored, but 0: a count that includes the picture cannot be 0, and
/// no measured file holds it.
fn shots_since_power_up<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: &str,
    cipher: Cipher,
) -> Result<Option<u32>> {
    if model != ILCE_7M2 {
        return Ok(None);
    }
    let Some(record) = record(src, ifd, TAG_9400, HEAD_9400, FIRST_9400, cipher)? else {
        return Ok(None);
    };
    let Some(&[b0, b1, b2, b3]) = record.get(POWER_UP_AT..POWER_UP_AT + 4) else {
        return Ok(None);
    };
    let count = ifd.order().u32([b0, b1, b2, b3]);
    Ok((count != 0).then_some(count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_body_is_listed_once_and_the_first_bytes_in_order() {
        assert!(AMBIENT.is_sorted_by(|a, b| a.0 < b.0));
        let mut bodies: Vec<&str> = AMBIENT
            .iter()
            .flat_map(|&(_, bodies)| bodies)
            .copied()
            .collect();
        assert_eq!(bodies.len(), 54);
        bodies.sort_unstable();
        bodies.dedup();
        assert_eq!(bodies.len(), 54);
    }

    #[test]
    fn each_head_holds_the_bytes_read_from_it() {
        for at in [SHAPE_AT, AMBIENT_AT, FOCUS_MODE_AT] {
            assert!(at < HEAD_9402 as usize);
        }
        assert!(CAMERA_AT < HEAD_9403 as usize);
        assert!(BATTERY_AT < HEAD_9406 as usize);
        assert!(POWER_UP_AT + 4 <= HEAD_9400 as usize);
    }

    #[test]
    fn no_listed_first_byte_is_one_the_cipher_leaves_as_it_is() {
        // A record enciphered twice shows another first byte only where
        // the cipher changes that byte.
        let firsts = AMBIENT
            .iter()
            .map(|&(first, _)| first)
            .chain([FIRST_9403, FIRST_9406, FIRST_9400]);
        for first in firsts {
            assert_ne!(
                super::super::cipher::encipher(&[first]),
                [first],
                "{first:#04x}"
            );
        }
    }
}
