// SPDX-License-Identifier: GPL-3.0-or-later

//! The lens's identifier and firmware, from Sony's MakerNote.
//!
//! A Sony file names its lens by a number, which
//! [`Lens::identifier`](crate::Lens::identifier) gives and a table of
//! lenses is keyed by (ADR022), and an E-mount lens reports its firmware's
//! version, which [`Lens::firmware`](crate::Lens::firmware) gives. Neither
//! is a standard tag.
//!
//! An E-mount lens's number is held only in records Sony enciphers
//! ([`cipher`]). 0x940C holds it at bytes 9 and 10, and the firmware at
//! bytes 20 and 21. A wrong place gives a wrong value, never an error, so
//! 0x940C's number is read only where a second record names the same
//! one for an E-mount lens (ADR025):
//!
//! - 0x9050, on the bodies of its layouts a and b ([`record_9050`]);
//! - else 0x9416, of the newer bodies: byte 74 is 2, E-mount, and the
//!   number is at bytes 75 and 76.
//!
//! The two records' agreement is the file's own check, as 0x9050's exposure
//! time is for its fields (ADR025), so neither record is tied to a list of
//! bodies: a wrong place in either would have to hold, by chance, an
//! E-mount mark and the same 16-bit number, not 0, as the other's. A body
//! whose records were never measured is read the same way, file by file.
//! Where both name a lens, 0x9050 agrees with 0x940C on every measured
//! file, and 0x9416 on every one but the ILME-FX2's, which the check leaves
//! out; so do the bodies whose 0x9416 holds no lens at these places, such
//! as the ILCE-7M5, whose places the documentation gives otherwise. A
//! number of 0, behind a lens that reports none, is no number.
//!
//! A lens that is not E-mount is named, plainly, by 0xB027, LensType: an
//! A-mount lens on an A-mount body or behind Sony's adapter, or a lens
//! behind another maker's adapter that reports such a number. 65535,
//! which E-mount bodies record for every E-mount lens, names none. No
//! measured file names both kinds; where one did, the E-mount number
//! would be taken.
//!
//! The ARW notes give the places, the checks and the files behind them
//! (`docs/formats/arw/makernote-and-metadata.md`, sections 4 and 9.5).
//!
//! [`cipher`]: super::cipher
//! [`record_9050`]: super::record_9050

use std::io::{Read, Seek};

use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::Cipher;
use crate::io::Source;
use crate::metadata::lens::{FirmwareVersion, LensIdentifier};

use super::rules;

/// The Sony MakerNote tag of the record that holds the E-mount lens's
/// number and firmware: UNDEFINED bytes, enciphered.
const LENS_RECORD: u16 = 0x940C;

/// Where 0x940C holds the lens's number, a little-endian 16-bit number.
const LENS_RECORD_NUMBER_AT: usize = 9;

/// Where 0x940C holds the lens's firmware, a little-endian 16-bit number.
const LENS_RECORD_FIRMWARE_AT: usize = 20;

/// The Sony MakerNote tag of the newer bodies' record that names the
/// lens a second time: UNDEFINED bytes, enciphered.
const RECORD_9416: u16 = 0x9416;

/// Where 0x9416 holds the lens's mount, the number right after it.
const RECORD_9416_MOUNT_AT: usize = 74;

/// The lens mount byte of 0x9416 for an E-mount lens.
const E_MOUNT: u8 = 2;

/// 0xB027's value for an E-mount lens, which names none.
const NO_LENS_TYPE: u32 = 65535;

/// The lens values a Sony file gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SonyLens {
    pub(super) identifier: Option<LensIdentifier>,
    pub(super) firmware: Option<FirmwareVersion>,
}

/// The lens values of the Sony MakerNote IFD `ifd`, deciphered by
/// `cipher`, whose 0x9050 names `from_9050` as its E-mount lens's number,
/// if it does.
///
/// [`LensIdentifier::SonyE`] and the firmware when 0x940C's number is not
/// 0 and equals `from_9050`, or else 0x9416's for an E-mount lens. Else
/// [`LensIdentifier::SonyA`] from 0xB027, with no firmware, unless it is
/// 65535. A record of a type other than UNDEFINED or BYTE gives none of
/// its values, and one too short for a field gives no value of it; under
/// a `cipher` other than Sony's, only 0xB027 is read. A firmware of 0 is
/// none.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    cipher: Cipher,
    from_9050: Option<u16>,
) -> Result<SonyLens> {
    if let Some(lens) = e_mount(src, ifd, cipher, from_9050)? {
        return Ok(lens);
    }
    let identifier = ifd
        .held(rules::LENS_TYPE)
        .and_then(|[number]| (number != NO_LENS_TYPE).then_some(LensIdentifier::SonyA(number)));
    Ok(SonyLens {
        identifier,
        firmware: None,
    })
}

/// The E-mount lens's values, when 0x940C's number is checked as
/// [`read`] says; `None` otherwise.
fn e_mount<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    cipher: Cipher,
    from_9050: Option<u16>,
) -> Result<Option<SonyLens>> {
    let Some(record) = deciphered(src, ifd, cipher, LENS_RECORD, LENS_RECORD_FIRMWARE_AT + 2)?
    else {
        return Ok(None);
    };
    let Some(number) = le_u16(&record, LENS_RECORD_NUMBER_AT).filter(|&number| number != 0) else {
        return Ok(None);
    };
    if from_9050 != Some(number) && from_9416(src, ifd, cipher)? != Some(number) {
        return Ok(None);
    }
    let firmware = le_u16(&record, LENS_RECORD_FIRMWARE_AT)
        .filter(|&version| version != 0)
        .map(|version| {
            let [minor, major] = version.to_le_bytes();
            FirmwareVersion { major, minor }
        });
    Ok(Some(SonyLens {
        identifier: Some(LensIdentifier::SonyE(number)),
        firmware,
    }))
}

/// The E-mount lens's number 0x9416 names: `None` when the record is
/// missing or too short, names a lens of another mount, or the number 0.
fn from_9416<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    cipher: Cipher,
) -> Result<Option<u16>> {
    let Some(record) = deciphered(src, ifd, cipher, RECORD_9416, RECORD_9416_MOUNT_AT + 3)? else {
        return Ok(None);
    };
    if record.get(RECORD_9416_MOUNT_AT) != Some(&E_MOUNT) {
        return Ok(None);
    }
    Ok(le_u16(&record, RECORD_9416_MOUNT_AT + 1).filter(|&number| number != 0))
}

/// The first `len` bytes of the record `tag` of `ifd`, deciphered by
/// `cipher`: `None` when there is no such record of type UNDEFINED or
/// BYTE, or `cipher` is not Sony's. The record may be shorter than `len`.
fn deciphered<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    cipher: Cipher,
    tag: u16,
    len: usize,
) -> Result<Option<Vec<u8>>> {
    let len = u32::try_from(len).expect("a record's head is short");
    let Some(mut record) = ifd.head(src, tag, len)? else {
        return Ok(None);
    };
    Ok(cipher.decipher(tag, &mut record)?.then_some(record))
}

/// The little-endian 16-bit number `record` holds at `at`; `None` when
/// the record is too short for it.
fn le_u16(record: &[u8], at: usize) -> Option<u16> {
    let &[low, high] = record.get(at..at + 2)? else {
        return None;
    };
    Some(u16::from_le_bytes([low, high]))
}

#[cfg(test)]
mod tests;
