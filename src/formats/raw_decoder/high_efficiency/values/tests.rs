// SPDX-License-Identifier: GPL-3.0-or-later

//! The codes of the bitplane counts, against the table of the format notes
//! (`docs/formats/nef/high-efficiency.md`, section 7). Whole packets are decoded in
//! `tests/high_efficiency.rs`.

use super::*;

/// The bytes that start with `ones` 1 bits, and zeros after them.
fn code(ones: u32) -> [u8; 8] {
    (!(u64::MAX >> ones)).to_be_bytes()
}

#[test]
fn a_code_gives_the_difference_of_the_notes() {
    // For a run of 0 to 7, where the prediction is 0 to 3 over the truncation
    // position.
    let differences = [
        [0, 0, 0, 0],
        [1, -1, -1, -1],
        [2, 1, 1, 1],
        [3, 2, -2, -2],
        [4, 3, 2, 2],
        [5, 4, 3, -3],
        [6, 5, 4, 3],
        [7, 6, 5, 4],
    ];
    for (ones, row) in (0..).zip(differences) {
        for (room, difference) in (0..).zip(row) {
            for truncation in [0, 5] {
                let prediction = truncation + room;
                let bytes = code(ones);
                let mut codes = Part::new(&bytes, 8);
                let count = next_count(&mut codes, truncation, prediction).unwrap();
                let what = format!("{ones}, {room}, {truncation}");
                assert_eq!(
                    i32::from(count),
                    i32::from(prediction) + difference,
                    "{what}"
                );
                // The run and its 0 bit were taken.
                assert!(codes.take(32).is_ok(), "{what}");
                assert!(codes.take(32 - ones).is_err(), "{what}");
                let mut codes = Part::new(&bytes, 8);
                next_count(&mut codes, truncation, prediction).unwrap();
                codes.take(31).unwrap();
                assert!(codes.take(32 - ones).is_ok(), "{what}");
            }
        }
    }
}

#[test]
fn every_count_from_the_truncation_position_to_15_has_one_code() {
    for truncation in 0..=15 {
        for prediction in truncation..=15 {
            let mut seen = Vec::new();
            for ones in 0..=40 {
                let bytes = code(ones);
                match next_count(&mut Part::new(&bytes, 8), truncation, prediction) {
                    Ok(count) => seen.push(count),
                    Err(fault) => assert_eq!(
                        fault.in_file(0).to_string(),
                        "a bitplane count of the raw data is over 15 at byte 0"
                    ),
                }
            }
            seen.sort_unstable();
            let all: Vec<u8> = (truncation..=15).collect();
            assert_eq!(seen, all, "{truncation}, {prediction}");
        }
    }
}
