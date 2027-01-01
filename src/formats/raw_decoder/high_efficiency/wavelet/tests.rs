// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps of the filter, against the examples of the format notes
//! (`docs/formats/nef/high-efficiency.md`, section 9) and a script of my own that
//! follows them, which is no part of raw-files.

use super::*;

/// A low part, a high part and the line they give: the table of the notes.
const JOINED: [(&[i32], &[i32], &[i32]); 2] = [
    (&[16, 32, 48], &[4, -8], &[14, 27, 33, 34, 52]),
    (&[16, 32], &[4, -8], &[14, 27, 33, 25]),
];

#[test]
fn two_bands_are_joined_across() {
    for (low, high, joined) in JOINED {
        let mut line = [low, high].concat();
        let widths = [low.len() as u32, high.len() as u32];
        across(&mut line, &widths, &mut vec![7; joined.len()]);
        assert_eq!(line, joined);
    }
}

#[test]
fn six_bands_are_joined_one_after_another() {
    // The narrowest line: 20 coefficients of an image 40 wide.
    let mut line = [
        -25, 12, -1, -14, 23, 10, -3, -16, 21, 8, -5, -18, 19, 6, -7, -20, 17, 4, -9, -22,
    ];
    across(&mut line, &[1, 1, 1, 2, 5, 10], &mut [0; 20]);
    // As the script gives it.
    assert_eq!(
        line,
        [
            -27, -29, -20, -49, -42, -23, -42, -27, -23, -31, -25, -36, -7, 10, -7, -18, -37, -39,
            -22, -44
        ]
    );
}

#[test]
fn a_line_of_one_band_stays_as_it_is() {
    let mut line = [3, -1, 4];
    across(&mut line, &[3], &mut [0; 3]);
    assert_eq!(line, [3, -1, 4]);
}

/// The rows that [`Down`] gives for the lines of each precinct, from the top.
fn down(lines: &[([i32; 2], [i32; 2])]) -> Vec<Vec<i32>> {
    let mut step = Down::new(2);
    let mut rows = Vec::new();
    for (number, (low, high)) in lines.iter().enumerate() {
        step.add(low, high);
        if number > 0 {
            rows.push(step.odd.clone());
        }
        rows.push(step.even.clone());
    }
    step.finish();
    rows.push(step.odd);
    rows
}

#[test]
fn the_lines_of_all_precincts_are_joined_down() {
    // The second example of the notes in the first column. In the second, its
    // parts negated, worked out by hand. Each division rounds down, so the rows are
    // not quite negated.
    let rows = down(&[([16, -16], [4, -4]), ([32, -32], [-8, 8])]);
    assert_eq!(rows, [[14, -14], [27, -28], [33, -33], [25, -25]]);
    // One precinct alone: its high line stands on both sides of the even row.
    assert_eq!(down(&[([10, 0], [6, 1])]), [[7, -1], [13, 0]]);
}
