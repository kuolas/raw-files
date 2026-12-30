// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::ErrorKind;
use crate::containers::tiff::Form;
use crate::cr3_builder::{BoxBuilder, file, ftyp};
use crate::jpeg_builder::JpegBuilder;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{ORDERS, Order, TiffBuilder};
use std::io::Cursor;

/// The one brand whose boxes the tests read.
const BRANDS: &[Brand] = &[Brand {
    code: *b"test",
    holders: &[],
}];

/// The structure read from the file `bytes`, under the default limits.
fn read(bytes: &[u8]) -> Result<Structure> {
    Structure::read(
        &mut Source::new(Cursor::new(bytes)).unwrap(),
        BRANDS,
        &Limits::default(),
    )
}

/// A TIFF file in byte order `order`, of one IFD that holds one entry,
/// an Orientation.
fn tiff_file(order: Order) -> TiffBuilder {
    let mut builder = TiffBuilder::new(order);
    let ifd = builder.ifd();
    builder.short(ifd, 0x0112, &[1]);
    builder
}

/// The error reading `bytes` gives, which must be `UnknownFormat` with
/// no offset, as its text.
fn unknown(bytes: &[u8]) -> String {
    let err = read(bytes).expect_err("of no container");
    assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
    assert_eq!(err.offset(), None, "{err:?}");
    err.to_string()
}

/// What a file of no container is refused with.
const NO_CONTAINER: &str = "the file does not start as a TIFF, a JPEG or a CR3 file does";

#[test]
fn a_jpeg_file_is_read_as_its_segments() {
    let mut builder = JpegBuilder::new();
    builder.frame(640, 480, 0xC0);
    match read(&builder.build().bytes).unwrap() {
        Structure::Jpeg(segments) => {
            let frame = segments.frame.expect("the frame header");
            assert_eq!((frame.width, frame.height), (640, 480));
        }
        other => panic!("a JPEG file read as {other:?}"),
    }
}

#[test]
fn a_tiff_file_in_either_byte_order_is_read_as_its_tree() {
    for order in ORDERS {
        match read(&tiff_file(order).build().bytes).unwrap() {
            Structure::Tiff(tree) => {
                assert_eq!(tree.len(), 1, "{order:?}");
                assert_eq!(tree.form(), Form::Bits32, "{order:?}");
            }
            other => panic!("a TIFF file read as {other:?}"),
        }
    }
}

#[test]
fn a_tiff_file_of_the_64_bit_form_is_read_as_its_tree() {
    for order in ORDERS {
        let mut builder = TiffBuilder::big(order);
        let ifd = builder.ifd();
        builder.short(ifd, 0x0112, &[1]);
        match read(&builder.build().bytes).unwrap() {
            Structure::Tiff(tree) => assert_eq!(tree.form(), Form::Bits64, "{order:?}"),
            other => panic!("a TIFF file read as {other:?}"),
        }
    }
}

#[test]
fn a_file_built_from_boxes_is_read_as_them_and_no_other_file_gives_any() {
    let bytes = file(&[ftyp(b"test"), BoxBuilder::new(b"moov")]);
    let structure = read(&bytes).unwrap();
    assert!(matches!(&structure, Structure::Boxes(boxes) if boxes.brand == Some(*b"test")));
    assert_eq!(structure.into_boxes().len(), 2);
    // Of a brand that no format reads, it is of the container all the same.
    let other = read(&file(&[ftyp(b"isom"), BoxBuilder::new(b"moov")])).unwrap();
    assert!(matches!(&other, Structure::Boxes(boxes) if boxes.brand == Some(*b"isom")));

    let tiff = read(&tiff_file(Order::Little).build().bytes).unwrap();
    assert!(tiff.into_boxes().is_empty());
    let jpeg = read(&JpegBuilder::new().build().bytes).unwrap();
    assert!(jpeg.into_boxes().is_empty());
}

#[test]
fn a_mark_not_followed_by_42_is_refused_by_the_tiff_header() {
    let mut builder = tiff_file(Order::Big);
    builder.magic(41);
    let text = unknown(&builder.build().bytes);
    assert!(text.contains("not followed by the number 42"), "{text}");
}

#[test]
fn a_byte_order_mark_alone_is_too_short_for_a_tiff_header() {
    for mark in [b"II", b"MM"] {
        let text = unknown(mark);
        assert!(text.contains("too short to hold a TIFF header"), "{text}");
    }
}

#[test]
fn a_file_that_starts_in_no_known_way_is_of_no_container() {
    for bytes in [
        &b""[..],
        b"I",
        &[0xFF],
        &[0xFF, 0xD8],
        &[0xFF, 0xD8, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        b"IM\x2A\x00\x08\x00\x00\x00",
        b"not a tiff",
    ] {
        assert_eq!(unknown(bytes), NO_CONTAINER, "{bytes:02X?}");
    }
}

#[test]
fn a_failing_reader_is_an_io_error() {
    // A JPEG file whose walk reads past `FAR` before its frame header:
    // two comments of 60,000 bytes after SOI.
    let big = vec![0x20; 60_000];
    let mut builder = JpegBuilder::new();
    builder.segment(0xFE, &big).segment(0xFE, &big);
    let jpeg = builder.build().bytes;
    // A TIFF file whose IFD0 lies past `FAR`, behind zeros.
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd = builder.ifd();
    builder
        .short(ifd, 0x0112, &[1])
        .prefix(ifd, &vec![0; usize::try_from(FAR).unwrap()]);
    let tiff = builder.build().bytes;
    for bytes in [jpeg, tiff] {
        assert!(u64::try_from(bytes.len()).unwrap() > FAR);
        let mut src = Source::new(FailsFar(Cursor::new(bytes.clone()))).unwrap();
        let err =
            Structure::read(&mut src, BRANDS, &Limits::default()).expect_err("the reader fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
        // Read without the failure, the same bytes are of a container.
        read(&bytes).unwrap();
    }
}
