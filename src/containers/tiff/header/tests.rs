// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::ErrorKind;
use crate::tiff_builder::{IfdId, ORDERS, Order, TiffBuilder};
use std::io::{self, Cursor, SeekFrom};

/// Reads the header of the file `bytes`, at byte 0.
fn parse(bytes: &[u8]) -> Result<Header> {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let block = Block::file(src.len());
    parse_header(&mut src, &block)
}

fn assert_unknown_format(bytes: &[u8]) -> Error {
    let err = parse(bytes).expect_err("not a TIFF header");
    assert_eq!(
        err.kind(),
        ErrorKind::UnknownFormat,
        "{err:?} for {bytes:02X?}"
    );
    assert_eq!(err.offset(), None, "{err:?}");
    err
}

/// A file with one IFD that holds one entry, and that IFD.
fn one_ifd(order: Order) -> (TiffBuilder, IfdId) {
    let mut builder = TiffBuilder::new(order);
    let ifd = builder.ifd();
    builder.short(ifd, 0x0112, &[1]);
    (builder, ifd)
}

#[test]
fn reads_both_byte_orders() {
    for (order, expected) in [
        (Order::Little, ByteOrder::Little),
        (Order::Big, ByteOrder::Big),
    ] {
        let (mut builder, _) = one_ifd(order);
        // An offset whose four bytes all differ, so that reading it in
        // the wrong order would show.
        builder.ifd0_offset(Some(0x0102_0304));
        let built = builder.build();
        let header = parse(&built.bytes).unwrap();
        assert_eq!(
            header,
            Header {
                order: expected,
                form: Form::Bits32,
                ifd0: 0x0102_0304
            }
        );
    }
}

#[test]
fn reads_a_header_at_an_offset_in_both_byte_orders() {
    for (order, expected) in [
        (Order::Little, ByteOrder::Little),
        (Order::Big, ByteOrder::Big),
    ] {
        let (mut builder, _) = one_ifd(order);
        builder.ifd0_offset(Some(0x0102_0304));
        // Ten bytes before the header, as a Nikon MakerNote has, the
        // first two of them a byte-order mark of the other order, so
        // that reading at the wrong position would show.
        let mut bytes = b"MMII\0\0\x02\x11\0\0".to_vec();
        bytes.extend_from_slice(&builder.build().bytes);
        let len = u64::try_from(bytes.len()).unwrap();
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let header = parse_header(&mut src, &Block::new(10, 10..len)).unwrap();
        assert_eq!(
            header,
            Header {
                order: expected,
                form: Form::Bits32,
                ifd0: 0x0102_0304
            },
            "{order:?}"
        );
    }
}

#[test]
fn a_header_must_lie_inside_its_block_and_the_file() {
    // A header 10 bytes in, and the file going on 10 bytes past it, so
    // that the block, not the file, is what refuses.
    let built = one_ifd(Order::Little).0.build();
    let mut bytes = vec![0; 10];
    bytes.extend_from_slice(&built.bytes[..8]);
    bytes.extend_from_slice(&[0; 10]);
    let mut src = Source::new(Cursor::new(bytes)).unwrap();

    // Ending exactly at the block's end; with bounds that run past the
    // end of the file, which the header does not reach.
    for bounds in [10..18, 0..1000] {
        parse_header(&mut src, &Block::new(10, bounds.clone()))
            .unwrap_or_else(|err| panic!("{bounds:?}: {err:?}"));
    }
    // One byte past the block's end; starting before the block; and at
    // the largest offset, where its end overflows.
    for block in [
        Block::new(10, 10..17),
        Block::new(10, 11..28),
        Block::new(u64::MAX, 0..u64::MAX),
    ] {
        let err = parse_header(&mut src, &block).expect_err("no room for a header");
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{block:?}: {err:?}");
        assert_eq!(err.offset(), None, "{block:?}: {err:?}");
    }

    // A file that ends one byte into the header's IFD0 offset, inside
    // bounds that run past it: the end of the file refuses it all the
    // same, as not a TIFF structure.
    let mut bytes = vec![0; 10];
    bytes.extend_from_slice(&built.bytes[..7]);
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let err = parse_header(&mut src, &Block::new(10, 0..1000)).expect_err("no room");
    assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
    assert_eq!(err.offset(), None, "{err:?}");
}

#[test]
fn ifd0_is_where_the_header_says() {
    for order in ORDERS {
        let (mut builder, ifd) = one_ifd(order);
        let built = builder.build();
        let ifd0 = built.ifd_offset(ifd);
        assert_eq!(parse(&built.bytes).unwrap().ifd0, ifd0);

        // Not validated here: zero and past the end come back as they are.
        for offset in [0, u32::MAX] {
            builder.ifd0_offset(Some(offset));
            assert_eq!(
                parse(&builder.build().bytes).unwrap().ifd0,
                u64::from(offset)
            );
        }
    }
}

#[test]
fn a_bad_byte_order_mark_is_not_a_tiff_file() {
    for mark in [*b"XX", *b"IM", *b"MI", *b"ii", [0, 0]] {
        let (mut builder, _) = one_ifd(Order::Little);
        builder.mark(mark);
        assert_unknown_format(&builder.build().bytes);
    }
}

#[test]
fn a_magic_other_than_42_is_not_a_tiff_file() {
    for order in ORDERS {
        for magic in [0, 41, 0x2A00, u16::MAX] {
            let (mut builder, _) = one_ifd(order);
            builder.magic(magic);
            assert_unknown_format(&builder.build().bytes);
        }
    }
}

/// The file of [`one_ifd`] in the 64-bit form.
fn one_big_ifd(order: Order) -> TiffBuilder {
    let mut builder = TiffBuilder::big(order);
    let ifd = builder.ifd();
    builder.short(ifd, 0x0112, &[1]);
    builder
}

/// The header of a whole file, of either form.
fn parse_file(bytes: &[u8]) -> Result<Header> {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let block = Block::file(src.len());
    parse_file_header(&mut src, &block)
}

#[test]
fn a_structure_inside_a_file_has_no_64_bit_form() {
    for order in ORDERS {
        let err = assert_unknown_format(&one_big_ifd(order).build().bytes);
        assert!(err.to_string().contains("BigTIFF"), "{err}");
    }
}

#[test]
fn a_files_own_header_has_either_form() {
    for (order, expected) in [
        (Order::Little, ByteOrder::Little),
        (Order::Big, ByteOrder::Big),
    ] {
        // Eight bytes that all differ, so that another order or width shows.
        let mut builder = one_big_ifd(order);
        builder.ifd0_offset8(0x0102_0304_0506_0708);
        assert_eq!(
            parse_file(&builder.build().bytes).unwrap(),
            Header {
                order: expected,
                form: Form::Bits64,
                ifd0: 0x0102_0304_0506_0708
            }
        );
        let small = one_ifd(order).0.build().bytes;
        assert_eq!(parse_file(&small).unwrap(), parse(&small).unwrap());
    }
}

#[test]
fn a_64_bit_header_says_that_offsets_take_eight_bytes() {
    for order in ORDERS {
        for numbers in [[4, 0], [16, 0], [0, 8], [8, 1], [0x0800, 0]] {
            let mut builder = one_big_ifd(order);
            builder.offset_size(numbers);
            let err = parse_file(&builder.build().bytes).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{numbers:?} {err}");
        }
        // Its 16 bytes are enough, and must all be there.
        let built = one_big_ifd(order).build();
        for len in 0..16 {
            let err = parse_file(&built.truncated(len)).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{len} {err}");
        }
        parse_file(&built.truncated(16)).unwrap();
    }
}

#[test]
fn a_file_shorter_than_the_header_is_not_a_tiff_file() {
    for order in ORDERS {
        let built = one_ifd(order).0.build();
        for len in 0..8 {
            assert_unknown_format(&built.truncated(len));
        }
        // Eight bytes are enough: the header does not need IFD0.
        parse(&built.truncated(8)).unwrap();
    }
}

#[test]
fn a_jpeg_is_not_a_tiff_file() {
    let jpeg = [
        0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x10, b'E', b'x', b'i', b'f', 0, 0, b'I', b'I', 42, 0,
    ];
    assert_unknown_format(&jpeg);
}

/// A reader that seeks, so that the source can be created, but fails
/// every read.
struct Unreadable;

impl Read for Unreadable {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    }
}

impl Seek for Unreadable {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        Ok(100)
    }
}

#[test]
fn a_reader_error_stays_an_io_error() {
    let mut src = Source::new(Unreadable).unwrap();
    let err = parse_header(&mut src, &Block::file(100)).expect_err("the read fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
}
