// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::containers::tiff::{Block, walk};
use crate::error::ErrorKind;
use crate::formats::testing;
use crate::geometry::Size;
use crate::io::Source;
use crate::preview::PreviewFormat;
use crate::testing::{FAR, FarReads};
use crate::tiff_builder::{LONG, Order, RawValue, TiffBuilder};
use crate::tiff_picture;
use std::io::Cursor;

#[test]
fn the_pictures_lists_of_strips_are_read_once() {
    // A picture of 1 by 2,048 pixels in 2,048 strips, whose two lists,
    // 8 KiB each, lie past the first cached block. IFD0 is asked alone
    // for its picture, then again among the IFDs, as it is not marked
    // as the full-resolution image: the reader serves each list once.
    const ROWS: u32 = 2_048;
    let at = u32::try_from(2 * FAR).unwrap();
    let list = 4 * ROWS;
    let pixels = at + 2 * list;
    for order in [Order::Little, Order::Big] {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = builder.ifd();
        let offsets: Vec<u8> = (0..ROWS)
            .flat_map(|row| order.u32(pixels + 3 * row))
            .collect();
        let lengths: Vec<u8> = (0..ROWS).flat_map(|_| order.u32(3)).collect();
        builder.blob_at(u64::from(at), &offsets);
        builder.blob_at(u64::from(at + list), &lengths);
        builder.blob_at(u64::from(pixels), &vec![0x80; 3 * 2_048]);
        builder
            .long(ifd0, 0x0100, &[1])
            .long(ifd0, 0x0101, &[ROWS])
            .short(ifd0, 0x0102, &[8, 8, 8])
            .short(ifd0, 0x0106, &[2])
            .short(ifd0, 0x0115, &[3])
            .raw(ifd0, 0x0111, LONG, ROWS, RawValue::Offset(at))
            .raw(ifd0, 0x0117, LONG, ROWS, RawValue::Offset(at + list));
        let reader = FarReads {
            inner: Cursor::new(builder.build().bytes),
            far: 2,
        };
        let mut src = Source::new(reader).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let parsed = parse(&mut src, &tree, &Limits::default()).expect("each list read once");
        let shapes: Vec<_> = parsed
            .previews
            .iter()
            .map(|p| (p.format(), p.size()))
            .collect();
        let size = Size {
            width: 1,
            height: ROWS,
        };
        assert_eq!(shapes, [(PreviewFormat::Rgb8, size)], "{order:?}");
    }
}

#[test]
fn parse_refuses_what_the_claim_refuses() {
    // A first IFD of a reduced copy, as a NEF's: no picture.
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = builder.ifd();
    builder.long(ifd0, 0x00FE, &[1]);
    let (mut src, tree) = testing::read(builder.build().bytes);
    assert!(!claims(&mut src, &tree).unwrap());
    let Err(err) = parse(&mut src, &tree, &Limits::default()) else {
        panic!("parsed a tree the claim refuses");
    };
    assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
    assert_eq!(err.to_string(), TIFF_UNCLAIMED);
}

#[test]
fn the_picture_keeps_its_place_against_an_ifd_that_names_its_bytes() {
    // IFD0 marked as the full-resolution image, as an editor marks it,
    // so raw data to the tree; IFD1 names the picture's first bytes as
    // its 80 × 60 thumbnail. One preview of that position: the picture,
    // asked first.
    let mut sample = tiff_picture::sample("DSCompany", "Example");
    let (width, height) = tiff_picture::THUMBNAIL;
    sample
        .builder
        .long(sample.ifd0, 0x00FE, &[0])
        .remove(sample.ifd1, 0x0111)
        .remove(sample.ifd1, 0x0117)
        .long(sample.ifd1, 0x0111, &[tiff_picture::PICTURE_AT])
        .long(sample.ifd1, 0x0117, &[width * height * 3]);
    let (mut src, tree) = testing::read(sample.bytes());
    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    let shapes: Vec<_> = parsed
        .previews
        .iter()
        .map(|p| (p.format(), p.size(), p.byte_range().start))
        .collect();
    let (width, height) = tiff_picture::PICTURE;
    assert_eq!(
        shapes,
        [(
            PreviewFormat::Rgb8,
            Size { width, height },
            u64::from(tiff_picture::PICTURE_AT)
        )]
    );
}
