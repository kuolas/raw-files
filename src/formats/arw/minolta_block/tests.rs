// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::*;
use crate::error::ErrorKind;
use crate::testing::{FAR, FailsFar};

/// Where the block lies in the files here: past the first cached block.
const AT: u64 = FAR + 3;

/// A record: its name, its length and its bytes.
fn record(name: &[u8; 3], bytes: &[u8]) -> Vec<u8> {
    let mut record = vec![0];
    record.extend(name);
    record.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    record.extend(bytes);
    record
}

/// The size record of the DSLR-A100's block.
fn size() -> Vec<u8> {
    let mut size = b"21870002".to_vec();
    size.extend([0x30, 0x0A, 0x28, 0x0F, 0x20, 0x0A, 0x20, 0x0F]);
    size.extend([0x10, 0x0C, 0x52, 1, 1, 0, 0, 0]);
    record(b"PRD", &size)
}

/// Its gains.
fn gains() -> Vec<u8> {
    record(b"WBG", &[2, 2, 2, 2, 0x91, 1, 0, 1, 0, 1, 0x3E, 2])
}

/// A settings record of `len` bytes, with the number 10,039,268 in the four
/// from byte 80 on.
fn settings(len: usize) -> Vec<u8> {
    let mut settings = vec![0; len];
    settings[80..84].copy_from_slice(&10_039_268_u32.to_le_bytes());
    record(b"RIF", &settings)
}

/// The block of `records`, whose head gives `len` for their length.
fn block(records: &[Vec<u8>], len: usize) -> Vec<u8> {
    let mut block = MARK.to_vec();
    block.extend(u32::try_from(len).unwrap().to_le_bytes());
    block.extend(records.concat());
    block
}

/// The same, with the length they have.
fn sound(records: &[Vec<u8>]) -> Vec<u8> {
    block(records, records.concat().len())
}

/// What is read of a file that ends with `block`.
fn read(block: &[u8]) -> Option<MinoltaBlock> {
    let mut bytes = vec![0xAA; AT as usize];
    bytes.extend(block);
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    MinoltaBlock::read(&mut src, AT).unwrap()
}

#[test]
fn the_records_give_their_numbers_in_any_order() {
    let expected = MinoltaBlock {
        sensor: Size {
            width: 3880,
            height: 2608,
        },
        bit_depth: 12,
        pattern: 0,
        white_balance: Some([401, 256, 256, 574]),
        data_len: Some(10_039_268),
    };
    let other = record(b"TTW", &[9; 5]);
    let records = [size(), gains(), settings(84), other];
    assert_eq!(read(&sound(&records)), Some(expected.clone()));
    let mut reversed = records;
    reversed.reverse();
    assert_eq!(read(&sound(&reversed)), Some(expected));
}

#[test]
fn a_record_that_is_missing_costs_its_own_numbers() {
    let alone = read(&sound(&[size()])).unwrap();
    assert_eq!((alone.white_balance, alone.data_len), (None, None));
    // The later bodies' settings have another number at that place.
    let longer = read(&sound(&[size(), settings(116)])).unwrap();
    assert_eq!(longer.data_len, None);
}

#[test]
fn a_block_that_does_not_hold_together_gives_nothing() {
    let records = [size(), gains()];
    let len = records.concat().len();
    let whole = sound(&records);
    let mut marked = whole.clone();
    marked[3] = b'M';
    let mut short = size();
    short.truncate(4 + 4 + 23);
    short[4] = 23;
    let most = usize::try_from(MOST_BYTES).unwrap();
    for (what, bytes) in [
        ("no size", sound(&[gains()])),
        ("a size record too short", sound(&[short])),
        ("another mark", marked),
        ("a length that cuts a record", block(&records, len - 1)),
        ("a length past the file", block(&records, len + 1)),
        ("no length", MARK.to_vec()),
        ("nothing", Vec::new()),
        (
            "too long",
            sound(&[size(), record(b"TTW", &vec![0; most - 39])]),
        ),
    ] {
        assert_eq!(read(&bytes), None, "{what}");
    }
    // The size takes 32 bytes, and the head of the other record 8.
    let longest = sound(&[size(), record(b"TTW", &vec![0; most - 40])]);
    assert!(read(&longest).is_some());
    // Cut at any byte, it gives nothing and does not panic.
    for end in 0..whole.len() {
        assert_eq!(read(&whole[..end]), None, "{end}");
    }
}

#[test]
fn a_reader_failure_is_an_error() {
    let mut bytes = vec![0xAA; AT as usize];
    bytes.extend(sound(&[size()]));
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let failed = MinoltaBlock::read(&mut src, AT);
    assert_eq!(failed.err().unwrap().kind(), ErrorKind::Io);
}
