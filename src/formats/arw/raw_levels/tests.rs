// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::formats::raw_decoder::sony_blocks::curve::Curve;

/// The levels of `on_the_samples_scale` for four equal recorded ones.
fn scaled(recorded: f32, bit_depth: u32) -> Option<Vec<f32>> {
    on_the_samples_scale([recorded; 4], bit_depth, None).map(|levels| levels.levels().to_vec())
}

// No layout decoded so far gives samples of 12 bits without a curve, so the
// scale is tested here rather than on a file.
#[test]
fn a_black_level_is_a_quarter_on_samples_of_12_bits() {
    assert_eq!(scaled(512.0, 14), Some(vec![512.0; 4]));
    assert_eq!(scaled(512.0, 12), Some(vec![128.0; 4]));
    // The DSLR-A200's, and that of the bodies like it.
    assert_eq!(scaled(4.0, 12), Some(vec![1.0; 4]));
    assert_eq!(scaled(0.0, 12), Some(vec![0.0; 4]));
    // The highest sample is 4095, a quarter of 16380.
    assert_eq!(scaled(16380.0, 12), Some(vec![4095.0; 4]));
    assert_eq!(scaled(16381.0, 12), None);
    assert_eq!(scaled(512.0, 15), None);
}

#[test]
fn a_white_level_is_given_for_samples_of_14_bits_alone() {
    assert_eq!(white_level(16380.0, 14, None), Some(16380.0));
    assert_eq!(white_level(16383.0, 14, None), Some(16383.0));
    assert_eq!(white_level(16384.0, 14, None), None);
    assert_eq!(white_level(16383.0, 12, None), None);
    assert_eq!(white_level(16383.0, 15, None), None);
}

#[test]
fn the_curve_of_compressed_samples_says_their_levels_whatever_their_depth() {
    // The usual one, of 15 bits, and that of the NEX-3 and NEX-5, of 14.
    let usual = Curve::through([2000, 2600, 3225, 3525]).unwrap();
    let nex = Curve::through([0, 2456, 2878, 4090]).unwrap();
    for (curve, bit_depth) in [(&usual, 15), (&nex, 14)] {
        let black = |level| on_the_samples_scale([level; 4], bit_depth, Some(curve));
        let levels = black(512.0).unwrap();
        assert_eq!(levels.levels(), [512.0; 4]);
        assert!(black(f32::from(curve.largest())).is_some());
        assert_eq!(black(f32::from(curve.largest()) + 1.0), None);
    }
    // The samples clip where the curve puts the recorded level.
    assert_eq!(white_level(16383.0, 15, Some(&usual)), Some(16372.0));
    assert_eq!(white_level(16380.0, 15, Some(&usual)), Some(16372.0));
    assert_eq!(white_level(17205.0, 15, Some(&usual)), None);
    assert_eq!(white_level(16383.0, 14, Some(&nex)), None);
    // Level 1 lies between the curve's first two samples, 0 and 2.
    assert_eq!(white_level(1.0, 15, Some(&usual)), None);
}
