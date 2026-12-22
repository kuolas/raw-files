// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::*;
use crate::containers::tiff::FieldType;
use crate::error::ErrorKind;
use crate::testing::{FAR, FailsFar};

/// Where the file of [`file()`] has its directory: past the first cached block, and at
/// no multiple of anything.
const AT: u32 = FAR as u32 + 3;

const KEY: u32 = 0x4433_2211;

const FOUR_SHORTS: Rule<[u32; 4]> = Rule::new(0x7310, &[FieldType::Short]);

/// A file that ends with an encrypted directory of one entry, four SHORTs.
fn file() -> (Vec<u8>, EncryptedIfd) {
    let mut block = vec![1, 0, 0x10, 0x73, 3, 0, 4, 0, 0, 0];
    block.extend((AT + 18).to_le_bytes());
    block.extend([0xFF; 4]);
    block.extend([1, 0, 2, 0, 3, 0, 4, 0]);
    let len = u32::try_from(block.len()).unwrap();
    keystream::apply(KEY, &mut block);
    let mut bytes = vec![0xAA; AT as usize];
    bytes.extend(block);
    let encrypted = EncryptedIfd {
        offset: AT,
        len,
        key: KEY,
        order: ByteOrder::Little,
    };
    (bytes, encrypted)
}

#[test]
fn a_directory_far_into_the_file_gives_its_values() {
    let (bytes, encrypted) = file();
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let read = encrypted.read(&mut src, &Limits::default()).unwrap();
    let mut directory = read.expect("a directory");
    assert_eq!(directory.get(FOUR_SHORTS).unwrap(), Some([1, 2, 3, 4]));
}

#[test]
fn a_reader_failure_while_reading_the_directory_is_an_error() {
    let (bytes, encrypted) = file();
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let failed = encrypted.read(&mut src, &Limits::default());
    assert_eq!(failed.err().unwrap().kind(), ErrorKind::Io);
}

#[test]
fn placed_bytes_read_as_the_end_of_a_file_of_zeros() {
    let mut placed = Placed::new(5, vec![1, 2, 3]);
    assert_eq!(placed.seek(SeekFrom::End(0)).unwrap(), 8);
    assert_eq!(placed.read(&mut [0; 4]).unwrap(), 0);
    assert_eq!(placed.seek(SeekFrom::Start(3)).unwrap(), 3);
    let mut rest = vec![9; 5];
    placed.read_exact(&mut rest).unwrap();
    assert_eq!(rest, [0, 0, 1, 2, 3]);
    assert_eq!(placed.seek(SeekFrom::Current(-2)).unwrap(), 6);
    let mut rest = Vec::new();
    placed.read_to_end(&mut rest).unwrap();
    assert_eq!(rest, [2, 3]);
    // Past the end there is nothing, and before the start no place.
    placed.seek(SeekFrom::Start(u64::MAX)).unwrap();
    assert_eq!(placed.read(&mut [0; 4]).unwrap(), 0);
    assert!(placed.seek(SeekFrom::Current(1)).is_err());
    assert!(placed.seek(SeekFrom::End(-9)).is_err());
}
