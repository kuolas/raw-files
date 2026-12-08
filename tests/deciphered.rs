// SPDX-License-Identifier: GPL-3.0-or-later

//! The records a camera maker hides in its MakerNote, given deciphered by
//! the raw view's second read, through the public API: Sony's enciphered
//! records and Nikon's encrypted ones, in a raw file and in a JPEG, the
//! entries that are no such record, and what raw-files cannot decipher.
//!
//! Each file is built in the test, and each record is enciphered here by
//! the rule the format notes state, apart from the library's code: Sony's
//! b³ mod 249 (ARW notes, section 4) and Nikon's stream (NEF notes,
//! section 5). Every serial number is made up.

mod support;

use raw_files::{CameraFile, Directory, ErrorKind, Limits, Options, Value};
use support::jpeg_files::{SONY_MAKE, nikon_jpeg, sony_jpeg};
use support::nef::nikon_makernote_with;
use support::tiff_builder::{IfdId, ORDERS, Order, RawValue, TiffBuilder};

/// The tags the tests write.
const MAKE: u16 = 0x010F;
const SOFTWARE: u16 = 0x0131;
const MAKER_NOTE: u16 = 0x927C;
const SERIAL_NUMBER: u16 = 0x001D;
const LENS: u16 = 0x0084;
const SHOT_INFO: u16 = 0x0091;
const COLOR_BALANCE: u16 = 0x0097;
const LENS_DATA: u16 = 0x0098;
const SHUTTER_COUNT: u16 = 0x00A7;

/// The field types the tests write.
const BYTE: u16 = 1;
const LONG: u16 = 4;

/// Sony's cipher: a byte below 249 is stored as its cube modulo 249, a
/// byte from 249 on as it is.
fn sony_encipher(plain: &[u8]) -> Vec<u8> {
    plain
        .iter()
        .map(|&b| {
            if b >= 249 {
                b
            } else {
                let b = u32::from(b);
                u8::try_from(b * b * b % 249).unwrap()
            }
        })
        .collect()
}

/// A Sony record of 64 bytes whose every byte is enciphered: the bytes
/// 0 to 63 as plain.
fn sony_plain() -> Vec<u8> {
    (0..64).collect()
}

/// Nikon's cipher, with the key (a, x₀), applied to `record` from its
/// byte `from`: xₙ = xₙ₋₁ + a · cₙ₋₁ and cₙ = cₙ₋₁ + 1 from c₀ = 0x60, each
/// byte XOR-ed with xₙ.
fn nikon_apply((a, x0): (u8, u8), record: &mut [u8], from: usize) {
    let (mut x, mut c) = (x0, 0x60_u8);
    for byte in &mut record[from..] {
        x = x.wrapping_add(a.wrapping_mul(c));
        c = c.wrapping_add(1);
        *byte ^= x;
    }
}

/// A made-up serial number whose low byte, 2, names the first key table's
/// entry 109 (`docs/formats/nef/key-tables.md`, section 4.1); with a
/// shutter count of 0, whose bytes XOR to 0, the second table's entry 167.
const IN_TABLE: &str = "1026";
const TABLE_KEY: (u8, u8) = (109, 167);

/// A made-up serial number whose low byte, 6, names an empty entry of the
/// first table, and a made-up key.
const NOT_IN_TABLE: &str = "262";
const MADE_UP: (u8, u8) = (77, 5);

/// The range of a 24-70 mm f/2.8 lens, as 0x0084 records it, and its four
/// bytes as LensData stores them: 24 · log2(f / 5) for a focal length f,
/// 24 · log2(A) for an f-number A.
const RANGE: [(u32, u32); 4] = [(24, 1), (70, 1), (28, 10), (28, 10)];
const RANGE_BYTES: [u8; 4] = [54, 91, 36, 36];

/// The plain records of a Nikon file: LensData 0204, whose identity at
/// byte 12 holds [`RANGE_BYTES`]; ShotInfo 0222, whose bytes 4 to 7 hold
/// the firmware `1.01`; ColorBalance 0204, of 600 bytes, encrypted from
/// byte 284.
fn nikon_plain() -> [(u16, Vec<u8>, usize); 3] {
    let mut lens = vec![0; 33];
    lens[..4].copy_from_slice(b"0204");
    lens[12..19].copy_from_slice(&[0x8A, 0x48, 54, 91, 36, 36, 0x06]);
    assert_eq!(lens[14..18], RANGE_BYTES);
    let mut shot: Vec<u8> = (0..200_u32).map(|v| (v * 3 % 256) as u8).collect();
    shot[..8].copy_from_slice(b"02221.01");
    let mut color: Vec<u8> = (0..600_u32).map(|v| (v * 5 % 256) as u8).collect();
    color[..4].copy_from_slice(b"0204");
    [
        (LENS_DATA, lens, 4),
        (SHOT_INFO, shot, 4),
        (COLOR_BALANCE, color, 284),
    ]
}

/// What a Nikon file's MakerNote records, for [`nikon_file`].
struct Nikon<'a> {
    serial_number: Option<&'a str>,
    range: bool,
    /// Each record, with its tag and plain bytes, encrypted under the key
    /// when one is given.
    records: Vec<(u16, Vec<u8>)>,
}

impl Nikon<'_> {
    /// A file's MakerNote whose three records are those of
    /// [`nikon_plain`], each encrypted under `key`.
    fn encrypted(serial_number: Option<&str>, range: bool, key: (u8, u8)) -> Nikon<'_> {
        let records = nikon_plain()
            .into_iter()
            .map(|(tag, mut record, from)| {
                nikon_apply(key, &mut record, from);
                (tag, record)
            })
            .collect();
        Nikon {
            serial_number,
            range,
            records,
        }
    }

    /// The MakerNote's block, in byte order `order`, with a shutter count
    /// of 0.
    fn block(&self, order: Order) -> Vec<u8> {
        let (block, _) = nikon_makernote_with(order, [0x02, 0x11], None, |inner, ifd| {
            if let Some(serial) = self.serial_number {
                inner.ascii(ifd, SERIAL_NUMBER, serial);
            }
            if self.range {
                inner.rational(ifd, LENS, &RANGE);
            }
            for (tag, record) in &self.records {
                inner.undefined(ifd, *tag, record);
            }
            inner.long(ifd, SHUTTER_COUNT, &[0]);
        });
        block
    }
}

/// A NEF file in byte order `order`: IFD0 with Nikon's Make and
/// Software `Ver.1.01`, and the Exif IFD with `makernote`.
fn nikon_file(order: Order, makernote: &Nikon<'_>) -> Vec<u8> {
    let block = makernote.block(order);
    let mut builder = TiffBuilder::new(order);
    let (ifd0, exif) = (builder.ifd(), builder.ifd());
    builder
        .ascii(ifd0, MAKE, "NIKON CORPORATION")
        .ascii(ifd0, SOFTWARE, "Ver.1.01");
    builder.exif(ifd0, exif);
    let blob = builder.blob(&block);
    builder.undefined_blob(exif, MAKER_NOTE, blob);
    builder.build().bytes
}

/// The value of the MakerNote entry of `tag` in `file`, deciphered.
fn deciphered<R: std::io::Read + std::io::Seek>(
    file: &CameraFile<R>,
    tag: u16,
) -> raw_files::Result<Option<Value>> {
    let entry = file
        .entries()
        .entry(Directory::MakerNote, tag)
        .unwrap_or_else(|| panic!("no MakerNote entry {tag:#06X}"));
    file.read_deciphered_value(&entry)
}

/// A Sony raw file in byte order `order`: IFD0 with Sony's Make, and an
/// entry 0x9050 enciphered as a MakerNote's would be, which is not one,
/// lying outside the MakerNote; and the Exif IFD with a MakerNote of no
/// header whose IFD's entries `tags` adds.
fn sony_file(order: Order, tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
    let mut builder = TiffBuilder::new(order);
    let (ifd0, exif, makernote) = (builder.ifd(), builder.ifd(), builder.ifd());
    builder
        .ascii(ifd0, MAKE, SONY_MAKE)
        .undefined(ifd0, 0x9050, &sony_encipher(&sony_plain()));
    builder.exif(ifd0, exif);
    tags(&mut builder, makernote);
    builder.undefined_ifd(exif, MAKER_NOTE, makernote);
    builder.build().bytes
}

#[test]
fn a_sony_record_is_given_deciphered_and_every_other_entry_none() {
    for order in ORDERS {
        let bytes = sony_file(order, |builder, makernote| {
            builder
                .undefined(makernote, 0x9050, &sony_encipher(&sony_plain()))
                .undefined(makernote, 0x9416, &sony_encipher(&sony_plain()))
                // Not enciphered: a tag no list names, and a plain one.
                .undefined(makernote, 0x9407, &sony_plain())
                .byte(makernote, 0x201B, &[3]);
        });
        let file = CameraFile::from_bytes(&bytes).unwrap();
        for tag in [0x9050, 0x9416] {
            let value = deciphered(&file, tag).unwrap().expect("deciphered");
            assert_eq!(
                value,
                Value::Undefined(sony_plain()),
                "{order:?} {tag:#06X}"
            );
            // The first read still gives the bytes as stored.
            let entry = file.entries().entry(Directory::MakerNote, tag).unwrap();
            assert_eq!(
                file.read_value(&entry).unwrap(),
                Value::Undefined(sony_encipher(&sony_plain()))
            );
        }
        for tag in [0x9407, 0x201B] {
            assert_eq!(
                deciphered(&file, tag).unwrap(),
                None,
                "{order:?} {tag:#06X}"
            );
        }
        for entry in file.entries().in_directory(Directory::Ifd(0)) {
            assert_eq!(file.read_deciphered_value(entry).unwrap(), None);
        }
    }
}

#[test]
fn a_sony_record_of_another_type_is_none() {
    // 0x9050 as LONGs, a type no camera writes it in, and as BYTEs.
    for order in ORDERS {
        let bytes = sony_file(order, |builder, makernote| {
            builder.raw(makernote, 0x9050, LONG, 1, RawValue::Inline([1, 2, 3, 4]));
            builder.raw(makernote, 0x9400, BYTE, 4, RawValue::Inline([8, 27, 0, 1]));
        });
        let file = CameraFile::from_bytes(&bytes).unwrap();
        assert_eq!(deciphered(&file, 0x9050).unwrap(), None, "{order:?}");
        assert_eq!(
            deciphered(&file, 0x9400).unwrap(),
            Some(Value::Byte(vec![2, 3, 0, 1])),
            "{order:?}"
        );
    }
}

#[test]
fn a_hidden_tag_of_another_type_is_none_whatever_its_length() {
    // 0x9400 as 100 SHORTs, 200 bytes, under a cap of 64 bytes: no
    // enciphered record, so none, before anything is read.
    for order in ORDERS {
        let bytes = sony_file(order, |builder, makernote| {
            builder.short(makernote, 0x9400, &[7; 100]);
        });
        let limits = Limits::default().with_max_value_bytes(64);
        let file = Options::new()
            .with_limits(limits)
            .from_bytes(&bytes)
            .unwrap();
        assert_eq!(deciphered(&file, 0x9400).unwrap(), None, "{order:?}");
    }
}

#[test]
fn a_sony_jpegs_record_is_given_deciphered() {
    for order in ORDERS {
        let jpeg = sony_jpeg(
            order,
            SONY_MAKE,
            "ILCE-7M3",
            (640, 480),
            false,
            |tiff, ifd| {
                tiff.undefined(ifd, 0x9400, &sony_encipher(&sony_plain()));
            },
        );
        let file = CameraFile::from_bytes(&jpeg.built.bytes).unwrap();
        let value = deciphered(&file, 0x9400).unwrap();
        assert_eq!(value, Some(Value::Undefined(sony_plain())), "{order:?}");
    }
}

#[test]
fn a_nikon_record_is_given_decrypted_by_the_tables_key() {
    for order in ORDERS {
        let makernote = Nikon::encrypted(Some(IN_TABLE), true, TABLE_KEY);
        let bytes = nikon_file(order, &makernote);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        for (tag, plain, _) in nikon_plain() {
            let value = deciphered(&file, tag).unwrap();
            assert_eq!(value, Some(Value::Undefined(plain)), "{order:?} {tag:#06X}");
        }
        // The serial number and the shutter count are no such records.
        for tag in [SERIAL_NUMBER, SHUTTER_COUNT, LENS] {
            assert_eq!(
                deciphered(&file, tag).unwrap(),
                None,
                "{order:?} {tag:#06X}"
            );
        }
    }
}

#[test]
fn a_nikon_file_whose_entry_is_empty_gives_its_own_key() {
    for order in ORDERS {
        let makernote = Nikon::encrypted(Some(NOT_IN_TABLE), true, MADE_UP);
        let bytes = nikon_file(order, &makernote);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        for (tag, plain, _) in nikon_plain() {
            let value = deciphered(&file, tag).unwrap();
            assert_eq!(value, Some(Value::Undefined(plain)), "{order:?} {tag:#06X}");
        }
        // With no serial number at all, the same.
        let makernote = Nikon::encrypted(None, true, MADE_UP);
        let bytes = nikon_file(order, &makernote);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        assert!(deciphered(&file, LENS_DATA).unwrap().is_some(), "{order:?}");
    }
}

#[test]
fn a_nikon_file_that_gives_no_key_or_two_gives_unsupported() {
    for order in ORDERS {
        // A key the file's own values contradict: the tables give one, the
        // records are encrypted under another.
        let contradicted = Nikon::encrypted(Some(IN_TABLE), true, MADE_UP);
        // An empty entry, no range, and no ShotInfo to hold the firmware's
        // version: nothing gives a key.
        let mut no_key = Nikon::encrypted(Some(NOT_IN_TABLE), false, MADE_UP);
        no_key.records.retain(|(tag, _)| *tag != SHOT_INFO);
        for (makernote, what) in [(contradicted, "contradicted"), (no_key, "no key")] {
            let bytes = nikon_file(order, &makernote);
            let file = CameraFile::from_bytes(&bytes).unwrap();
            for (tag, _) in &makernote.records {
                let err = deciphered(&file, *tag).unwrap_err();
                assert_eq!(
                    err.kind(),
                    ErrorKind::Unsupported,
                    "{order:?} {what} {tag:#06X}: {err}"
                );
            }
        }
    }
}

#[test]
fn the_firmware_version_alone_gives_a_nikon_files_key() {
    // An empty entry and no range: ShotInfo's firmware, `1.01`, against
    // Software's `Ver.1.01` gives the key.
    for order in ORDERS {
        let makernote = Nikon::encrypted(Some(NOT_IN_TABLE), false, MADE_UP);
        let bytes = nikon_file(order, &makernote);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        for (tag, plain, _) in nikon_plain() {
            let value = deciphered(&file, tag).unwrap();
            assert_eq!(value, Some(Value::Undefined(plain)), "{order:?} {tag:#06X}");
        }
    }
}

#[test]
fn a_firmware_version_of_five_characters_gives_the_key() {
    // A Z 9 at firmware 5.30 writes Software `Ver.05.30`, and ShotInfo
    // holds `05.30` from byte 4 to byte 8. An empty entry and no range:
    // that text alone gives the key.
    for order in ORDERS {
        let mut shot: Vec<u8> = (0..64_u32).map(|v| (v * 7 % 256) as u8).collect();
        shot[..9].copy_from_slice(b"080505.30");
        let mut encrypted = shot.clone();
        nikon_apply(MADE_UP, &mut encrypted, 4);
        let makernote = Nikon {
            serial_number: Some(NOT_IN_TABLE),
            range: false,
            records: vec![(SHOT_INFO, encrypted)],
        };
        let block = makernote.block(order);
        let mut builder = TiffBuilder::new(order);
        let (ifd0, exif) = (builder.ifd(), builder.ifd());
        builder
            .ascii(ifd0, MAKE, "NIKON CORPORATION")
            .ascii(ifd0, SOFTWARE, "Ver.05.30");
        builder.exif(ifd0, exif);
        let blob = builder.blob(&block);
        builder.undefined_blob(exif, MAKER_NOTE, blob);
        let bytes = builder.build().bytes;
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let value = deciphered(&file, SHOT_INFO).unwrap();
        assert_eq!(value, Some(Value::Undefined(shot)), "{order:?}");
    }
}

#[test]
fn a_nikon_record_at_a_plain_or_unknown_version() {
    for order in ORDERS {
        let makernote = Nikon {
            serial_number: Some(IN_TABLE),
            range: true,
            records: vec![
                // Plain versions, and a record with no version: none.
                (LENS_DATA, b"0101 plain".to_vec()),
                (SHOT_INFO, b"0103 plain".to_vec()),
                (0x0099, b"0204 no record".to_vec()),
                (COLOR_BALANCE, b"\0\0\0\0 blank".to_vec()),
            ],
        };
        let bytes = nikon_file(order, &makernote);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        for tag in [LENS_DATA, SHOT_INFO, 0x0099, COLOR_BALANCE] {
            assert_eq!(
                deciphered(&file, tag).unwrap(),
                None,
                "{order:?} {tag:#06X}"
            );
        }
        // Versions whose encryption is not known: unsupported.
        let makernote = Nikon {
            serial_number: Some(IN_TABLE),
            range: true,
            records: vec![
                (COLOR_BALANCE, b"0602 not measured".to_vec()),
                (LENS_DATA, b"0300 not measured".to_vec()),
            ],
        };
        let bytes = nikon_file(order, &makernote);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        for tag in [COLOR_BALANCE, LENS_DATA] {
            let err = deciphered(&file, tag).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::Unsupported, "{order:?} {tag:#06X}");
        }
    }
}

#[test]
fn color_balance_is_given_decrypted_from_its_measured_start() {
    // ColorBalance laid out as the NEF notes give the measured versions
    // decrypted (section 4). At 0803, encrypted from byte 4: the head of
    // nine 32-bit numbers at bytes 4 to 39, then 0x000C's red and blue
    // levels in 1/2048 steps in the first of the pairs from byte 40. At
    // 0601, encrypted from byte 284: the levels in 0x000C's 1/256 steps,
    // big-endian at bytes 290 and 292. The levels here are made up.
    let mut z = b"0803".to_vec();
    for number in [0_u32, 7, 40, 60, 63, 73, 93, 121, 122] {
        z.extend_from_slice(&number.to_le_bytes());
    }
    z.extend_from_slice(&4332_u16.to_le_bytes());
    z.extend_from_slice(&2808_u16.to_le_bytes());
    z.resize(166, 0);
    let mut coolpix = b"0601".to_vec();
    coolpix.resize(608, 0);
    coolpix[290..292].copy_from_slice(&1083_u16.to_be_bytes());
    coolpix[292..294].copy_from_slice(&702_u16.to_be_bytes());
    for (plain, from) in [(z, 4), (coolpix, 284)] {
        let mut lens = nikon_plain()[0].1.clone();
        nikon_apply(TABLE_KEY, &mut lens, 4);
        let mut color = plain.clone();
        nikon_apply(TABLE_KEY, &mut color, from);
        for order in ORDERS {
            let makernote = Nikon {
                serial_number: Some(IN_TABLE),
                range: true,
                records: vec![(LENS_DATA, lens.clone()), (COLOR_BALANCE, color.clone())],
            };
            let bytes = nikon_file(order, &makernote);
            let file = CameraFile::from_bytes(&bytes).unwrap();
            assert_eq!(
                deciphered(&file, COLOR_BALANCE).unwrap(),
                Some(Value::Undefined(plain.clone())),
                "{order:?} from byte {from}"
            );
        }
    }
}

#[test]
fn a_nikon_jpegs_record_is_given_decrypted() {
    for order in ORDERS {
        let block = Nikon::encrypted(Some(NOT_IN_TABLE), true, MADE_UP).block(order);
        let jpeg = nikon_jpeg(
            order,
            (640, 480),
            false,
            &[],
            |_, _, _| {},
            &block,
            block.len(),
        );
        let file = CameraFile::from_bytes(&jpeg.built.bytes).unwrap();
        for (tag, plain, _) in nikon_plain() {
            let value = deciphered(&file, tag).unwrap();
            assert_eq!(value, Some(Value::Undefined(plain)), "{order:?} {tag:#06X}");
        }
    }
}

#[test]
fn a_deciphered_record_keeps_to_the_cap_on_one_value() {
    for order in ORDERS {
        let makernote = Nikon::encrypted(Some(IN_TABLE), true, TABLE_KEY);
        let bytes = nikon_file(order, &makernote);
        let limits = Limits::default().with_max_value_bytes(100);
        let file = Options::new()
            .with_limits(limits)
            .from_bytes(&bytes)
            .unwrap();
        // ColorBalance, 600 bytes, is over the cap; LensData is not.
        let err = deciphered(&file, COLOR_BALANCE).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{order:?}");
        assert!(deciphered(&file, LENS_DATA).unwrap().is_some(), "{order:?}");
    }
}
