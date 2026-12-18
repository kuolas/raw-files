// SPDX-License-Identifier: GPL-3.0-or-later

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
    let fuzz_manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/Cargo.toml");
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
