// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::error::ErrorKind;
use crate::formats::testing::file;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{Order, TiffBuilder};
use std::io::Cursor;

/// The MakerNote of the tests: no maker's, since none is read here.
const NOTE: &[u8] = b"the MakerNote";

/// A block of the private data.
fn block(name: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let len = u32::try_from(data.len()).unwrap();
    [&name[..], &len.to_be_bytes(), data].concat()
}

/// The MakerNote's block: the byte order's mark, the offset 0x0102_0304 and
/// [`NOTE`].
fn makn(mark: &[u8]) -> Vec<u8> {
    block(b"MakN", &[mark, &[1, 2, 3, 4], NOTE].concat())
}

/// What a DNG whose private data is `parts`, one after the other, gives, and the
/// file's bytes at the place it names.
fn found(parts: &[&[u8]]) -> Option<(MakerNoteBlock, Vec<u8>)> {
    let private = parts.concat();
    let (mut src, tree) = file(|builder, ifd| {
        builder.byte(ifd, tags::DNG_PRIVATE_DATA, &private);
    });
    let block = makernote(&mut src, tree.ifd0()).unwrap()?;
    let range = block.range().clone();
    let bytes = src.bytes(range.start, range.end - range.start).unwrap();
    Some((block, bytes))
}

#[test]
fn the_makernotes_block_says_where_it_was() {
    for (mark, order) in [(b"II", ByteOrder::Little), (b"MM", ByteOrder::Big)] {
        let (block, bytes) = found(&[ADOBE, &makn(mark)]).expect("a MakerNote");
        assert_eq!(bytes, NOTE);
        assert_eq!(block.order(), order);
        assert_eq!(block.first(), 0x0102_0304);
    }
}

#[test]
fn a_block_after_the_makernotes_is_not_part_of_it() {
    let (block, bytes) = found(&[ADOBE, &makn(b"II"), &block(b"SR2 ", b"data")]).unwrap();
    assert_eq!(bytes, NOTE);
    assert_eq!(block.order(), ByteOrder::Little);
}

#[test]
fn private_data_without_the_makernote_gives_none() {
    for parts in [
        // Another writer's, and one that only starts as Adobe's does.
        &[&b"PENTAX \0"[..], &makn(b"II")][..],
        &[b"Adobe ", &makn(b"II")],
        &[b"Adobe"],
        // No block, or none of that name.
        &[ADOBE],
        &[ADOBE, &block(b"Pano", b"data")],
        &[ADOBE, &block(b"makn", b"II\x01\x02\x03\x04 data")],
        // Another byte order's mark.
        &[ADOBE, &makn(b"IM")],
    ] {
        assert!(found(parts).is_none(), "{parts:?}");
    }
}

#[test]
fn a_block_cut_short_gives_none_at_every_length() {
    let whole = [ADOBE, &makn(b"II")[..]].concat();
    for len in 5..whole.len() {
        assert!(found(&[&whole[..len]]).is_none(), "{len}");
    }
    assert!(found(&[&whole]).is_some());
    // A length too short for the order and the offset, with more data after it.
    let short = block(b"MakN", b"II\x01\x02\x03");
    assert!(found(&[ADOBE, &short, &makn(b"II")]).is_none());
    // One that covers them and no byte more is a MakerNote of no bytes.
    let empty = block(b"MakN", b"II\x01\x02\x03\x04");
    assert_eq!(found(&[ADOBE, &empty]).unwrap().1, b"");
    // The longest length there is.
    let long = [&b"MakN"[..], &[0xFF; 4], b"II\x01\x02\x03\x04", NOTE].concat();
    assert!(found(&[ADOBE, &long]).is_none());
}

#[test]
fn a_failing_reader_is_an_error_and_not_damage() {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd = builder.ifd();
    let far = builder.blob_at(FAR, &[ADOBE, &makn(b"II")[..]].concat());
    builder.undefined_blob(ifd, tags::DNG_PRIVATE_DATA, far);
    let bytes = builder.build().bytes;
    let block = crate::containers::tiff::Block::file(u64::try_from(bytes.len()).unwrap());
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let limits = crate::limits::Limits::default();
    let tree = crate::containers::tiff::walk(&mut src, &block, &limits).unwrap();
    let error = makernote(&mut src, tree.ifd0()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Io);
}
