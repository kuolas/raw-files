// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps after the entropy coding, at the ends of their range, and how far they
//! reach. What they give is tested step by step, and on whole streams in
//! `tests/high_efficiency.rs`.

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

/// The samples of an image of `layout`, a row of it at a time, from coefficients
/// drawn by a fixed rule. Those of `precinct` are drawn by another.
fn rows(layout: &StreamLayout, precinct: Option<u32>) -> Vec<Vec<u16>> {
    let mut picture = Picture::new(layout);
    let mut samples = Vec::new();
    for number in 0..layout.precincts {
        let other = i32::from(Some(number) == precinct);
        let mut lines: Vec<i32> = (0..)
            .map(|place: i32| {
                let drawn = (place + 1) * (number as i32 * 2 + 3);
                (drawn.wrapping_mul(7919) ^ (drawn * 31)) % 6007 + other * (place % 500 + 400)
            })
            .take(PACKETS.len() * layout.line)
            .collect();
        picture.add(&mut lines, layout, &mut samples);
    }
    picture.finish(&mut samples);
    samples
        .chunks(layout.line * 2)
        .map(<[u16]>::to_vec)
        .collect()
}

#[test]
fn a_precinct_reaches_the_rows_that_the_notes_say_and_no_other() {
    let size = Size {
        width: 40,
        height: 48,
    };
    let layout = StreamLayout::new(size).unwrap();
    let as_drawn = rows(&layout, None);
    for precinct in 0..layout.precincts {
        let changed = rows(&layout, Some(precinct));
        let differ =
            (0..size.height).filter(|&row| as_drawn[row as usize] != changed[row as usize]);
        let reached = rows_reached(precinct..precinct + 1, &layout);
        assert_eq!(
            differ.collect::<Vec<_>>(),
            reached.collect::<Vec<_>>(),
            "{precinct}"
        );
    }
    assert_eq!(rows_reached(5..6, &layout), 16..30);
}
