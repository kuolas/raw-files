// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::written;
use super::*;
use crate::canon_builder::{CAMERA_SETTINGS, COLOR_DATA, color_data};
use crate::testing::format_notes;

/// A row of the notes' table of the layouts: the version, the count of numbers, and the
/// places. The version is `None` on the two that have none.
type Row = (Option<i16>, usize, Places);

/// The layouts of the public CR2 files, as the notes' table gives them
/// (`docs/formats/cr2/raw-data.md`, section 5). `None` in the packaged crate.
fn rows_of_the_notes() -> Option<Vec<Row>> {
    let notes = format_notes("cr2/raw-data.md")?;
    let table = notes
        .lines()
        .skip_while(|line| !line.starts_with("| Version | Numbers | Files |"))
        .skip(2)
        .take_while(|line| line.starts_with('|'));
    let rows = table.map(|line| {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let places = Places {
            as_shot: cells[4].parse().unwrap(),
            average_black: cells[5].parse().ok(),
            black_by_color: cells[6].parse().ok(),
            specular_white: cells[8].parse().ok(),
        };
        (cells[1].parse().ok(), cells[2].parse().unwrap(), places)
    });
    Some(rows.collect())
}

#[test]
fn the_places_are_those_of_the_notes_and_no_other_layout_has_any() {
    let Some(rows) = rows_of_the_notes() else {
        return;
    };
    assert_eq!(rows.len(), 24);
    let lengths: Vec<usize> = rows.iter().map(|&(_, len, _)| len).collect();
    for version in -6..=70 {
        for len in lengths.iter().flat_map(|&len| [len - 1, len, len + 1]) {
            for bytes in [false, true] {
                let row = rows.iter().find(|&&(of, count, _)| {
                    let stored = of.map_or(!bytes, |of| of == version && bytes == (of < 0));
                    stored && count == len
                });
                let expected = row.map(|&(.., places)| places);
                assert_eq!(places(version, len, bytes), expected, "{version}, {len}");
            }
        }
    }
}

#[test]
fn every_place_lies_inside_its_record() {
    for (version, len, _) in rows_of_the_notes().unwrap_or_default() {
        let version = version.unwrap_or(900);
        let places = places(version, len, version < 0).unwrap();
        let record = color_data(version, len, &[]);
        let read = ColorData::of(&record, version < 0).unwrap();
        assert_eq!(read.average_black.is_some(), places.average_black.is_some());
        assert_eq!(
            read.black_by_color.is_some(),
            places.black_by_color.is_some()
        );
        assert_eq!(
            read.specular_white.is_some(),
            places.specular_white.is_some()
        );
    }
}

#[test]
fn a_record_of_another_type_or_of_no_numbers_says_nothing() {
    let record = color_data(7, 1251, &[]);
    assert!(ColorData::of(&record, false).is_some());
    let longs: Vec<u32> = record.iter().map(|&number| number.into()).collect();
    for note in [
        &(|_: &mut _, _| {}) as &dyn Fn(&mut crate::tiff_builder::TiffBuilder, _),
        &|tiff, ifd| _ = tiff.long(ifd, COLOR_DATA, &longs),
        &|tiff, ifd| _ = tiff.short(ifd, COLOR_DATA, &[]),
        &|tiff, ifd| _ = tiff.undefined(ifd, COLOR_DATA, &[0xFD]),
    ] {
        // A directory without one sound entry would be none.
        let (mut src, ifd) = written(|tiff, ifd| {
            tiff.short(ifd, CAMERA_SETTINGS, &[2]);
            note(tiff, ifd);
        });
        assert_eq!(ColorData::read(&mut src, &ifd).unwrap(), None);
    }
}
