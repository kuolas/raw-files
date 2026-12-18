// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::ErrorKind;
use crate::options::Options;

/// The bytes of a dataset numbered `number` in record `record`, holding
/// `data`.
fn dataset(record: u8, number: u8, data: &[u8]) -> Vec<u8> {
    let len = u16::try_from(data.len()).unwrap();
    let mut bytes = vec![TAG_MARKER, record, number];
    bytes.extend_from_slice(&len.to_be_bytes());
    bytes.extend_from_slice(data);
    bytes
}

/// The block of `datasets`, one after the other.
fn block(datasets: &[Vec<u8>]) -> Vec<u8> {
    datasets.concat()
}

fn malformed_at(bytes: &[u8]) -> u64 {
    let err = Iim::from_bytes(bytes).expect_err("damage");
    assert_eq!(err.kind(), ErrorKind::Malformed);
    err.offset().expect("an offset")
}

#[test]
fn a_key_is_written_as_iim_writes_it() {
    for (record, number, written) in [
        (2, 0, "2:00"),
        (2, 5, "2:05"),
        (1, 90, "1:90"),
        (2, 120, "2:120"),
        (255, 255, "255:255"),
    ] {
        assert_eq!(IimKey { record, number }.to_string(), written);
    }
}

#[test]
fn keys_order_by_record_then_by_number() {
    let keys = [(1, 90), (1, 120), (2, 5), (2, 25), (2, 120), (3, 0)]
        .map(|(record, number)| IimKey { record, number });
    assert!(keys.windows(2).all(|pair| pair[0] < pair[1]), "{keys:?}");
}

#[test]
fn each_dataset_is_read_in_the_blocks_order() {
    let bytes = block(&[
        dataset(1, 90, &UTF8_DESIGNATION),
        dataset(2, 0, &[0, 4]),
        dataset(2, 25, b"harbor"),
        dataset(2, 120, b""),
        dataset(2, 25, b"sunrise"),
    ]);
    let iim = Iim::from_bytes(&bytes).unwrap();
    let read: Vec<(u8, u8, &[u8])> = iim
        .iter()
        .map(|d| (d.key().record, d.key().number, d.bytes()))
        .collect();
    assert_eq!(
        read,
        [
            (1, 90, &UTF8_DESIGNATION[..]),
            (2, 0, &[0, 4][..]),
            (2, 25, &b"harbor"[..]),
            (2, 120, &b""[..]),
            (2, 25, &b"sunrise"[..]),
        ]
    );
    assert_eq!(iim.len(), 5);
    assert!(!iim.is_empty());
    assert_eq!((&iim).into_iter().count(), 5);
}

#[test]
fn no_bytes_and_padding_alone_are_an_empty_block() {
    for bytes in [&b""[..], b"\0", b"\0\0\0\0"] {
        let iim = Iim::from_bytes(bytes).unwrap();
        assert!(iim.is_empty(), "{bytes:?}");
        assert_eq!(iim, Iim::default());
    }
}

#[test]
fn nul_padding_after_the_last_dataset_ends_the_block() {
    let mut bytes = dataset(2, 5, b"Title");
    let iim = Iim::from_bytes(&bytes).unwrap();
    for padding in 1..=3 {
        bytes.push(0);
        assert_eq!(Iim::from_bytes(&bytes).unwrap(), iim, "{padding}");
    }
}

#[test]
fn a_byte_after_the_padding_is_damage() {
    let mut bytes = dataset(2, 5, b"Title");
    let pad = bytes.len();
    bytes.extend_from_slice(&[0, 0, TAG_MARKER]);
    assert_eq!(malformed_at(&bytes), offset(pad + 2));
}

#[test]
fn a_byte_other_than_the_tag_marker_is_damage() {
    let first = dataset(2, 5, b"Title");
    let mut bytes = first.clone();
    bytes.extend_from_slice(&dataset(2, 25, b"harbor"));
    bytes[first.len()] = 0x1D;
    assert_eq!(malformed_at(&bytes), offset(first.len()));
    // At the start too.
    assert_eq!(malformed_at(b"\x1D\x02\x05\x00\x00"), 0);
}

#[test]
fn an_extended_length_is_damage() {
    // A length with its high bit set: the 15 bits count the bytes of a
    // length that follows, 2 here.
    // Enough bytes follow that a reader taking the length as a standard
    // one, 32,770, would find them all.
    let mut bytes = dataset(2, 5, b"Title");
    let at = bytes.len();
    bytes.extend_from_slice(&[TAG_MARKER, 2, 120, 0x80, 0x02, 0x80, 0x02]);
    bytes.resize(at + HEADER_LEN + 0x8002, b'x');
    assert_eq!(malformed_at(&bytes), offset(at));
}

#[test]
fn a_dataset_one_byte_past_the_end_is_damage() {
    let mut bytes = dataset(2, 5, b"Title");
    let whole = Iim::from_bytes(&bytes).unwrap();
    assert_eq!(whole.len(), 1);
    bytes.pop();
    assert_eq!(malformed_at(&bytes), 0);
    // A header cut short is damage too, wherever it is cut.
    let first = dataset(2, 5, b"Title");
    let second = dataset(2, 25, b"harbor");
    for cut in 1..HEADER_LEN {
        let mut bytes = first.clone();
        bytes.extend_from_slice(&second[..cut]);
        assert_eq!(malformed_at(&bytes), offset(first.len()), "{cut}");
    }
}

#[test]
fn dataset_gives_the_first_and_datasets_gives_every_one() {
    let another_record = IimKey {
        record: 3,
        number: 25,
    };
    let absent = IimKey {
        record: 2,
        number: 26,
    };
    let iim = Iim::default()
        .with_dataset(datasets::KEYWORDS, "harbor")
        .with_dataset(datasets::OBJECT_NAME, "Title")
        .with_dataset(datasets::KEYWORDS, "sunrise")
        .with_dataset(another_record, "another record");
    assert_eq!(iim.dataset(datasets::KEYWORDS), Some(&b"harbor"[..]));
    let every: Vec<&[u8]> = iim.datasets(datasets::KEYWORDS).collect();
    assert_eq!(every, [&b"harbor"[..], &b"sunrise"[..]]);
    assert_eq!(iim.dataset(absent), None);
    assert_eq!(iim.datasets(absent).count(), 0);
    assert_eq!(iim.dataset(another_record), Some(&b"another record"[..]));
}

#[test]
fn a_key_with_its_numbers_swapped_finds_nothing() {
    let iim = Iim::default().with_dataset(
        IimKey {
            record: 2,
            number: 25,
        },
        "harbor",
    );
    let swapped = IimKey {
        record: 25,
        number: 2,
    };
    assert_eq!(iim.dataset(swapped), None);
    assert_eq!(iim.datasets(swapped).count(), 0);
    assert_eq!(iim.dataset(datasets::KEYWORDS), Some(&b"harbor"[..]));
}

#[test]
fn with_dataset_builds_what_from_bytes_reads() {
    let bytes = block(&[dataset(2, 25, b"harbor"), dataset(2, 25, b"sunrise")]);
    let built = Iim::default()
        .with_dataset(datasets::KEYWORDS, b"harbor".to_vec())
        .with_dataset(datasets::KEYWORDS, &b"sunrise"[..]);
    assert_eq!(Iim::from_bytes(&bytes).unwrap(), built);
}

#[test]
fn utf8_is_declared_by_the_escape_sequence_alone() {
    let declared = Iim::default().with_dataset(datasets::CODED_CHARACTER_SET, UTF8_DESIGNATION);
    assert!(declared.is_utf8());
    // None, another sequence, the sequence with more after it, or in
    // another record: none declares UTF-8.
    assert!(!Iim::default().is_utf8());
    assert!(
        !Iim::default()
            .with_dataset(datasets::CODED_CHARACTER_SET, *b"\x1B\x2D\x41")
            .is_utf8()
    );
    assert!(
        !Iim::default()
            .with_dataset(datasets::CODED_CHARACTER_SET, *b"\x1B\x25\x47\0")
            .is_utf8()
    );
    assert!(
        !Iim::default()
            .with_dataset(datasets::CITY, UTF8_DESIGNATION)
            .is_utf8()
    );
    // The first 1:90 stands.
    let first = Iim::default()
        .with_dataset(datasets::CODED_CHARACTER_SET, *b"\x1B\x2D\x41")
        .with_dataset(datasets::CODED_CHARACTER_SET, UTF8_DESIGNATION);
    assert!(!first.is_utf8());
}

#[test]
fn the_dataset_cap_holds_at_the_limit_and_refuses_one_past() {
    let bytes = block(&[
        dataset(2, 25, b"a"),
        dataset(2, 25, b"b"),
        dataset(2, 25, b"c"),
    ]);
    let at_cap = Options::new().with_limits(Limits::default().with_max_iim_datasets(3));
    assert_eq!(at_cap.iim_from_bytes(&bytes).unwrap().len(), 3);
    let below = Options::new().with_limits(Limits::default().with_max_iim_datasets(2));
    let err = below.iim_from_bytes(&bytes).expect_err("over the cap");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    // The third dataset, which crosses the cap, starts at 12.
    assert_eq!(err.offset(), Some(12));
    // Padding is no dataset.
    let mut padded = bytes.clone();
    padded.extend_from_slice(&[0; 4]);
    assert_eq!(at_cap.iim_from_bytes(&padded).unwrap().len(), 3);
}

#[test]
fn the_default_cap_is_a_thousand_datasets() {
    let one = dataset(2, 25, b"k");
    let bytes: Vec<u8> = one.repeat(1_000);
    assert_eq!(Iim::from_bytes(&bytes).unwrap().len(), 1_000);
    let bytes: Vec<u8> = one.repeat(1_001);
    let err = Iim::from_bytes(&bytes).expect_err("over the cap");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
}

#[test]
fn a_dataset_of_the_longest_standard_length_is_read() {
    let data = vec![b'x'; 0x7FFF];
    let bytes = dataset(2, 120, &data);
    let iim = Iim::from_bytes(&bytes).unwrap();
    assert_eq!(
        iim.dataset(datasets::CAPTION_ABSTRACT).map(<[u8]>::len),
        Some(0x7FFF)
    );
}
