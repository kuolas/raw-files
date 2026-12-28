// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_field_holds_every_so_many_rows_and_follows_the_one_before() {
    for side in 1..=20 {
        // More fields than rows leave the rows as they are.
        for factor in 1..=23 {
            let rows = (0..factor).flat_map(|first| (first..side).step_by(factor as usize));
            let fields = Fields { factor, side };
            let places = (0..side).map(|stored| fields.place(stored));
            assert!(places.eq(rows), "{side} rows in {factor} fields");
        }
    }
}

#[test]
fn the_largest_side_does_not_overflow() {
    let last = u32::MAX - 1;
    for (factor, stored, place) in [
        (1, last, last),
        // The rows of even number are one more than the others.
        (2, u32::MAX / 2, last),
        (2, u32::MAX / 2 + 1, 1),
        (2, last, last - 1),
        (u32::MAX - 1, 1, last),
        (u32::MAX - 1, last, last - 1),
        (u32::MAX, last, last),
    ] {
        let side = u32::MAX;
        let fields = Fields { factor, side };
        assert_eq!(fields.place(stored), place, "{factor} fields");
    }
}
