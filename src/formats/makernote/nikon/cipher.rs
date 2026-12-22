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
/// ColorBalance's start at 0205 from the sources they cite, and the one
/// public file confirms it: decrypted from there, the record holds the
/// gains the file's own picture was made with. At 0601 and 0800 to 0803 no
/// source gives a start, and at 0225 to 0228 the files contradict the one
/// the sources give. The notes measured these on files: 284 at 0601, and 4
/// at 0225 to 0228 and 0800 to 0803.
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
                let stored = Rational {
                    numerator: number(&pair[..2]),
                    denominator: number(&pair[2..]),
                };
                *value = stored.known();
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
mod tests;
