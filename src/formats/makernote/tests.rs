// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::containers::tiff::walk;
use crate::formats::testing::{Src, byte_order};
use crate::tiff_builder::{ASCII, Built, IfdId, ORDERS, Order, RawValue, TiffBuilder, UNDEFINED};
use std::io::Cursor;

// Tags that mean nothing here, for entries the tests read back by tag.
const FIRST: u16 = 0x0101;
const SECOND: u16 = 0x0102;

/// The four SHORTs of the MakerNote IFD's second entry, stored out of
/// line, so that reading them back takes an offset counted from the
/// right base.
const SHORTS: [u16; 4] = [10, 20, 30, 40];

/// A header of 12 bytes before a MakerNote IFD, as Sony's `SONY DSC`
/// header is.
const HEADER: &[u8; 12] = b"SONY DSC \0\0\0";

/// Where the tests of a TIFF structure inside a larger file place its
/// header, as a JPEG file holds the structure of its Exif segment.
const POS: u64 = 1000;

/// A TIFF structure in byte order `order`, as a builder: IFD0 points at
/// an Exif IFD, which holds ExifVersion; and the Exif IFD.
fn structure(order: Order) -> (TiffBuilder, IfdId) {
    let mut builder = TiffBuilder::new(order);
    let ifd0 = builder.ifd();
    let exif = builder.ifd();
    builder.exif(ifd0, exif);
    builder.undefined(exif, 0x9000, b"0231");
    (builder, exif)
}

/// A TIFF structure in byte order `order` whose MakerNote is an IFD
/// after `prefix`, holding a SHORT under [`FIRST`], which the entry
/// holds, and [`SHORTS`] under [`SECOND`]; the structure, and the
/// MakerNote IFD.
fn with_makernote(order: Order, prefix: &[u8]) -> (Built, IfdId) {
    let (mut builder, exif) = structure(order);
    let makernote = builder.ifd();
    builder
        .prefix(makernote, prefix)
        .short(makernote, FIRST, &[7])
        .short(makernote, SECOND, &SHORTS);
    builder.undefined_ifd(exif, MAKER_NOTE, makernote);
    (builder.build(), makernote)
}

/// The structure `bytes` at position `pos` of a larger file, after
/// `pos` NULs, read into a source and walked with its header at `pos`
/// as the base and the bytes from there as the bounds, as a JPEG
/// file's Exif segment is.
fn opened_at(bytes: &[u8], pos: u64) -> (Src, Tree) {
    let mut file = vec![0; usize::try_from(pos).unwrap()];
    file.extend_from_slice(bytes);
    let mut src = Source::new(Cursor::new(file)).unwrap();
    let block = Block::new(pos, pos..src.len());
    let tree = walk(&mut src, &block, &Limits::default()).unwrap();
    (src, tree)
}

#[test]
fn the_block_is_the_value_of_the_exif_ifds_makernote() {
    for order in ORDERS {
        for pos in [0, POS] {
            let (built, ifd) = with_makernote(order, HEADER);
            let (mut src, tree) = opened_at(&built.bytes, pos);
            let block = MakerNoteBlock::find(&tree).expect("a block");
            let range = built.ifd_block(ifd);
            let label = format!("{order:?}, {pos}");
            assert_eq!(
                block.range(),
                &(pos + range.start..pos + range.end),
                "{label}"
            );
            assert_eq!(block.link, (Directory::Exif, MAKER_NOTE), "{label}");
            assert_eq!(block.first_bytes(&mut src, 12).unwrap(), HEADER, "{label}");
            assert_eq!(block.first_bytes(&mut src, 4).unwrap(), b"SONY");
        }
    }
}

#[test]
fn the_first_bytes_stop_at_the_blocks_end() {
    for order in ORDERS {
        let (mut builder, exif) = structure(order);
        let blob = builder.blob(b"12345");
        builder.undefined_blob(exif, MAKER_NOTE, blob);
        let (mut src, tree) = opened_at(&builder.build().bytes, 0);
        let block = MakerNoteBlock::find(&tree).expect("a block");
        assert_eq!(block.first_bytes(&mut src, 12).unwrap(), b"12345");
        assert_eq!(block.first_bytes(&mut src, 5).unwrap(), b"12345");
        assert_eq!(block.first_bytes(&mut src, 0).unwrap(), b"");
    }
}

#[test]
fn a_file_without_a_makernote_of_bytes_has_no_block() {
    for order in ORDERS {
        // No Exif IFD, a MakerNote in IFD0 instead.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = builder.ifd();
        let blob = builder.blob(b"12345");
        builder.undefined_blob(ifd0, MAKER_NOTE, blob);
        let (_, tree) = opened_at(&builder.build().bytes, 0);
        assert!(MakerNoteBlock::find(&tree).is_none(), "{order:?}");

        // An Exif IFD without a MakerNote.
        let (builder, _) = structure(order);
        let (_, tree) = opened_at(&builder.build().bytes, 0);
        assert!(MakerNoteBlock::find(&tree).is_none(), "{order:?}");

        // A MakerNote of text, and one held in its entry: entries the
        // walk keeps, but whose values are not bytes stored out of line.
        // Offsets written into entries move nothing, so a copy with a
        // stand-in one gives where the text lies.
        let (mut text, exif) = structure(order);
        let blob = text.blob(b"12345");
        let mut probe = text.clone();
        probe.raw(exif, MAKER_NOTE, ASCII, 5, RawValue::Offset(0));
        let at = u32::try_from(probe.build().blob_offset(blob)).unwrap();
        text.raw(exif, MAKER_NOTE, ASCII, 5, RawValue::Offset(at));
        let (mut inline, exif) = structure(order);
        inline.undefined(exif, MAKER_NOTE, b"1234");
        for builder in [text, inline] {
            let (_, tree) = opened_at(&builder.build().bytes, 0);
            let entry = tree.exif().and_then(|exif| exif.entry(MAKER_NOTE));
            assert!(entry.is_some(), "{order:?}");
            assert!(MakerNoteBlock::find(&tree).is_none(), "{order:?}");
        }
    }
}

#[test]
fn the_ifd_counts_from_the_structures_header_in_its_byte_order() {
    // The base at the start of the file and further in, the IFD at the
    // block's start and 12 bytes in. Counted from anywhere but the
    // structure's header, the offset of SHORTS would miss them.
    for order in ORDERS {
        for pos in [0, POS] {
            for prefix in [&b""[..], HEADER] {
                let (built, ifd) = with_makernote(order, prefix);
                let (mut src, tree) = opened_at(&built.bytes, pos);
                let block = MakerNoteBlock::find(&tree).expect("a block");
                let skip = u64::try_from(prefix.len()).unwrap();
                let limits = Limits::default();
                let found = block.ifd_at(&mut src, skip, &limits).unwrap().ok();
                let found = found.expect("an IFD");
                let label = format!("{order:?}, {pos}, {skip}");
                let range = built.ifd_block(ifd);
                assert_eq!(found.offset(), pos + built.ifd_offset(ifd), "{label}");
                assert_eq!(found.block().base(), pos, "{label}");
                assert_eq!(
                    found.block().bounds(),
                    &(pos + range.start..pos + range.end),
                    "{label}"
                );
                assert_eq!(found.order(), byte_order(order), "{label}");
                assert_eq!(found.invalid_entries(), 0, "{label}");
                assert_eq!(found.u32(&mut src, FIRST).unwrap(), Some(7), "{label}");
                assert_eq!(
                    found.u32s(&mut src, SECOND).unwrap(),
                    Some(SHORTS.map(u32::from).to_vec()),
                    "{label}"
                );
            }
        }
    }
}

#[test]
fn an_ifd_that_does_not_hold_together_inside_the_block_gives_none() {
    for order in ORDERS {
        // Two entries whose values the entries hold: the table ends
        // 2 + 24 bytes into the IFD. The file goes on past it, so only
        // the block's end can cut it.
        let (mut builder, exif) = structure(order);
        let ifd = builder.ifd();
        builder.short(ifd, FIRST, &[7]).long(ifd, SECOND, &[8]);
        let mut probe = builder.clone();
        probe.raw(exif, MAKER_NOTE, UNDEFINED, 0, RawValue::Offset(0));
        let at = u32::try_from(probe.build().ifd_offset(ifd)).unwrap();
        let table = 2 + 24;
        let declared = |len: u32| {
            let mut builder = builder.clone();
            builder.raw(exif, MAKER_NOTE, UNDEFINED, len, RawValue::Offset(at));
            opened_at(&builder.build().bytes, 0)
        };
        let limits = Limits::default();

        // The block ends one byte before the table does.
        let (mut src, tree) = declared(table - 1);
        let block = MakerNoteBlock::find(&tree).expect("a block");
        let found = block.ifd_at(&mut src, 0, &limits).unwrap().ok();
        assert!(found.is_none(), "{order:?}");

        // The control: a block that ends with the table gives the IFD,
        // unless it holds more entries than the limits allow.
        let (mut src, tree) = declared(table);
        let block = MakerNoteBlock::find(&tree).expect("a block");
        let found = block.ifd_at(&mut src, 0, &limits).unwrap().ok();
        let found = found.expect("an IFD");
        assert_eq!(found.u32(&mut src, SECOND).unwrap(), Some(8), "{order:?}");
        let limits = Limits::default().with_max_ifd_entries(1);
        let found = block.ifd_at(&mut src, 0, &limits).unwrap().ok();
        assert!(found.is_none(), "{order:?}");
    }
}

#[test]
fn a_makernote_ifd_before_the_base_has_no_offset() {
    // An offset as a TIFF offset is written, counted from the base.
    let ifd_offset =
        |base, start, skip| super::ifd_offset(&Block::new(base, start..u64::MAX), skip);
    assert_eq!(ifd_offset(0, 600, 12), Some(612));
    assert_eq!(ifd_offset(1000, 1000, 0), Some(0));
    assert_eq!(ifd_offset(1000, 1600, 12), Some(612));
    // The IFD before the base, whether its block starts there or only
    // the header before it does.
    assert_eq!(ifd_offset(1000, 900, 0), None);
    assert_eq!(ifd_offset(1000, 988, 11), None);
    assert_eq!(ifd_offset(1000, 988, 12), Some(0));
    // The IFD past the 32-bit range from the base, and past the largest
    // position.
    let top = 1000 + u64::from(u32::MAX);
    assert_eq!(ifd_offset(1000, top, 0), Some(u32::MAX));
    assert_eq!(ifd_offset(1000, top, 1), None);
    assert_eq!(ifd_offset(0, u64::MAX, 12), None);
}

/// The bytes of the MakerNote of [`with_makernote`], and the offset it had in the
/// file it was written in.
fn cut_out(order: Order, prefix: &[u8]) -> (Vec<u8>, u32) {
    let (built, ifd) = with_makernote(order, prefix);
    let range = built.ifd_block(ifd);
    let [start, end] = [range.start, range.end].map(|at| usize::try_from(at).unwrap());
    (
        built.bytes[start..end].to_vec(),
        u32::try_from(start).unwrap(),
    )
}

#[test]
fn a_converted_block_counts_from_where_the_makernote_was() {
    // Moved to a place before and after its own, the MakerNote keeps the
    // offsets it was written with.
    for order in ORDERS {
        for prefix in [&b""[..], HEADER] {
            let (bytes, first) = cut_out(order, prefix);
            for pos in [1, first, 5000] {
                let mut file = vec![0; usize::try_from(pos).unwrap()];
                file.extend_from_slice(&bytes);
                // What follows is not the MakerNote's.
                let range = u64::from(pos)..u64::try_from(file.len()).unwrap();
                file.extend_from_slice(&[0xFF; 64]);
                let mut src = Source::new(Cursor::new(file)).unwrap();
                let block = MakerNoteBlock::converted(range.clone(), first, byte_order(order));
                let skip = u64::try_from(prefix.len()).unwrap();
                let label = format!("{order:?}, {pos}, {skip}");
                let found = block.makernote_ifd_at(&mut src, skip, &Limits::default());
                let found = found.unwrap().found().expect(&label);
                assert_eq!(found.offset(), range.start + skip, "{label}");
                assert_eq!(found.invalid_entries(), 0, "{label}");
                assert_eq!(
                    found.u32s(&mut src, SECOND).unwrap(),
                    Some(SHORTS.map(u32::from).to_vec()),
                    "{label}"
                );
            }
        }
    }
}

#[test]
fn a_converted_makernote_that_cannot_be_read_is_skipped_under_ifd0() {
    for order in ORDERS {
        let (bytes, first) = cut_out(order, b"");
        let len = u64::try_from(bytes.len()).unwrap();
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let block = MakerNoteBlock::converted(0..len, first, byte_order(order));
        let limits = Limits::default().with_max_ifd_entries(1);
        let Lookup::Skipped(skipped) = block.makernote_ifd_at(&mut src, 0, &limits).unwrap() else {
            panic!("{order:?}: the IFD holds two entries");
        };
        assert_eq!(skipped.parent(), Directory::Ifd(0), "{order:?}");
        assert_eq!(skipped.tag(), Some(DNG_PRIVATE_DATA), "{order:?}");
        assert_eq!(skipped.offset(), Some(0), "{order:?}");
        assert_eq!(skipped.kind(), ErrorKind::LimitExceeded, "{order:?}");
    }
}
