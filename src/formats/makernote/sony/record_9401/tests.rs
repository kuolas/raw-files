// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::format_notes;

/// ExposureMode's codes for the program, priority and manual modes:
/// Program AE, Aperture-priority AE, Shutter speed priority AE and
/// Manual.
const PASM: [u32; 4] = [0, 7, 8, 15];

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
    for code in PASM {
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
