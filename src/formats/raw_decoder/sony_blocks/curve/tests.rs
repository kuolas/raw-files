// SPDX-License-Identifier: GPL-3.0-or-later

//! The curves of both measured sets of knots, and the knots that give none.

use super::*;

/// The knots of nearly every measured file, and of the NEX-3 and NEX-5.
const USUAL: [u32; 4] = [2000, 2600, 3225, 3525];
const NEX: [u32; 4] = [0, 2456, 2878, 4090];

#[test]
fn the_usual_curve_rises_twice_as_fast_from_knot_to_knot() {
    let curve = Curve::through(USUAL).unwrap();
    // By hand, from the notes: 2000 places by 1, 600 by 2, 625 by 4, 300 by 8
    // and the rest by 16. The third knot is at an odd place, in no code.
    for (code, sample) in [
        (0, 0),
        (1, 2),
        (1000, 2000),
        (1001, 2004),
        (1300, 3200),
        (1301, 3208),
        (1612, 5696),
        (1613, 5700 + 8),
        (1762, 8092),
        (1763, 8100 + 16),
        (1764, 8100 + 48),
        (2021, 16372),
        (2047, 17204),
    ] {
        assert_eq!(curve.sample(code), sample, "{code}");
    }
    assert_eq!(curve.sample(2048), 17204);
    assert_eq!(curve.bit_depth(), 15);
}

#[test]
fn a_first_knot_at_the_start_leaves_out_the_slowest_segment() {
    let curve = Curve::through(NEX).unwrap();
    for (code, sample) in [(0, 0), (1, 4), (1228, 4912), (2045, 16296), (2047, 16360)] {
        assert_eq!(curve.sample(code), sample, "{code}");
    }
    assert_eq!(curve.bit_depth(), 14);
    // Every knot there gives the steepest curve, which 16 bits still hold.
    let steepest = Curve::through([0; 4]).unwrap();
    assert_eq!(steepest.largest(), 65504);
    assert_eq!(steepest.bit_depth(), 16);
}

#[test]
fn knots_that_do_not_follow_one_another_give_no_curve() {
    assert_eq!(Curve::through([2000, 3225, 2600, 3525]), None);
    assert_eq!(Curve::through([1, 0, 2600, 3525]), None);
    assert_eq!(Curve::through([2000, 2600, 3225, 4096]), None);
    assert!(Curve::through([2000, 2000, 3225, 4095]).is_some());
}

#[test]
fn a_level_becomes_the_largest_sample_not_above_it() {
    let curve = Curve::through(USUAL).unwrap();
    for (level, expected) in [
        (16383.0, Some(16372)),
        (16380.0, Some(16372)),
        (16372.0, Some(16372)),
        (16371.0, Some(16340)),
        (512.0, Some(512)),
        (0.0, Some(0)),
        (17204.0, Some(17204)),
        (17205.0, None),
    ] {
        assert_eq!(curve.at_or_below(level), expected, "{level}");
    }
}
