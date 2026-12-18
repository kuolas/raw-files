// SPDX-License-Identifier: GPL-3.0-or-later

//! LensData, the Nikon MakerNote record of the lens's identity and state
//! ([`LENS_DATA`]): what of it raw-files reads, through the file's key
//! where the record is encrypted ([`cipher`](super::cipher)).
//!
//! The record starts with its version, four ASCII digits. After it, the
//! older versions hold the lens's identity in seven bytes: the lens
//! number, the f-stops, the shortest and longest focal length, the
//! f-number at each, and the MCU version. A focal length f is stored as
//! 24 · log2(f / 5) and an f-number A as 24 · log2(A). The 08xx versions
//! of the D6, the D780 and the Z bodies hold those seven bytes for an
//! F-mount lens, and a Z-mount lens's fields as 16-bit little-endian
//! numbers from byte 48; bit 0 of byte 95 says which mount the lens is.
//! The Nikon 1's versions, 0401 to 0403, hold no identity this way.
//!
//! A value read through a key is read only where the file's own plain
//! values check it (ADR025): a wrong key decrypts to wrong bytes
//! silently. The identity's range must agree with the range tag 0x0084
//! records in the clear; a Z lens's focal length with Exif's, where Exif
//! records one.
//!
//! The NEF notes give each version's layout and each field's check, with
//! the files that check it (`docs/formats/nef/makernote-and-metadata.md`,
//! section 7).

use std::ops::RangeInclusive;

use super::LENS_DATA;
use super::cipher::{Key, version};
use crate::formats::makernote::Cipher;
use crate::metadata::lens::{FirmwareVersion, LensIdentifier};
use crate::rational::Rational;

/// What the file records in the clear that a LensData read through a
/// key is checked against, each `None` where the file records none.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Plain {
    /// The lens's range the MakerNote records in the clear (0x0084): the
    /// shortest and longest focal length, then the f-number at each.
    pub(super) range: [Option<Rational>; 4],
    /// The lens type byte the MakerNote records (0x0083).
    pub(super) lens_type: Option<u8>,
    /// The focal length Exif records, in millimeters.
    pub(super) focal_length: Option<Rational>,
}

/// What raw-files reads of a LensData: the lens's identifier and, for a
/// Z lens, its firmware's version.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct LensData {
    /// The lens's identifier.
    pub(super) identifier: Option<LensIdentifier>,
    /// The version of a Z lens's firmware, bytes 52 and 53 of an 08xx
    /// record.
    pub(super) firmware: Option<FirmwareVersion>,
}

/// What `record`, a LensData read whole, gives of the lens, decrypted
/// with `key` where its version is encrypted, and checked against
/// `plain`:
///
/// - **An F-mount lens**: its seven identity bytes and `plain`'s lens
///   type byte ([`LensIdentifier::NikonF`]), at every version that holds
///   them, plain or encrypted, and at 08xx when the mount bit says
///   F-mount. Each value of the range that 0x0084 records must lie
///   within one step of the identity's byte for it ([`stored_range`]); a
///   value no byte can hold disagrees. A record read through the key
///   needs at least one such value: with no range to check it against,
///   its identity gives none. A plain version, read with no key, needs
///   none.
/// - **A Z-mount lens**, at 08xx when the mount bit says Z-mount: its
///   lens number ([`LensIdentifier::NikonZ`]) and its firmware's version,
///   the 16-bit little-endian number at bytes 52 and 53, its high byte
///   the major number, as the NEF notes read it. A firmware of 0 is none.
///   The F-mount identity must be zero, and the focal length at byte 60
///   must equal Exif's where Exif records one. Behind a teleconverter,
///   which no measured file shows, Exif may record the longer focal length,
///   and the lens then gives none.
///
/// Nothing when the record is encrypted and `key` is `None`, at a version
/// whose encryption or layout is not known, for a record too short for
/// its layout, when the check fails, for an identity of zeros or a lens
/// number of zero, which a lens without a CPU leaves, and for an F-mount
/// identity without a lens type byte.
pub(super) fn read(record: Vec<u8>, key: Option<Key>, plain: &Plain) -> LensData {
    lens(record, key, plain).unwrap_or_default()
}

/// What [`read`] gives, `None` where it gives nothing.
fn lens(mut record: Vec<u8>, key: Option<Key>, plain: &Plain) -> Option<LensData> {
    // The same decryption the raw view's second read gives: a plain
    // version is left as it is.
    let decrypted = Cipher::Nikon(key).decipher(LENS_DATA, &mut record).ok()?;
    let version = version(&record)?;
    if is_z_era(version) && !is_f_mount(&record)? {
        return z_lens(&record, plain);
    }
    Some(LensData {
        identifier: Some(f_mount_lens(
            &record,
            identity_at(version)?,
            decrypted,
            plain,
        )?),
        firmware: None,
    })
}

/// Whether `version` is one of the 08xx versions, whose mount bit says
/// which layout the record uses.
fn is_z_era(version: u16) -> bool {
    matches!(version, 800..=802)
}

/// Whether an 08xx `record`'s lens is an F-mount one: bit 0 of byte 95.
/// `None` when the record ends before it.
fn is_f_mount(record: &[u8]) -> Option<bool> {
    Some(record.get(95)? & 1 == 1)
}

/// Where the lens's identity starts in a LensData of `version`: 6 at
/// 0100, 11 from 0101 to 0203, 12 at 0204, 13 at 08xx for an F-mount
/// lens (NEF notes, section 7). `None` at the versions that hold none.
pub(super) fn identity_at(version: u16) -> Option<usize> {
    match version {
        100 => Some(6),
        101 | 201..=203 => Some(11),
        204 => Some(12),
        800..=802 => Some(13),
        _ => None,
    }
}

/// The F-mount lens whose identity starts at `at` in `record`, decrypted
/// through the key when `decrypted`, as [`read`] gives it.
fn f_mount_lens(
    record: &[u8],
    at: usize,
    decrypted: bool,
    plain: &Plain,
) -> Option<LensIdentifier> {
    let identity: [u8; 7] = record.get(at..at.checked_add(7)?)?.try_into().ok()?;
    if identity == [0; 7] {
        return None;
    }
    // Bytes read through the key need a plain value to check them.
    if decrypted && plain.range.iter().all(Option::is_none) {
        return None;
    }
    // The identity's range follows the lens number and the f-stops.
    for (i, value) in plain.range.iter().enumerate() {
        if let Some(value) = value
            && !stored_range(*value, i < 2)?.contains(&identity[2 + i])
        {
            return None;
        }
    }
    let [number, stops, min, max, at_min, at_max, mcu] = identity;
    Some(LensIdentifier::NikonF([
        number,
        stops,
        min,
        max,
        at_min,
        at_max,
        mcu,
        plain.lens_type?,
    ]))
}

/// The Z-mount lens an 08xx `record`, decrypted, names, and its
/// firmware's version, as [`read`] gives them.
fn z_lens(record: &[u8], plain: &Plain) -> Option<LensData> {
    let at = identity_at(800)?;
    if record.get(at..at + 7)? != [0; 7] {
        return None;
    }
    let number = little_endian(record, 48)?;
    let focal_length = little_endian(record, 60)?;
    if let Some(exif) = plain.focal_length
        && u64::from(exif.numerator) != u64::from(focal_length) * u64::from(exif.denominator)
    {
        return None;
    }
    if number == 0 {
        return None;
    }
    let firmware = little_endian(record, 52)
        .filter(|&version| version != 0)
        .map(|version| {
            let [minor, major] = version.to_le_bytes();
            FirmwareVersion { major, minor }
        });
    Some(LensData {
        identifier: Some(LensIdentifier::NikonZ(number)),
        firmware,
    })
}

/// The 16-bit little-endian number at `at` in `record`; `None` when the
/// record ends before its second byte.
fn little_endian(record: &[u8], at: usize) -> Option<u16> {
    let bytes = record.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

/// The bytes LensData may store for `value`, a value of the range tag
/// 0x0084: those within one step of 24 · log2(`value` / 5) for a focal
/// length, of 24 · log2(`value`) for an f-number. At most three; `None`
/// when `value` is zero or none of them is a byte.
pub(super) fn stored_range(value: Rational, focal_length: bool) -> Option<RangeInclusive<u8>> {
    if value.numerator == 0 || value.denominator == 0 {
        return None;
    }
    let value = f64::from(value.numerator) / f64::from(value.denominator);
    let stored = if focal_length {
        24.0 * (value / 5.0).log2()
    } else {
        24.0 * value.log2()
    };
    let low = (stored - 1.0).ceil().max(0.0);
    let high = (stored + 1.0).floor().min(255.0);
    // Both are whole numbers from 0 to 255 here, or `high` is below `low`.
    (low <= high).then_some((low as u8)..=(high as u8))
}

#[cfg(test)]
mod tests;
