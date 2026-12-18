// SPDX-License-Identifier: GPL-3.0-or-later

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
