// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::super::testing::directory;
use super::*;
use crate::canon_builder::{COLOR_DATA, MULTI_EXP, WB_INFO, color_data, long_record, wb_info};
use crate::error::ErrorKind;
use crate::raw_image::samples::Samples;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{IfdId, Order, TiffBuilder};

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
    let notes: [Tags; 4] = [
        |tiff, ifd| _ = tiff.short(ifd, COLOR_DATA, &color_data(1, 796, &[])),
        |tiff, ifd| {
            let record = color_data(-3, 2560, &[]);
            let bytes: Vec<u8> = record.iter().flat_map(|n| n.to_le_bytes()).collect();
            tiff.undefined(ifd, COLOR_DATA, &bytes);
        },
        |tiff, ifd| _ = tiff.byte(ifd, WB_INFO, &wb_info(66, [820, 1901, 1584, 820])),
        |tiff, ifd| _ = tiff.long(ifd, MULTI_EXP, &long_record(5, &[(1, 1)])),
    ];
    for note in notes {
        let mut tiff = TiffBuilder::new(Order::Little);
        let ifd = tiff.ifd();
        // An entry of a lower tag, whose value takes the first block of the file. The
        // records lie behind it.
        tiff.undefined(ifd, 0x0001, &vec![0; usize::try_from(FAR).unwrap()]);
        note(&mut tiff, ifd);
        let bytes = tiff.build().bytes;
        let (mut src, ifd) = directory(bytes.clone());
        let mut read = mosaic();
        set_levels(&mut src, &ifd, &mut read).unwrap();
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let failed = set_levels(&mut src, &ifd, &mut mosaic());
        assert_eq!(failed.unwrap_err().kind(), ErrorKind::Io);
    }
}
