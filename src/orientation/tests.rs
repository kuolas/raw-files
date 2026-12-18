// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

const TABLE: [(u16, Orientation); 8] = [
    (1, Orientation::NoTransforms),
    (2, Orientation::FlipHorizontal),
    (3, Orientation::Rotate180),
    (4, Orientation::FlipVertical),
    (5, Orientation::Rotate90FlipH),
    (6, Orientation::Rotate90),
    (7, Orientation::Rotate270FlipH),
    (8, Orientation::Rotate270),
];

#[test]
fn each_number_maps_to_its_variant() {
    for (number, orientation) in TABLE {
        assert_eq!(Orientation::from_exif(number), Some(orientation));
        assert_eq!(orientation.to_exif(), number);
    }
}

#[test]
fn round_trip() {
    for n in 1..=8 {
        assert_eq!(Orientation::from_exif(n).unwrap().to_exif(), n);
    }
}

#[test]
fn out_of_range_values_are_none() {
    for n in [0, 9, 255, u16::MAX] {
        assert_eq!(Orientation::from_exif(n), None);
    }
}

#[test]
fn only_the_quarter_turns_swap_dimensions() {
    for n in 1..=8 {
        let orientation = Orientation::from_exif(n).unwrap();
        assert_eq!(orientation.swaps_dimensions(), n >= 5, "Exif {n}");
    }
}

#[test]
fn every_orientation_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here. `TABLE` lists every variant,
    // in Exif order, which is their declaration order.
    let all = TABLE.map(|(_, orientation)| orientation);
    assert_ordered(&all);
    assert_names(
        &all,
        Orientation::name,
        &[
            "No change",
            "Mirror left to right",
            "Rotate 180 degrees",
            "Mirror top to bottom",
            "Rotate 90 degrees clockwise, then mirror left to right",
            "Rotate 90 degrees clockwise",
            "Rotate 90 degrees counterclockwise, then mirror left to right",
            "Rotate 90 degrees counterclockwise",
        ],
    );
}

#[test]
fn default_is_no_transforms() {
    assert_eq!(Orientation::default(), Orientation::NoTransforms);
}

#[test]
fn each_orientation_gives_the_rotation_and_mirror_of_the_table() {
    let table = [
        (Orientation::NoTransforms, 0, false),
        (Orientation::FlipHorizontal, 0, true),
        (Orientation::Rotate180, 180, false),
        (Orientation::FlipVertical, 180, true),
        (Orientation::Rotate90FlipH, 90, true),
        (Orientation::Rotate90, 90, false),
        (Orientation::Rotate270FlipH, 270, true),
        (Orientation::Rotate270, 270, false),
    ];
    for (orientation, degrees, mirrored) in table {
        assert_eq!(orientation.rotation_degrees(), degrees, "{orientation:?}");
        assert_eq!(orientation.is_mirrored(), mirrored, "{orientation:?}");
        assert_eq!(
            orientation.swaps_dimensions(),
            degrees == 90 || degrees == 270,
            "{orientation:?}"
        );
    }
}

/// A side of the picture as a viewer shows it.
#[derive(Debug, PartialEq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// The grid a viewer shows from `stored`, a grid of the stored pixels'
/// places: turned clockwise by the rotation, then mirrored left to
/// right when the orientation says so.
fn shown(orientation: Orientation, stored: &[Vec<(usize, usize)>]) -> Vec<Vec<(usize, usize)>> {
    let mut grid = stored.to_vec();
    for _ in 0..orientation.rotation_degrees() / 90 {
        // A quarter turn clockwise: the first column, read from the
        // bottom up, becomes the first row.
        let rows = grid.len();
        let columns = grid[0].len();
        grid = (0..columns)
            .map(|column| (0..rows).rev().map(|row| grid[row][column]).collect())
            .collect();
    }
    if orientation.is_mirrored() {
        for row in &mut grid {
            row.reverse();
        }
    }
    grid
}

/// The side of `grid` along which every place lies that `stored`
/// accepts, and no other place does.
fn side_of(grid: &[Vec<(usize, usize)>], stored: impl Fn((usize, usize)) -> bool) -> Side {
    let last_row = grid.len() - 1;
    let last_column = grid[0].len() - 1;
    let on_side = |side: &Side, row: usize, column: usize| match side {
        Side::Top => row == 0,
        Side::Bottom => row == last_row,
        Side::Left => column == 0,
        Side::Right => column == last_column,
    };
    [Side::Top, Side::Bottom, Side::Left, Side::Right]
        .into_iter()
        .find(|side| {
            grid.iter().enumerate().all(|(row, places)| {
                places
                    .iter()
                    .enumerate()
                    .all(|(column, &place)| stored(place) == on_side(side, row, column))
            })
        })
        .expect("the places lie along one side")
}

#[test]
fn the_rotation_then_the_mirror_put_row_0_and_column_0_where_exif_says() {
    // CIPA DC-008 (Exif), the Orientation tag, names for each value the
    // side of the shown picture on which the stored picture's 0th row
    // and 0th column lie.
    let exif = [
        (1, Side::Top, Side::Left),
        (2, Side::Top, Side::Right),
        (3, Side::Bottom, Side::Right),
        (4, Side::Bottom, Side::Left),
        (5, Side::Left, Side::Top),
        (6, Side::Right, Side::Top),
        (7, Side::Right, Side::Bottom),
        (8, Side::Left, Side::Bottom),
    ];
    // Two rows of three, so that a row cannot pass for a column.
    let stored: Vec<Vec<(usize, usize)>> = (0..2)
        .map(|row| (0..3).map(|column| (row, column)).collect())
        .collect();
    for (number, row_0, column_0) in exif {
        let orientation = Orientation::from_exif(number).unwrap();
        let grid = shown(orientation, &stored);
        assert_eq!(
            side_of(&grid, |(row, _)| row == 0),
            row_0,
            "Exif {number}, row 0"
        );
        assert_eq!(
            side_of(&grid, |(_, column)| column == 0),
            column_0,
            "Exif {number}, column 0"
        );
        assert_eq!(
            grid.len() == 3,
            orientation.swaps_dimensions(),
            "Exif {number}"
        );
    }
}
