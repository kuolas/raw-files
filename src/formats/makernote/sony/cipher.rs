// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sony's substitution cipher, and the MakerNote records it enciphers.
//!
//! Sony hides the bytes of some MakerNote records, such as 0x9050, which
//! holds the shutter count. A TIFF reader sees each as a plain UNDEFINED
//! entry. Each byte is enciphered on its own, whatever its place: a byte
//! b from 0 to 248 is stored as b³ mod 249, and a byte from 249 to 255 as
//! it is. There is no key and no state.
//!
//! Cubing is a permutation of 0 to 248. 249 is 3 × 83, and cubing permutes
//! the residues modulo 3 and modulo 83, since 3 does not divide 82. So
//! every stored byte has one plain byte. [`decipher`] looks it up in a
//! table that a `const fn` builds from the rule when the crate is
//! compiled: no table of the cipher is written in the source
//! ([ADR025](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).
//!
//! The ARW notes state the rule, why it can be inverted, and the values
//! the tests check
//! (`docs/formats/arw/makernote-and-metadata.md`, section 4). Sixteen
//! bytes are their own cipher, so a deciphered record can still show
//! bytes that look plain. Files that ExifTool 9.04 to 9.10 rewrote have
//! their records enciphered twice. Deciphered once, they are still
//! enciphered, and nothing here tells them apart.

/// Whether the MakerNote entry of tag `tag` is a record Sony enciphers:
/// 0x2010, 0x900B, 0x9050, 0x9400 to 0x9406, 0x940A, 0x940C, 0x940E or
/// 0x9416.
///
/// They are the records the ARW notes give as enciphered, each known to
/// be or assumed to be by the published documentation, and deciphered on
/// every file measured (section 4). Other 0x94xx tags are not listed: no
/// documentation gives what they hold.
pub(in crate::formats) fn is_enciphered(tag: u16) -> bool {
    matches!(
        tag,
        0x2010 | 0x900B | 0x9050 | 0x9400..=0x9406 | 0x940A | 0x940C | 0x940E | 0x9416
    )
}

/// Deciphers `record`, the bytes of an enciphered record, in place.
pub(in crate::formats) fn decipher(record: &mut [u8]) {
    for byte in record {
        *byte = INVERSE[usize::from(*byte)];
    }
}

/// Enciphers `plain` by the rule, as a camera writes a record.
#[cfg(test)]
pub(super) fn encipher(plain: &[u8]) -> Vec<u8> {
    plain.iter().map(|&b| stored(b)).collect()
}

/// Deciphers `data` as one record, and checks that enciphering it again
/// by the rule gives `data` back: the fuzz target's Sony part.
#[cfg(any(test, fuzzing))]
pub(in crate::formats) fn fuzz(data: &[u8]) {
    let mut record = data.to_vec();
    decipher(&mut record);
    let again: Vec<u8> = record.iter().map(|&b| stored(b)).collect();
    assert_eq!(again, data, "enciphering a deciphered record gives it back");
}

/// The plain byte of each stored byte, by the stored byte.
static INVERSE: [u8; 256] = inverse();

/// The cipher's inverse, built from the rule: each plain byte b is set at
/// the place of the byte it is stored as.
const fn inverse() -> [u8; 256] {
    let mut table = [0; 256];
    let mut plain: u8 = 0;
    loop {
        table[stored(plain) as usize] = plain;
        if plain == u8::MAX {
            return table;
        }
        plain += 1;
    }
}

/// The byte `plain` is stored as: its cube modulo 249 below 249, itself
/// from 249 on.
const fn stored(plain: u8) -> u8 {
    if plain >= 249 {
        return plain;
    }
    let b = plain as u32;
    // Below 249, so the cube is below 2^24 and the remainder below 249.
    (b * b * b % 249) as u8
}

#[cfg(test)]
mod tests {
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
                0x2010, 0x900B, 0x9050, 0x9400, 0x9401, 0x9402, 0x9403, 0x9404, 0x9405, 0x9406,
                0x940A, 0x940C, 0x940E, 0x9416,
            ]
        );
    }
}
