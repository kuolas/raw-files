// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::focus_file;
use super::super::{EXPOSURE_MODE, cipher};
use super::*;
use crate::formats::makernote::{Picture, Reader};
use crate::formats::standard_tags::Standard;
use crate::metadata::Metadata;
use crate::metadata::camera::Camera;
use crate::metadata::exposure::Exposure;
use crate::testing::format_notes;
use crate::tiff_builder::{IfdId, Order, TiffBuilder};

/// ExposureMode's codes for the program, priority and manual modes:
/// Program AE, Aperture-priority AE, Shutter speed priority AE and
/// Manual.
const PASM: [u16; 4] = [0, 7, 8, 15];

/// The modes that leave a set byte or a 0 with bounds as it is: the
/// four of [`PASM`], Intelligent Auto, a scene, none recorded, and a
/// code off the list.
const EVERY_KIND: [Option<u32>; 8] = [
    Some(0),
    Some(7),
    Some(8),
    Some(15),
    Some(6),
    Some(5),
    None,
    Some(65_535),
];

#[test]
fn every_listed_place_holds_its_bytes_within_the_head() {
    for &(version, at, _) in PLACES {
        assert!(at + UPPER_BOUND < HEAD as usize, "{version:#04x}");
    }
}

#[test]
fn a_set_byte_is_off_where_it_agrees_with_exifs_iso() {
    for mode in EVERY_KIND {
        // 11 is ISO 100, 12 ISO 125 and 13 ISO 160, as Exif names
        // them, and 17 ISO 400; 26 is ISO 3200, 41 ISO 102400.
        for (setting, iso) in [(11, 100), (12, 125), (13, 160), (17, 400), (26, 3200)] {
            assert_eq!(
                auto_iso(setting, 0, 0, iso, mode),
                Some(false),
                "{setting} {mode:?}"
            );
        }
        assert_eq!(auto_iso(41, 0, 0, 102_400, mode), Some(false));
        // The bounds that follow a set byte are not looked at.
        assert_eq!(auto_iso(17, 11, 29, 400, mode), Some(false));
    }
}

#[test]
fn a_set_byte_that_disagrees_with_exifs_iso_gives_none() {
    for mode in EVERY_KIND {
        // A third of a stop off, a whole stop off, and an Exif ISO
        // that stops at 65535 though the byte says 102400.
        assert_eq!(auto_iso(12, 0, 0, 100, mode), None, "{mode:?}");
        assert_eq!(auto_iso(17, 0, 0, 200, mode), None, "{mode:?}");
        assert_eq!(auto_iso(41, 0, 0, 65_535, mode), None, "{mode:?}");
    }
}

#[test]
fn a_zero_is_on_where_exifs_iso_lies_between_the_bounds() {
    for mode in EVERY_KIND {
        // Bounds of ISO 100 and 6400, as the ILCE-6700 sample's.
        for iso in [100, 125, 800, 6400] {
            assert_eq!(auto_iso(0, 11, 29, iso, mode), Some(true), "{iso}");
        }
        // Exif's nominal ISO a sixth of a stop or less outside them.
        assert_eq!(auto_iso(0, 12, 29, 115, mode), Some(true));
        assert_eq!(auto_iso(0, 11, 29, 7000, mode), Some(true));
    }
}

#[test]
fn a_zero_outside_its_bounds_or_with_one_bound_gives_none() {
    for mode in EVERY_KIND {
        // One bound 0, in any mode.
        assert_eq!(auto_iso(0, 11, 0, 400, mode), None, "{mode:?}");
        assert_eq!(auto_iso(0, 0, 29, 400, mode), None, "{mode:?}");
        // Exif's ISO a third of a stop or more outside the bounds.
        assert_eq!(auto_iso(0, 11, 29, 80, mode), None, "{mode:?}");
        assert_eq!(auto_iso(0, 11, 29, 8000, mode), None, "{mode:?}");
        assert_eq!(auto_iso(0, 14, 29, 160, mode), None, "{mode:?}");
    }
}

#[test]
fn a_zero_with_no_bounds_is_on_in_a_mode_where_the_camera_chooses_the_iso() {
    for &code in CAMERA_CHOOSES_ISO {
        assert_eq!(auto_iso(0, 0, 0, 400, Some(code)), Some(true), "{code}");
    }
}

#[test]
fn a_zero_with_no_bounds_gives_none_in_the_program_priority_and_manual_modes() {
    for code in PASM.map(u32::from) {
        assert_eq!(auto_iso(0, 0, 0, 400, Some(code)), None, "{code}");
    }
}

#[test]
fn a_zero_with_no_bounds_gives_none_with_no_mode_or_one_not_listed() {
    assert_eq!(auto_iso(0, 0, 0, 400, None), None);
    // Beach and Snow, scenes no guide read names; n/a; and codes the
    // documentation does not list.
    for code in [2, 4, 65_535, 16, 43, 1 << 16] {
        assert_eq!(auto_iso(0, 0, 0, 400, Some(code)), None, "{code}");
    }
}

/// The cells of a row of a Markdown table.
fn cells(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

#[test]
fn the_modes_where_the_camera_chooses_the_iso_are_the_arw_notes() {
    let Some(notes) = format_notes("arw/makernote-and-metadata.md") else {
        return;
    };
    let from = notes.find("**0x9401, auto ISO.**").unwrap();
    let to = from
        + notes[from..]
            .find("**Temperatures and the battery.**")
            .unwrap();
    let header = "| Code | ExposureMode | Camera chooses the ISO |";
    let table = &notes[from..to][notes[from..to].find(header).unwrap()..];
    let mut chooses = Vec::new();
    let mut every = Vec::new();
    for row in table
        .lines()
        .skip(2)
        .take_while(|line| line.starts_with("| "))
    {
        let row = cells(row);
        let yes = match row[2] {
            "yes" => true,
            "no" | "not named" => false,
            other => panic!("{other}"),
        };
        for code in row[0].split(", ") {
            let code: u32 = code.parse().unwrap();
            every.push(code);
            if yes {
                chooses.push(code);
            }
        }
    }
    chooses.sort_unstable();
    assert_eq!(chooses, CAMERA_CHOOSES_ISO);
    // Every code of the documented list, once: 0 to 15, 18 to 20, 29,
    // 33 to 42 and 65535.
    every.sort_unstable();
    let documented: Vec<u32> = (0..=15)
        .chain(18..=20)
        .chain([29])
        .chain(33..=42)
        .chain([65_535])
        .collect();
    assert_eq!(every, documented);
}

/// A 0x9401 record of 4,096 bytes, all 0x11 but `setting` at `at`
/// and `bounds` two and four bytes on, enciphered, whose first byte
/// as stored is `version`.
fn record_9401(version: u8, at: usize, setting: u8, bounds: [u8; 2]) -> Vec<u8> {
    let mut plain = vec![0x11; 4096];
    plain[at] = setting;
    plain[at + 2] = bounds[0];
    plain[at + 4] = bounds[1];
    let mut record = cipher::encipher(&plain);
    record[0] = version;
    record
}

/// Whether auto ISO was on, as [`MakerNote::metadata`] gives it for a
/// little-endian file of the body `model` whose Exif records the ISO
/// `iso`, if any, and whose MakerNote holds `record` as its 0x9401,
/// read under `cipher`.
///
/// [`MakerNote::metadata`]: Reader::metadata
fn auto_iso_of(model: &str, iso: Option<u32>, record: &[u8], cipher: Cipher) -> Option<bool> {
    auto_iso_with(model, iso, record, cipher, |_, _| {})
}

/// Whether auto ISO was on, as [`auto_iso_of`] gives it for a file
/// whose MakerNote also holds `mode` as its plain ExposureMode, one
/// SHORT, if any.
fn auto_iso_in(model: &str, iso: u32, record: &[u8], mode: Option<u16>) -> Option<bool> {
    auto_iso_with(model, Some(iso), record, Cipher::Sony, |builder, ifd| {
        if let Some(code) = mode {
            builder.short(ifd, EXPOSURE_MODE, &[code]);
        }
    })
}

/// Whether auto ISO was on, as [`auto_iso_of`] gives it for a file
/// whose MakerNote also holds what `tags` writes.
fn auto_iso_with(
    model: &str,
    iso: Option<u32>,
    record: &[u8],
    cipher: Cipher,
    tags: impl FnOnce(&mut TiffBuilder, IfdId),
) -> Option<bool> {
    let (mut src, makernote) = focus_file(Order::Little, b"", |builder, ifd| {
        builder.undefined(ifd, 0x9401, record);
        tags(builder, ifd);
    });
    let mut exposure = Exposure::default();
    if let Some(iso) = iso {
        exposure = exposure.with_iso(iso);
    }
    let standard = Standard {
        metadata: Metadata::default()
            .with_camera(Camera::default().with_recorded_model(model))
            .with_exposure(exposure),
        ..Standard::default()
    };
    makernote
        .metadata(&mut src, standard, Picture::Raw, cipher)
        .unwrap()
        .camera_settings()
        .auto_iso()
}

/// Each version 0x9401 is read at, the place of its setting byte, and
/// a body that writes it.
const ISO_VERSIONS: [(u8, usize, &str); 5] = [
    (0x37, 994, "ILCE-6700"),
    (0x4a, 1767, "ILCE-7M3"),
    (0x65, 1590, "ILCE-7S"),
    (0x86, 1437, "ILCE-6400"),
    (0xcf, 1612, "ILCE-7M2"),
];

#[test]
fn the_iso_setting_at_its_versions_place_says_whether_auto_iso_was_on() {
    for (version, at, model) in ISO_VERSIONS {
        // ISO 400 set, with bounds left behind from auto ISO.
        let set = record_9401(version, at, 17, [11, 29]);
        assert_eq!(
            auto_iso_of(model, Some(400), &set, Cipher::Sony),
            Some(false),
            "{model}"
        );
        // Auto ISO between ISO 100 and 6400, which chose ISO 800.
        let auto = record_9401(version, at, 0, [11, 29]);
        assert_eq!(
            auto_iso_of(model, Some(800), &auto, Cipher::Sony),
            Some(true),
            "{model}"
        );
    }
}

#[test]
fn a_version_is_read_only_on_the_bodies_that_write_it() {
    // An ILCE-7M2's record, read on a body that writes another
    // version, on one no measured file shows, and on a Model of no
    // Sony body.
    let record = record_9401(0xcf, 1612, 17, [0, 0]);
    for model in ["ILCE-7M3", "ILCE-9M3", "?"] {
        assert_eq!(
            auto_iso_of(model, Some(400), &record, Cipher::Sony),
            None,
            "{model}"
        );
    }
    // Each version's place, on a body of another version.
    let record = record_9401(0x65, 1590, 17, [0, 0]);
    assert_eq!(
        auto_iso_of("ILCE-7M2", Some(400), &record, Cipher::Sony),
        None
    );
}

#[test]
fn a_0x4a_record_enciphered_twice_gives_no_auto_iso() {
    // An ILCE-7M3's record as the camera stores it, holding at 0x65's
    // place bytes that would pass 0x65's check once deciphered: auto
    // ISO between ISO 100 and 6400.
    let mut stored = cipher::encipher(&[0x11; 4096]);
    stored[0] = 0x4a;
    stored[1590] = 0;
    stored[1592] = 11;
    stored[1594] = 29;
    // Enciphered again, 0x4a reads as 0x65, a version of other bodies.
    let twice = cipher::encipher(&stored);
    assert_eq!(twice[0], 0x65);
    for model in ["ILCE-7M3", "ILCE-7RM3", "ILCE-7RM3A"] {
        assert_eq!(
            auto_iso_of(model, Some(400), &twice, Cipher::Sony),
            None,
            "{model}"
        );
    }
    // On a body that writes 0x65, the same bytes pass.
    assert_eq!(
        auto_iso_of("ILCE-7S", Some(400), &twice, Cipher::Sony),
        Some(true)
    );
}

#[test]
fn a_0x9401_that_does_not_check_gives_no_auto_iso() {
    let (version, at, model) = ISO_VERSIONS[4];
    let set = record_9401(version, at, 17, [0, 0]);
    let auto = record_9401(version, at, 0, [11, 29]);
    for (label, iso, record) in [
        // A set ISO that disagrees with Exif's, and auto ISO whose
        // bounds Exif's ISO lies outside.
        ("set, disagrees", Some(200), set.clone()),
        ("auto, outside", Some(12_800), auto.clone()),
        // A 0 with no bounds, as the camera's auto modes record it, in
        // a file with no ExposureMode.
        ("no bounds", Some(400), record_9401(version, at, 0, [0, 0])),
        // Exif records no ISO, or 0.
        ("no Exif ISO", None, set.clone()),
        ("Exif ISO 0", Some(0), set.clone()),
        // A version not listed, as the ILCE-7M4's 0xa7, and a record
        // enciphered twice, whose first byte becomes 0x72.
        ("version a7", Some(400), record_9401(0xa7, at, 17, [0, 0])),
        ("enciphered twice", Some(400), cipher::encipher(&set)),
        // A record that ends before the upper bound.
        ("short", Some(400), set[..at + 4].to_vec()),
    ] {
        assert_eq!(
            auto_iso_of(model, iso, &record, Cipher::Sony),
            None,
            "{label}"
        );
    }
    // Under any cipher but Sony's, even where the stored bytes,
    // read as they are, would pass: ISO 400 set.
    let mut stored = record_9401(version, at, 17, [0, 0]);
    stored[at] = 17;
    assert_eq!(auto_iso_of(model, Some(400), &stored, Cipher::None), None);
    // A record that holds the upper bound is enough.
    assert_eq!(
        auto_iso_of(model, Some(800), &auto[..at + 5], Cipher::Sony),
        Some(true)
    );
}

#[test]
fn a_zero_with_no_bounds_is_on_in_the_auto_and_scene_modes() {
    for (version, at, model) in ISO_VERSIONS {
        let record = record_9401(version, at, 0, [0, 0]);
        // Auto, as Intelligent Auto records it, Landscape and Twilight
        // Portrait, the three the measured files hold.
        for code in [6, 5, 11] {
            assert_eq!(
                auto_iso_in(model, 400, &record, Some(code)),
                Some(true),
                "{model} {code}"
            );
        }
        // The program, priority and manual modes, and no ExposureMode.
        for mode in PASM.map(Some).into_iter().chain([None]) {
            assert_eq!(
                auto_iso_in(model, 400, &record, mode),
                None,
                "{model} {mode:?}"
            );
        }
    }
}

#[test]
fn an_exposure_mode_that_breaks_its_rule_gives_no_auto_iso() {
    let (version, at, model) = ISO_VERSIONS[4];
    let record = record_9401(version, at, 0, [0, 0]);
    let modes: [fn(&mut TiffBuilder, IfdId); 3] = [
        // Auto as one LONG, as two SHORTs, and as one BYTE.
        |builder, ifd| {
            builder.long(ifd, EXPOSURE_MODE, &[6]);
        },
        |builder, ifd| {
            builder.short(ifd, EXPOSURE_MODE, &[6, 6]);
        },
        |builder, ifd| {
            builder.byte(ifd, EXPOSURE_MODE, &[6]);
        },
    ];
    for (index, mode) in modes.into_iter().enumerate() {
        assert_eq!(
            auto_iso_with(model, Some(400), &record, Cipher::Sony, mode),
            None,
            "{index}"
        );
    }
}

#[test]
fn the_exposure_mode_leaves_a_set_byte_and_a_zero_with_bounds_as_they_are() {
    for (version, at, model) in ISO_VERSIONS {
        let set = record_9401(version, at, 17, [0, 0]);
        let auto = record_9401(version, at, 0, [11, 29]);
        for mode in [Some(6), Some(15), Some(2), None] {
            assert_eq!(auto_iso_in(model, 400, &set, mode), Some(false));
            assert_eq!(auto_iso_in(model, 800, &auto, mode), Some(true));
            // And where they do not check, none, whatever the mode.
            assert_eq!(auto_iso_in(model, 200, &set, mode), None);
            assert_eq!(auto_iso_in(model, 12_800, &auto, mode), None);
        }
    }
}

#[test]
fn a_wrong_place_holding_zeros_gives_no_auto_iso_in_the_program_priority_and_manual_modes() {
    for (version, at, model) in ISO_VERSIONS {
        for shift in [-2, -1, 1, 2] {
            // The ISO bytes one or two places off, ISO 400 set, then
            // zeros where the reader looks, as a firmware that moved
            // them could leave. Two places off, the zeros overwrite the
            // setting byte or the bounds of the moved bytes.
            let real = at.checked_add_signed(shift).unwrap();
            let mut plain = vec![0x11; 4096];
            plain[real] = 17;
            plain[real + 2] = 11;
            plain[real + 4] = 29;
            for byte in [at, at + 2, at + 4] {
                plain[byte] = 0;
            }
            let mut record = cipher::encipher(&plain);
            record[0] = version;
            for code in PASM {
                assert_eq!(
                    auto_iso_in(model, 400, &record, Some(code)),
                    None,
                    "{model} {shift} {code}"
                );
            }
            // What the rule cannot catch: in an auto mode the same
            // record reads as on.
            assert_eq!(
                auto_iso_in(model, 400, &record, Some(6)),
                Some(true),
                "{model} {shift}"
            );
        }
    }
}
