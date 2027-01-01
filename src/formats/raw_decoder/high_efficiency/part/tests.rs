// SPDX-License-Identifier: GPL-3.0-or-later

//! The bits of a part, and what is said where it ends.

use super::*;

/// What `fault` says and the byte it names.
fn said(fault: Fault) -> String {
    fault.in_file(0).to_string()
}

const TOO_SHORT: &str = "a part of a packet of the raw data is too short for its bands at byte";

#[test]
fn bits_are_taken_from_the_highest_of_each_byte() {
    let bytes: Vec<u8> = (0..20).map(|byte| byte * 13 + 1).collect();
    let bit = |at: usize| u32::from(bytes[at / 8] >> (7 - at % 8) & 1);
    for count in 1..=32 {
        let mut part = Part::new(&bytes, bytes.len());
        for start in (0..=160 - count as usize).step_by(count as usize) {
            let expected = (start..start + count as usize).fold(0, |bits, at| bits << 1 | bit(at));
            assert_eq!(part.take(count).unwrap(), expected, "{count} at {start}");
        }
        // What is left is fewer bits than that, and is not given as a number.
        assert!(part.take(count).is_err(), "{count}");
    }
}

#[test]
fn a_run_ends_at_its_zero_bit() {
    for ones in 0..32_usize {
        // Between three bits and the last 0 bit of the part.
        let bits = [&[0, 1, 0][..], &vec![1; ones], &[0]].concat();
        let bytes: Vec<u8> = bits
            .chunks(8)
            .map(|bits| (0..8).fold(0, |byte, at| byte << 1 | bits.get(at).unwrap_or(&0)))
            .collect();
        let mut part = Part::new(&bytes, bytes.len());
        part.take(3).unwrap();
        assert_eq!(part.run().unwrap(), ones as u32);
        // It was only looked at.
        assert_eq!(part.run().unwrap(), ones as u32);
        part.skip(ones as u32 + 1);
        assert_eq!(
            part.held as usize + 8 * part.bytes.len(),
            bytes.len() * 8 - bits.len()
        );
    }
}

#[test]
fn a_run_that_the_part_ends_in_is_a_fault_until_it_is_too_long_for_any_code() {
    for len in 0..4 {
        let bytes = vec![0xFF; len];
        let fault = Part::new(&bytes, 10).run().unwrap_err();
        assert_eq!(said(fault), format!("{TOO_SHORT} {}", 10 - len));
    }
    // 30 and 31 bits are still too few, after the first or the first two.
    for taken in 1..=2 {
        let mut part = Part::new(&[0xFF; 4], 4);
        part.take(taken).unwrap();
        assert_eq!(said(part.run().unwrap_err()), format!("{TOO_SHORT} 0"));
    }
    for len in 4..20 {
        let bytes = vec![0xFF; len];
        assert!(Part::new(&bytes, len).run().unwrap() >= 32, "{len}");
    }
}

#[test]
fn a_fault_is_at_the_byte_of_the_next_bit() {
    let bytes = [0; 12];
    let mut part = Part::new(&bytes, 100);
    for bit in 0..96 {
        let fault = part.fault("here");
        assert_eq!(
            said(fault),
            format!("here at byte {}", 88 + bit / 8),
            "{bit}"
        );
        part.take(1).unwrap();
    }
    assert_eq!(said(part.take(1).unwrap_err()), format!("{TOO_SHORT} 100"));
}
