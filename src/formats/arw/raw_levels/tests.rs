// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// The levels of `on_the_samples_scale` for four equal recorded ones.
fn scaled(recorded: f32, bit_depth: u32) -> Option<Vec<f32>> {
    on_the_samples_scale([recorded; 4], bit_depth).map(|levels| levels.levels().to_vec())
}

// No layout decoded so far gives samples of another depth than 14, so the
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
    assert_eq!(white_level(16380.0, 14), Some(16380.0));
    assert_eq!(white_level(16383.0, 14), Some(16383.0));
    assert_eq!(white_level(16384.0, 14), None);
    assert_eq!(white_level(16383.0, 12), None);
    assert_eq!(white_level(16383.0, 15), None);
}
