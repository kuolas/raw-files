// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps after the entropy coding, at the ends of their range. What they give
//! is tested step by step, and on whole streams in `tests/high_efficiency.rs`.

use super::*;
use crate::geometry::Size;

/// The coefficients of a precinct stay under this, whatever a stream holds
/// (`docs/formats/nef/high-efficiency.md`, section 13).
const LARGEST: i32 = (1 << 19) - 1;

#[test]
fn no_step_overflows_on_the_largest_coefficients() {
    let size = Size {
        width: 104,
        height: 24,
    };
    let layout = StreamLayout::new(size).unwrap();
    // A build for tests stops at an overflow. The signs follow a pattern of their
    // own in each run, from all alike to one that looks drawn at random.
    for pattern in 0..200_u64 {
        let mut picture = Picture::new(&layout);
        let mut samples = Vec::new();
        let mut signs = pattern.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for _ in 0..layout.precincts {
            let mut lines: Vec<i32> = (0..PACKETS.len() * layout.line)
                .map(|_| {
                    signs = signs.rotate_left(7).wrapping_mul(pattern | 1);
                    if signs >> 63 == 0 { LARGEST } else { -LARGEST }
                })
                .collect();
            picture.add(&mut lines, &layout, &mut samples);
        }
        picture.finish(&mut samples);
        assert_eq!(samples.len() as u64, size.area(), "{pattern}");
    }
}
