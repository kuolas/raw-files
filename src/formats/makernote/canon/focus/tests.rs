// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{check_codes, directory, written};
use super::super::{AF_INFO_2, AF_INFO_3};
use super::*;
use crate::canon_builder::record;
use crate::error::ErrorKind;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{IfdId, Order, TiffBuilder};
use std::io::Cursor;

/// The focus record of the directory that `note` writes.
fn focus_record(note: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<FocusRecord> {
    let (mut src, ifd) = written(note);
    FocusRecord::read(&mut src, &ifd).unwrap()
}

#[test]
fn the_area_mode_is_named_by_the_documented_codes() {
    check_codes(
        area_mode,
        &[
            (&[2, 13], FocusAreaMode::Single),
            (&[9], FocusAreaMode::Pinpoint),
            (&[1, 8, 10], FocusAreaMode::Dynamic),
            (&[4, 6, 11, 22], FocusAreaMode::Auto),
            (&[7, 12, 14, 16, 17, 19, 20, 21], FocusAreaMode::Zone),
        ],
    );
}

#[test]
fn the_area_mode_is_that_of_the_focus_record_the_body_writes() {
    let of = |tag, code| {
        let record = record(49, &[(1, code)]);
        focus_record(|tiff, ifd| _ = tiff.short(ifd, tag, &record))?.area_mode()
    };
    assert_eq!(of(AF_INFO_2, 9), Some(FocusAreaMode::Pinpoint));
    assert_eq!(of(AF_INFO_3, 6), Some(FocusAreaMode::Auto));
    // The oldest bodies' record has no mode.
    assert_eq!(of(0x0012, 9), None);
    // A record of another type.
    assert!(focus_record(|tiff, ifd| _ = tiff.long(ifd, AF_INFO_2, &[8, 2])).is_none());
}

#[test]
fn a_reader_that_fails_at_the_focus_record_is_an_error() {
    for tag in [AF_INFO_2, AF_INFO_3] {
        let mut tiff = TiffBuilder::new(Order::Little);
        let ifd = tiff.ifd();
        tiff.unsorted(ifd)
            .undefined(ifd, 0x4001, &vec![0; usize::try_from(FAR).unwrap()])
            .short(ifd, tag, &[8, 0, 0, 0]);
        let bytes = tiff.build().bytes;
        let (_, ifd) = directory(bytes.clone());
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let read = FocusRecord::read(&mut src, &ifd);
        assert_eq!(read.unwrap_err().kind(), ErrorKind::Io, "{tag:#06x}");
    }
}
