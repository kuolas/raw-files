// SPDX-License-Identifier: GPL-3.0-or-later

//! The last step, against the table of the format notes
//! (`docs/formats/nef/high-efficiency.md`, section 11).

use super::*;

#[test]
fn a_value_gives_the_sample_of_the_notes() {
    for (value, expected) in [
        (-32768, 0),
        (-20000, 962),
        (-16513, 1008),
        (0, 2734),
        (10000, 5458),
        (32767, 16383),
    ] {
        assert_eq!(sample(value), expected, "{value}");
    }
}

#[test]
fn the_samples_rise_through_all_14_bits_and_hold_at_both_ends() {
    let samples: Vec<u16> = (-32768..=32767).map(sample).collect();
    assert!(samples.is_sorted());
    let mut values = samples;
    values.dedup();
    assert!(values.iter().copied().eq(0..=16383));
    // The largest that the steps before can give is about 16.6 million.
    for far in [40_000, 17_000_000, i32::MAX] {
        assert_eq!((sample(-far), sample(far)), (0, 16383), "{far}");
    }
    assert_eq!(sample(i32::MIN), 0);
}
