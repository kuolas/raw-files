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
        .within(bits)
        .bit_depth()
    };
    assert_eq!(depth(&[0, 1, 2, 3], 2), 2);
    // The largest is not the last, and the one after it cannot be reached.
    assert_eq!(depth(&[0, 256, 5, 5, 65_535], 2), 9);
    assert_eq!(depth(&[0, 256, 5, 5, 65_535], 3), 16);
    assert_eq!(depth(&[u16::MAX; 65_536], 16), 16);
    // No sample has zero bits.
    assert_eq!(depth(&[0, 0], 1), 1);
}

#[test]
fn a_level_is_the_largest_sample_not_above_it() {
    // The last entries cannot be reached, and the samples do not rise.
    let curve = Curve {
        entries: vec![8, 40, 20, 30, 50, 45],
    }
    .within(2);
    let given = [7.0, 8.0, 29.5, 30.0, 39.0, 40.0, 50.0].map(|level| curve.at_or_below(level));
    assert_eq!(
        given,
        [0, 8, 20, 30, 30, 40, 40].map(|sample| (sample > 0).then_some(sample))
    );
}
