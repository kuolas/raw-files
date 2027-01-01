// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps from four components to the colors of the mosaic, against a script of
//! my own that follows the format notes (`docs/formats/nef/high-efficiency.md`,
//! section 10) and is no part of raw-files.

use super::*;

/// The rows of the mosaic that `rows` of cells give: of each, the four components.
fn mosaic(rows: &[[&[i32]; 4]]) -> Vec<Vec<i32>> {
    let mut colors = Colors::new(rows[0][0].len());
    let mut mosaic = Vec::new();
    let mut write = |cells: &Cells| {
        for (even, odd) in [
            (&cells.red, &cells.second_green),
            (&cells.first_green, &cells.blue),
        ] {
            let pairs = even.iter().zip(odd);
            mosaic.push(pairs.flat_map(|(&even, &odd)| [even, odd]).collect());
        }
    };
    for &[average, red, lumas, blue] in rows {
        let row = Components {
            average,
            red,
            lumas,
            blue,
        };
        if let Some(cells) = colors.add(row) {
            write(cells);
        }
    }
    write(colors.finish());
    mosaic
}

#[test]
fn the_four_steps_give_the_mosaic_of_the_script() {
    let rows = mosaic(&[
        [
            &[100, -37, 64],
            &[40, -25, 13],
            &[-11, 30, -52],
            &[17, -46, 28],
        ],
        [&[5, 81, -90], &[-60, 7, 90], &[21, -8, 66], &[3, 59, -20]],
        [&[33, 0, -12], &[18, -3, 55], &[-74, 9, 2], &[-35, 70, -1]],
    ]);
    // Every place but one is at an edge, where a neighbor is mirrored.
    assert_eq!(
        rows,
        [
            [103, 90, 28, -18, 2, 80],
            [36, 67, 71, -30, -52, -7],
            [-37, 6, 45, 64, 71, -116],
            [46, 29, 11, 77, 29, -45],
            [43, 43, 8, -30, 35, -40],
            [-29, -16, 22, 50, -39, -41],
        ]
    );
}

#[test]
fn a_flat_component_gives_each_color_its_share() {
    // Of a value of 16, by the table of the notes.
    for (component, [red, second, first, blue]) in [
        (0, [16, 16, 16, 16]),
        (1, [12, -4, -4, -4]),
        (2, [0, -8, 8, 0]),
        (3, [-4, -4, -4, 12]),
    ] {
        let flat = [16; 5];
        let mut row = [&[0; 5][..]; 4];
        row[component] = &flat;
        for (number, samples) in mosaic(&[row; 3]).iter().enumerate() {
            let pair = [[red, second], [first, blue]][number % 2];
            assert_eq!(samples[..], pair.repeat(5), "{component}, {number}");
        }
    }
}
