// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// The places that `slices` of `rows` rows give for a stream whose rows have `line`
/// samples, by their row and column.
fn filled(slices: Slices, rows: u32, line: usize, width: u32) -> Vec<(usize, usize)> {
    let mut places = slices.places(rows);
    let count = (width * rows) as usize;
    let mut filled = Vec::with_capacity(count);
    while filled.len() < count {
        let mut left = line.min(count - filled.len());
        while left > 0 {
            let run = places.next(left).unwrap();
            assert!((1..=left).contains(&run.len));
            filled.extend((0..run.len).map(|at| (run.row, run.column + at)));
            left -= run.len;
        }
    }
    assert_eq!(places.next(1), None, "every slice is full");
    filled
}

#[test]
fn the_samples_fill_each_slice_row_by_row_whatever_the_rows_of_the_stream() {
    for (before, width, last) in (0..4).flat_map(|before| {
        (1..5).flat_map(move |width| (1..6).map(move |last| (before, width, last)))
    }) {
        let slices = Slices {
            before,
            width,
            last,
        };
        // The sides of each slice, from the left.
        let mut sides = vec![width; before as usize];
        sides.push(last);
        let whole: u32 = sides.iter().sum();
        for rows in 1..5 {
            let mut expected = Vec::new();
            let mut left = 0;
            for side in &sides {
                for row in 0..rows {
                    expected.extend((left..left + side).map(|x| (row as usize, x as usize)));
                }
                left += side;
            }
            for line in 1..=(whole * rows) as usize {
                let filled = filled(slices, rows, line, whole);
                assert_eq!(filled, expected, "{slices:?}, {rows} rows, lines of {line}");
            }
        }
    }
}

#[test]
fn as_many_slices_as_a_short_counts_are_filled() {
    let slices = Slices {
        before: 65_535,
        width: 1,
        last: 65_535,
    };
    let places = filled(slices, 1, 65_536, 131_070);
    let in_order = (0..131_070).map(|column| (0, column));
    assert!(places.into_iter().eq(in_order));
}

#[test]
fn an_image_without_rows_has_no_places() {
    let slices = Slices {
        before: 0,
        width: 0,
        last: 4,
    };
    assert_eq!(slices.places(0).next(1), None);
}
