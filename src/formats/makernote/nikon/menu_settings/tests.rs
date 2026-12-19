// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::RULE_FREE_ROWS;
use super::*;
use crate::metadata::menu_settings::ALL_ITEMS;
use crate::testing::format_notes;
use std::collections::BTreeMap;

/// Both byte orders: the record follows the MakerNote's.
const ORDERS: [ByteOrder; 2] = [ByteOrder::Little, ByteOrder::Big];

/// The bytes of `value` in `order`.
fn u16_in(order: ByteOrder, value: u16) -> [u8; 2] {
    match order {
        ByteOrder::Little => value.to_le_bytes(),
        ByteOrder::Big => value.to_be_bytes(),
    }
}

/// The bytes of `value` in `order`.
fn u32_in(order: ByteOrder, value: u32) -> [u8; 4] {
    match order {
        ByteOrder::Little => value.to_le_bytes(),
        ByteOrder::Big => value.to_be_bytes(),
    }
}

/// A record in `order` as a Z body writes it, whose head counts
/// `count` records, followed by `records`, each a tag, a type and a
/// value.
fn record_counting(order: ByteOrder, count: u32, records: &[(u16, u16, u32)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"0100");
    bytes.extend_from_slice(&u32_in(order, 2));
    bytes.extend_from_slice(b"0100");
    bytes.extend_from_slice(&u32_in(order, 1));
    bytes.extend_from_slice(b"0200");
    bytes.extend_from_slice(&u32_in(order, count));
    for &(tag, kind, value) in records {
        bytes.extend_from_slice(&u16_in(order, tag));
        bytes.extend_from_slice(&u16_in(order, kind));
        bytes.extend_from_slice(&u32_in(order, value));
    }
    bytes
}

/// A record in `order` holding `records`, each a tag and a value of
/// the type every file writes.
fn record(order: ByteOrder, records: &[(u16, u32)]) -> Vec<u8> {
    let typed: Vec<(u16, u16, u32)> = records
        .iter()
        .map(|&(tag, value)| (tag, RECORD_TYPE, value))
        .collect();
    record_counting(order, u32::try_from(typed.len()).unwrap(), &typed)
}

/// Each setting of `settings`: its item, its value and its value's
/// name.
fn listed(settings: &MenuSettings) -> Vec<(MenuItem, i64, Option<String>)> {
    settings
        .iter()
        .map(|setting| {
            let name = setting.value_name().map(str::to_owned);
            (setting.item(), setting.value(), name)
        })
        .collect()
}

/// `name` as a value's name, owned, as [`listed`] gives it.
fn named(name: &str) -> Option<String> {
    Some(name.to_owned())
}

#[test]
fn a_built_record_reads_back_setting_by_setting_in_the_items_order() {
    for order in ORDERS {
        // Out of the items' order, as 10 of the 12 bodies write it.
        let bytes = record(
            order,
            &[
                (0x00A0, 12),  // Fn1 button: Spot metering on the Z 7II
                (0x003F, 200), // Maximum shots per burst: a number
                (0x000B, 2),   // Photo flicker reduction: OFF
                (0x00D4, 1),   // Shooting menu bank: A
            ],
        );
        let settings = read(&bytes, order, Some("NIKON Z 7_2"));
        assert_eq!(
            listed(&settings),
            [
                (MenuItem::ShootingMenuBank, 1, named("A")),
                (MenuItem::PhotoFlickerReduction, 2, named("OFF")),
                (MenuItem::MaximumShotsPerBurst, 200, None),
                (MenuItem::Fn1Button, 12, named("Spot metering")),
            ],
            "{order:?}"
        );
        assert!(
            settings
                .iter()
                .all(|setting| setting.origin() == MenuSettingOrigin::SettingsRecord)
        );
        // Each name is the table's own text, not a copy.
        assert!(
            settings
                .iter()
                .all(|setting| setting.value_name().is_none() || setting.borrows_value_name())
        );
    }
}

#[test]
fn a_count_that_runs_past_the_record_gives_an_empty_list() {
    for order in ORDERS {
        let records = [(0x000B, RECORD_TYPE, 2), (0x00D4, RECORD_TYPE, 1)];
        assert_eq!(
            read(&record_counting(order, 2, &records), order, None).len(),
            2
        );
        for count in [3, 1_000, u32::MAX] {
            let bytes = record_counting(order, count, &records);
            assert!(read(&bytes, order, None).is_empty(), "{order:?}, {count}");
        }
    }
}

#[test]
fn a_record_cut_inside_its_head_or_a_record_gives_an_empty_list() {
    for order in ORDERS {
        let whole = record(order, &[(0x000B, 2), (0x00D4, 1)]);
        assert_eq!(read(&whole, order, None).len(), 2);
        for len in 0..whole.len() {
            let cut = &whole[..len];
            assert!(read(cut, order, None).is_empty(), "{order:?}, {len} bytes");
        }
    }
}

#[test]
fn a_head_of_another_version_gives_an_empty_list() {
    for order in ORDERS {
        let whole = record(order, &[(0x000B, 2)]);
        for at in [0, 8] {
            let mut other = whole.clone();
            other[at..at + 4].copy_from_slice(b"0101");
            assert!(read(&other, order, None).is_empty(), "{order:?}, {at}");
        }
        // The third group's digits are the firmware's, any of them.
        let mut firmware = whole.clone();
        firmware[16..20].copy_from_slice(b"0170");
        assert_eq!(read(&firmware, order, None).len(), 1, "{order:?}");
    }
}

#[test]
fn a_record_of_another_type_is_left_out() {
    for order in ORDERS {
        let records = [(0x000B, 0x0004, 2), (0x00D4, RECORD_TYPE, 1)];
        let settings = read(&record_counting(order, 2, &records), order, None);
        assert_eq!(
            listed(&settings),
            [(MenuItem::ShootingMenuBank, 1, named("A"))]
        );
    }
    // A little-endian record read as big-endian: every type reads
    // 0x0004, so nothing is read.
    let little = record(ByteOrder::Little, &[(0x000B, 2), (0x00D4, 1)]);
    assert!(read(&little, ByteOrder::Big, None).is_empty());
}

#[test]
fn a_setting_recorded_twice_is_given_once_where_its_values_agree_and_never_where_they_differ() {
    let order = ByteOrder::Little;
    let model = Some("NIKON D780");
    // The same value twice.
    let settings = read(&record(order, &[(0x000B, 2), (0x000B, 2)]), order, model);
    assert_eq!(
        listed(&settings),
        [(MenuItem::PhotoFlickerReduction, 2, named("OFF"))]
    );
    // As every D780 file records Output data depth: 5, then 1.
    let settings = read(
        &record(order, &[(0x0102, 5), (0x000B, 2), (0x0102, 1)]),
        order,
        model,
    );
    assert_eq!(
        listed(&settings),
        [(MenuItem::PhotoFlickerReduction, 2, named("OFF"))]
    );
    // A third value, equal to the first, does not bring it back.
    let settings = read(
        &record(order, &[(0x0102, 5), (0x0102, 1), (0x0102, 5)]),
        order,
        model,
    );
    assert!(settings.is_empty());
    // Two tags of one setting, as the D6's 0x0120 and the others'
    // 0x003E for Continuous low-speed: each body reads its own, so the
    // two codes, of two lists, are never compared.
    let both = record(order, &[(0x003E, 4), (0x0120, 6)]);
    let settings = read(&both, order, model);
    assert_eq!(listed(&settings), [(MenuItem::ContinuousLowSpeed, 4, None)]);
    let settings = read(&both, order, Some("NIKON D6"));
    assert_eq!(listed(&settings), [(MenuItem::ContinuousLowSpeed, 6, None)]);
    // A body the pages do not name reads neither.
    assert!(read(&both, order, None).is_empty());
}

#[test]
fn a_code_off_its_list_keeps_its_value_and_has_no_name() {
    let order = ByteOrder::Little;
    let settings = read(
        &record(order, &[(0x000B, 9), (0x0063, 4)]),
        order,
        Some("NIKON D6"),
    );
    assert_eq!(
        listed(&settings),
        [
            (MenuItem::PhotoFlickerReduction, 9, None),
            (MenuItem::Language, 4, None),
        ]
    );
}

#[test]
fn a_tag_the_pages_do_not_name_stays_out() {
    let order = ByteOrder::Little;
    // 0x00FE has no documented meaning; every D780 file holds it.
    let settings = read(
        &record(order, &[(0x00FE, 2), (0x00FE, 6)]),
        order,
        Some("NIKON D780"),
    );
    assert!(settings.is_empty());
}

#[test]
fn a_tag_holds_its_setting_and_a_code_its_name_by_the_body() {
    let order = ByteOrder::Little;
    let bytes = record(order, &[(0x00B1, 1), (0x001D, 2)]);
    let settings = |model| listed(&read(&bytes, order, model));
    // The D6's video Preview button, and its list's name for code 2.
    assert_eq!(
        settings(Some("NIKON D6")),
        [
            (MenuItem::AfCPrioritySelection, 2, named("Release + focus")),
            (
                MenuItem::VideoPreviewButton,
                1,
                named("Power aperture (open)")
            ),
        ]
    );
    // The Z bodies' video Fn1 button, and their list's name.
    assert_eq!(
        settings(Some("NIKON Z 6")),
        [
            (MenuItem::AfCPrioritySelection, 2, named("Focus")),
            (MenuItem::VideoFn1Button, 1, named("Power aperture (open)")),
        ]
    );
    // Neither list names the D850: no setting for 0x00B1, and code 2,
    // which the lists name otherwise, no name.
    let unnamed = [(MenuItem::AfCPrioritySelection, 2, None)];
    assert_eq!(settings(Some("NIKON D850")), unnamed);
    // Nor a body the pages do not name, or a file with no Model.
    assert_eq!(settings(Some("NIKON Z 9")), unnamed);
    assert_eq!(settings(None), unnamed);
}

#[test]
fn a_sensitivity_is_named_by_its_bodys_list_or_where_the_lists_agree_up_to_it() {
    let order = ByteOrder::Little;
    let one = |tag, code, model| listed(&read(&record(order, &[(tag, code)]), order, model));
    let photo = |code: u32, name| [(MenuItem::MaximumSensitivity, i64::from(code), name)];
    let flash = |code: u32, name| [(MenuItem::MaximumSensitivityWithFlash, i64::from(code), name)];
    let video = |code: u32, name| [(MenuItem::VideoMaximumSensitivity, i64::from(code), name)];
    // Code 5 is ISO 400 in the D6's list, ISO 200 in the Z 7 and
    // Z 7II's; video code 34 is 64000 in one, Hi 0.3 in the other.
    assert_eq!(one(0x0001, 5, Some("NIKON D6")), photo(5, named("400")));
    assert_eq!(
        one(0x0001, 45, Some("NIKON D6")),
        photo(45, named("Hi 5.0"))
    );
    assert_eq!(one(0x000D, 34, Some("NIKON D6")), video(34, named("64000")));
    for model in [Some("NIKON Z 7"), Some("NIKON Z 7_2")] {
        assert_eq!(one(0x0001, 5, model), photo(5, named("200")), "{model:?}");
        assert_eq!(one(0x0002, 6, model), flash(6, named("200")), "{model:?}");
        assert_eq!(
            one(0x000D, 34, model),
            video(34, named("Hi 0.3")),
            "{model:?}"
        );
        // Code 3 is on the D6's lists alone.
        assert_eq!(one(0x000D, 3, model), video(3, None), "{model:?}");
    }
    // Every other body: the photo and flash lists differ from their
    // first step, so no step is named, Hi 0.3 at 38 in both included;
    // the video lists agree up to 29, ISO 25600, and no further.
    for model in [
        Some("NIKON D850"),
        Some("NIKON Z 6"),
        Some("NIKON Z 30"),
        None,
    ] {
        assert_eq!(one(0x0001, 5, model), photo(5, None), "{model:?}");
        assert_eq!(one(0x0001, 38, model), photo(38, None), "{model:?}");
        let same = named("Same as without flash");
        assert_eq!(one(0x0002, 1, model), flash(1, same), "{model:?}");
        assert_eq!(one(0x0002, 6, model), flash(6, None), "{model:?}");
        assert_eq!(one(0x000D, 1, model), video(1, named("200")), "{model:?}");
        assert_eq!(
            one(0x000D, 29, model),
            video(29, named("25600")),
            "{model:?}"
        );
        assert_eq!(one(0x000D, 33, model), video(33, None), "{model:?}");
        assert_eq!(one(0x000D, 34, model), video(34, None), "{model:?}");
    }
}

#[test]
fn a_bracketing_program_is_named_but_for_adl_and_an_increment_for_exposure_bracketing_alone() {
    let order = ByteOrder::Little;
    let one = |tag, code, model| listed(&read(&record(order, &[(tag, code)]), order, model));
    let shots = |code: u32, name| [(MenuItem::AutoBracketingNumberOfShots, i64::from(code), name)];
    let increment = |code: u32, name| [(MenuItem::AutoBracketingIncrement, i64::from(code), name)];
    for model in [
        Some("NIKON D6"),
        Some("NIKON Z 30"),
        Some("NIKON Z 7"),
        None,
    ] {
        // AE and flash bracketing's codes, then white balance's; 19 is
        // disabled in one list and not applicable in the other.
        for (code, name) in [(19, "0F"), (15, "+3F"), (21, "5F"), (1, "B3F"), (5, "0F")] {
            assert_eq!(
                one(0x010A, code, model),
                shots(code, named(name)),
                "{model:?}"
            );
        }
        // ADL bracketing's codes are documented by their low four bits
        // alone; 24 is on no list.
        for code in [10, 12, 14, 24] {
            assert_eq!(one(0x010A, code, model), shots(code, None), "{model:?}");
        }
        // The increments are listed for AE and flash bracketing alone:
        // codes 1 to 3 of the bracketing set, 0x0109.
        let with_set = |set, code| {
            let settings = read(
                &record(order, &[(0x0109, set), (0x010B, code)]),
                order,
                model,
            );
            let increment = settings.setting(MenuItem::AutoBracketingIncrement);
            increment.map(|setting| setting.value_name().map(str::to_owned))
        };
        for set in [1, 2, 3] {
            assert_eq!(with_set(set, 4), Some(named("1.0")), "{model:?}, set {set}");
            // 0.5 EV, which the guides print at no step size.
            assert_eq!(with_set(set, 3), Some(None), "{model:?}, set {set}");
        }
        // White balance and ADL bracketing, or no set recorded.
        for set in [4, 5] {
            assert_eq!(with_set(set, 4), Some(None), "{model:?}, set {set}");
        }
        assert_eq!(one(0x010B, 4, model), increment(4, None), "{model:?}");
    }
}

#[test]
fn a_minimum_shutter_speed_is_named_on_every_body_but_auto_made_slower_or_faster() {
    let order = ByteOrder::Little;
    // Codes 1, 2, 4 and 5 are Auto made slower or faster, which the
    // guides show on a scale; 58 is on no list.
    let speeds = [
        (3, named("Auto")),
        (6, named("1/4000 s")),
        (20, named("1/160 s")),
        (57, named("30 s")),
        (1, None),
        (5, None),
        (58, None),
    ];
    for model in [
        Some("NIKON D6"),
        Some("NIKON Z 7"),
        Some("NIKON D850"),
        None,
    ] {
        for (code, name) in speeds.clone() {
            let settings = read(&record(order, &[(0x0003, code)]), order, model);
            assert_eq!(
                listed(&settings),
                [(MenuItem::MinimumShutterSpeed, i64::from(code), name)],
                "{model:?}, code {code}"
            );
        }
    }
}

#[test]
fn a_role_is_named_only_for_the_bodies_whose_guide_offers_it() {
    let order = ByteOrder::Little;
    let bytes = record(order, &[(0x00A0, 21)]);
    let name = |model| {
        let settings = read(&bytes, order, Some(model));
        settings
            .setting(MenuItem::Fn1Button)
            .map(|setting| setting.value_name().map(str::to_owned))
    };
    // Silent photography: the Z 7II's guide offers it on Fn1.
    assert_eq!(
        name("NIKON Z 7_2"),
        Some(Some("Silent photography".to_owned()))
    );
    // The Z 5's list holds the code; its guide does not offer the role.
    assert_eq!(name("NIKON Z 5"), Some(None));
    // The Z 7's files contradict its list: none of its codes is named.
    assert_eq!(name("NIKON Z 7"), Some(None));
    let bytes = record(order, &[(0x00A0, 12)]);
    let settings = read(&bytes, order, Some("NIKON Z 7"));
    assert_eq!(listed(&settings), [(MenuItem::Fn1Button, 12, None)]);
    // A body the pages do not name gets no role's name.
    let settings = read(&bytes, order, Some("NIKON Z 9"));
    assert_eq!(listed(&settings), [(MenuItem::Fn1Button, 12, None)]);
}

#[test]
fn a_role_whose_second_step_has_no_name_is_named_by_the_role_alone() {
    let order = ByteOrder::Little;
    let bytes = record(order, &[(0x00A0, 45), (0x00A2, 15)]);
    let settings = read(&bytes, order, Some("NIKON Z 7_2"));
    assert_eq!(
        listed(&settings),
        [
            (MenuItem::Fn1Button, 45, named("Rating")),
            (MenuItem::Fn2Button, 15, named("Sync. release selection")),
        ]
    );
}

#[test]
fn the_tables_are_sorted_for_their_lookups() {
    assert!(TAGS.windows(2).all(|pair| pair[0].tag <= pair[1].tag));
    assert!(
        NAMES
            .windows(2)
            .all(|pair| (pair[0].tag, pair[0].code) <= (pair[1].tag, pair[1].code))
    );
    // A tag's rows, and a code's, are for bodies apart.
    for pair in TAGS.windows(2) {
        if pair[0].tag == pair[1].tag {
            assert_eq!(pair[0].bodies & pair[1].bodies, 0, "{pair:?}");
        }
    }
    for pair in NAMES.windows(2) {
        if (pair[0].tag, pair[0].code) == (pair[1].tag, pair[1].code) {
            assert_eq!(pair[0].bodies & pair[1].bodies, 0, "{pair:?}");
        }
    }
    // Every name belongs to a tag of the table.
    assert!(
        NAMES
            .iter()
            .all(|name| TAGS.iter().any(|row| row.tag == name.tag))
    );
    // A body reads each setting from one tag at most.
    for bit in (0..13).map(|shift| 1u16 << shift) {
        for &(_, item) in ALL_ITEMS {
            let tags = TAGS
                .iter()
                .filter(|row| row.item == item && row.bodies & bit != 0)
                .count();
            assert!(tags <= 1, "{item:?} on {bit:#x}");
        }
    }
}

#[test]
fn opening_a_file_reads_its_record_named_for_its_model() {
    use super::super::NIKON_SETTINGS;
    use super::super::testing::{AT, ORDERS as FILE_ORDERS, TAIL, entry_at, metadata_of};
    use super::super::testing::{nikon_file_with, tags_block, whole};
    use crate::containers::tiff::tags::{MAKER_NOTE, MODEL};
    use crate::tiff_builder::{Order, UNDEFINED};

    for order in FILE_ORDERS {
        let byte_order = match order {
            Order::Little => ByteOrder::Little,
            Order::Big => ByteOrder::Big,
        };
        let bytes = record(byte_order, &[(0x00B1, 1), (0x000B, 2)]);
        let block = tags_block(order, |inner, ifd| {
            inner.undefined(ifd, NIKON_SETTINGS, &bytes);
        })
        .0;
        let count = whole(&block);
        let file = |model: Option<&str>| {
            nikon_file_with(order, AT, &block, TAIL, |builder, ifd0, exif| {
                if let Some(model) = model {
                    builder.ascii(ifd0, MODEL, model);
                }
                entry_at(builder, exif, MAKER_NOTE, UNDEFINED, AT, count);
            })
        };
        let metadata = metadata_of(file(Some("NIKON D6")));
        assert_eq!(
            listed(metadata.menu_settings()),
            [
                (MenuItem::PhotoFlickerReduction, 2, named("OFF")),
                (
                    MenuItem::VideoPreviewButton,
                    1,
                    named("Power aperture (open)")
                ),
            ],
            "{order:?}"
        );
        let metadata = metadata_of(file(None));
        assert_eq!(
            listed(metadata.menu_settings()),
            [(MenuItem::PhotoFlickerReduction, 2, named("OFF"))],
            "{order:?}"
        );
    }
}

/// The seeds of the fuzz target, each a first byte picking the body
/// and the byte order, then a record: a D6's, little-endian, with a
/// role and a code named for the D6 alone; a Z 7II's, big-endian, with
/// roles and a setting recorded twice; and one of a body the pages do
/// not name.
fn seeds() -> Vec<(&'static str, Vec<u8>)> {
    let seed = |first: u8, order: ByteOrder, records: &[(u16, u32)]| {
        let mut bytes = vec![first];
        bytes.extend(record(order, records));
        bytes
    };
    vec![
        (
            "d6.bin",
            seed(
                0x00,
                ByteOrder::Little,
                &[
                    (0x00D4, 1),
                    (0x001D, 2),
                    (0x00B1, 1),
                    (0x0120, 6),
                    (0x00A0, 50),
                ],
            ),
        ),
        (
            "z7ii-big.bin",
            seed(
                0x8A,
                ByteOrder::Big,
                &[
                    (0x00A0, 45),
                    (0x00A2, 15),
                    (0x000B, 2),
                    (0x000B, 2),
                    (0x003F, 200),
                ],
            ),
        ),
        (
            "other.bin",
            seed(
                0x0C,
                ByteOrder::Little,
                &[(0x00B3, 1), (0x0063, 4), (0x00FE, 2)],
            ),
        ),
    ]
}

/// Where the seed files live, under the crate's root.
fn seeds_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/menu_settings")
}

#[test]
fn the_fuzz_entry_holds_on_its_seeds() {
    for (name, seed) in seeds() {
        crate::formats::fuzz_menu_settings(&seed);
        // Each seed cut short anywhere, and with its first byte
        // changed, holds too.
        for len in 0..seed.len() {
            crate::formats::fuzz_menu_settings(&seed[..len]);
        }
        for first in 0..=u8::MAX {
            let mut other = seed.clone();
            other[0] = first;
            crate::formats::fuzz_menu_settings(&other);
        }
        // The seed's record gives settings.
        let order = if seed[0] & 0x80 == 0 {
            ByteOrder::Little
        } else {
            ByteOrder::Big
        };
        assert!(!read(&seed[1..], order, None).is_empty(), "{name}");
    }
}

/// Writes the seeds to `fuzz/seeds/menu_settings`. Run it by hand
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
fn the_menu_settings_fuzz_seeds_match_the_records() {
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
            "fuzz/seeds/menu_settings/{name} is missing or differs from its records: \
                 regenerate it with `cargo test write_fuzz_seeds -- --ignored`"
        );
    }
}

// ---- The tables against the pages ----------------------------------

/// The bodies as the pages write them, and their bits.
const PAGE_BODIES: [(&str, u16); 12] = [
    ("D6", D6),
    ("D7500", D7500),
    ("D780", D780),
    ("D850", D850),
    ("Z 30", Z30),
    ("Z 5", Z5),
    ("Z 50", Z50),
    ("Z 6", Z6),
    ("Z 6II", Z6II),
    ("Z 7", Z7),
    ("Z 7II", Z7II),
    ("Z fc", ZFC),
];

/// The guides as the pages write them, and the bodies each is the
/// guide of among those that write the record.
const PAGE_GUIDES: [(&str, u16); 13] = [
    ("D6", D6),
    ("D7500", D7500),
    ("D780", D780),
    ("D850", D850),
    ("Z 30", Z30),
    ("Z 5", Z5),
    ("Z 50", Z50),
    ("Z fc", ZFC),
    ("Z 7II/Z 6II", Z7II | Z6II),
    ("Z 7/Z 6", Z7 | Z6),
    ("Z 8", 0),
    ("Z 9", 0),
    ("Z6III", 0),
];

/// The bodies of a list such as `D6, Z 5`.
fn bodies_of(list: &str) -> u16 {
    list.split(", ")
        .map(|body| {
            let found = PAGE_BODIES.iter().find(|(name, _)| *name == body);
            found.unwrap_or_else(|| panic!("body {body:?}")).1
        })
        .fold(0, |bits, bit| bits | bit)
}

/// The bodies whose guides a list such as `Z fc, Z 7II/Z 6II and Z 5`
/// names.
fn guides_of(list: &str) -> u16 {
    list.split(", ")
        .flat_map(|part| part.split(" and "))
        .map(|guide| {
            let found = PAGE_GUIDES.iter().find(|(name, _)| *name == guide);
            found.unwrap_or_else(|| panic!("guide {guide:?}")).1
        })
        .fold(0, |bits, bit| bits | bit)
}

/// The cells of a row of a Markdown table, trimmed.
fn cells(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

/// The part of `text` from `start` up to `end`.
fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    let from = text.find(start).unwrap();
    let to = from + text[from..].find(end).unwrap();
    &text[from..to]
}

/// The rows of section 3 that the record holds, in order: each row's
/// number and its tags, each with the bodies the row lists for it.
fn held_rows(notes: &str) -> Vec<(u32, Vec<(u16, u16)>)> {
    let mut rows = Vec::new();
    let mut custom = false;
    for line in between(notes, "\n## 3. The settings", "\n## 4. The values").lines() {
        if let Some(heading) = line.strip_prefix("### ") {
            custom = heading == "Custom settings menu";
            continue;
        }
        let row = cells(line);
        let Some(number) = row.first().and_then(|first| first.parse().ok()) else {
            continue;
        };
        let record = if custom { row[6] } else { row[5] };
        if record == "—" {
            continue;
        }
        let tags = record
            .split("; ")
            .map(|part| {
                let (tag, bodies) = part.split_once(": ").unwrap();
                let tag = tag.trim_matches('`').trim_start_matches("0x");
                (u16::from_str_radix(tag, 16).unwrap(), bodies_of(bodies))
            })
            .collect();
        rows.push((number, tags));
    }
    rows
}

/// Each tag's uses: the rows it is in, each with the bodies it holds
/// that row's setting on. A tag that is its row's only tag and in no
/// other row holds it on every body; a tag in two rows, or one of two
/// tags of a row, on the bodies the row lists for it.
fn tag_uses(rows: &[(u32, Vec<(u16, u16)>)]) -> BTreeMap<u16, Vec<(u32, u16)>> {
    let mut uses: BTreeMap<u16, Vec<(u32, u16)>> = BTreeMap::new();
    let mut shared = Vec::new();
    for (row, tags) in rows {
        for &(tag, bodies) in tags {
            uses.entry(tag).or_default().push((*row, bodies));
        }
        if tags.len() > 1 {
            shared.extend(tags.iter().map(|&(tag, _)| tag));
        }
    }
    for (tag, rows) in &mut uses {
        if let [(_, bodies)] = rows.as_mut_slice()
            && !shared.contains(tag)
        {
            *bodies = ALL;
        }
    }
    uses
}

/// `name` without the guide the pages write after it in brackets
/// where the name is another guide's words than the row's.
fn unmarked(name: &str) -> &str {
    PAGE_GUIDES
        .iter()
        .find_map(|(guide, _)| {
            name.strip_suffix(')')
                .and_then(|name| name.strip_suffix(guide))
                .and_then(|name| name.strip_suffix(" ("))
        })
        .unwrap_or(name)
}

/// Adds `name` for `tag`'s `code` on each body of `bodies`, checking
/// that no body takes two names.
fn add(
    names: &mut BTreeMap<(u16, u32, u16), String>,
    (tag, code): (u16, u32),
    bodies: u16,
    name: &str,
) {
    for bit in (0..13).map(|shift| 1u16 << shift) {
        if bodies & bit != 0 {
            let earlier = names.insert((tag, code, bit), name.to_owned());
            assert!(
                earlier.is_none_or(|earlier| earlier == name),
                "{tag:#06x} {code}"
            );
        }
    }
}

/// The names section 4 of the settings page gives the record's codes.
fn settings_page_names(
    notes: &str,
    rows: &[(u32, Vec<(u16, u16)>)],
    uses: &BTreeMap<u16, Vec<(u32, u16)>>,
    names: &mut BTreeMap<(u16, u32, u16), String>,
) {
    let mut current = 0;
    for line in between(notes, "\n## 4. The values", "\n## 5. ").lines() {
        if !line.starts_with("| ") || line.starts_with("| # ") {
            continue;
        }
        let row = cells(line);
        if let Ok(number) = row[0].parse() {
            current = number;
        }
        let (source, code, name) = (row[2], row[3], row[4]);
        // These rows give every code its name or its reason (#273).
        assert!(
            !(RULE_FREE_ROWS.contains(&current) && name == "by the rule below"),
            "row {current} names a code by a rule"
        );
        let bodies = match source {
            "0x004E" => ALL,
            "0x004E, D6" => D6,
            "0x004E, Z bodies to November 2021" => Z_LIST,
            "0x004E, D7500, D780, D850, Z 30" => D7500 | D780 | D850 | Z30 | OTHER,
            "0x004E, Z 7 and Z 7II" => Z7_LIST,
            "0x004E, other bodies" => ALL & !(D6 | Z7_LIST),
            _ => continue,
        };
        let Ok(code) = code.parse() else {
            continue;
        };
        if name == "no name" || name == "by the rule below" {
            continue;
        }
        let (_, tags) = rows.iter().find(|(number, _)| *number == current).unwrap();
        for &(tag, _) in tags {
            let used = uses[&tag]
                .iter()
                .filter(|(row, _)| *row == current)
                .fold(0, |bits, (_, bodies)| bits | bodies);
            add(names, (tag, code), bodies & used, unmarked(name));
        }
    }
}

/// The names section 3 of the roles page gives the codes of the
/// record's button tags.
fn roles_page_names(
    roles: &str,
    rows: &[(u32, Vec<(u16, u16)>)],
    uses: &BTreeMap<u16, Vec<(u32, u16)>>,
    names: &mut BTreeMap<(u16, u32, u16), String>,
) {
    let lists = between(roles, "\n## 3. The lists", "\n## 4. ");
    for block in lists.split("\n### ").skip(1) {
        let title = block.lines().next().unwrap().trim();
        let Some(tag) = title.strip_prefix("0x") else {
            continue; // a menu block's list
        };
        let tag = u16::from_str_radix(tag, 16).unwrap();
        let used = uses[&tag].iter().fold(0, |bits, (_, bodies)| bits | bodies);
        // A tag's one list is for the bodies that record it: those the
        // settings page lists for it.
        let listed = rows
            .iter()
            .flat_map(|(_, tags)| tags)
            .filter(|&&(listed, _)| listed == tag)
            .fold(0, |bits, (_, bodies)| bits | bodies);
        let lines: Vec<&str> = block
            .lines()
            .filter(|line| line.starts_with("| "))
            .collect();
        let head = cells(lines[0]);
        let columns = &head[1..head.len() - 1];
        let own_z6_z7 = columns.contains(&"The Z 6 and Z 7's list");
        let column_bodies: Vec<u16> = columns
            .iter()
            .map(|&column| match column {
                "Role" => listed,
                "The D6's list" => D6,
                "The Z 6 and Z 7's list" => Z6 | Z7,
                "The Z bodies' list" if own_z6_z7 => Z_LIST & !(Z6 | Z7),
                "The Z bodies' list" => Z_LIST,
                bodies => bodies_of(bodies),
            })
            .collect();
        // The separator row starts `|---`, so `lines` lacks it.
        let rows: Vec<Vec<&str>> = lines[1..].iter().map(|line| cells(line)).collect();
        // The bodies whose files contradict the lists: none of their
        // codes is named.
        let mut contradicting = 0;
        for row in &rows {
            // Such as `Z 6II: 6 (no list); no list gives the code`.
            for held in row[row.len() - 1].split([',', ';']) {
                if let Some((body, _)) = held.trim().split_once(" (no list)") {
                    let (body, _) = body.split_once(": ").unwrap();
                    contradicting |= bodies_of(body);
                }
            }
        }
        for row in &rows {
            let code = row[0].parse().unwrap();
            for (&cell, &bodies) in row[1..row.len() - 1].iter().zip(&column_bodies) {
                let (cell, bodies) = match cell
                    .strip_suffix(" only)")
                    .and_then(|cell| cell.rsplit_once(" ("))
                {
                    Some((cell, guides)) => (cell, bodies & guides_of(guides)),
                    None => (cell, bodies),
                };
                let name = match cell {
                    "—" | "no name" => continue,
                    cell => cell.strip_suffix(" > no name").unwrap_or(cell),
                };
                add(names, (tag, code), bodies & used & !contradicting, name);
            }
        }
    }
}

#[test]
fn the_tables_give_each_setting_and_name_the_pages_give_on_each_body() {
    let (Some(notes), Some(roles)) = (
        format_notes("nef/menu-settings.md"),
        format_notes("nef/button-roles.md"),
    ) else {
        return;
    };
    let rows = held_rows(&notes);
    let uses = tag_uses(&rows);
    let bodies: Vec<u16> = (0..13).map(|shift| 1u16 << shift).collect();
    // Each tag holds, on each body, the item of the row whose bodies
    // hold it.
    for (&tag, rows_of_tag) in &uses {
        for &body in &bodies {
            let expected = rows_of_tag
                .iter()
                .find(|(_, bodies)| bodies & body != 0)
                .map(|(row, _)| {
                    let found = ALL_ITEMS.iter().find(|(number, _)| number == row);
                    found.map(|&(_, item)| item).expect("an item for the row")
                });
            assert_eq!(item(tag, body), expected, "{tag:#06x} on {body:#x}");
        }
    }
    assert!(TAGS.iter().all(|row| uses.contains_key(&row.tag)));
    // Each code takes, on each body, the name the pages give it there.
    let mut names = BTreeMap::new();
    settings_page_names(&notes, &rows, &uses, &mut names);
    roles_page_names(&roles, &rows, &uses, &mut names);
    let mut codes: Vec<(u16, u32)> = names.keys().map(|&(tag, code, _)| (tag, code)).collect();
    codes.extend(NAMES.iter().map(|name| (name.tag, name.code)));
    codes.sort_unstable();
    codes.dedup();
    for (tag, code) in codes {
        for &body in &bodies {
            let expected = names.get(&(tag, code, body)).map(String::as_str);
            assert_eq!(
                name(tag, code, body),
                expected,
                "{tag:#06x} {code} on {body:#x}"
            );
        }
    }
}
