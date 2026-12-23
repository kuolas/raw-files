// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::format_notes;
use crate::{Camera, CameraSettings, CfaColor, CfaPattern, Exposure, Samples};

/// The metadata of a file of `model` at `bit_depth` bits, `compression` and
/// `iso`.
fn metadata(model: &str, bit_depth: u32, compression: RawCompression, iso: u32) -> Metadata {
    Metadata::default()
        .with_camera(Camera::default().with_recorded_model(model))
        .with_camera_settings(
            CameraSettings::default()
                .with_raw_bit_depth(bit_depth)
                .with_raw_compression(compression),
        )
        .with_exposure(Exposure::default().with_iso(iso))
}

/// A mosaic of two samples of `bit_depth` bits.
fn mosaic(bit_depth: u32) -> Mosaic {
    let size = Size {
        width: 2,
        height: 1,
    };
    let pattern = CfaPattern::new(size, &[CfaColor::Red, CfaColor::Green]).unwrap();
    Mosaic::new(size, Samples::U16(vec![0, 1]), bit_depth, pattern).unwrap()
}

/// One black level of `level` for every place.
fn everywhere(level: f32) -> Option<BlackLevels> {
    let size = Size {
        width: 1,
        height: 1,
    };
    Some(BlackLevels::new(size, &[level]).unwrap())
}

#[test]
fn a_file_is_given_the_row_of_its_model_depth_compression_and_iso() {
    for row in &TABLE {
        let (first, last) = (*row.iso.start(), *row.iso.end());
        for iso in [first, last] {
            let file = metadata(row.recorded_model, row.bit_depth, row.compression, iso);
            assert_eq!(MeasuredLevels::of(&file), Some(row));
        }
        for iso in [first - 1, last + 1] {
            let file = metadata(row.recorded_model, row.bit_depth, row.compression, iso);
            assert_eq!(MeasuredLevels::of(&file), None, "{row:?}, ISO {iso}");
        }
    }
}

#[test]
fn a_file_that_differs_from_every_row_is_given_none() {
    let lossless = RawCompression::Lossless;
    let d600 = metadata("NIKON D600", 14, lossless, 100);
    assert!(MeasuredLevels::of(&d600).is_some());
    for (what, file) in [
        ("another body", metadata("NIKON D610", 14, lossless, 100)),
        ("another depth", metadata("NIKON D600", 12, lossless, 100)),
        (
            "another compression",
            metadata("NIKON D600", 14, RawCompression::Lossy, 100),
        ),
        ("no Model", d600.clone().with_camera(Camera::default())),
        (
            "no depth and no compression",
            d600.clone().with_camera_settings(CameraSettings::default()),
        ),
        ("no ISO", d600.clone().with_exposure(Exposure::default())),
    ] {
        assert_eq!(MeasuredLevels::of(&file), None, "{what}");
    }
}

#[test]
fn a_row_completes_a_mosaic_and_every_level_of_the_table_is_taken() {
    for row in &TABLE {
        let mut completed = mosaic(row.bit_depth);
        row.complete(&mut completed).unwrap();
        let black = row.black_level.and_then(everywhere);
        assert_eq!(completed.black_levels(), black.as_ref(), "{row:?}");
        assert_eq!(completed.white_level(), Some(row.white_level), "{row:?}");
        // A measured level is no recorded one.
        assert_eq!(completed.recorded_black_levels(), None, "{row:?}");
        assert_eq!(completed.recorded_white_level(), None, "{row:?}");
        // It is one the samples can have.
        let highest = f32::from((1_u16 << row.bit_depth) - 1);
        assert!(row.white_level <= highest, "{row:?}");
    }
}

#[test]
fn a_level_the_file_records_is_never_replaced() {
    let row = &TABLE[0];
    let unchanged = |mosaic: Mosaic| {
        let mut completed = mosaic.clone();
        row.complete(&mut completed).unwrap();
        assert_eq!(completed, mosaic);
    };
    let mut recorded = mosaic(14);
    recorded.set_recorded_black_levels(everywhere(600.0).unwrap());
    recorded.set_black_levels(everywhere(600.0).unwrap());
    recorded.set_recorded_white_level(16000.0).unwrap();
    recorded.set_white_level(16000.0).unwrap();
    unchanged(recorded);
    // Nor where the recorded one gave none to develop with.
    let mut unusable = mosaic(14);
    unusable.set_recorded_black_levels(everywhere(60000.0).unwrap());
    unusable.set_recorded_white_level(60000.0).unwrap();
    unchanged(unusable);
}

/// The cells of the rows of the table under `## 2. The levels` of the notes
/// on measured levels, in their order.
fn rows_of_the_notes(notes: &str) -> Vec<Vec<String>> {
    notes
        .lines()
        .skip_while(|&line| line != "## 2. The levels")
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            let cells = line.trim_matches('|').split('|');
            cells.map(|cell| cell.trim().to_owned()).collect()
        })
        .collect()
}

#[test]
fn the_table_holds_the_rows_of_the_notes_in_their_order() {
    let Some(notes) = format_notes("measured-levels.md") else {
        return;
    };
    let table: Vec<Vec<String>> = TABLE
        .iter()
        .map(|row| {
            vec![
                format!("`{}`", row.recorded_model),
                row.bit_depth.to_string(),
                row.compression.name().to_owned(),
                format!("{} to {}", row.iso.start(), row.iso.end()),
                match row.black_level {
                    Some(level) => level.to_string(),
                    None => "recorded".to_owned(),
                },
                row.white_level.to_string(),
            ]
        })
        .collect();
    assert_eq!(table, rows_of_the_notes(&notes));
}
