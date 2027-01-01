// SPDX-License-Identifier: GPL-3.0-or-later

//! The size of a coefficient, against the table of the format notes
//! (`docs/formats/nef/high-efficiency.md`, section 8).

use super::*;

#[test]
fn an_index_gives_the_coefficient_of_the_notes() {
    // An index, its truncation position and bitplane count, and the coefficient.
    for (index, truncation, count, coefficient) in [
        (1, 0, 1, 1),
        (1, 3, 4, 10),
        (1, 3, 6, 8),
        (5, 3, 6, 42),
        (7, 3, 6, 59),
        // The code group worked out in section 7.
        (1, 2, 4, 4),
        (3, 2, 4, 13),
        (2, 2, 4, 9),
    ] {
        assert_eq!(
            magnitude(index, truncation, count),
            coefficient * 16,
            "{index}, {truncation}, {count}"
        );
    }
}

#[test]
fn the_largest_indices_stay_under_2_to_the_19() {
    for count in 1..=15 {
        for truncation in 0..count {
            let largest = (1 << (count - truncation)) - 1;
            let coefficient = magnitude(largest, truncation, count);
            // At least what the stored bits say, and less than one bit more.
            let stored = (largest as i32) << truncation;
            assert!(coefficient >= stored * 16, "{truncation}, {count}");
            assert!(coefficient < 16 << count, "{truncation}, {count}");
        }
        // Nothing was left out.
        assert_eq!(
            magnitude((1 << count) - 1, 0, count),
            ((1 << count) - 1) * 16
        );
    }
}
