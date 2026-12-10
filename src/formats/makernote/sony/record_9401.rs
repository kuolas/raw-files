// SPDX-License-Identifier: GPL-3.0-or-later

//! Sony's enciphered record 0x9401, and the value read from it: whether
//! auto ISO was on.
//!
//! 0x9401 is one of the MakerNote records Sony enciphers ([`cipher`]). It
//! holds the ISO setting: a byte that is 0 under auto ISO, followed two
//! and four bytes on by auto ISO's lower and upper bounds, and otherwise
//! the ISO the photographer set. The documentation gives 19 places for
//! these bytes and names no body for any of them. The record's version,
//! its first byte as stored, before deciphering, selects the place. A
//! wrong place gives a wrong value, never an error, so the setting is
//! read only at a version whose files check its place, and only on a
//! body whose measured files write that version (ADR025):
//!
//! - a version passes when exactly one of the 19 places agrees with
//!   Exif's ISO on every measured file whose byte there is not 0, across
//!   two ISO values at least. Five versions pass ([`PLACES`]), each
//!   written by the bodies listed with it, by the Model Exif records;
//! - the other versions give nothing: those with one ISO value or one
//!   file only, those where two places tie, those where the place differs
//!   on some file, as the ILCE-7C's, the ILCE-7M4's and the ILCE-1M2's
//!   do, and those holding zeros only;
//! - a body not listed with the version gives nothing either. One version
//!   may sit at different places on different bodies: under 0x50, the
//!   ZV-1's file agrees at one documented place, and the ILCE-7C's, the
//!   ZV-1M2's and the ZV-E10's at none. So a version alone does not give
//!   the place on a body no measured file shows.
//!
//! Each file's record checks itself too, as 0x9050's exposure time does
//! for its fields:
//!
//! - a byte v other than 0 is ISO 100 · 2^((v − 11)/3), a scale measured
//!   on the files. The setting reads as off only where that ISO agrees
//!   with Exif's within a sixth of a stop;
//! - a 0 reads as on where both bounds are set, not 0, and Exif's ISO
//!   lies between them on the same scale, give or take a sixth of a stop;
//! - a 0 whose bounds are both 0, as the camera's auto and scene modes
//!   record it, reads as on only where Sony's plain ExposureMode, 0xB041,
//!   names a mode in which the camera chooses the ISO
//!   ([`CAMERA_CHOOSES_ISO`]). Sony's guides say ISO AUTO is selected in
//!   those modes, and on the measured files a 0 with no bounds comes in
//!   those modes alone, never in the program, priority or manual modes.
//!   There the mode is the check: a wrong place that holds 0, 0, 0 in a
//!   program, priority or manual mode gives none. In an auto or scene
//!   mode it would pass, and only the version and the body pin the place.
//!
//! Any other record gives none: one at a version not listed for the
//! body, one too short, one whose set byte disagrees with Exif's ISO, one
//! whose 0 has bounds that Exif's ISO lies outside or only one bound, and
//! one whose 0 has no bounds in a mode not listed, or in a file with no
//! ExposureMode. A record
//! enciphered twice, as ExifTool 9.04 to 9.10 rewrote some, shows another
//! first byte, which its body does not write: 0x4a, enciphered again,
//! becomes 0x65, a version of other bodies. The scale serves as a check
//! alone: the set ISO is Exif's, and the bounds are not given as values.
//!
//! The ARW notes give the places, the checks and the files behind them
//! (`docs/formats/arw/makernote-and-metadata.md`, section 4).
//!
//! [`cipher`]: super::cipher

use std::io::{Read, Seek};

use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::Cipher;
use crate::io::Source;

/// The Sony MakerNote tag of the record: UNDEFINED bytes, enciphered.
const TAG: u16 = 0x9401;

/// Each version whose files check the place of the ISO setting byte, by
/// the record's first byte as stored: the place, and the bodies whose
/// measured files write the version, by the Model Exif records, in the
/// order of the ARW notes' table (section 4). Each body writes one
/// version on every measured file. The bounds lie two and four bytes
/// after the setting byte.
const PLACES: &[(u8, usize, &[&str])] = &[
    (0x37, 994, &["ILCE-6700", "ILCE-7CM2", "ILCE-7CR", "ZV-E1"]),
    (0x4a, 1767, &["ILCE-7M3", "ILCE-7RM3", "ILCE-7RM3A"]),
    (
        0x65,
        1590,
        &[
            "DSC-RX100M3",
            "ILCE-5100",
            "ILCE-7S",
            "ILCE-QX1",
            "UMC-R10C",
        ],
    ),
    (
        0x86,
        1437,
        &["ILCE-6100", "ILCE-6400", "ILCE-6400A", "ILCE-6600"],
    ),
    (0xcf, 1612, &["ILCE-7M2"]),
];

/// How far past the setting byte the upper bound lies, the last byte
/// read.
const UPPER_BOUND: usize = 4;

/// How many bytes of the record are read: up to the upper bound of the
/// latest place. Every measured record holds 4,096 bytes or more.
const HEAD: u32 = 1767 + UPPER_BOUND as u32 + 1;

/// The place of the setting byte in a record of `version` from the body
/// whose Model is `model`; `None` for a version [`PLACES`] does not list
/// with that body.
fn place(version: u8, model: &str) -> Option<usize> {
    PLACES
        .iter()
        .find(|&&(listed, _, bodies)| listed == version && bodies.contains(&model))
        .map(|&(_, at, _)| at)
}

/// The codes of Sony's plain ExposureMode, 0xB041, that name a mode in
/// which the camera chooses the ISO, as Sony's guides say: Intelligent
/// Auto, Superior Auto, Sweep Panorama and the scenes of Scene Selection.
/// The other documented codes are the program, priority and manual modes,
/// where the photographer may set the ISO, and scenes that no guide read
/// names, such as Beach and Snow. The ARW notes' table gives each code,
/// its name and its files (section 4).
const CAMERA_CHOOSES_ISO: &[u32] = &[
    1,  // Portrait
    3,  // Sports, the guides' Sports Action
    5,  // Landscape
    6,  // Auto, the guides' Intelligent Auto
    9,  // Night Scene / Twilight
    11, // Twilight Portrait, the guides' Night Portrait
    13, // Fireworks
    18, // High Sensitivity
    19, // Macro
    33, // Food, the guides' Gourmet
    34, // Sweep Panorama
    35, // Handheld Night Shot, the guides' Hand-held Twilight
    36, // Anti Motion Blur
    37, // Pet
    39, // Superior Auto
];

/// How far a setting byte, or a bound, may lie from Exif's ISO and still
/// agree with it: a sixth of a stop, half the scale's step.
const TOLERANCE: f64 = 1.0 / 6.0;

/// The stops above ISO 100 of `byte`, a setting byte or a bound other
/// than 0, on the scale measured on the files: thirds of a stop, with 11
/// for ISO 100.
fn stops(byte: u8) -> f64 {
    (f64::from(byte) - 11.0) / 3.0
}

/// Whether auto ISO was on, as the 0x9401 that `ifd`, a Sony MakerNote
/// IFD, holds says, deciphered by `cipher`, in the file of the body whose
/// Model is `model`, whose Exif records the ISO `iso` and whose plain
/// ExposureMode, 0xB041, holds the code `exposure_mode`.
///
/// `Some(false)` when the setting byte holds an ISO that agrees with
/// `iso`. `Some(true)` when it is 0 and `iso` lies between the bounds,
/// both set, or when it is 0, both bounds are 0 and `exposure_mode` is
/// one of [`CAMERA_CHOOSES_ISO`]. `None` when there is no 0x9401 of type
/// UNDEFINED or BYTE, or `cipher` is not Sony's; when the record's version
/// is not one [`PLACES`] lists for the body, or the file records no Model,
/// or the record is too short for its place's bytes; when Exif records no
/// ISO, or 0; and when the record does not check as the module says.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: Option<&str>,
    iso: Option<u32>,
    exposure_mode: Option<u32>,
    cipher: Cipher,
) -> Result<Option<bool>> {
    let (Some(model), Some(iso)) = (model, iso.filter(|&iso| iso != 0)) else {
        return Ok(None);
    };
    let Some(mut record) = ifd.head(src, TAG, HEAD)? else {
        return Ok(None);
    };
    let Some(at) = record.first().and_then(|&version| place(version, model)) else {
        return Ok(None);
    };
    if !cipher.decipher(TAG, &mut record)? {
        return Ok(None);
    }
    let Some(&[setting, _, lower, _, upper]) = record.get(at..=at + UPPER_BOUND) else {
        return Ok(None);
    };
    Ok(auto_iso(setting, lower, upper, iso, exposure_mode))
}

/// Whether auto ISO was on, by `setting`, the setting byte, and `lower`
/// and `upper`, the bounds, in a file whose Exif records the ISO `iso`,
/// not 0, and whose ExposureMode holds `exposure_mode`, if it has one.
/// `None` where they do not check against `iso`, or, for a 0 with no
/// bounds, against `exposure_mode`.
fn auto_iso(
    setting: u8,
    lower: u8,
    upper: u8,
    iso: u32,
    exposure_mode: Option<u32>,
) -> Option<bool> {
    let exif = (f64::from(iso) / 100.0).log2();
    if setting != 0 {
        return ((stops(setting) - exif).abs() <= TOLERANCE).then_some(false);
    }
    if lower == 0 && upper == 0 {
        let chosen = exposure_mode.is_some_and(|code| CAMERA_CHOOSES_ISO.contains(&code));
        return chosen.then_some(true);
    }
    if lower == 0 || upper == 0 {
        return None;
    }
    let within = stops(lower) - TOLERANCE <= exif && exif <= stops(upper) + TOLERANCE;
    within.then_some(true)
}

#[cfg(test)]
mod tests {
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
}
