// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{record_of, written};
use super::super::{CAMERA_SETTINGS, TIME_INFO, rules};
use super::*;
use crate::error::ErrorKind;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{Order, TiffBuilder};
use std::io::Cursor;

#[test]
fn a_record_that_starts_with_its_length_gives_its_numbers_by_place() {
    let record = record_of(&[8, 20, 65535, 3]).expect("a record");
    let numbers: Vec<Option<u32>> = (0..5).map(|place| record.number(place)).collect();
    assert_eq!(numbers, [Some(8), Some(20), Some(65535), Some(3), None]);
    // Two numbers fit the entry itself.
    assert_eq!(record_of(&[4, 7]).unwrap().number(1), Some(7));
}

#[test]
fn a_short_is_read_as_signed_where_canon_stores_a_negative_number() {
    let record = record_of(&[8, 32767, 32768, 65535]).unwrap();
    let numbers = [1, 2, 3, 4].map(|place| record.signed_short(place));
    assert_eq!(numbers, [Some(32767), Some(-32768), Some(-1), None]);
}

#[test]
fn a_long_is_read_as_signed_where_canon_stores_a_negative_number() {
    let (mut src, ifd) = written(|tiff, ifd| {
        tiff.long(ifd, TIME_INFO, &[16, 0x7FFF_FFFF, 0x8000_0000, u32::MAX]);
    });
    let record = Record::read(&mut src, &ifd, rules::TIME_INFO);
    let record = record.unwrap().expect("a record");
    let numbers = [1, 2, 3, 4].map(|place| record.signed_long(place));
    assert_eq!(numbers, [Some(i32::MAX), Some(i32::MIN), Some(-1), None]);
}

#[test]
fn a_record_that_starts_with_another_number_is_none() {
    // The count of its numbers, a byte or a number off either way, and the zeros
    // that a moved MakerNote's offset led to.
    for first in [4, 7, 9, 6, 10, 0] {
        assert!(record_of(&[first, 0, 0, 0]).is_none(), "{first}");
    }
}

#[test]
fn a_record_of_another_type_or_none_is_none() {
    let read = |note: fn(&mut TiffBuilder, crate::tiff_builder::IfdId)| {
        let (mut src, ifd) = written(note);
        Record::read(&mut src, &ifd, rules::CAMERA_SETTINGS).unwrap()
    };
    // Each has its length in bytes as its first number, in the type it is of.
    assert!(read(|tiff, ifd| _ = tiff.long(ifd, CAMERA_SETTINGS, &[8, 1])).is_none());
    assert!(
        read(|tiff, ifd| _ = tiff.undefined(ifd, CAMERA_SETTINGS, &[6, 0, 1, 0, 2, 0])).is_none()
    );
    assert!(read(|tiff, ifd| _ = tiff.short(ifd, 0x0002, &[4, 1])).is_none());
    assert!(read(|tiff, ifd| _ = tiff.short(ifd, CAMERA_SETTINGS, &[4, 1])).is_some());
}

#[test]
fn a_reader_that_fails_at_a_record_is_an_error() {
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    // The first value is laid out first, and pushes the record past the first block.
    let far = usize::try_from(FAR).unwrap();
    tiff.unsorted(ifd)
        .undefined(ifd, 0x4001, &vec![0; far])
        .short(ifd, CAMERA_SETTINGS, &[8, 1, 2, 3]);
    let bytes = tiff.build().bytes;
    let (mut src, ifd) = super::super::testing::directory(bytes.clone());
    assert!(
        Record::read(&mut src, &ifd, rules::CAMERA_SETTINGS)
            .unwrap()
            .is_some()
    );
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let err = Record::read(&mut src, &ifd, rules::CAMERA_SETTINGS).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Io);
}
