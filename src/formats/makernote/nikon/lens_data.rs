// SPDX-License-Identifier: MIT OR Apache-2.0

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
use crate::metadata::{FirmwareVersion, LensIdentifier};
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
///   the major number, as the NEF notes read it. The F-mount identity
///   must be zero, and the focal length at byte 60 must equal Exif's where
///   Exif records one. Behind a teleconverter, which no measured file
///   shows, Exif may record the longer focal length, and the lens then
///   gives none.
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
    let [minor, major] = little_endian(record, 52)?.to_le_bytes();
    Some(LensData {
        identifier: Some(LensIdentifier::NikonZ(number)),
        firmware: Some(FirmwareVersion { major, minor }),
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
mod tests {
    use super::super::testing::makernote_metadata;
    use super::super::{LENS, LENS_TYPE, SERIAL_NUMBER, SHUTTER_COUNT};
    use super::*;
    use crate::testing::fraction;
    use crate::tiff_builder::Order;

    /// The identifier [`read`] gives.
    fn identifier(record: Vec<u8>, key: Option<Key>, plain: &Plain) -> Option<LensIdentifier> {
        read(record, key, plain).identifier
    }

    /// A made-up key, as a camera would encrypt with.
    const KEY: Key = Key::new(77, 5);

    /// The identity of a 24-70 mm f/2.8 lens: a made-up lens number and
    /// f-stops, then its range as LensData stores it, 24 · log2(24 / 5),
    /// 24 · log2(70 / 5) and 24 · log2(2.8) twice, rounded, then a made-up
    /// MCU version.
    const IDENTITY: [u8; 7] = [0x8A, 0x48, 54, 91, 36, 36, 0x06];

    /// A made-up lens type byte.
    const TYPE: u8 = 0x0E;

    /// The range of that lens, as 0x0084 records it.
    fn range() -> [Option<Rational>; 4] {
        [(24, 1), (70, 1), (28, 10), (28, 10)].map(|(n, d)| Some(fraction(n, d)))
    }

    /// What the file records in the clear beside it: the range, the lens
    /// type, and a focal length of 50 mm.
    fn recorded() -> Plain {
        Plain {
            range: range(),
            lens_type: Some(TYPE),
            focal_length: Some(fraction(500, 10)),
        }
    }

    /// The F-mount identifier of that lens.
    const F_MOUNT: LensIdentifier = LensIdentifier::NikonF([
        IDENTITY[0],
        IDENTITY[1],
        IDENTITY[2],
        IDENTITY[3],
        IDENTITY[4],
        IDENTITY[5],
        IDENTITY[6],
        TYPE,
    ]);

    /// A LensData of `version` and `len` bytes, holding `identity` at
    /// `at`, encrypted under [`KEY`] from byte 4 when `encrypted`.
    fn record(
        version: &[u8; 4],
        len: usize,
        at: usize,
        identity: [u8; 7],
        encrypted: bool,
    ) -> Vec<u8> {
        let mut record = vec![0; len];
        record[..4].copy_from_slice(version);
        record[at..at + 7].copy_from_slice(&identity);
        if encrypted {
            KEY.apply(&mut record, 4);
        }
        record
    }

    /// A Z lens's firmware as LensData stores it, 1.02.
    const FIRMWARE: u16 = 0x0102;

    /// An 08xx LensData, 108 bytes: an F-mount lens's identity when
    /// `f_mount`, else a Z lens of number `number` at focal length
    /// `focal_length`, with the firmware [`FIRMWARE`]; encrypted under
    /// [`KEY`].
    fn z_era(version: &[u8; 4], f_mount: bool, number: u16, focal_length: u16) -> Vec<u8> {
        let mut record = vec![0; 108];
        record[..4].copy_from_slice(version);
        if f_mount {
            record[13..20].copy_from_slice(&IDENTITY);
            record[95] = 1;
        } else {
            record[48..50].copy_from_slice(&number.to_le_bytes());
            record[52..54].copy_from_slice(&FIRMWARE.to_le_bytes());
            record[60..62].copy_from_slice(&focal_length.to_le_bytes());
        }
        KEY.apply(&mut record, 4);
        record
    }

    /// Each version that holds an F-mount identity, with the length and
    /// place the NEF notes give it, and whether it is encrypted.
    const VERSIONS: [(&[u8; 4], usize, usize, bool); 7] = [
        (b"0100", 20, 6, false),
        (b"0101", 31, 11, false),
        (b"0201", 31, 11, true),
        (b"0202", 32, 11, true),
        (b"0203", 32, 11, true),
        (b"0204", 33, 12, true),
        (b"0204", 41, 12, true),
    ];

    #[test]
    fn each_version_family_gives_the_f_mount_identifier() {
        for (version, len, at, encrypted) in VERSIONS {
            let record = record(version, len, at, IDENTITY, encrypted);
            assert_eq!(
                identifier(record, Some(KEY), &recorded()),
                Some(F_MOUNT),
                "{version:?} {len}"
            );
        }
        for version in [b"0800", b"0801", b"0802"] {
            assert_eq!(
                identifier(z_era(version, true, 0, 0), Some(KEY), &recorded()),
                Some(F_MOUNT),
                "{version:?}"
            );
        }
    }

    #[test]
    fn an_encrypted_record_needs_the_key() {
        for (version, len, at, encrypted) in VERSIONS {
            let record = record(version, len, at, IDENTITY, encrypted);
            let expected = (!encrypted).then_some(F_MOUNT);
            assert_eq!(
                identifier(record.clone(), None, &recorded()),
                expected,
                "{version:?}"
            );
            // Another key decrypts other bytes, which the range refuses.
            let other = Key::new(77, 6);
            assert_eq!(
                identifier(record, Some(other), &recorded()),
                expected,
                "{version:?}"
            );
        }
    }

    #[test]
    fn a_range_that_contradicts_the_plain_range_gives_none() {
        // An 85 mm long end, 24 · log2(85 / 5) = 98, seven steps from 91.
        let mut contradicting = range();
        contradicting[1] = Some(fraction(85, 1));
        for (version, len, at, encrypted) in VERSIONS {
            let record = record(version, len, at, IDENTITY, encrypted);
            let plain = Plain {
                range: contradicting,
                ..recorded()
            };
            assert_eq!(identifier(record, Some(KEY), &plain), None, "{version:?}");
        }
        let plain = Plain {
            range: contradicting,
            ..recorded()
        };
        assert_eq!(
            identifier(z_era(b"0801", true, 0, 0), Some(KEY), &plain),
            None
        );
        // One step off agrees: 71 mm is 24 · log2(71 / 5) = 91.9.
        let mut near = range();
        near[1] = Some(fraction(71, 1));
        let plain = Plain {
            range: near,
            ..recorded()
        };
        let record = record(b"0204", 33, 12, IDENTITY, true);
        assert_eq!(identifier(record, Some(KEY), &plain), Some(F_MOUNT));
    }

    #[test]
    fn the_range_is_checked_where_the_file_records_it() {
        let no_range = Plain {
            range: [None; 4],
            ..recorded()
        };
        // A plain version, read with no key, needs no range.
        for (version, len, at) in [(b"0100", 20, 6), (b"0101", 31, 11)] {
            let record = record(version, len, at, IDENTITY, false);
            assert_eq!(
                identifier(record, None, &no_range),
                Some(F_MOUNT),
                "{version:?}"
            );
        }
        // Bytes read through the key need a range to check them.
        let record = record(b"0204", 33, 12, IDENTITY, true);
        assert_eq!(identifier(record.clone(), Some(KEY), &no_range), None);
        assert_eq!(
            identifier(z_era(b"0801", true, 0, 0), Some(KEY), &no_range),
            None
        );
        // One value is enough, the long end here.
        let long_end = Plain {
            range: [None, Some(fraction(70, 1)), None, None],
            ..recorded()
        };
        assert_eq!(
            identifier(record.clone(), Some(KEY), &long_end),
            Some(F_MOUNT)
        );
        // Only the values recorded are checked: a wrong long end alone
        // still fails.
        let plain = Plain {
            range: [None, Some(fraction(85, 1)), None, None],
            ..recorded()
        };
        assert_eq!(identifier(record.clone(), Some(KEY), &plain), None);
        // A value no byte can hold, an f-number below 1, disagrees.
        let plain = Plain {
            range: [None, None, Some(fraction(95, 100)), None],
            ..recorded()
        };
        assert_eq!(identifier(record, Some(KEY), &plain), None);
    }

    #[test]
    fn a_z_record_with_an_f_mount_lens_gives_nikon_f() {
        assert_eq!(
            identifier(z_era(b"0801", true, 0, 0), Some(KEY), &recorded()),
            Some(F_MOUNT)
        );
        // The same bytes with the mount bit clear are read as a Z lens,
        // whose F-mount identity must be zero: none.
        let mut record = vec![0; 108];
        record[..4].copy_from_slice(b"0801");
        record[13..20].copy_from_slice(&IDENTITY);
        KEY.apply(&mut record, 4);
        assert_eq!(identifier(record, Some(KEY), &recorded()), None);
    }

    #[test]
    fn a_z_lens_gives_its_number() {
        for version in [b"0800", b"0801", b"0802"] {
            let record = z_era(version, false, 0x0123, 50);
            assert_eq!(
                identifier(record, Some(KEY), &recorded()),
                Some(LensIdentifier::NikonZ(0x0123)),
                "{version:?}"
            );
        }
        // Without Exif's focal length, nothing to check it against.
        let plain_without = Plain {
            focal_length: None,
            ..recorded()
        };
        let record = z_era(b"0801", false, 0x0123, 35);
        assert_eq!(
            identifier(record.clone(), Some(KEY), &plain_without),
            Some(LensIdentifier::NikonZ(0x0123))
        );
        // A focal length other than Exif's: none.
        assert_eq!(identifier(record, Some(KEY), &recorded()), None);
        // A lens number of zero names no lens.
        assert_eq!(
            identifier(z_era(b"0801", false, 0, 50), Some(KEY), &recorded()),
            None
        );
        // The range plays no part for a Z lens.
        let plain = Plain {
            range: [None, Some(fraction(85, 1)), None, None],
            ..recorded()
        };
        let record = z_era(b"0801", false, 0x0123, 50);
        assert_eq!(
            identifier(record, Some(KEY), &plain),
            Some(LensIdentifier::NikonZ(0x0123))
        );
    }

    #[test]
    fn a_z_lens_gives_its_firmware_high_byte_first() {
        let lens = read(z_era(b"0802", false, 0x0123, 50), Some(KEY), &recorded());
        assert_eq!(
            lens,
            LensData {
                identifier: Some(LensIdentifier::NikonZ(0x0123)),
                firmware: Some(FirmwareVersion { major: 1, minor: 2 }),
            }
        );
        // An F-mount lens gives none, whatever bytes 52 and 53 hold.
        let mut f_mount = vec![0; 108];
        f_mount[..4].copy_from_slice(b"0802");
        f_mount[13..20].copy_from_slice(&IDENTITY);
        f_mount[52..54].copy_from_slice(&FIRMWARE.to_le_bytes());
        f_mount[95] = 1;
        KEY.apply(&mut f_mount, 4);
        let lens = read(f_mount, Some(KEY), &recorded());
        assert_eq!(lens.identifier, Some(F_MOUNT));
        assert_eq!(lens.firmware, None);
        // A Z record that fails its check gives neither.
        let lens = read(z_era(b"0802", false, 0x0123, 35), Some(KEY), &recorded());
        assert_eq!(lens, LensData::default());
        assert_eq!(
            read(z_era(b"0802", false, 0, 50), Some(KEY), &recorded()),
            LensData::default()
        );
    }

    #[test]
    fn zeros_and_a_missing_lens_type_give_none() {
        let zeros = record(b"0204", 33, 12, [0; 7], true);
        assert_eq!(identifier(zeros, Some(KEY), &recorded()), None);
        let plain = Plain {
            lens_type: None,
            ..recorded()
        };
        let record = record(b"0204", 33, 12, IDENTITY, true);
        assert_eq!(identifier(record, Some(KEY), &plain), None);
    }

    #[test]
    fn other_versions_and_short_records_give_none() {
        // The Nikon 1's versions hold no identity this way, and 0205 is
        // not a version of LensData whose encryption is known.
        for version in [b"0401", b"0402", b"0403", b"0205", b"0900"] {
            let record = record(version, 879, 12, IDENTITY, true);
            assert_eq!(
                identifier(record, Some(KEY), &recorded()),
                None,
                "{version:?}"
            );
        }
        // A record that ends inside its identity, or before the mount bit.
        let short = record(b"0204", 33, 12, IDENTITY, true);
        assert_eq!(
            identifier(short[..18].to_vec(), Some(KEY), &recorded()),
            None
        );
        let z = z_era(b"0801", true, 0, 0);
        assert_eq!(identifier(z[..95].to_vec(), Some(KEY), &recorded()), None);
        let z = z_era(b"0801", false, 0x0123, 50);
        assert_eq!(identifier(z[..61].to_vec(), Some(KEY), &recorded()), None);
        // No version at all.
        assert_eq!(identifier(b"lens".to_vec(), Some(KEY), &recorded()), None);
        assert_eq!(identifier(Vec::new(), Some(KEY), &recorded()), None);
    }

    #[test]
    fn a_range_value_is_stored_within_one_step() {
        // 24 · log2(24 / 5) = 54.3, and 24 · log2(2.8) = 35.7.
        assert_eq!(stored_range(fraction(24, 1), true), Some(54..=55));
        assert_eq!(stored_range(fraction(28, 10), false), Some(35..=36));
        // 5 mm and f/1 are stored as 0.
        assert_eq!(stored_range(fraction(5, 1), true), Some(0..=1));
        assert_eq!(stored_range(fraction(1, 1), false), Some(0..=1));
        // A value below what a byte can hold, a zero, a zero denominator,
        // and one past it.
        assert_eq!(stored_range(fraction(2, 1), true), None);
        assert_eq!(stored_range(fraction(0, 1), true), None);
        assert_eq!(
            stored_range(
                Rational {
                    numerator: 1,
                    denominator: 0
                },
                true
            ),
            None
        );
        assert_eq!(stored_range(fraction(u32::MAX, 1), false), None);
    }

    #[test]
    fn the_file_gives_the_identifier_through_its_own_key() {
        // A serial number whose low byte names no measured entry of the
        // first table, so the key is the one LensData's range gives.
        let order = Order::Little;
        let lens = record(b"0204", 33, 12, IDENTITY, true);
        let with = |range: bool| {
            makernote_metadata(order, |inner, ifd| {
                inner
                    .ascii(ifd, SERIAL_NUMBER, "256")
                    .long(ifd, SHUTTER_COUNT, &[0])
                    .byte(ifd, LENS_TYPE, &[TYPE])
                    .undefined(ifd, LENS_DATA, &lens);
                if range {
                    inner.rational(ifd, LENS, &[(24, 1), (70, 1), (28, 10), (28, 10)]);
                }
            })
        };
        assert_eq!(with(true).lens.identifier, Some(F_MOUNT));
        // Without the range, the file gives no key, so no identifier.
        assert_eq!(with(false).lens.identifier, None);
        // LensData stored as BYTE is read alike, as the key's search
        // reads it.
        let as_bytes = makernote_metadata(order, |inner, ifd| {
            inner
                .ascii(ifd, SERIAL_NUMBER, "256")
                .long(ifd, SHUTTER_COUNT, &[0])
                .byte(ifd, LENS_TYPE, &[TYPE])
                .byte(ifd, LENS_DATA, &lens)
                .rational(ifd, LENS, &[(24, 1), (70, 1), (28, 10), (28, 10)]);
        });
        assert_eq!(as_bytes.lens.identifier, Some(F_MOUNT));
    }

    #[test]
    fn the_file_gives_a_z_lens_and_its_firmware_through_the_tables() {
        // A made-up serial number whose low byte, 2, names the first
        // table's entry 109, and a shutter count of 0, whose entry of the
        // second is 167: the key the tables give.
        let key = Key::new(109, 167);
        let mut lens = vec![0; 108];
        lens[..4].copy_from_slice(b"0801");
        lens[48..50].copy_from_slice(&0x0123_u16.to_le_bytes());
        lens[52..54].copy_from_slice(&FIRMWARE.to_le_bytes());
        key.apply(&mut lens, 4);
        let metadata = makernote_metadata(Order::Big, |inner, ifd| {
            inner
                .ascii(ifd, SERIAL_NUMBER, "1026")
                .long(ifd, SHUTTER_COUNT, &[0])
                .undefined(ifd, LENS_DATA, &lens);
        });
        assert_eq!(
            metadata.lens.identifier,
            Some(LensIdentifier::NikonZ(0x0123))
        );
        assert_eq!(
            metadata.lens().firmware(),
            Some(FirmwareVersion { major: 1, minor: 2 })
        );
    }
}

/// The lens each Nikon sample file of `tests/samples.tsv` gives, read
/// from the file as it was downloaded. The identifier has no public
/// getter, so the integration tests cannot see it: these tests open the
/// samples from inside the library, as the focus tables' tests open their
/// frames.
#[cfg(test)]
mod samples {
    use std::env;
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::entries::Directory;
    use crate::file::CameraFile;
    use LensIdentifier::{NikonF, NikonZ};

    /// A firmware version, as the samples hold them.
    const fn firmware(major: u8, minor: u8) -> Option<FirmwareVersion> {
        Some(FirmwareVersion { major, minor })
    }

    /// A row of [`SAMPLES`]: a file's name, its LensData's version, and
    /// the identifier and the firmware it gives.
    type Row = (
        &'static str,
        Option<&'static [u8; 4]>,
        Option<LensIdentifier>,
        Option<FirmwareVersion>,
    );

    /// Each Nikon sample file: its name in `raw-samples/`, its LensData's
    /// version, the identifier and the firmware it gives. Every version
    /// the samples hold is here: 0100, 0101, 0201, 0203, 0204, 0401, an
    /// F-mount and a Z lens at 0800, an F-mount lens behind the FTZ
    /// adapter at 0801, and Z lenses at 0802. The bodies before the D100,
    /// the Coolpix bodies and the camera JPEGs of the E series record no
    /// LensData, and the Nikon 1 J1's 0401 holds no identity.
    #[rustfmt::skip]
    const SAMPLES: [Row; 40] = [
        ("nikon-z9-lossless.nef", Some(b"0802"), Some(NikonZ(2)), firmware(1, 0)),
        ("nikon-z9-he-star.nef", Some(b"0802"), Some(NikonZ(2)), firmware(1, 0)),
        ("nikon-z9-he.nef", Some(b"0802"), Some(NikonZ(2)), firmware(1, 0)),
        ("nikon-d1h-12bit-uncompressed.nef", None, None, None),
        ("nikon-d1x-12bit-lossy.nef", None, None, None),
        ("nikon-d1x-12bit-uncompressed.nef", None, None, None),
        ("nikon-d100-12bit-uncompressed.nef", Some(b"0100"), Some(NikonF([105, 72, 92, 142, 48, 60, 111, 6])), None),
        ("nikon-d70-12bit-lossy.nef", Some(b"0101"), Some(NikonF([118, 88, 80, 80, 20, 20, 122, 2])), None),
        ("nikon-d200-12bit-lossy.nef", Some(b"0201"), Some(NikonF([139, 64, 45, 128, 44, 60, 253, 14])), None),
        ("nikon-d300-12bit-lossy.nef", Some(b"0203"), Some(NikonF([127, 64, 45, 92, 44, 52, 132, 6])), None),
        ("nikon-d700-12bit-lossy.nef", Some(b"0203"), Some(NikonF([169, 76, 49, 49, 20, 20, 196, 6])), None),
        ("nikon-d7000-12bit-lossy.nef", Some(b"0204"), Some(NikonF([176, 76, 80, 80, 20, 20, 178, 6])), None),
        ("nikon-d750-12bit-lossy.nef", Some(b"0204"), Some(NikonF([232, 76, 68, 68, 20, 20, 223, 14])), None),
        ("nikon-d810-12bit-small.nef", Some(b"0204"), Some(NikonF([160, 84, 80, 80, 12, 12, 162, 6])), None),
        ("nikon-d850-12bit-lossless-small.nef", Some(b"0204"), Some(NikonF([145, 84, 68, 68, 12, 12, 75, 6])), None),
        ("nikon-d780-12bit-lossy.nef", Some(b"0800"), Some(NikonF([170, 60, 55, 110, 48, 48, 172, 14])), None),
        ("nikon-z6-12bit-small.nef", Some(b"0800"), Some(NikonZ(1)), firmware(1, 0)),
        ("nikon-zf-14bit.nef", Some(b"0802"), Some(NikonZ(0xE002)), firmware(1, 0)),
        ("nikon-z6iii-14bit-3x2.nef", Some(b"0802"), Some(NikonZ(18)), firmware(1, 0)),
        ("nikon-z6iii-14bit-16x9.nef", Some(b"0802"), Some(NikonZ(18)), firmware(1, 0)),
        ("nikon-z6iii-14bit-1x1.nef", Some(b"0802"), Some(NikonZ(18)), firmware(1, 0)),
        ("nikon-coolpix-a-14bit-lossy.nef", None, None, None),
        ("nikon-coolpix-p7800-12bit.nrw", None, None, None),
        ("nikon-e5700-12bit-uncompressed.nef", None, None, None),
        ("nikon-1-j1-12bit-lossy.nef", Some(b"0401"), None, None),
        ("nikon-d5600-12bit-lossy.nef", Some(b"0204"), Some(NikonF([142, 72, 43, 92, 36, 48, 75, 14])), None),
        ("nikon-z5ii-14bit-1x1.nef", Some(b"0802"), Some(NikonZ(1)), firmware(1, 1)),
        ("nikon-z5ii-14bit-16x9.nef", Some(b"0802"), Some(NikonZ(1)), firmware(1, 1)),
        ("nikon-z50ii-14bit-1x1.nef", Some(b"0802"), Some(NikonZ(11)), firmware(1, 1)),
        ("nikon-z50ii-14bit-16x9.nef", Some(b"0802"), Some(NikonZ(11)), firmware(1, 1)),
        ("nikon-z6iii-14bit-1x1-he-star.nef", Some(b"0802"), Some(NikonZ(18)), firmware(1, 0)),
        ("nikon-z6iii-14bit-16x9-he-star.nef", Some(b"0802"), Some(NikonZ(18)), firmware(1, 0)),
        ("nikon-d5-14bit-lossy.nef", Some(b"0204"), Some(NikonF([146, 72, 36, 55, 36, 36, 148, 6])), None),
        ("nikon-z30-12bit-lossless.nef", Some(b"0802"), Some(NikonZ(11)), firmware(1, 1)),
        ("nikon-zfc-12bit-lossless.nef", Some(b"0801"), Some(NikonF([127, 64, 45, 92, 44, 52, 132, 6])), None),
        ("nikon-d5300.jpg", Some(b"0204"), Some(NikonF([160, 64, 45, 83, 44, 60, 202, 142])), None),
        ("nikon-d70.jpg", Some(b"0101"), Some(NikonF([104, 66, 60, 96, 42, 60, 110, 6])), None),
        ("nikon-e800.jpg", None, None, None),
        ("nikon-e900.jpg", None, None, None),
        ("nikon-e950.jpg", None, None, None),
    ];

    /// The path of the downloaded sample `name`, found as the integration
    /// tests find it (`tests/support/samples.rs`): in `RAW_FILES_SAMPLES`,
    /// or in `raw-samples` at the crate's root. `None`, with a note, when
    /// it has not been downloaded, unless `RAW_FILES_REQUIRE_SAMPLES=1`
    /// asks for the samples ([`required`]): then a missing file fails.
    /// Every Nikon sample is of the normal tier, which that switch
    /// requires whatever `RAW_FILES_LARGE` says.
    fn sample(name: &str) -> Option<PathBuf> {
        let dir = match env::var_os("RAW_FILES_SAMPLES") {
            Some(dir) if !dir.is_empty() => PathBuf::from(dir),
            _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("raw-samples"),
        };
        let path = dir.join(name);
        if path.is_file() {
            return Some(path);
        }
        let note = format!(
            "sample file {} is missing; scripts/fetch-samples.sh downloads it",
            path.display()
        );
        assert!(
            !required(),
            "{note}, and RAW_FILES_REQUIRE_SAMPLES=1 requires it"
        );
        eprintln!("skipped: {note}");
        None
    }

    /// Whether `RAW_FILES_REQUIRE_SAMPLES` asks for the samples, read as
    /// the integration tests read it: unset or empty is no, `1` is yes,
    /// and any other value is a mistake, which fails rather than lets a
    /// run meant to require the samples pass without them.
    fn required() -> bool {
        match env::var_os("RAW_FILES_REQUIRE_SAMPLES") {
            None => false,
            Some(value) if value.is_empty() => false,
            Some(value) if value == "1" => true,
            Some(value) => {
                panic!("RAW_FILES_REQUIRE_SAMPLES is {value:?}; set it to 1, or leave it unset")
            }
        }
    }

    #[test]
    fn the_sample_files_give_their_lens() {
        for (name, version, identifier, firmware) in SAMPLES {
            let Some(path) = sample(name) else {
                continue;
            };
            let file = CameraFile::open(&path).unwrap();
            let recorded = file
                .entries()
                .entry(Directory::MakerNote, LENS_DATA)
                .map(|entry| file.read_value(&entry).unwrap());
            let head = recorded
                .as_ref()
                .and_then(|value| value.bytes()?.first_chunk::<4>());
            assert_eq!(head, version, "{name}: the version");
            let lens = &file.metadata().lens;
            assert_eq!(lens.identifier, identifier, "{name}: the identifier");
            assert_eq!(lens.firmware(), firmware, "{name}: the firmware");
        }
    }

    /// The table lists every Nikon file of `tests/samples.tsv`, in its
    /// order. The list is checked only in the repository: the packaged
    /// crate leaves `tests/` out but for three builders. The skip is keyed
    /// on `fuzz/Cargo.toml`, as the focus tables' frames are, so that in
    /// the repository a missing list fails rather than skips.
    #[test]
    fn every_nikon_sample_has_a_row() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        if !root.join("fuzz/Cargo.toml").is_file() {
            eprintln!("skipped: the list of samples is not in the packaged crate");
            return;
        }
        let list = std::fs::read_to_string(root.join("tests/samples.tsv")).unwrap();
        let listed: Vec<&str> = list
            .lines()
            .filter_map(|line| line.split('\t').nth(3))
            .filter(|name| name.starts_with("nikon"))
            .collect();
        let rows: Vec<&str> = SAMPLES.iter().map(|row| row.0).collect();
        assert_eq!(rows, listed);
    }
}
