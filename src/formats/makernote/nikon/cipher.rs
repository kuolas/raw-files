// SPDX-License-Identifier: GPL-3.0-or-later

//! Nikon's stream cipher: the key of a file's encrypted records, found
//! from the file, and the records decrypted with it.
//!
//! Nikon encrypts three MakerNote records, ShotInfo, ColorBalance and
//! LensData ([`SHOT_INFO`], [`COLOR_BALANCE`], [`LENS_DATA`]). Each starts
//! with its version, four ASCII digits, which are never encrypted. The
//! version says whether the record is encrypted, and from which byte
//! ([`encryption`]).
//!
//! The cipher XORs the record with a stream of bytes, so the same
//! routine encrypts and decrypts ([`Key::apply`]). Its key is two bytes,
//! a and x₀. For the n-th byte of the encrypted part, n = 1, 2, …, the
//! stream byte is xₙ = xₙ₋₁ + a · cₙ₋₁, and the counter cₙ = cₙ₋₁ + 1,
//! from c₀ = 0x60, all modulo 256.
//!
//! The key comes from the file, two ways ([`Key::find`]):
//!
//! - **Through two tables.** a is the first table's entry for the serial
//!   number's low byte, and x₀ the second table's entry for the shutter
//!   count's four bytes XOR-ed together. No file carries either table.
//!   Both here are raw-files' own, measured on files.
//! - **From the file's own plain values.** LensData repeats the lens's
//!   range, which the plain tag 0x0084 gives, and ShotInfo the firmware's
//!   version, which IFD0's Software gives. A Nikon 1's LensData repeats
//!   Exif's LensModel. Of the 65,536 keys, the one that decrypts those
//!   bytes to the plain values is the file's own.
//!
//! Where both give a key, they must agree; where the file's own values
//! give two keys, or the tables a key they contradict, there is none
//! ([ADR025](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).
//!
//! I measured both tables from the key each file gives of its own: on
//! 2026-11-29 on the public samples of raw.pixls.us and on my own files,
//! and on 2026-12-08 on the first bytes of Nikon JPEG files of Wikimedia
//! Commons. No entry ever showed two values. The record, with the
//! procedure, every entry and its count of files, is the key tables page
//! of the NEF notes
//! ([`docs/formats/nef/key-tables.md`](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/key-tables.md)),
//! which the tables below are written from. No reader's source was read
//! for them, and no other project's table was compared with them
//! (ADR013, ADR017). The cipher, the key's procedure and where each
//! version starts to be encrypted are in the NEF notes
//! (`docs/formats/nef/makernote-and-metadata.md`, sections 4, 5 and 7).

use std::io::{Read, Seek};
use std::ops::RangeInclusive;

use super::block::MakerNote;
use super::lens_data::{identity_at, stored_range};
use super::metadata::{lens_range, serial_number};
use super::{COLOR_BALANCE, LENS_DATA, SHOT_INFO, rules};
use crate::error::Result;
use crate::io::Source;
use crate::metadata::Metadata;
use crate::rational::Rational;

/// The key of a file's encrypted records: the stream's step a, and its
/// first byte x₀.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Key {
    /// The step, a: the first table's entry for the serial number's low
    /// byte. It stays the same for the whole record.
    a: u8,
    /// The stream's first byte, x₀, before the first step: the second
    /// table's entry for the shutter count's bytes XOR-ed together.
    x0: u8,
}

/// The counter's first value, c₀.
const COUNTER: u8 = 0x60;

impl Key {
    /// The key of step `a` and first byte `x0`: a key the tests encrypt
    /// with, as a camera would.
    #[cfg(test)]
    pub(in crate::formats) const fn new(a: u8, x0: u8) -> Self {
        Self { a, x0 }
    }

    /// Decrypts `record` in place from its byte `from`, where its
    /// encryption starts, or encrypts it: the cipher is its own inverse.
    /// The bytes before `from` are left as they are, and so is a record
    /// that ends before it.
    pub(in crate::formats) fn apply(self, record: &mut [u8], from: usize) {
        let Some(encrypted) = record.get_mut(from..) else {
            return;
        };
        let mut x = self.x0;
        let mut c = COUNTER;
        for byte in encrypted {
            x = x.wrapping_add(self.a.wrapping_mul(c));
            c = c.wrapping_add(1);
            *byte ^= x;
        }
    }

    /// Decrypts `part` in place, or encrypts it: the bytes from byte `at`
    /// on of a record whose encryption starts at its byte `from`. It
    /// gives what [`apply`](Self::apply) gives for those bytes of the
    /// whole record, without the bytes before them. A byte of `part`
    /// that lies before `from` is left as it is.
    pub(in crate::formats) fn apply_at(self, part: &mut [u8], from: usize, at: usize) {
        for (position, byte) in (at..).zip(part) {
            if position >= from {
                let n = u64::try_from(position - from).unwrap_or(u64::MAX);
                *byte ^= self.stream(n.wrapping_add(1));
            }
        }
    }

    /// The stream's byte for the `n`-th byte of the encrypted part, n
    /// from 1: xₙ = x₀ + a · (n · c₀ + n · (n − 1) / 2), modulo 256, the
    /// steps summed (NEF notes, section 5, step 5).
    fn stream(self, n: u64) -> u8 {
        // Modulo 256, so the products may wrap: 256 divides 2^64. The
        // halving is of whichever factor is even, so it is exact.
        let triangle = if n.is_multiple_of(2) {
            (n / 2).wrapping_mul(n.wrapping_sub(1))
        } else {
            n.wrapping_mul(n.wrapping_sub(1) / 2)
        };
        let steps = n.wrapping_mul(u64::from(COUNTER)).wrapping_add(triangle);
        // Only the low byte counts, modulo 256.
        let steps = steps.to_le_bytes()[0];
        self.x0.wrapping_add(self.a.wrapping_mul(steps))
    }

    /// The key of the file that `clues` describes: through the tables,
    /// else from its own plain values, as the module says. `None` when
    /// neither gives one, when the file's own values give two keys, or
    /// when they give one the tables contradict.
    pub(in crate::formats) fn find(clues: &Clues<'_>) -> Option<Self> {
        let tables = Self::from_tables(clues.serial_number, clues.shutter_count);
        match (tables, own_key(clues)) {
            (_, Own::Contradicted) => None,
            (Some(tables), Own::Key(own)) => (tables == own).then_some(tables),
            (Some(key), Own::None) | (None, Own::Key(key)) => Some(key),
            (None, Own::None) => None,
        }
    }

    /// The key the two tables give for a file of `serial_number` and
    /// `shutter_count`. `None` when either is missing, when the serial
    /// number is not all digits, and when the first table's entry for its
    /// low byte has not been measured.
    fn from_tables(serial_number: Option<&str>, shutter_count: Option<u32>) -> Option<Self> {
        let s = low_byte(serial_number?)?;
        let k = shutter_count?
            .to_le_bytes()
            .into_iter()
            .fold(0, |k, b| k ^ b);
        Some(Self {
            a: FIRST[usize::from(s)]?,
            x0: SECOND[usize::from(k)],
        })
    }
}

/// The low byte of `serial_number` read as a decimal number, its value
/// modulo 256; `None` unless it is all digits. A serial number with a
/// letter gets no entry of the first table: no rule for it is settled, and
/// such a file is read by its own key (NEF notes, section 5.1).
fn low_byte(serial_number: &str) -> Option<u8> {
    if serial_number.is_empty() || !serial_number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // Digit by digit, modulo 256, so a number of any length fits.
    let low = serial_number.bytes().fold(0_u32, |low, digit| {
        (low * 10 + u32::from(digit - b'0')) % 256
    });
    u8::try_from(low).ok()
}

/// What a file states in the clear that gives its key: the values
/// [`Key::find`] reads, each `None` where the file records none.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::formats) struct Clues<'a> {
    /// The serial number the MakerNote records (0x001D), as text.
    pub(in crate::formats) serial_number: Option<&'a str>,
    /// The shutter count the MakerNote records (0x00A7).
    pub(in crate::formats) shutter_count: Option<u32>,
    /// LensData's bytes from its start, its version first: enough of them
    /// to hold the lens's range, or a Nikon 1's lens model text.
    pub(in crate::formats) lens_data: Option<&'a [u8]>,
    /// The lens's range the MakerNote records in the clear (0x0084): the
    /// shortest and longest focal length, then the f-number at each.
    pub(in crate::formats) lens_range: [Option<Rational>; 4],
    /// The lens's model Exif records (LensModel), as text.
    pub(in crate::formats) lens_model: Option<&'a str>,
    /// ShotInfo's first bytes, its version first: enough of them to hold
    /// the firmware's version, from byte 4 to byte 8 at most.
    pub(in crate::formats) shot_info: Option<&'a [u8]>,
    /// The software that wrote the file, as IFD0's Software records it,
    /// such as `Ver.1.01`.
    pub(in crate::formats) software: Option<&'a str>,
}

/// The key a file's own plain values give.
enum Own {
    /// No way applies, or none singles out one key.
    None,
    /// The one key every way that singles one out gives.
    Key(Key),
    /// Two ways single out two different keys.
    Contradicted,
}

/// The key a file's own plain values give: each way that applies, whose
/// bytes exactly one key decrypts to the plain values, gives that key.
/// A way that no key fits, or more than one, gives none, as LensData's
/// range on a Z lens, whose record holds zeros there.
fn own_key(clues: &Clues<'_>) -> Own {
    let mut own = Own::None;
    let ways = [range_way(clues), firmware_way(clues), lens_model_way(clues)];
    for (record, constraints) in ways.into_iter().flatten() {
        let &[key] = fitting(record, &constraints).as_slice() else {
            continue;
        };
        own = match own {
            Own::None => Own::Key(key),
            Own::Key(found) if found == key => Own::Key(found),
            Own::Key(_) | Own::Contradicted => return Own::Contradicted,
        };
    }
    own
}

/// A byte of a record whose plain value the file states: its place in the
/// record, from the record's start, and the plain bytes it may decrypt to.
struct Constraint {
    at: usize,
    plain: RangeInclusive<u8>,
}

/// Where LensData and ShotInfo start to be encrypted, at every version
/// whose bytes give a key.
const FROM: usize = 4;

/// The keys that decrypt every byte `constraints` names in `record` to a
/// plain byte it allows. Empty when there are no constraints, or one lies
/// outside the record.
///
/// For each a, the first constraint leaves at most three x₀, one per plain
/// byte it allows; the rest are then checked. That is the same set as all
/// 65,536 keys tried in turn.
fn fitting(record: &[u8], constraints: &[Constraint]) -> Vec<Key> {
    let stored: Option<Vec<(u64, u8, &RangeInclusive<u8>)>> = constraints
        .iter()
        .map(|constraint| {
            let byte = *record.get(constraint.at)?;
            // The n-th byte of the encrypted part, n from 1.
            let n = u64::try_from(constraint.at.checked_sub(FROM)?.checked_add(1)?).ok()?;
            Some((n, byte, &constraint.plain))
        })
        .collect();
    let Some(stored) = stored else {
        return Vec::new();
    };
    let Some((&(n, byte, plain), rest)) = stored.split_first() else {
        return Vec::new();
    };
    let mut keys = Vec::new();
    for a in 0..=u8::MAX {
        for plain in plain.clone() {
            // The stream byte this plain byte needs, and the x₀ that gives it.
            let wanted = byte ^ plain;
            let at_zero = Key { a, x0: 0 }.stream(n);
            let key = Key {
                a,
                x0: wanted.wrapping_sub(at_zero),
            };
            if rest
                .iter()
                .all(|&(n, byte, plain)| plain.contains(&(byte ^ key.stream(n))))
            {
                keys.push(key);
            }
        }
    }
    keys
}

/// The record and constraints of LensData's range: its four range bytes,
/// each within one step of 0x0084's value ([`stored_range`]). `None` when
/// the record or the range is missing, when a value of the range is zero
/// or unknown, at a plain version, or at a version whose identity has no
/// known place ([`identity_at`]).
fn range_way<'a>(clues: &Clues<'a>) -> Option<(&'a [u8], Vec<Constraint>)> {
    let record = clues.lens_data?;
    // A plain version's bytes give no key.
    if !matches!(encryption(LENS_DATA, record)?, Encryption::From(_)) {
        return None;
    }
    let identity = version(record).and_then(identity_at)?;
    let mut constraints = Vec::new();
    for (i, value) in clues.lens_range.iter().enumerate() {
        let plain = stored_range((*value)?, i < 2)?;
        // The identity's range follows the lens number and the f-stops.
        constraints.push(Constraint {
            at: identity + 2 + i,
            plain,
        });
    }
    Some((record, constraints))
}

/// The record and constraints of ShotInfo's firmware version, from its
/// byte 4 from version 0210: Software's text after `Ver.`, when that is
/// four or five digits and dots, such as `1.01` at bytes 4 to 7 or `05.30`
/// at bytes 4 to 8. `None` otherwise.
fn firmware_way<'a>(clues: &Clues<'a>) -> Option<(&'a [u8], Vec<Constraint>)> {
    let record = clues.shot_info?;
    if !version(record).is_some_and(|version| matches!(version, 210..=246 | 800..=811)) {
        return None;
    }
    let firmware = clues.software?.strip_prefix("Ver.")?;
    if !(4..=5).contains(&firmware.len())
        || !firmware.bytes().all(|b| b.is_ascii_digit() || b == b'.')
    {
        return None;
    }
    Some((record, exactly(FROM, firmware)))
}

/// The record and constraints of a Nikon 1's lens model text, at the
/// place its version holds it: 394 at 0401, 395 at 0402, 684 at 0403.
/// `None` otherwise. A Nikon 1 behind the FT1 adapter may hold the
/// adapter's name, `FT1`, at that place, where Exif's LensModel names
/// the F-mount lens, so it gives no key this way.
fn lens_model_way<'a>(clues: &Clues<'a>) -> Option<(&'a [u8], Vec<Constraint>)> {
    let record = clues.lens_data?;
    let model = clues.lens_model.filter(|model| !model.is_empty())?;
    let at = match version(record)? {
        401 => 394,
        402 => 395,
        403 => 684,
        _ => return None,
    };
    Some((record, exactly(at, model)))
}

/// A constraint for each byte of `text`, from the record's byte `at`, to
/// that byte exactly.
fn exactly(at: usize, text: &str) -> Vec<Constraint> {
    text.bytes()
        .enumerate()
        .map(|(i, b)| Constraint {
            at: at + i,
            plain: b..=b,
        })
        .collect()
}

/// A record's version, its first four bytes read as a decimal number, such
/// as 204 for `0204`; `None` unless they are four ASCII digits.
pub(super) fn version(record: &[u8]) -> Option<u16> {
    let digits = record.get(..4)?;
    digits.iter().try_fold(0_u16, |version, &digit| {
        digit
            .is_ascii_digit()
            .then(|| version * 10 + u16::from(digit - b'0'))
    })
}

/// Whether the MakerNote entry of tag `tag` is one of the three records
/// Nikon encrypts, at most of their versions: ShotInfo, ColorBalance or
/// LensData.
pub(in crate::formats) fn is_record(tag: u16) -> bool {
    matches!(tag, SHOT_INFO | COLOR_BALANCE | LENS_DATA)
}

/// Whether and where a record is encrypted, by its version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) enum Encryption {
    /// A plain version: the record is stored as it is.
    Plain,
    /// An encrypted version, encrypted from this byte on.
    From(usize),
    /// A version whose encryption is not known: one no measured file
    /// holds.
    Unknown,
}

/// Whether and from where the MakerNote record of tag `tag` is encrypted,
/// by the version at the start of `record`, as the NEF notes measured it
/// (section 4). `None` for a tag of no encrypted record, and for a record
/// that does not start with a version, four ASCII digits: the version is
/// what says a record is encrypted, and such a record has none, as some
/// Coolpix bodies' ShotInfo.
///
/// The table is written from the NEF notes alone. They give
/// ColorBalance's start at 0205 from the sources they cite, and no file
/// confirms it: its one public file records no white balance levels to
/// compare. At 0601 and 0800 to 0803 no source gives a start, and at 0225
/// to 0228 the files contradict the one the sources give. The notes
/// measured these on files: 284 at 0601, and 4 at 0225 to 0228 and 0800 to
/// 0803.
pub(in crate::formats) fn encryption(tag: u16, record: &[u8]) -> Option<Encryption> {
    if !is_record(tag) {
        return None;
    }
    let encryption = match (tag, version(record)?) {
        (SHOT_INFO, 100 | 102 | 103 | 400 | 600)
        | (COLOR_BALANCE, 100 | 102 | 103 | 500 | 502)
        | (LENS_DATA, 100 | 101) => Encryption::Plain,
        (SHOT_INFO, 204..=236 | 238..=246 | 800..=811)
        | (COLOR_BALANCE, 205 | 218 | 219 | 221..=228 | 400..=405 | 800..=803)
        | (LENS_DATA, 201..=204 | 401..=403 | 800..=802) => Encryption::From(FROM),
        (COLOR_BALANCE, 204 | 206..=217 | 220 | 601) => Encryption::From(284),
        _ => Encryption::Unknown,
    };
    Some(encryption)
}

/// Searches for a key in the clues `data` holds, then decrypts each of
/// its records with the key found: the fuzz target's Nikon part.
///
/// `data` is a list of fields, each a 16-bit big-endian length and that
/// many bytes, the last cut short where `data` ends: the serial number,
/// the shutter count (four big-endian bytes), LensData, the range (four
/// fractions of two 16-bit big-endian numbers each), the lens model,
/// ShotInfo, Software, then ColorBalance. A field missing, or of the wrong
/// length, is `None`.
///
/// Whatever `data` holds, this must return, never panic. A record
/// decrypted twice must be the record, its head untouched.
#[cfg(any(test, fuzzing))]
pub(in crate::formats) fn fuzz(data: &[u8]) {
    use super::super::Cipher;

    let mut fields = Vec::new();
    let mut rest = data;
    while let [high, low, after @ ..] = rest {
        let len = usize::from(u16::from_be_bytes([*high, *low])).min(after.len());
        let (field, next) = after.split_at(len);
        fields.push(field);
        rest = next;
    }
    let field = |i: usize| fields.get(i).copied();
    let text = |i: usize| field(i).and_then(|bytes| std::str::from_utf8(bytes).ok());
    let number = |bytes: &[u8]| u32::from(u16::from_be_bytes([bytes[0], bytes[1]]));
    let lens_range = field(3)
        .and_then(|bytes| <&[u8; 16]>::try_from(bytes).ok())
        .map_or([None; 4], |bytes| {
            let (pairs, _) = bytes.as_chunks::<4>();
            let mut range = [None; 4];
            for (value, pair) in range.iter_mut().zip(pairs) {
                *value = Rational::known(number(&pair[..2]), number(&pair[2..]));
            }
            range
        });
    let clues = Clues {
        serial_number: text(0),
        shutter_count: field(1)
            .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
            .map(u32::from_be_bytes),
        lens_data: field(2),
        lens_range,
        lens_model: text(4),
        shot_info: field(5),
        software: text(6),
    };
    let key = Key::find(&clues);
    let records = [
        (LENS_DATA, field(2)),
        (SHOT_INFO, field(5)),
        (COLOR_BALANCE, field(7)),
    ];
    for (tag, record) in records {
        let Some(record) = record else {
            continue;
        };
        let mut copy = record.to_vec();
        match Cipher::Nikon(key).decipher(tag, &mut copy) {
            Ok(true) => {
                let Some(Encryption::From(from)) = encryption(tag, record) else {
                    panic!("deciphered at no start");
                };
                assert_eq!(copy.get(..from), record.get(..from), "the head is kept");
                Cipher::Nikon(key).decipher(tag, &mut copy).unwrap();
                assert_eq!(copy, record, "decrypting twice gives the record");
            }
            Ok(false) | Err(_) => assert_eq!(copy, record, "left as it was"),
        }
    }
}

/// The key of the file whose MakerNote is `makernote` and whose standard
/// tags gave `standard`, read from `src`: the [`Clues`] it records, and
/// [`Key::find`]. `None` when it gives none, and for a MakerNote of the
/// short-header layout, which holds no encrypted record.
///
/// It reads the serial number, the lens's range, LensData's head and
/// ShotInfo's first 9 bytes from the MakerNote, which lie in blocks that
/// opening the file has read on every file measured.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn read_key<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    standard: &Metadata,
) -> Result<Option<Key>> {
    let Some(ifd) = makernote.tagged() else {
        return Ok(None);
    };
    let serial_number = serial_number(src, makernote)?;
    let lens_data = match ifd.head(src, LENS_DATA, 4)? {
        // The Nikon 1's text ends at most 64 bytes after its last place.
        Some(head) => match version(&head) {
            Some(401..=403) => ifd.head(src, LENS_DATA, 684 + 64)?,
            Some(_) => ifd.head(src, LENS_DATA, 19)?,
            None => None,
        },
        None => None,
    };
    // Bytes 4 to 8 hold a firmware version of five characters.
    let shot_info = ifd.head(src, SHOT_INFO, 9)?;
    let clues = Clues {
        serial_number: serial_number.as_deref(),
        shutter_count: ifd.held(rules::SHUTTER_COUNT).map(|[count]| count),
        lens_data: lens_data.as_deref(),
        lens_range: lens_range(src, makernote)?,
        lens_model: standard.lens().recorded_model(),
        shot_info: shot_info.as_deref(),
        software: standard.software(),
    };
    Ok(Key::find(&clues))
}

/// The first table: a, by s, the serial number's low byte. It holds the
/// 234 entries public files show, of 256: the samples of raw.pixls.us and
/// the JPEG files of Wikimedia Commons. A file whose s names one of the 22
/// others is read by its own key. An entry that only my files show stays
/// out: its index is the low byte of a serial number of mine (ADR025).
/// Every value is odd.
static FIRST: [Option<u8>; 256] = first();

/// The first table's entries, (s, a), as the key tables page gives them
/// (section 4.1), each with its count of files of each public set.
const FIRST_ENTRIES: [(u8, u8); 234] = [
    (0, 193),   // 4 Commons files
    (1, 191),   // 2 Commons files
    (2, 109),   // 4 raw.pixls.us files
    (3, 13),    // 2 raw.pixls.us files, 2 Commons files
    (4, 89),    // 2 raw.pixls.us files, 5 Commons files
    (5, 197),   // 1 raw.pixls.us file, 3 Commons files
    (8, 131),   // 2 Commons files
    (9, 97),    // 7 Commons files
    (10, 107),  // 1 raw.pixls.us file, 1 Commons file
    (11, 79),   // 5 Commons files
    (12, 199),  // 4 Commons files
    (13, 127),  // 2 Commons files
    (14, 61),   // 4 Commons files
    (15, 61),   // 3 Commons files
    (16, 83),   // 3 raw.pixls.us files, 3 Commons files
    (17, 89),   // 4 Commons files
    (18, 227),  // 4 Commons files
    (19, 199),  // 5 Commons files
    (20, 233),  // 3 Commons files
    (21, 47),   // 4 Commons files
    (22, 149),  // 8 raw.pixls.us files, 1 Commons file
    (23, 167),  // 3 Commons files
    (24, 149),  // 2 Commons files
    (25, 31),   // 1 Commons file
    (26, 223),  // 3 Commons files
    (27, 127),  // 5 Commons files
    (28, 43),   // 2 Commons files
    (29, 41),   // 1 Commons file
    (30, 199),  // 1 Commons file
    (31, 13),   // 5 Commons files
    (32, 223),  // 1 Commons file
    (33, 7),    // 1 Commons file
    (34, 239),  // 1 raw.pixls.us file, 1 Commons file
    (35, 113),  // 12 raw.pixls.us files, 4 Commons files
    (36, 137),  // 1 Commons file
    (37, 61),   // 3 Commons files
    (38, 19),   // 2 Commons files
    (39, 61),   // 2 raw.pixls.us files, 3 Commons files
    (40, 59),   // 1 Commons file
    (41, 19),   // 2 Commons files
    (42, 251),  // 1 Commons file
    (44, 137),  // 1 Commons file
    (46, 101),  // 1 raw.pixls.us file, 1 Commons file
    (47, 31),   // 1 Commons file
    (48, 179),  // 2 Commons files
    (49, 13),   // 4 Commons files
    (50, 107),  // 6 raw.pixls.us files, 1 Commons file
    (51, 41),   // 1 raw.pixls.us file, 1 Commons file
    (52, 227),  // 4 raw.pixls.us files, 5 Commons files
    (53, 251),  // 4 raw.pixls.us files, 2 Commons files
    (54, 239),  // 6 Commons files
    (55, 163),  // 1 Commons file
    (58, 127),  // 2 Commons files
    (59, 149),  // 8 Commons files
    (60, 53),   // 6 raw.pixls.us files, 3 Commons files
    (61, 167),  // 2 raw.pixls.us files, 2 Commons files
    (63, 79),   // 1 Commons file
    (64, 199),  // 1 Commons file
    (65, 241),  // 4 raw.pixls.us files, 1 Commons file
    (66, 89),   // 2 raw.pixls.us files, 3 Commons files
    (67, 149),  // 5 raw.pixls.us files, 6 Commons files
    (68, 53),   // 7 raw.pixls.us files
    (69, 17),   // 4 Commons files
    (70, 41),   // 3 Commons files
    (71, 97),   // 1 Commons file
    (72, 241),  // 1 Commons file
    (73, 61),   // 3 Commons files
    (74, 179),  // 1 Commons file
    (76, 13),   // 1 Commons file
    (77, 67),   // 4 Commons files
    (78, 137),  // 3 raw.pixls.us files, 4 Commons files
    (79, 193),  // 2 raw.pixls.us files, 4 Commons files
    (80, 157),  // 6 Commons files
    (81, 157),  // 3 Commons files
    (82, 137),  // 2 raw.pixls.us files, 3 Commons files
    (83, 101),  // 1 raw.pixls.us file
    (85, 233),  // 8 raw.pixls.us files, 4 Commons files
    (86, 223),  // 3 Commons files
    (87, 191),  // 5 Commons files
    (88, 61),   // 6 raw.pixls.us files, 1 Commons file
    (89, 127),  // 12 Commons files
    (90, 83),   // 2 Commons files
    (91, 151),  // 1 raw.pixls.us file, 4 Commons files
    (92, 229),  // 3 raw.pixls.us files, 3 Commons files
    (93, 233),  // 6 Commons files
    (94, 149),  // 3 Commons files
    (95, 23),   // 1 raw.pixls.us file, 1 Commons file
    (96, 29),   // 3 Commons files
    (97, 61),   // 3 Commons files
    (98, 139),  // 2 Commons files
    (99, 251),  // 2 Commons files
    (100, 199), // 3 Commons files
    (101, 227), // 14 Commons files
    (102, 103), // 1 Commons file
    (103, 167), // 11 Commons files
    (104, 7),   // 1 Commons file
    (105, 241), // 6 raw.pixls.us files, 6 Commons files
    (107, 167), // 3 Commons files
    (109, 181), // 3 Commons files
    (110, 41),  // 3 raw.pixls.us files, 2 Commons files
    (111, 137), // 9 raw.pixls.us files, 3 Commons files
    (112, 229), // 1 Commons file
    (113, 43),  // 1 raw.pixls.us file, 1 Commons file
    (114, 167), // 6 Commons files
    (115, 23),  // 1 raw.pixls.us file, 4 Commons files
    (116, 41),  // 2 Commons files
    (117, 233), // 2 Commons files
    (118, 79),  // 3 Commons files
    (119, 197), // 3 Commons files
    (120, 101), // 3 Commons files
    (121, 109), // 7 raw.pixls.us files, 2 Commons files
    (122, 107), // 1 Commons file
    (123, 239), // 1 Commons file
    (124, 13),  // 7 Commons files
    (125, 137), // 4 Commons files
    (126, 73),  // 3 Commons files
    (127, 47),  // 1 Commons file
    (128, 179), // 2 raw.pixls.us files, 1 Commons file
    (129, 67),  // 11 raw.pixls.us files, 2 Commons files
    (130, 83),  // 7 raw.pixls.us files, 3 Commons files
    (131, 101), // 1 raw.pixls.us file, 2 Commons files
    (132, 29),  // 1 Commons file
    (134, 163), // 4 Commons files
    (135, 19),  // 3 Commons files
    (136, 137), // 3 Commons files
    (137, 89),  // 3 Commons files
    (138, 239), // 1 Commons file
    (139, 107), // 2 Commons files
    (141, 101), // 3 Commons files
    (142, 29),  // 3 raw.pixls.us files, 2 Commons files
    (143, 11),  // 2 Commons files
    (145, 19),  // 4 Commons files
    (146, 227), // 8 raw.pixls.us files, 2 Commons files
    (147, 79),  // 1 raw.pixls.us file
    (148, 157), // 3 Commons files
    (149, 179), // 3 Commons files
    (150, 41),  // 1 raw.pixls.us file, 1 Commons file
    (151, 67),  // 2 Commons files
    (152, 43),  // 2 Commons files
    (153, 7),   // 2 Commons files
    (154, 29),  // 3 Commons files
    (155, 149), // 1 raw.pixls.us file, 2 Commons files
    (156, 89),  // 2 Commons files
    (157, 89),  // 2 Commons files
    (159, 251), // 1 Commons file
    (160, 229), // 6 Commons files
    (161, 233), // 3 Commons files
    (162, 97),  // 4 Commons files
    (163, 71),  // 2 Commons files
    (164, 47),  // 1 raw.pixls.us file, 1 Commons file
    (165, 53),  // 4 Commons files
    (166, 127), // 1 Commons file
    (167, 23),  // 1 raw.pixls.us file, 2 Commons files
    (168, 127), // 1 raw.pixls.us file, 3 Commons files
    (169, 239), // 4 Commons files
    (171, 149), // 3 Commons files
    (172, 149), // 2 Commons files
    (173, 113), // 4 raw.pixls.us files, 3 Commons files
    (174, 211), // 9 raw.pixls.us files, 3 Commons files
    (175, 163), // 4 Commons files
    (176, 11),  // 3 Commons files
    (177, 113), // 2 Commons files
    (178, 163), // 1 raw.pixls.us file, 2 Commons files
    (179, 173), // 12 raw.pixls.us files
    (181, 59),  // 2 Commons files
    (182, 181), // 6 Commons files
    (183, 251), // 3 Commons files
    (184, 163), // 4 Commons files
    (185, 191), // 1 Commons file
    (186, 79),  // 5 Commons files
    (187, 131), // 2 Commons files
    (188, 29),  // 4 Commons files
    (189, 173), // 1 Commons file
    (190, 233), // 1 Commons file
    (191, 47),  // 2 Commons files
    (192, 113), // 2 Commons files
    (193, 101), // 6 Commons files
    (194, 163), // 8 raw.pixls.us files, 4 Commons files
    (196, 7),   // 1 raw.pixls.us file, 1 Commons file
    (197, 53),  // 10 Commons files
    (198, 61),  // 1 Commons file
    (199, 13),  // 4 Commons files
    (200, 181), // 3 Commons files
    (201, 233), // 3 Commons files
    (202, 229), // 6 raw.pixls.us files, 3 Commons files
    (203, 71),  // 3 Commons files
    (204, 59),  // 1 Commons file
    (205, 157), // 7 raw.pixls.us files, 7 Commons files
    (206, 239), // 2 Commons files
    (207, 53),  // 1 raw.pixls.us file, 1 Commons file
    (208, 163), // 2 Commons files
    (209, 191), // 4 Commons files
    (210, 179), // 1 Commons file
    (211, 223), // 1 Commons file
    (212, 83),  // 4 Commons files
    (213, 211), // 3 Commons files
    (214, 151), // 7 raw.pixls.us files, 1 Commons file
    (215, 83),  // 7 Commons files
    (216, 73),  // 4 raw.pixls.us files, 1 Commons file
    (217, 113), // 6 raw.pixls.us files, 7 Commons files
    (218, 7),   // 5 Commons files
    (219, 53),  // 1 Commons file
    (220, 97),  // 1 Commons file
    (221, 113), // 3 Commons files
    (222, 47),  // 2 Commons files
    (223, 67),  // 2 Commons files
    (224, 47),  // 2 Commons files
    (225, 17),  // 4 Commons files
    (226, 223), // 1 Commons file
    (228, 151), // 3 raw.pixls.us files, 2 Commons files
    (229, 251), // 6 Commons files
    (230, 149), // 3 Commons files
    (231, 59),  // 3 raw.pixls.us files, 1 Commons file
    (232, 127), // 1 raw.pixls.us file, 1 Commons file
    (233, 107), // 1 Commons file
    (234, 211), // 4 Commons files
    (235, 37),  // 1 Commons file
    (237, 173), // 2 Commons files
    (238, 199), // 4 Commons files
    (240, 197), // 4 raw.pixls.us files, 1 Commons file
    (241, 181), // 1 Commons file
    (242, 139), // 2 Commons files
    (243, 239), // 6 Commons files
    (244, 47),  // 6 Commons files
    (245, 211), // 2 Commons files
    (246, 7),   // 2 raw.pixls.us files, 1 Commons file
    (247, 107), // 4 Commons files
    (248, 37),  // 6 raw.pixls.us files, 1 Commons file
    (249, 73),  // 1 raw.pixls.us file, 2 Commons files
    (250, 149), // 5 Commons files
    (252, 73),  // 1 Commons file
    (253, 109), // 4 Commons files
    (254, 113), // 1 Commons file
    (255, 199), // 1 Commons file
];

/// The first table, built from its entries.
const fn first() -> [Option<u8>; 256] {
    let mut table = [None; 256];
    let mut i = 0;
    while i < FIRST_ENTRIES.len() {
        let (s, a) = FIRST_ENTRIES[i];
        table[s as usize] = Some(a);
        i += 1;
    }
    table
}

/// The second table: x₀, by k, the shutter count's four bytes XOR-ed
/// together. It is whole, as the key tables page gives it (section 4.2):
/// 161 entries seen on raw.pixls.us and 240 on Commons, and every entry
/// on 108 to 131 of my files. Its index names no camera, so it is held whole
/// (ADR025).
#[rustfmt::skip]
static SECOND: [u8; 256] = [
    167, 188, 201, 173, 145, 223, 133, 229, 212, 120, 213, 23, 70, 124, 41, 76, // 0 to 15
    77, 3, 233, 37, 104, 17, 134, 179, 189, 247, 111, 97, 34, 162, 38, 52, // 16 to 31
    42, 190, 30, 70, 20, 104, 157, 68, 24, 194, 64, 244, 126, 95, 27, 173, // 32 to 47
    11, 148, 182, 103, 180, 11, 225, 234, 149, 156, 102, 220, 231, 93, 108, 5, // 48 to 63
    218, 213, 223, 122, 239, 246, 219, 31, 130, 76, 192, 104, 71, 161, 189, 238, // 64 to 79
    57, 80, 86, 74, 221, 223, 165, 248, 198, 218, 202, 144, 202, 1, 66, 157, // 80 to 95
    139, 12, 115, 67, 117, 5, 148, 222, 36, 179, 128, 52, 229, 44, 220, 155, // 96 to 111
    63, 202, 51, 69, 208, 219, 95, 245, 82, 195, 33, 218, 226, 34, 114, 107, // 112 to 127
    62, 208, 91, 168, 135, 140, 6, 93, 15, 221, 9, 25, 147, 208, 185, 252, // 128 to 143
    139, 15, 132, 96, 51, 28, 155, 69, 241, 240, 163, 148, 58, 18, 119, 51, // 144 to 159
    77, 68, 120, 40, 60, 158, 253, 101, 87, 22, 148, 107, 251, 89, 208, 200, // 160 to 175
    34, 54, 219, 210, 99, 152, 67, 161, 4, 135, 134, 247, 166, 38, 187, 214, // 176 to 191
    89, 77, 191, 106, 46, 170, 43, 239, 230, 120, 182, 78, 224, 47, 220, 124, // 192 to 207
    190, 87, 25, 50, 126, 42, 208, 184, 186, 41, 0, 60, 82, 125, 168, 73, // 208 to 223
    59, 45, 235, 37, 73, 250, 163, 170, 57, 167, 197, 167, 80, 17, 54, 251, // 224 to 239
    198, 103, 74, 245, 165, 18, 101, 126, 176, 223, 175, 78, 179, 97, 127, 47, // 240 to 255
];

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up serial number whose low byte, 2, names the first table's
    /// entry 109, and one whose low byte, 6, names an empty entry.
    const IN_TABLE: &str = "1026";
    const NOT_IN_TABLE: &str = "262";

    /// The key the tables give `IN_TABLE` at a shutter count of 0: the
    /// first table's entry 2 and the second's entry 0.
    const TABLE_KEY: Key = Key { a: 109, x0: 167 };

    /// A key no table gives: a made-up one.
    const MADE_UP: Key = Key { a: 77, x0: 5 };

    /// The range of a 24-70 mm f/2.8 lens, as 0x0084 records it, and its
    /// four bytes as LensData stores them: 24 · log2(24 / 5), 24 · log2(70 /
    /// 5) and 24 · log2(2.8), rounded.
    fn range() -> [Option<Rational>; 4] {
        [(24, 1), (70, 1), (28, 10), (28, 10)].map(|(numerator, denominator)| {
            Some(Rational {
                numerator,
                denominator,
            })
        })
    }
    const RANGE_BYTES: [u8; 4] = [54, 91, 36, 36];

    /// A LensData record of `version`, 33 bytes, whose identity holds the
    /// range of [`range`] at `identity`, encrypted under `key`.
    fn lens_data(version: &[u8; 4], identity: usize, key: Key) -> Vec<u8> {
        let mut record = vec![0; 33];
        record[..4].copy_from_slice(version);
        record[identity..identity + 7].copy_from_slice(&[
            0x8A,
            0x48,
            RANGE_BYTES[0],
            RANGE_BYTES[1],
            RANGE_BYTES[2],
            RANGE_BYTES[3],
            0x06,
        ]);
        key.apply(&mut record, FROM);
        record
    }

    /// A ShotInfo record of version 0222 whose bytes 4 to 7 hold `1.01`,
    /// encrypted under `key`.
    fn shot_info(key: Key) -> Vec<u8> {
        let mut record = b"02221.01".to_vec();
        key.apply(&mut record, FROM);
        record
    }

    #[test]
    fn the_stream_starts_with_the_steps_of_the_counter() {
        // a = 1, x₀ = 0: x₁ = 0x60, x₂ = 0x60 + 0x61, x₃ = x₂ + 0x62.
        let mut record = [b'0', b'2', b'0', b'4', 0, 0, 0];
        Key { a: 1, x0: 0 }.apply(&mut record, FROM);
        assert_eq!(record, [b'0', b'2', b'0', b'4', 0x60, 0xC1, 0x23]);
    }

    #[test]
    fn the_stream_summed_is_the_stream_stepped() {
        for key in [TABLE_KEY, MADE_UP, Key { a: 255, x0: 255 }] {
            let mut record = vec![0; FROM + 2000];
            key.apply(&mut record, FROM);
            for n in 1..=2000 {
                assert_eq!(key.stream(n), record[FROM + n as usize - 1], "{key:?} {n}");
            }
        }
    }

    #[test]
    fn a_part_is_decrypted_as_it_is_in_the_whole_record() {
        // A record longer than the stream's period of 256 bytes, so that
        // a part far in is not a part near the start.
        let plain: Vec<u8> = (0..3000_u32).map(|v| (v % 251) as u8).collect();
        for key in [Key::new(0x1B, 0x4E), Key::new(0xC1, 0x00), Key::new(0, 7)] {
            for from in [4, 284] {
                let mut record = plain.clone();
                key.apply(&mut record, from);
                for (at, len) in [(0, 12), (from - 2, 9), (from, 1), (1500, 12), (2988, 12)] {
                    let mut part = record[at..at + len].to_vec();
                    key.apply_at(&mut part, from, at);
                    assert_eq!(part, plain[at..at + len], "{key:?}, {from}, {at}");
                }
            }
        }
        // Nothing to decrypt.
        Key::new(0x1B, 0x4E).apply_at(&mut [], 4, 100);
    }

    #[test]
    fn the_cipher_is_its_own_inverse_and_leaves_the_head() {
        let plain: Vec<u8> = (0..600_u32).map(|v| (v * 7 % 256) as u8).collect();
        let mut record = plain.clone();
        MADE_UP.apply(&mut record, 284);
        assert_eq!(record[..284], plain[..284]);
        assert_ne!(record[284..], plain[284..]);
        MADE_UP.apply(&mut record, 284);
        assert_eq!(record, plain);
        // A record that ends before the start is left as it is.
        let mut short = plain[..100].to_vec();
        MADE_UP.apply(&mut short, 284);
        assert_eq!(short, plain[..100]);
    }

    #[test]
    fn the_tables_give_a_measured_entry() {
        assert_eq!(Key::from_tables(Some(IN_TABLE), Some(0)), Some(TABLE_KEY));
        // k = 1 ^ 2 ^ 3 ^ 4 = 4, whose entry is 145.
        assert_eq!(
            Key::from_tables(Some(IN_TABLE), Some(0x0102_0304)),
            Some(Key { a: 109, x0: 145 })
        );
        assert_eq!(Key::from_tables(Some(NOT_IN_TABLE), Some(0)), None);
        assert_eq!(Key::from_tables(Some(IN_TABLE), None), None);
        assert_eq!(Key::from_tables(None, Some(0)), None);
    }

    #[test]
    fn an_entry_measured_on_commons_reads_a_file_with_no_plain_value() {
        // A made-up serial number whose low byte, 59, names an entry that
        // only Commons' files show, at 149; the file holds no record that
        // gives its own key.
        let clues = Clues {
            serial_number: Some("315"),
            shutter_count: Some(0),
            ..Clues::default()
        };
        assert_eq!(Key::find(&clues), Some(Key { a: 149, x0: 167 }));
    }

    #[test]
    fn a_serial_number_not_all_digits_names_no_entry() {
        for serial in ["", "1O26", "D1026", "10 26", "１０２６"] {
            assert_eq!(low_byte(serial), None, "{serial:?}");
        }
        assert_eq!(low_byte("1026"), Some(2));
        assert_eq!(low_byte("0002"), Some(2));
        let long = "99999999999999999999999999999999";
        let expected = long.parse::<u128>().unwrap() % 256;
        assert_eq!(low_byte(long).map(u128::from), Some(expected));
    }

    #[test]
    fn a_key_from_the_tables_that_the_file_confirms_is_the_key() {
        let lens = lens_data(b"0204", 12, TABLE_KEY);
        let clues = Clues {
            serial_number: Some(IN_TABLE),
            shutter_count: Some(0),
            lens_data: Some(&lens),
            lens_range: range(),
            ..Clues::default()
        };
        assert_eq!(Key::find(&clues), Some(TABLE_KEY));
    }

    #[test]
    fn a_key_from_the_tables_that_the_file_contradicts_gives_none() {
        let lens = lens_data(b"0204", 12, MADE_UP);
        let clues = Clues {
            serial_number: Some(IN_TABLE),
            shutter_count: Some(0),
            lens_data: Some(&lens),
            lens_range: range(),
            ..Clues::default()
        };
        assert_eq!(Key::find(&clues), None);
    }

    #[test]
    fn an_empty_entry_falls_back_to_the_files_own_values() {
        for (version, identity) in [(b"0201", 11), (b"0203", 11), (b"0204", 12), (b"0801", 13)] {
            let lens = lens_data(version, identity, MADE_UP);
            let clues = Clues {
                serial_number: Some(NOT_IN_TABLE),
                shutter_count: Some(0),
                lens_data: Some(&lens),
                lens_range: range(),
                ..Clues::default()
            };
            assert_eq!(Key::find(&clues), Some(MADE_UP), "{version:?}");
            // Without the plain range, nothing gives a key.
            let clues = Clues {
                lens_range: [None; 4],
                ..clues
            };
            assert_eq!(Key::find(&clues), None, "{version:?}");
        }
    }

    #[test]
    fn a_serial_number_not_all_digits_is_read_by_its_own_key() {
        let lens = lens_data(b"0201", 11, MADE_UP);
        let clues = Clues {
            serial_number: Some("D50 1026"),
            shutter_count: Some(0),
            lens_data: Some(&lens),
            lens_range: range(),
            ..Clues::default()
        };
        assert_eq!(Key::find(&clues), Some(MADE_UP));
    }

    #[test]
    fn the_firmware_version_gives_the_key() {
        let shot = shot_info(MADE_UP);
        let clues = Clues {
            shot_info: Some(&shot),
            software: Some("Ver.1.01"),
            ..Clues::default()
        };
        assert_eq!(Key::find(&clues), Some(MADE_UP));
        // Five characters, as a Z 9's `Ver.05.30`, from byte 4 to byte 8.
        let mut five = b"022205.30".to_vec();
        MADE_UP.apply(&mut five, FROM);
        let clues = Clues {
            shot_info: Some(&five),
            software: Some("Ver.05.30"),
            ..Clues::default()
        };
        assert_eq!(Key::find(&clues), Some(MADE_UP));
        // Before 0210, or under a Software of another form, it gives none.
        let mut old = b"02091.01".to_vec();
        MADE_UP.apply(&mut old, FROM);
        for (record, software) in [
            (&old, "Ver.1.01"),
            (&shot, "1.01"),
            (&shot, "Ver.1.01a"),
            (&shot, "Ver.1,01"),
            (&shot, "Ver.001.01"),
        ] {
            let clues = Clues {
                shot_info: Some(record),
                software: Some(software),
                ..Clues::default()
            };
            assert_eq!(Key::find(&clues), None, "{software:?}");
        }
    }

    #[test]
    fn two_ways_that_give_two_keys_give_none() {
        let lens = lens_data(b"0204", 12, MADE_UP);
        let shot = shot_info(TABLE_KEY);
        let clues = Clues {
            lens_data: Some(&lens),
            lens_range: range(),
            shot_info: Some(&shot),
            software: Some("Ver.1.01"),
            ..Clues::default()
        };
        assert_eq!(Key::find(&clues), None);
        // The same key both ways is the key.
        let shot = shot_info(MADE_UP);
        let clues = Clues {
            shot_info: Some(&shot),
            ..clues
        };
        assert_eq!(Key::find(&clues), Some(MADE_UP));
    }

    #[test]
    fn a_way_that_no_key_fits_leaves_the_tables_key() {
        // A Z lens: an 0801 record whose old identity is zero, while 0x0084
        // gives the lens's range. No key decrypts zeros to the range.
        let mut lens = vec![0; 108];
        lens[..4].copy_from_slice(b"0801");
        TABLE_KEY.apply(&mut lens, FROM);
        let shot = shot_info(TABLE_KEY);
        let clues = Clues {
            serial_number: Some(IN_TABLE),
            shutter_count: Some(0),
            lens_data: Some(&lens),
            lens_range: range(),
            shot_info: Some(&shot),
            software: Some("Ver.1.01"),
            ..Clues::default()
        };
        let (record, constraints) = range_way(&clues).unwrap();
        assert!(fitting(record, &constraints).is_empty());
        assert_eq!(Key::find(&clues), Some(TABLE_KEY));
        // With no other way, the tables alone.
        let clues = Clues {
            shot_info: None,
            ..clues
        };
        assert_eq!(Key::find(&clues), Some(TABLE_KEY));
    }

    #[test]
    fn a_nikon_1_lens_model_gives_the_key() {
        let model = "1 NIKKOR 10mm f/2.8";
        for (version, at) in [(b"0401", 394), (b"0402", 395), (b"0403", 684)] {
            let mut lens = vec![0; 879];
            lens[..4].copy_from_slice(version);
            lens[at..at + model.len()].copy_from_slice(model.as_bytes());
            MADE_UP.apply(&mut lens, FROM);
            let clues = Clues {
                lens_data: Some(&lens),
                lens_model: Some(model),
                ..Clues::default()
            };
            assert_eq!(Key::find(&clues), Some(MADE_UP), "{version:?} {at}");
            // Another model text is no key.
            let clues = Clues {
                lens_model: Some("1 NIKKOR 18.5mm f/1.8"),
                ..clues
            };
            assert_eq!(Key::find(&clues), None, "{version:?} {at}");
        }
    }

    #[test]
    fn a_record_too_short_for_its_constraints_gives_no_key() {
        let lens = lens_data(b"0204", 12, MADE_UP);
        let clues = Clues {
            lens_data: Some(&lens[..16]),
            lens_range: range(),
            ..Clues::default()
        };
        assert_eq!(Key::find(&clues), None);
    }

    #[test]
    fn the_version_says_whether_and_where_a_record_is_encrypted() {
        use Encryption::{From, Plain, Unknown};
        let cases: [(u16, &[u8], Option<Encryption>); 33] = [
            (SHOT_INFO, b"0103", Some(Plain)),
            (SHOT_INFO, b"0600", Some(Plain)),
            (SHOT_INFO, b"0204", Some(From(4))),
            (SHOT_INFO, b"0246", Some(From(4))),
            (SHOT_INFO, b"0811", Some(From(4))),
            // No measured file holds 0237, between two that files hold.
            (SHOT_INFO, b"0236", Some(From(4))),
            (SHOT_INFO, b"0237", Some(Unknown)),
            (SHOT_INFO, b"0238", Some(From(4))),
            (SHOT_INFO, b"0247", Some(Unknown)),
            (SHOT_INFO, b"0812", Some(Unknown)),
            (SHOT_INFO, b"NIKO", None),
            (COLOR_BALANCE, b"0502", Some(Plain)),
            (COLOR_BALANCE, b"0204", Some(From(284))),
            (COLOR_BALANCE, b"0205", Some(From(4))),
            (COLOR_BALANCE, b"0220", Some(From(284))),
            (COLOR_BALANCE, b"0224", Some(From(4))),
            (COLOR_BALANCE, b"0225", Some(From(4))),
            (COLOR_BALANCE, b"0226", Some(From(4))),
            (COLOR_BALANCE, b"0227", Some(From(4))),
            (COLOR_BALANCE, b"0228", Some(From(4))),
            (COLOR_BALANCE, b"0405", Some(From(4))),
            (COLOR_BALANCE, b"0601", Some(From(284))),
            (COLOR_BALANCE, b"0602", Some(Unknown)),
            (COLOR_BALANCE, b"0800", Some(From(4))),
            (COLOR_BALANCE, b"0802", Some(From(4))),
            (COLOR_BALANCE, b"0803", Some(From(4))),
            (COLOR_BALANCE, b"0804", Some(Unknown)),
            (LENS_DATA, b"0101", Some(Plain)),
            (LENS_DATA, b"0201", Some(From(4))),
            (LENS_DATA, b"0802", Some(From(4))),
            (LENS_DATA, b"02", None),
            (LENS_DATA, b"0300", Some(Unknown)),
            (0x0093, b"0204", None),
        ];
        for (tag, record, expected) in cases {
            assert_eq!(
                encryption(tag, record),
                expected,
                "{tag:#06X} {}",
                String::from_utf8_lossy(record)
            );
        }
    }

    /// The tables are the key tables page's, entry by entry, where the page
    /// is at hand: the repository has it, a packaged crate does not.
    #[test]
    fn the_tables_are_the_key_tables_page() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/docs/formats/nef/key-tables.md"
        );
        let Ok(page) = std::fs::read_to_string(path) else {
            return;
        };
        let (_, rest) = page.split_once("### 4.1").unwrap();
        let (first, second) = rest.split_once("### 4.2").unwrap();
        // The rows of a table: the numbers of each line that starts "| digit".
        let rows = |text: &str| -> Vec<Vec<u32>> {
            text.lines()
                .filter(|line| line.starts_with("| ") && line.as_bytes()[2].is_ascii_digit())
                .map(|line| {
                    line.split('|')
                        .filter_map(|cell| cell.trim().parse().ok())
                        .collect()
                })
                .collect()
        };
        let first: Vec<(usize, u8)> = rows(first)
            .iter()
            .map(|row| (row[0] as usize, u8::try_from(row[1]).unwrap()))
            .collect();
        assert_eq!(first.len(), FIRST_ENTRIES.len());
        let mut table = [None; 256];
        for (s, a) in first {
            table[s] = Some(a);
        }
        for (s, (page, code)) in table.iter().zip(FIRST).enumerate() {
            assert_eq!(*page, code, "entry {s} of the first table");
        }
        let second: Vec<u8> = rows(second)
            .iter()
            .enumerate()
            .map(|(k, row)| {
                assert_eq!(row[0] as usize, k);
                u8::try_from(row[1]).unwrap()
            })
            .collect();
        assert_eq!(second, SECOND);
        assert!(FIRST.iter().flatten().all(|a| a % 2 == 1));
    }

    /// One field of the fuzz target's input: its 16-bit big-endian length,
    /// then its bytes.
    fn field(bytes: &[u8]) -> Vec<u8> {
        let mut field = u16::try_from(bytes.len()).unwrap().to_be_bytes().to_vec();
        field.extend_from_slice(bytes);
        field
    }

    /// The fuzz target's range field: [`range`]'s four fractions, each two
    /// 16-bit big-endian numbers.
    fn range_field() -> Vec<u8> {
        range()
            .iter()
            .flatten()
            .flat_map(|value| {
                let numerator = u16::try_from(value.numerator).unwrap();
                let denominator = u16::try_from(value.denominator).unwrap();
                [numerator.to_be_bytes(), denominator.to_be_bytes()].concat()
            })
            .collect()
    }

    /// The seeds of the `decipher` fuzz target, in the input's form that
    /// [`fuzz`] reads: the clues and records of a Nikon file whose key the
    /// tables give, one whose key only its own values give, a Nikon 1's,
    /// one whose tables and values give two keys, and an enciphered Sony
    /// record, which the Nikon part reads as fields too.
    fn seeds() -> Vec<(&'static str, Vec<u8>)> {
        let mut color: Vec<u8> = (0..600_u32).map(|v| (v * 5 % 256) as u8).collect();
        color[..4].copy_from_slice(b"0204");
        let nikon = |serial: &str, key: Key, lens: Vec<u8>, model: &str| -> Vec<u8> {
            let mut color = color.clone();
            key.apply(&mut color, 284);
            [
                field(serial.as_bytes()),
                field(&[0, 0, 0, 0]),
                field(&lens),
                field(&range_field()),
                field(model.as_bytes()),
                field(&shot_info(key)),
                field(b"Ver.1.01"),
                field(&color),
            ]
            .concat()
        };
        let mut z = vec![0; 108];
        z[..4].copy_from_slice(b"0801");
        z[13..20].copy_from_slice(&[0x8A, 0x48, 54, 91, 36, 36, 0x06]);
        MADE_UP.apply(&mut z, FROM);
        let model = "1 NIKKOR VR 10-30mm f/3.5-5.6";
        let mut nikon_1 = vec![0; 879];
        nikon_1[..4].copy_from_slice(b"0403");
        nikon_1[684..684 + model.len()].copy_from_slice(model.as_bytes());
        MADE_UP.apply(&mut nikon_1, FROM);
        let sony: Vec<u8> = (0..64_u32)
            .map(|b| if b >= 249 { b } else { b * b * b % 249 })
            .map(|b| u8::try_from(b).unwrap())
            .collect();
        vec![
            (
                "nikon-tables.bin",
                nikon(IN_TABLE, TABLE_KEY, lens_data(b"0204", 12, TABLE_KEY), ""),
            ),
            ("nikon-own-key.bin", nikon(NOT_IN_TABLE, MADE_UP, z, "")),
            ("nikon-1.bin", nikon(NOT_IN_TABLE, MADE_UP, nikon_1, model)),
            (
                "nikon-two-keys.bin",
                nikon(IN_TABLE, MADE_UP, lens_data(b"0204", 12, MADE_UP), ""),
            ),
            ("sony.bin", sony),
        ]
    }

    /// Where the seed files live, under the crate's root.
    fn seeds_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/decipher")
    }

    #[test]
    fn the_fuzz_entry_holds_on_its_seeds() {
        for (name, seed) in seeds() {
            crate::formats::fuzz_ciphers(&seed);
            // Each seed cut short anywhere holds too.
            for len in (0..seed.len()).step_by(7) {
                crate::formats::fuzz_ciphers(&seed[..len]);
            }
            // The three Nikon files whose key is found decrypt their records.
            if name != "sony.bin" && name != "nikon-two-keys.bin" {
                let mut fields = Vec::new();
                let mut rest = &seed[..];
                while let [high, low, after @ ..] = rest {
                    let len = usize::from(u16::from_be_bytes([*high, *low]));
                    fields.push(&after[..len]);
                    rest = &after[len..];
                }
                let clues = Clues {
                    serial_number: std::str::from_utf8(fields[0]).ok(),
                    shutter_count: Some(0),
                    lens_data: Some(fields[2]),
                    lens_range: range(),
                    lens_model: std::str::from_utf8(fields[4])
                        .ok()
                        .filter(|m| !m.is_empty()),
                    shot_info: Some(fields[5]),
                    software: Some("Ver.1.01"),
                };
                assert!(Key::find(&clues).is_some(), "{name}");
            }
        }
    }

    /// Writes the seeds to `fuzz/seeds/decipher/`, where the fuzz target
    /// starts from them. Ignored, as it writes to the source tree; run it
    /// after changing a seed: `cargo test write_fuzz_seeds -- --ignored`,
    /// which writes the other targets' seeds too.
    #[test]
    #[ignore = "writes the seed files; run it to regenerate them"]
    fn write_fuzz_seeds() {
        let dir = seeds_dir();
        std::fs::create_dir_all(&dir).unwrap();
        for (name, bytes) in seeds() {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
    }

    /// The committed seed files hold the seeds' bytes. Skipped where
    /// `fuzz/Cargo.toml` is missing, as in the packaged crate; with it,
    /// every seed file must exist and match.
    #[test]
    fn the_decipher_fuzz_seeds_match_the_records() {
        let fuzz_manifest =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/Cargo.toml");
        if !fuzz_manifest.is_file() {
            eprintln!(
                "skipped: {} does not exist, as in the packaged crate",
                fuzz_manifest.display()
            );
            return;
        }
        let dir = seeds_dir();
        for (name, bytes) in seeds() {
            let committed = std::fs::read(dir.join(name)).ok();
            assert!(
                committed.as_deref() == Some(&bytes[..]),
                "fuzz/seeds/decipher/{name} is missing or differs from its records: \
                 regenerate it with `cargo test write_fuzz_seeds -- --ignored`"
            );
        }
    }

    #[test]
    fn a_version_is_four_ascii_digits() {
        assert_eq!(version(b"0204"), Some(204));
        assert_eq!(version(b"08001234"), Some(800));
        assert_eq!(version(b"020"), None);
        assert_eq!(version(b"02a4"), None);
        assert_eq!(version(b"\x000204"), None);
    }
}
