// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::super::testing::{entry_at, nikon_file, read_file, tags_block, whole};
use super::super::{BLACK_LEVEL, WB_RB_LEVELS};
use super::*;
use crate::containers::tiff::tags::MAKER_NOTE;
use crate::containers::tiff::{self, walk};
use crate::error::ErrorKind;
use crate::limits::Limits;
use crate::raw_image::cfa_pattern::{CfaColor, CfaPattern};
use crate::raw_image::samples::Samples;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{IfdId, Order, TiffBuilder, UNDEFINED};

/// What adds a tag to a MakerNote IFD.
type Tags = fn(&mut TiffBuilder, IfdId);

/// Four 14-bit samples behind an RGGB pattern.
fn mosaic() -> Mosaic {
    use CfaColor::{Blue, Green, Red};
    let pattern = CfaPattern::new(TILE, &[Red, Green, Green, Blue]).unwrap();
    Mosaic::new(TILE, Samples::U16(vec![1000; 4]), 14, pattern).unwrap()
}

#[test]
fn a_reader_failure_while_reading_the_levels_is_an_error() {
    // Each tag alone in the block, whose last bytes its value is, placed
    // from FAR on, with the MakerNote IFD before FAR.
    let order = Order::Big;
    let tags: [(u64, Tags); 3] = [
        (8, |inner, ifd| {
            inner.short(ifd, BLACK_LEVEL, &[600; 4]);
        }),
        (32, |inner, ifd| {
            inner.rational(ifd, WB_RB_LEVELS, &[(2, 1), (3, 1), (1, 1), (1, 1)]);
        }),
        (28, |inner, ifd| {
            let mut record = b"0103".to_vec();
            record.resize(28, 1);
            inner.undefined(ifd, COLOR_BALANCE, &record);
        }),
    ];
    for (len, tag) in tags {
        let block = tags_block(order, tag).0;
        let at = FAR - (whole(&block) - len);
        let bytes = nikon_file(order, at, &block, 0, |builder, exif| {
            entry_at(builder, exif, MAKER_NOTE, UNDEFINED, at, whole(&block));
        });
        // The value is read by a reader that does not fail.
        let (mut src, makernote, _) = read_file(bytes.clone());
        let mut read = mosaic();
        makernote
            .set_levels(&mut src, None, None, &mut read)
            .unwrap();
        assert_ne!(read, mosaic(), "{len}");

        let limits = Limits::default();
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = tiff::Block::file(src.len());
        let tree = walk(&mut src, &file_block, &limits).unwrap();
        let makernote = super::super::read(&mut src, &tree, &limits)
            .unwrap()
            .expect("a MakerNote");
        let failed = makernote.set_levels(&mut src, None, None, &mut mosaic());
        assert_eq!(failed.unwrap_err().kind(), ErrorKind::Io, "{len}");
    }
}
