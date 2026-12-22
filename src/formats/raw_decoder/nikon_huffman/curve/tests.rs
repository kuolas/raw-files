// SPDX-License-Identifier: GPL-3.0-or-later

//! The three forms of the curve, and the values outside one.

use super::*;

#[test]
fn a_lossless_value_is_its_own_sample() {
    for (bit_depth, last) in [(12, 4095), (14, 16383), (16, 65535)] {
        let curve = Curve::identity(bit_depth);
        assert_eq!(curve.largest(), last);
        for value in [0, 1, 2047, last] {
            assert_eq!(curve.sample(i64::from(value), 0), (value, true));
        }
        assert_eq!(curve.sample(i64::from(last) + 1, 0), (last, false));
    }
}

#[test]
fn a_sparse_curve_is_straight_between_its_anchors() {
    let curve = Curve::sparse(&[0, 8, 9, 100], 12).unwrap();
    // By hand: steps of 4; 8/4 = 2 a value, then 1/4, then 91/4.
    let samples = [0, 2, 4, 6, 8, 8, 8, 8, 9, 31, 54, 77, 100];
    assert_eq!(curve, Curve(samples.to_vec()));
    assert_eq!(curve.largest(), 100);
}

#[test]
fn anchors_that_do_not_tile_their_range_give_no_curve() {
    assert_eq!(Curve::sparse(&[], 12), None);
    assert_eq!(Curve::sparse(&[1], 12), None);
    assert_eq!(Curve::sparse(&[0; 6], 12), None);
    assert_eq!(Curve::sparse(&[0; 14], 12), None);
    assert_eq!(Curve::sparse(&[7; 13], 12), Some(Curve(vec![7; 13])));
}

#[test]
fn a_value_past_either_end_takes_the_nearer_sample() {
    let curve = Curve::full(vec![3, 5, 9]).unwrap();
    for (value, slack, expected) in [
        (0, 0, (3, true)),
        (2, 0, (9, true)),
        (3, 0, (9, false)),
        (-1, 0, (3, false)),
        (18, 16, (9, true)),
        (19, 16, (9, false)),
        (-16, 16, (3, true)),
        (-17, 16, (3, false)),
        (i64::MAX, 16, (9, false)),
        (i64::MIN, 16, (3, false)),
    ] {
        assert_eq!(curve.sample(value, slack), expected, "{value}, {slack}");
    }
    assert_eq!(Curve::full(Vec::new()), None);
}
