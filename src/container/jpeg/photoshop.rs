// SPDX-License-Identifier: MIT OR Apache-2.0

//! Photoshop's image resources: the list in which Photoshop and the editors
//! after it keep, among much else, the IIM block.
//!
//! A JPEG file holds the list in its APP13 segments whose payload starts
//! with `Photoshop 3.0` and a NUL; a TIFF-based file, as the value of
//! IFD0's tag 0x8649 (XMP Part 3, §3.1.3, p. 66). raw-files reads one
//! resource of the list, 1028, the IIM block, and walks past the others:
//! thumbnails, print settings, slices and the rest are not metadata it
//! gives.
//!
//! Each resource is (Table 33, p. 66):
//!
//! - a type of four bytes, `8BIM` for the resources described there;
//! - its number, two bytes, most significant first;
//! - a name, a Pascal string: a byte of length, then that many bytes;
//! - the length of its data, four bytes, most significant first;
//! - the data.
//!
//! The name and the data are each followed by a NUL where needed to make
//! their length even, counted from the start of the list (p. 67). The XMP
//! and IPTC notes describe where the list lies and the files that repeat
//! it (`docs/formats/xmp-and-iptc.md`, sections 2 and 9).

use std::ops::Range;

use crate::error::{Error, Result};

/// The type of every resource Photoshop writes, and the only one whose
/// numbers raw-files reads (XMP Part 3, Table 33, p. 66). Part 3 asks
/// readers to tolerate others (Table 19, p. 39), so a resource of another
/// type is walked past.
const TYPE: &[u8; 4] = b"8BIM";

/// The number of the resource that holds the IIM block (XMP Part 3,
/// §3.1.4 and Table 36, p. 68).
const IPTC_RESOURCE: u16 = 1028;

/// Where in `resources`, a list of Photoshop's image resources, the data
/// of the first resource 1028 of type `8BIM` lies; `None` when the list
/// holds none.
///
/// The first stands, as for every repeated segment and resource: a JPEG
/// whose APP13 segments each hold a whole list, as 11 measured files do,
/// gives the first segment's block. The walk stops there, so damage after
/// it costs nothing. NUL bytes after the last resource end the list, as
/// padding.
///
/// # Errors
///
/// `Malformed`, with the offset in `resources` where the resource starts,
/// when a resource before the first 1028 runs past the end of the list,
/// or bytes other than NUL stand where a resource should start but are
/// too few to hold one. The walk cannot find what lies past such damage.
pub(crate) fn iptc_block(resources: &[u8]) -> Result<Option<Range<usize>>> {
    // Where the NUL padding after the last resource starts, found once: a
    // resource that starts there or later is padding. Looking for it at
    // each resource would scan to the end each time, which a list of
    // empty resources of type 0000 would make quadratic.
    let end = resources
        .iter()
        .rposition(|&b| b != 0)
        .map_or(0, |last| last + 1);
    let mut at = 0;
    while at < end {
        let rest = &resources[at..];
        let damage = || {
            Error::malformed(
                "a Photoshop image resource runs past the end of the list",
                u64::try_from(at).unwrap_or(u64::MAX),
            )
        };
        // The type, the number and the name's length byte.
        let Some((&[t0, t1, t2, t3, n0, n1, name_len], _)) = rest.split_first_chunk::<7>() else {
            return Err(damage());
        };
        // The name's length byte and the name, after the type and the
        // number, padded to an even length.
        let name_end = even(7 + usize::from(name_len)).ok_or_else(damage)?;
        let size_end = name_end.checked_add(4).ok_or_else(damage)?;
        let Some(&[s0, s1, s2, s3]) = rest.get(name_end..size_end) else {
            return Err(damage());
        };
        let size = usize::try_from(u32::from_be_bytes([s0, s1, s2, s3])).map_err(|_| damage())?;
        let data_end = size_end.checked_add(size).ok_or_else(damage)?;
        if data_end > rest.len() {
            return Err(damage());
        }
        if [t0, t1, t2, t3] == *TYPE && u16::from_be_bytes([n0, n1]) == IPTC_RESOURCE {
            return Ok(Some(at + size_end..at + data_end));
        }
        // The data, padded to an even length; a list may end without the
        // last pad.
        at = match even(data_end) {
            Some(next) => at.saturating_add(next),
            None => break,
        };
    }
    Ok(None)
}

/// `len` rounded up to an even number; `None` when that overflows.
fn even(len: usize) -> Option<usize> {
    len.checked_add(len % 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorKind;

    /// The bytes of a resource of type `kind`, numbered `number`, named
    /// `name`, holding `data`, each padded as Photoshop pads them.
    fn resource_of(kind: &[u8; 4], number: u16, name: &[u8], data: &[u8]) -> Vec<u8> {
        let mut bytes = kind.to_vec();
        bytes.extend_from_slice(&number.to_be_bytes());
        bytes.push(u8::try_from(name.len()).unwrap());
        bytes.extend_from_slice(name);
        if bytes.len() % 2 == 1 {
            bytes.push(0);
        }
        bytes.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
        bytes.extend_from_slice(data);
        if data.len() % 2 == 1 {
            bytes.push(0);
        }
        bytes
    }

    fn resource(number: u16, name: &[u8], data: &[u8]) -> Vec<u8> {
        resource_of(TYPE, number, name, data)
    }

    /// The data of the IIM block `resources` hold, found by the walk.
    fn block(resources: &[u8]) -> Option<&[u8]> {
        iptc_block(resources)
            .expect("no damage")
            .map(|range| &resources[range])
    }

    fn malformed_at(resources: &[u8]) -> u64 {
        let err = iptc_block(resources).expect_err("damage");
        assert_eq!(err.kind(), ErrorKind::Malformed);
        err.offset().expect("an offset")
    }

    #[test]
    fn the_block_is_found_among_other_resources() {
        let list = [
            resource(1005, b"", &[0; 16]),
            resource(IPTC_RESOURCE, b"", b"\x1C\x02\x05\x00\x01T"),
            resource(1061, b"", &[0xAB; 16]),
        ]
        .concat();
        assert_eq!(block(&list), Some(&b"\x1C\x02\x05\x00\x01T"[..]));
    }

    #[test]
    fn names_of_odd_and_even_length_and_data_of_odd_length_are_padded() {
        // A name of one byte takes two with its length byte, and no pad; a
        // name of two bytes takes three, and a pad. Data of odd length is
        // followed by a pad.
        for name in [&b""[..], b"a", b"ab", b"abc"] {
            for size in [0, 1, 2, 7] {
                let list = [
                    resource(1005, name, &vec![0xEE; size]),
                    resource(IPTC_RESOURCE, name, b"iim"),
                ]
                .concat();
                assert_eq!(
                    block(&list),
                    Some(&b"iim"[..]),
                    "name {name:?}, size {size}"
                );
            }
        }
    }

    #[test]
    fn a_list_without_the_block_gives_none() {
        let list = [resource(1005, b"", &[0; 16]), resource(1061, b"", &[1; 16])].concat();
        assert_eq!(block(&list), None);
        assert_eq!(block(b""), None);
        assert_eq!(block(&[0; 6]), None);
    }

    #[test]
    fn the_first_block_stands() {
        let list = [
            resource(IPTC_RESOURCE, b"", b"first"),
            resource(IPTC_RESOURCE, b"", b"second"),
        ]
        .concat();
        assert_eq!(block(&list), Some(&b"first"[..]));
    }

    #[test]
    fn a_resource_of_another_type_is_walked_past() {
        let list = [
            resource_of(b"MeSa", IPTC_RESOURCE, b"", b"not iim"),
            resource(IPTC_RESOURCE, b"", b"iim"),
        ]
        .concat();
        assert_eq!(block(&list), Some(&b"iim"[..]));
    }

    #[test]
    fn the_last_pad_may_be_missing() {
        let mut list = resource(1005, b"", b"odd");
        assert_eq!(list.pop(), Some(0));
        assert_eq!(block(&list), None);
        // The block itself, last and unpadded.
        let mut list = [
            resource(1005, b"", &[0; 4]),
            resource(IPTC_RESOURCE, b"", b"iim"),
        ]
        .concat();
        assert_eq!(list.pop(), Some(0));
        assert_eq!(block(&list), Some(&b"iim"[..]));
    }

    #[test]
    fn nul_padding_after_the_last_resource_ends_the_list() {
        let mut list = resource(1005, b"", &[0; 4]);
        list.extend_from_slice(&[0; 5]);
        assert_eq!(block(&list), None);
    }

    #[test]
    fn a_resource_past_the_end_before_the_block_is_damage() {
        let first = resource(1005, b"name", &[0; 8]);
        let list = [first.clone(), resource(IPTC_RESOURCE, b"", b"iim")].concat();
        // The second resource cut anywhere in its header or its data; a cut
        // of one byte drops only its last pad, which a list may lack.
        for cut in 2..list.len() - first.len() {
            let cut_list = &list[..list.len() - cut];
            assert_eq!(
                malformed_at(cut_list),
                u64::try_from(first.len()).unwrap(),
                "{cut}"
            );
        }
        // The first resource's size past the end hides the block.
        let mut hidden = list.clone();
        hidden[first.len() - 8 - 4..first.len() - 8].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(malformed_at(&hidden), 0);
        // A few stray bytes where a resource should start.
        let mut stray = resource(1005, b"", &[0; 4]);
        let at = stray.len();
        stray.extend_from_slice(b"8B");
        assert_eq!(malformed_at(&stray), u64::try_from(at).unwrap());
    }

    #[test]
    fn a_long_list_of_empty_resources_is_walked_in_linear_time() {
        // Resources of type 0000, number 0, no name and no data, 12 bytes
        // each, all NUL, then one byte that is not: a walk that looked
        // for padding by scanning to the end at each resource would take
        // minutes over a megabyte, the cap on one value.
        let mut list = vec![0; 1024 * 1024];
        list.push(1);
        let start = std::time::Instant::now();
        let err = iptc_block(&list).expect_err("the last byte is damage");
        assert_eq!(err.kind(), ErrorKind::Malformed);
        assert!(
            start.elapsed() < std::time::Duration::from_secs(5),
            "{:?}",
            start.elapsed()
        );
    }

    #[test]
    fn damage_after_the_block_costs_nothing() {
        let mut list = resource(IPTC_RESOURCE, b"", b"iim");
        list.extend_from_slice(b"8BIM\x04");
        assert_eq!(block(&list), Some(&b"iim"[..]));
    }
}
