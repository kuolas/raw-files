// SPDX-License-Identifier: GPL-3.0-or-later

//! The bit reader against the same bits read one by one.

use std::io::Cursor;

use super::*;

/// Bytes with no pattern a reader could fall in step with.
fn bytes(len: u64) -> Vec<u8> {
    (0..len).map(|i| (i * i * 31 + i / 7) as u8).collect()
}

/// Reads all of the strip of `len` bytes at `offset` in takes of `counts`,
/// over and over, and checks each against the bits themselves.
fn read_all(offset: u64, len: u64, counts: &[u32]) {
    let file = bytes(offset + len + 9);
    let bit = |at: u64| u32::from(file[(at / 8) as usize] >> (7 - at % 8) & 1);
    let mut src = Source::new(Cursor::new(&file)).unwrap();
    let mut reader = BitReader::new(&mut src, Strip { offset, len });
    let mut at = offset * 8;
    let end = at + len * 8;
    for &count in counts.iter().cycle() {
        reader.fill().unwrap();
        let left = end - at;
        assert!(u64::from(reader.held()) >= left.min(u64::from(FILLED)));
        assert!(u64::from(reader.held()) <= left);
        if left < u64::from(count) || left == 0 {
            assert_eq!(u64::from(reader.held()), left);
            break;
        }
        let expected = (at..at + u64::from(count)).fold(0, |value, i| value << 1 | bit(i));
        assert_eq!(reader.peek(count), expected, "{count} bits at bit {at}");
        assert_eq!(reader.offset(0), at / 8);
        assert_eq!(reader.take(count), expected);
        at += u64::from(count);
        assert_eq!(reader.offset(count), (at - u64::from(count)) / 8);
    }
}

#[test]
fn every_bit_of_a_strip_is_read_in_order() {
    for len in 0..40 {
        read_all(3, len, &[1]);
        read_all(0, len, &[7, 0, 11, 25, 32, 2]);
    }
}

#[test]
fn a_piece_ends_in_the_middle_of_a_take() {
    // 25 and 8 bits: over a thousand bytes, every place in a byte.
    for extra in [0, 1, 5] {
        read_all(5, PIECE + extra, &[25, 8, 32, 32, 32]);
    }
}

#[test]
fn a_failed_read_is_an_error() {
    let mut src = Source::new(Cursor::new(vec![0; 8])).unwrap();
    // The caller checks the strip; one outside the file reaches the source.
    let mut reader = BitReader::new(&mut src, Strip { offset: 4, len: 8 });
    assert!(reader.fill().is_err());
}
