// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn the_spot_values_of_the_notes_decipher_as_they_give() {
    // ARW notes, section 4: plain 2 and 3 are stored as 8 and 27, and
    // stored 231, 234, 205, 138 and 112 are plain 9, 12, 13, 15, 16.
    assert_eq!(encipher(&[2, 3]), [8, 27]);
    let mut record = [8, 27, 231, 234, 205, 138, 112];
    decipher(&mut record);
    assert_eq!(record, [2, 3, 9, 12, 13, 15, 16]);
    // The 0x9400 "version" 0xD0 is plain 88.
    let mut version = [0xD0];
    decipher(&mut version);
    assert_eq!(version, [88]);
}

#[test]
fn every_byte_deciphers_to_the_byte_it_was_enciphered_from() {
    let plain: Vec<u8> = (0..=u8::MAX).collect();
    let mut record = encipher(&plain);
    // Every stored byte is a different one: the rule is a permutation.
    let mut sorted = record.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, plain);
    decipher(&mut record);
    assert_eq!(record, plain);
}

#[test]
fn sixteen_bytes_are_their_own_cipher() {
    let fixed: Vec<u8> = (0..=u8::MAX).filter(|&b| stored(b) == b).collect();
    // ARW notes, section 4: 0, 1 or 82 modulo 83, and 249 to 255.
    assert_eq!(
        fixed,
        [
            0, 1, 82, 83, 84, 165, 166, 167, 248, 249, 250, 251, 252, 253, 254, 255
        ]
    );
}

#[test]
fn the_enciphered_records_are_the_ones_the_notes_list() {
    let listed: Vec<u16> = (0..=u16::MAX).filter(|&tag| is_enciphered(tag)).collect();
    assert_eq!(
        listed,
        [
            0x2010, 0x900B, 0x9050, 0x9400, 0x9401, 0x9402, 0x9403, 0x9404, 0x9405, 0x9406, 0x940A,
            0x940C, 0x940E, 0x9416,
        ]
    );
}
