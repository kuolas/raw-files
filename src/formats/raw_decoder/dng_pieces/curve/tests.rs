// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_number_past_the_end_is_the_last_entry() {
    let curve = Curve {
        entries: vec![7, 9, 40],
    };
    let given = [0, 1, 2, 3, u16::MAX].map(|stored| curve.sample(stored));
    assert_eq!(given, [7, 9, 40, 40, 40]);
}

#[test]
fn the_depth_is_that_of_the_largest_entry_in_reach() {
    let depth = |entries: &[u16], bits| {
        Curve {
            entries: entries.to_vec(),
        }
        .bit_depth(bits)
    };
    assert_eq!(depth(&[0, 1, 2, 3], 2), 2);
    // The largest is not the last, and the one after it cannot be reached.
    assert_eq!(depth(&[0, 256, 5, 5, 65_535], 2), 9);
    assert_eq!(depth(&[0, 256, 5, 5, 65_535], 3), 16);
    assert_eq!(depth(&[u16::MAX; 65_536], 16), 16);
    // No sample has zero bits.
    assert_eq!(depth(&[0, 0], 1), 1);
}
