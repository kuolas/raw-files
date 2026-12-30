// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};

use super::*;
use crate::testing::{all_makes, format_notes, fraction, z_lens};

/// The hash of `value`, by std's default hasher.
fn hash_of(value: &impl Hash) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// An F-mount identifier, as the notes on lens names give my own
/// AF-S NIKKOR 50mm f/1.4G.
const F_MOUNT: LensIdentifier =
    LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]);

#[test]
fn lenses_that_differ_in_one_value_are_unequal_and_hash_apart() {
    let lenses = [
        z_lens(),
        z_lens().with_recorded_make("x"),
        z_lens().with_recorded_model("x"),
        z_lens().with_serial_number("x"),
        z_lens().with_min_focal_length(fraction(1, 1)),
        z_lens().with_max_focal_length(fraction(1, 1)),
        z_lens().with_f_number_at_min_focal_length(fraction(1, 1)),
        z_lens().with_f_number_at_max_focal_length(fraction(1, 1)),
        z_lens().with_firmware(FirmwareVersion { major: 2, minor: 0 }),
        z_lens().with_identifier(F_MOUNT),
    ];
    for (i, a) in lenses.iter().enumerate() {
        for (j, b) in lenses.iter().enumerate() {
            assert_eq!(a == b, i == j, "{i} {j}");
            assert_eq!(hash_of(a) == hash_of(b), i == j, "the hash, {i} {j}");
        }
    }
    // A file's lens is not one built without its identifier.
    assert_ne!(Lens::default().with_identifier(F_MOUNT), Lens::default());
}

#[test]
fn each_kind_of_identifier_reads_back_as_set() {
    let identifiers = [
        F_MOUNT,
        LensIdentifier::NikonZ(0xE002),
        LensIdentifier::SonyE(32824),
        LensIdentifier::SonyA(61213),
        LensIdentifier::CanonEf(61182),
        LensIdentifier::CanonRf(303),
        // Stored as given, though no file gives them.
        LensIdentifier::NikonF([0; 8]),
        LensIdentifier::NikonZ(0),
        LensIdentifier::SonyE(0),
        LensIdentifier::SonyA(65535),
    ];
    for identifier in identifiers {
        let lens = Lens::default().with_identifier(identifier);
        assert_eq!(lens.identifier(), Some(identifier));
    }
    // One number is another identifier in each variant that holds it.
    assert_ne!(LensIdentifier::NikonZ(1), LensIdentifier::SonyE(1));
    assert_ne!(LensIdentifier::SonyE(1), LensIdentifier::SonyA(1));
    assert_ne!(LensIdentifier::CanonEf(1), LensIdentifier::CanonRf(1));
}

#[test]
fn identifiers_order_by_variant_then_by_value() {
    let ordered = [
        LensIdentifier::NikonF([0, 0, 0, 0, 0, 0, 0, 1]),
        LensIdentifier::NikonF([0, 1, 0, 0, 0, 0, 0, 0]),
        LensIdentifier::NikonF([0xFF; 8]),
        LensIdentifier::NikonZ(1),
        LensIdentifier::NikonZ(0xE002),
        LensIdentifier::SonyE(1),
        LensIdentifier::SonyE(50503),
        LensIdentifier::SonyA(0),
        LensIdentifier::SonyA(61213),
        LensIdentifier::CanonEf(1),
        LensIdentifier::CanonEf(61182),
        LensIdentifier::CanonRf(0),
    ];
    for pair in ordered.windows(2) {
        assert!(pair[0] < pair[1], "{pair:?}");
    }
}

#[test]
fn default_lens_is_empty() {
    let lens = Lens::default();
    assert_eq!(lens.recorded_make(), None);
    assert_eq!(lens.recorded_model(), None);
    assert_eq!(lens.serial_number(), None);
    assert_eq!(lens.min_focal_length(), None);
    assert_eq!(lens.max_focal_length(), None);
    assert_eq!(lens.f_number_at_min_focal_length(), None);
    assert_eq!(lens.f_number_at_max_focal_length(), None);
    assert_eq!(lens.firmware(), None);
    assert_eq!(lens.identifier(), None);
    assert!(!lens.has_range());
}

#[test]
fn a_z_lens_reads_back_exactly() {
    let lens = z_lens();
    assert_eq!(lens.recorded_make(), Some("Nikon"));
    assert_eq!(lens.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
    assert_eq!(lens.serial_number(), Some("20012345"));
    assert_eq!(lens.min_focal_length(), Some(fraction(140, 10)));
    assert_eq!(lens.max_focal_length(), Some(fraction(300, 10)));
    assert_eq!(
        lens.f_number_at_min_focal_length(),
        Some(fraction(400, 100))
    );
    assert_eq!(
        lens.f_number_at_max_focal_length(),
        Some(fraction(400, 100))
    );
    assert_eq!(
        lens.firmware(),
        Some(FirmwareVersion { major: 1, minor: 1 })
    );
    assert_eq!(lens.identifier(), Some(LensIdentifier::NikonZ(2)));
    // As stored, not reduced: 140/10 is not 14/1.
    assert_ne!(lens.min_focal_length(), Some(fraction(14, 1)));
}

#[test]
fn firmware_versions_order_by_major_then_minor() {
    let version = |major, minor| FirmwareVersion { major, minor };
    let ordered = [
        version(0, 255),
        version(1, 0),
        version(1, 1),
        version(1, 10),
        version(2, 0),
    ];
    for pair in ordered.windows(2) {
        assert!(pair[0] < pair[1], "{pair:?}");
    }
}

#[test]
fn a_fixed_lens_described_by_its_ranges_alone() {
    let lens = Lens::default()
        .with_min_focal_length(fraction(90, 10))
        .with_max_focal_length(fraction(720, 10))
        .with_f_number_at_min_focal_length(fraction(28, 10))
        .with_f_number_at_max_focal_length(fraction(45, 10));
    assert_eq!(lens.recorded_model(), None);
    assert_eq!(lens.min_focal_length(), Some(fraction(90, 10)));
    assert_eq!(lens.max_focal_length(), Some(fraction(720, 10)));
    assert_eq!(lens.f_number_at_min_focal_length(), Some(fraction(28, 10)));
    assert_eq!(lens.f_number_at_max_focal_length(), Some(fraction(45, 10)));
}

#[test]
fn a_lens_has_a_range_when_any_of_its_four_fractions_is_known() {
    let value = fraction(1, 1);
    // A lens named but with no range, as the Nikon 1 J1's Exif tags
    // describe it (public sample 2956).
    assert!(!Lens::default().with_recorded_model("x").has_range());
    let ranges = [
        Lens::default().with_min_focal_length(value),
        Lens::default().with_max_focal_length(value),
        Lens::default().with_f_number_at_min_focal_length(value),
        Lens::default().with_f_number_at_max_focal_length(value),
    ];
    for (place, lens) in ranges.into_iter().enumerate() {
        assert!(lens.has_range(), "value {place}");
    }
}

#[test]
fn setting_a_range_replaces_the_four_values_in_order_and_keeps_the_texts() {
    // Four values that differ from each other, so that any two swapped
    // are caught, and from the Z lens's, so that one left unset is.
    let range = [
        Some(fraction(240, 10)),
        Some(fraction(700, 10)),
        Some(fraction(28, 10)),
        Some(fraction(40, 10)),
    ];
    let mut lens = z_lens();
    lens.set_range(range);
    assert_eq!(
        lens,
        Lens {
            min_focal_length: range[0],
            max_focal_length: range[1],
            f_number_at_min_focal_length: range[2],
            f_number_at_max_focal_length: range[3],
            ..z_lens()
        }
    );
    // A range of nothing leaves the texts alone.
    lens.set_range([None; 4]);
    assert!(!lens.has_range());
    assert_eq!(lens.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
}

#[test]
fn each_lens_builder_sets_its_own_value_and_no_other() {
    let one = fraction(1, 1);
    // From the empty lens, and from a full one whose every value
    // differs from the one set, so that a builder writing another
    // value, or clearing one, is caught. The expected value is built
    // field by field, not through the builders.
    for start in [Lens::default(), z_lens()] {
        let cases = [
            (
                start.clone().with_recorded_make("x"),
                Lens {
                    recorded_make: Some("x".to_owned()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_recorded_model("x"),
                Lens {
                    recorded_model: Some("x".to_owned()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_serial_number("x"),
                Lens {
                    serial_number: Some("x".to_owned()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_min_focal_length(one),
                Lens {
                    min_focal_length: Some(one),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_max_focal_length(one),
                Lens {
                    max_focal_length: Some(one),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_f_number_at_min_focal_length(one),
                Lens {
                    f_number_at_min_focal_length: Some(one),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_f_number_at_max_focal_length(one),
                Lens {
                    f_number_at_max_focal_length: Some(one),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_firmware(FirmwareVersion { major: 2, minor: 0 }),
                Lens {
                    firmware: Some(FirmwareVersion { major: 2, minor: 0 }),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_identifier(F_MOUNT),
                Lens {
                    identifier: Some(F_MOUNT),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
}

#[test]
fn a_lens_keeps_its_texts_as_given() {
    // Neither trimmed nor left out, as the readers would a file's.
    let lens = Lens::default()
        .with_recorded_make("  padded  ")
        .with_recorded_model("----")
        .with_serial_number("");
    assert_eq!(lens.recorded_make(), Some("  padded  "));
    assert_eq!(lens.recorded_model(), Some("----"));
    assert_eq!(lens.serial_number(), Some(""));
}

#[test]
fn a_lens_moves_an_owned_text_rather_than_copy_it() {
    let make = String::from("Nikon");
    let model = String::from("NIKKOR Z 14-30mm f/4 S");
    let serial_number = String::from("20012345");
    let addresses = [make.as_ptr(), model.as_ptr(), serial_number.as_ptr()];
    let lens = Lens::default()
        .with_recorded_make(make)
        .with_recorded_model(model)
        .with_serial_number(serial_number);
    let texts = [
        lens.recorded_make(),
        lens.recorded_model(),
        lens.serial_number(),
    ];
    assert_eq!(
        texts,
        [
            Some("Nikon"),
            Some("NIKKOR Z 14-30mm f/4 S"),
            Some("20012345")
        ]
    );
    // The very texts given, not copies of them.
    assert_eq!(texts.map(|text| text.map(str::as_ptr)), addresses.map(Some));
}

#[test]
fn a_later_lens_value_replaces_an_earlier_one() {
    let one = fraction(1, 1);
    let lens = Lens::default()
        .with_recorded_make("A")
        .with_recorded_model("A")
        .with_serial_number("A")
        .with_min_focal_length(one)
        .with_max_focal_length(one)
        .with_f_number_at_min_focal_length(one)
        .with_f_number_at_max_focal_length(one)
        .with_firmware(FirmwareVersion { major: 9, minor: 9 })
        .with_identifier(F_MOUNT);
    // The Z lens's values, each set after an earlier one.
    let lens = lens
        .with_recorded_make("Nikon")
        .with_recorded_model("NIKKOR Z 14-30mm f/4 S")
        .with_serial_number("20012345")
        .with_min_focal_length(fraction(140, 10))
        .with_max_focal_length(fraction(300, 10))
        .with_f_number_at_min_focal_length(fraction(400, 100))
        .with_f_number_at_max_focal_length(fraction(400, 100))
        .with_firmware(FirmwareVersion { major: 1, minor: 1 })
        .with_identifier(LensIdentifier::NikonZ(2));
    assert_eq!(lens, z_lens());
}

/// The lens of `identifier`, every other value unset.
fn lens_of(identifier: LensIdentifier) -> Lens {
    Lens::default().with_identifier(identifier)
}

/// Every identifier one step from `identifier` in one of its values:
/// each byte of an F-mount identifier one higher and one lower, and a
/// number one higher and one lower, each wrapping.
fn neighbors(identifier: LensIdentifier) -> Vec<LensIdentifier> {
    match identifier {
        LensIdentifier::NikonF(bytes) => (0..bytes.len())
            .flat_map(|place| {
                [1, u8::MAX].map(|step| {
                    let mut other = bytes;
                    other[place] = other[place].wrapping_add(step);
                    LensIdentifier::NikonF(other)
                })
            })
            .collect(),
        LensIdentifier::NikonZ(number) => vec![
            LensIdentifier::NikonZ(number.wrapping_add(1)),
            LensIdentifier::NikonZ(number.wrapping_sub(1)),
        ],
        LensIdentifier::SonyE(number) => vec![
            LensIdentifier::SonyE(number.wrapping_add(1)),
            LensIdentifier::SonyE(number.wrapping_sub(1)),
        ],
        LensIdentifier::SonyA(number) => vec![
            LensIdentifier::SonyA(number.wrapping_add(1)),
            LensIdentifier::SonyA(number.wrapping_sub(1)),
        ],
        LensIdentifier::CanonEf(number) => vec![
            LensIdentifier::CanonEf(number.wrapping_add(1)),
            LensIdentifier::CanonEf(number.wrapping_sub(1)),
        ],
        LensIdentifier::CanonRf(number) => vec![
            LensIdentifier::CanonRf(number.wrapping_add(1)),
            LensIdentifier::CanonRf(number.wrapping_sub(1)),
        ],
    }
}

#[test]
fn every_row_gives_its_maker_and_its_name_by_its_identifier() {
    for row in NAMES {
        let lens = lens_of(row.identifier);
        assert_eq!(lens.make(), Some(row.make), "{:?}", row.identifier);
        assert_eq!(lens.model(), Some(row.name), "{:?}", row.identifier);
    }
    // Two rows, set by hand, so that a table and a lookup that agree
    // with each other but not with the notes are caught.
    assert_eq!(lens_of(F_MOUNT).make(), Some(Make::Nikon));
    assert_eq!(lens_of(F_MOUNT).model(), Some("AF-S NIKKOR 50mm f/1.4G"));
    let fe_50 = lens_of(LensIdentifier::SonyE(32824));
    assert_eq!(fe_50.make(), Some(Make::Sony));
    assert_eq!(fe_50.model(), Some("FE 50mm F1.8"));
}

#[test]
fn an_identifier_one_step_off_a_rows_gives_neither() {
    // No byte is left out of the key: a lens whose identifier differs
    // from a row's in one value alone, as a second production run's
    // MCU version may, is another lens until a file shows it.
    for row in NAMES {
        for other in neighbors(row.identifier) {
            if NAMES.iter().any(|row| row.identifier == other) {
                continue;
            }
            let lens = lens_of(other);
            assert_eq!(lens.make(), None, "{other:?}");
            assert_eq!(lens.model(), None, "{other:?}");
        }
    }
}

#[test]
fn a_sony_a_mount_number_gives_neither() {
    // The numbers of the E-mount rows, the three that newer bodies pair
    // with a text, and an adapter's: each names no lens.
    assert!(
        !NAMES
            .iter()
            .any(|row| matches!(row.identifier, LensIdentifier::SonyA(_))),
        "a row is keyed by an A-mount number"
    );
    for number in [32813, 32824, 24, 55, 128, 61213] {
        let lens = lens_of(LensIdentifier::SonyA(number));
        assert_eq!(lens.make(), None, "{number}");
        assert_eq!(lens.model(), None, "{number}");
    }
}

#[test]
fn the_maker_and_the_name_are_some_together() {
    // A promise of the docs, kept today because both read one row: it
    // fails if the two lookups are ever split and disagree.
    let mut lenses = vec![
        Lens::default(),
        z_lens(),
        Lens::default().with_recorded_make("NIKON"),
        Lens::default().with_recorded_model("AF-S NIKKOR 50mm f/1.4G"),
    ];
    for row in NAMES {
        lenses.push(lens_of(row.identifier));
        lenses.extend(neighbors(row.identifier).into_iter().map(lens_of));
    }
    for lens in lenses {
        assert_eq!(lens.make().is_some(), lens.model().is_some(), "{lens:?}");
    }
}

#[test]
fn the_maker_and_the_name_are_read_from_the_identifier_each_time() {
    // A lens with no identifier has neither, whatever texts it records.
    let recorded = Lens::default()
        .with_recorded_make("NIKON")
        .with_recorded_model("AF-S NIKKOR 50mm f/1.4G");
    assert_eq!(recorded.make(), None);
    assert_eq!(recorded.model(), None);
    // The identifier names the lens, and the texts change nothing.
    let named = recorded.with_identifier(F_MOUNT);
    assert_eq!(named.model(), Some("AF-S NIKKOR 50mm f/1.4G"));
    // No name is kept beside the identifier: a new one gives its own,
    // and one the table does not hold gives none.
    let sigma = named.with_identifier(LensIdentifier::NikonF([
        0x9E, 0x38, 0x11, 0x29, 0x34, 0x3C, 0x4B, 0x06,
    ]));
    assert_eq!(sigma.make(), Some(Make::Sigma));
    assert_eq!(sigma.model(), Some("8-16mm F4.5-5.6 DC HSM"));
    let unnamed = sigma.with_identifier(LensIdentifier::NikonZ(2));
    assert_eq!(unnamed.make(), None);
    assert_eq!(unnamed.model(), None);
}

#[test]
fn every_identifier_is_in_the_table_once() {
    // An identifier listed twice would give the first row's name and
    // hide the second's: one name per identifier.
    let mut seen = BTreeSet::new();
    for row in NAMES {
        assert!(
            seen.insert(row.identifier),
            "{:?} is listed twice",
            row.identifier
        );
    }
}

#[test]
fn every_name_is_written_as_a_name_without_its_company() {
    // Not empty, with no space at either end and no two together, each
    // space a plain one, and holding no maker's name in any case: the
    // company is `make()`'s. A brand such as NIKKOR stays.
    for row in NAMES {
        let name = row.name;
        assert!(!name.is_empty(), "{:?}: an empty name", row.identifier);
        assert_eq!(name, name.trim(), "{name:?}: spaces at an end");
        assert!(!name.contains("  "), "{name:?}: two spaces together");
        assert!(
            name.chars().filter(|c| c.is_whitespace()).all(|c| c == ' '),
            "{name:?}: a space other than U+0020"
        );
        for make in all_makes() {
            assert!(
                !name.to_lowercase().contains(&make.name().to_lowercase()),
                "{name:?} holds the company {make}"
            );
        }
    }
}

/// The rows of the tables under the heading `## {heading}` of the notes
/// on lens names whose first cell is a key, in their order: the key, as
/// `key` reads it, and the row's sixth and seventh cells, the maker and
/// the name. Each table of lenses has these two at the same places. A
/// row whose first cell `is_key` says is no key, such as the header or
/// a row of the table of documents, is skipped; one it says is a key
/// that `key` cannot read fails, so that a mistyped row is not skipped.
/// No cell before the name holds a `|`.
fn rows_under(
    notes: &str,
    heading: &str,
    is_key: fn(&str) -> bool,
    key: fn(&str) -> Option<LensIdentifier>,
) -> Vec<(LensIdentifier, String, String)> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in notes.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title == heading;
            continue;
        }
        if !inside || !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let Some(&first) = cells.get(1).filter(|&&cell| is_key(cell)) else {
            continue;
        };
        let Some(identifier) = key(first) else {
            panic!("a row whose key does not read: {line}");
        };
        let (Some(make), Some(name)) = (cells.get(6), cells.get(7)) else {
            panic!("a row with fewer than seven cells: {line}");
        };
        rows.push((identifier, (*make).to_owned(), (*name).to_owned()));
    }
    assert!(!rows.is_empty(), "no rows under \"## {heading}\"");
    rows
}

/// Whether a first cell of section 3 is a key: a text in backticks.
fn is_f_mount(cell: &str) -> bool {
    cell.starts_with('`')
}

/// An F-mount identifier as the notes write it: eight bytes, each two
/// hexadecimal digits, separated by single spaces, in backticks.
fn f_mount(cell: &str) -> Option<LensIdentifier> {
    let text = cell.strip_prefix('`')?.strip_suffix('`')?;
    let bytes: Vec<u8> = text
        .split(' ')
        .map(|byte| {
            let digits = byte.len() == 2 && byte.bytes().all(|b| b.is_ascii_hexdigit());
            digits.then(|| u8::from_str_radix(byte, 16).ok()).flatten()
        })
        .collect::<Option<_>>()?;
    Some(LensIdentifier::NikonF(bytes.try_into().ok()?))
}

/// Whether a first cell of section 4 is a key: it starts with a digit.
fn is_e_mount(cell: &str) -> bool {
    cell.starts_with(|c: char| c.is_ascii_digit())
}

/// An E-mount lens's number as the notes write it: decimal digits
/// alone.
fn e_mount(cell: &str) -> Option<LensIdentifier> {
    if !cell.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    cell.parse().ok().map(LensIdentifier::SonyE)
}

#[test]
fn the_table_holds_the_lenses_the_notes_list_in_their_order() {
    let Some(notes) = format_notes("lens-names.md") else {
        return;
    };
    let mut listed = rows_under(
        &notes,
        "3. F-mount lenses on Nikon bodies",
        is_f_mount,
        f_mount,
    );
    listed.extend(rows_under(
        &notes,
        "4. E-mount lenses on Sony bodies",
        is_e_mount,
        e_mount,
    ));
    let table: Vec<(LensIdentifier, String, String)> = NAMES
        .iter()
        .map(|row| {
            (
                row.identifier,
                row.make.name().to_owned(),
                row.name.to_owned(),
            )
        })
        .collect();
    // Both ways, and in order: every row of the notes is a row of the
    // table with its maker and its name, and every row of the table a
    // row of the notes.
    assert_eq!(table, listed);
}

/// A lens with the range `[shortest, longest, f-number at the
/// shortest, f-number at the longest]`, each a fraction as
/// `(numerator, denominator)`, every other value unset.
fn ranged(range: [(u32, u32); 4]) -> Lens {
    let [min, max, at_min, at_max] = range.map(|(n, d)| Rational {
        numerator: n,
        denominator: d,
    });
    Lens::default()
        .with_min_focal_length(min)
        .with_max_focal_length(max)
        .with_f_number_at_min_focal_length(at_min)
        .with_f_number_at_max_focal_length(at_max)
}

/// A 70-300 mm f/4.5-5.6 lens, as Nikon's Lens tag stores the range.
const ZOOM: [(u32, u32); 4] = [(700, 10), (3000, 10), (45, 10), (56, 10)];

/// The text built for the 70-300 mm zoom with an F-mount identifier no
/// row holds, whose lens type is `lens_type`.
fn built_with_lens_type(lens_type: u8) -> Option<String> {
    ranged(ZOOM)
        .with_identifier(LensIdentifier::NikonF([0, 0, 0, 0, 0, 0, 0, lens_type]))
        .display_name()
}

#[test]
fn a_lens_of_the_table_shows_its_maker_and_its_name_first() {
    // Before a recorded model and a range, which a Z 9 records for the
    // lens as `50mm f/1.4G`.
    let lens = ranged([(500, 10), (500, 10), (14, 10), (14, 10)])
        .with_recorded_model("50mm f/1.4G")
        .with_identifier(F_MOUNT);
    assert_eq!(
        lens.display_name().as_deref(),
        Some("Nikon AF-S NIKKOR 50mm f/1.4G")
    );
    // Every row, by its maker's name and its own, with no range at all.
    for row in NAMES {
        assert_eq!(
            lens_of(row.identifier).display_name(),
            Some(format!("{} {}", row.make.name(), row.name)),
            "{:?}",
            row.identifier
        );
    }
    let sigma = lens_of(LensIdentifier::NikonF([
        0x9E, 0x38, 0x11, 0x29, 0x34, 0x3C, 0x4B, 0x06,
    ]));
    assert_eq!(
        sigma.display_name().as_deref(),
        Some("Sigma 8-16mm F4.5-5.6 DC HSM")
    );
}

#[test]
fn a_recorded_model_comes_before_the_built_text() {
    let lens = ranged(ZOOM)
        .with_identifier(LensIdentifier::NikonF([0, 0, 0, 0, 0, 0, 0, 0xCE]))
        .with_recorded_model("x");
    assert_eq!(lens.display_name().as_deref(), Some("x"));
    // A model with no range, as a Nikon 1 J1's Exif records it.
    let alone = Lens::default().with_recorded_model("1 NIKKOR 10mm f/2.8");
    assert_eq!(alone.display_name().as_deref(), Some("1 NIKKOR 10mm f/2.8"));
    // A Sony A-mount number, which names no lens, and a model.
    let a_mount = ranged(ZOOM)
        .with_identifier(LensIdentifier::SonyA(24))
        .with_recorded_model("x");
    assert_eq!(a_mount.display_name().as_deref(), Some("x"));
}

#[test]
fn each_bit_of_the_lens_type_adds_its_mark() {
    // VR alone, in front.
    assert_eq!(
        built_with_lens_type(1 << 3).as_deref(),
        Some("VR 70-300mm f/4.5-5.6")
    );
    // E before G and D.
    assert_eq!(
        built_with_lens_type(1 << 6 | 1 << 2 | 1 << 1).as_deref(),
        Some("70-300mm f/4.5-5.6E")
    );
    assert_eq!(
        built_with_lens_type(1 << 6).as_deref(),
        Some("70-300mm f/4.5-5.6E")
    );
    // G before D.
    assert_eq!(
        built_with_lens_type(1 << 2 | 1 << 1).as_deref(),
        Some("70-300mm f/4.5-5.6G")
    );
    // D alone.
    assert_eq!(
        built_with_lens_type(1 << 1).as_deref(),
        Some("70-300mm f/4.5-5.6D")
    );
    // None of the four, and the bits raw-files describes no meaning
    // for: nothing.
    for lens_type in [0, 1 << 0, 1 << 4, 1 << 5, 1 << 7, 0b1011_0001] {
        assert_eq!(
            built_with_lens_type(lens_type).as_deref(),
            Some("70-300mm f/4.5-5.6"),
            "{lens_type:#04x}"
        );
    }
}

#[test]
fn each_lens_type_the_files_hold_builds_its_text() {
    let expected = [
        (2, "70-300mm f/4.5-5.6D"),
        (6, "70-300mm f/4.5-5.6G"),
        (14, "VR 70-300mm f/4.5-5.6G"),
        (70, "70-300mm f/4.5-5.6E"),
        (78, "VR 70-300mm f/4.5-5.6E"),
        (134, "70-300mm f/4.5-5.6G"),
        (142, "VR 70-300mm f/4.5-5.6G"),
        (206, "VR 70-300mm f/4.5-5.6E"),
    ];
    for (lens_type, text) in expected {
        assert_eq!(
            built_with_lens_type(lens_type).as_deref(),
            Some(text),
            "{lens_type}"
        );
    }
}

#[test]
fn only_an_f_mount_identifier_adds_marks() {
    // Each other kind, with numbers whose low byte would read as VR
    // and E were it read as a lens type, and no identifier at all.
    let others = [
        Some(LensIdentifier::NikonZ(0x00CE)),
        Some(LensIdentifier::SonyE(0x00CE)),
        Some(LensIdentifier::SonyA(0x00CE)),
        None,
    ];
    for identifier in others {
        let mut lens = ranged(ZOOM);
        lens.identifier = identifier;
        assert_eq!(
            lens.display_name().as_deref(),
            Some("70-300mm f/4.5-5.6"),
            "{identifier:?}"
        );
    }
}

#[test]
fn a_prime_and_a_zoom_of_one_aperture_write_an_end_once() {
    let prime = ranged([(350, 10), (350, 10), (18, 10), (18, 10)]);
    assert_eq!(prime.display_name().as_deref(), Some("35mm f/1.8"));
    let constant = ranged([(240, 10), (700, 10), (28, 10), (28, 10)]);
    assert_eq!(constant.display_name().as_deref(), Some("24-70mm f/2.8"));
    // Equal by value, stored apart.
    let stored_apart = ranged([(50, 1), (500, 10), (18, 10), (180, 100)]);
    assert_eq!(stored_apart.display_name().as_deref(), Some("50mm f/1.8"));
    // Apart by value, written alike: one end.
    let written_alike = ranged([(50, 1), (50001, 1000), (4501, 1000), (4499, 1000)]);
    assert_eq!(written_alike.display_name().as_deref(), Some("50mm f/4.5"));
    // A range stored longest first is written as stored.
    let reversed = ranged([(700, 10), (240, 10), (40, 10), (28, 10)]);
    assert_eq!(reversed.display_name().as_deref(), Some("70-24mm f/4-2.8"));
}

#[test]
fn a_number_is_written_by_value_to_two_decimals() {
    let f_number = |n, d| ranged([(50, 1), (50, 1), (n, d), (n, d)]).display_name();
    // One value, stored three ways.
    for (n, d) in [(450, 100), (45, 10), (9, 2)] {
        assert_eq!(f_number(n, d).as_deref(), Some("50mm f/4.5"), "{n}/{d}");
    }
    assert_eq!(f_number(425, 100).as_deref(), Some("50mm f/4.25"));
    assert_eq!(f_number(4, 1).as_deref(), Some("50mm f/4"));
    assert_eq!(f_number(105, 100).as_deref(), Some("50mm f/1.05"));
    // Rounded to the nearest hundredth, a half up.
    assert_eq!(f_number(5596, 1000).as_deref(), Some("50mm f/5.6"));
    assert_eq!(f_number(55959, 10000).as_deref(), Some("50mm f/5.6"));
    assert_eq!(f_number(4254, 1000).as_deref(), Some("50mm f/4.25"));
    assert_eq!(f_number(4255, 1000).as_deref(), Some("50mm f/4.26"));
    assert_eq!(f_number(995, 1000).as_deref(), Some("50mm f/1"));
    assert_eq!(f_number(1, 3).as_deref(), Some("50mm f/0.33"));
    assert_eq!(f_number(2, 3).as_deref(), Some("50mm f/0.67"));
    // The largest value a fraction holds, without overflow.
    assert_eq!(f_number(u32::MAX, 1).as_deref(), Some("50mm f/4294967295"));
    assert_eq!(f_number(u32::MAX, u32::MAX).as_deref(), Some("50mm f/1"));
}

#[test]
fn a_range_that_is_not_whole_or_holds_a_zero_builds_no_text() {
    let whole = [(240, 10), (700, 10), (28, 10), (40, 10)];
    assert_eq!(
        ranged(whole).display_name().as_deref(),
        Some("24-70mm f/2.8-4")
    );
    for place in 0..4 {
        // A value of 0, one with a denominator of 0, and one that
        // rounds to 0, each in one place.
        for bad in [(0, 10), (10, 0), (0, 0), (1, 1000), (4, 1000)] {
            let mut range = whole;
            range[place] = bad;
            assert_eq!(ranged(range).display_name(), None, "{bad:?} at {place}");
        }
        // Three values of four.
        let mut lens = ranged(whole);
        let mut values = [
            lens.min_focal_length,
            lens.max_focal_length,
            lens.f_number_at_min_focal_length,
            lens.f_number_at_max_focal_length,
        ];
        values[place] = None;
        lens.set_range(values);
        assert_eq!(lens.display_name(), None, "value {place} missing");
    }
    // A value that rounds up to a hundredth is one.
    let mut range = whole;
    range[2] = (5, 1000);
    assert_eq!(
        ranged(range).display_name().as_deref(),
        Some("24-70mm f/0.01-4")
    );
}

#[test]
fn an_empty_lens_and_a_bare_number_show_nothing() {
    assert_eq!(Lens::default().display_name(), None);
    // An identifier no row holds, with no model and no range.
    for identifier in [
        LensIdentifier::NikonF([0; 8]),
        LensIdentifier::NikonZ(2),
        LensIdentifier::SonyE(1),
        LensIdentifier::SonyA(24),
    ] {
        assert_eq!(lens_of(identifier).display_name(), None, "{identifier:?}");
    }
    // The other values name no lens either.
    let rest = Lens::default()
        .with_recorded_make("NIKON")
        .with_serial_number("20012345")
        .with_firmware(FirmwareVersion { major: 1, minor: 1 });
    assert_eq!(rest.display_name(), None);
}
