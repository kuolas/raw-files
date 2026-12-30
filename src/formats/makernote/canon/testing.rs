// SPDX-License-Identifier: GPL-3.0-or-later

//! What the unit tests of more than one file of the Canon reader share: a
//! MakerNote's directory read from memory, a record of numbers, and the check of a list
//! of codes.

use super::record::Record;
use super::rules;
use crate::containers::tiff::{Block, Ifd, ifd_in, parse_header};
use crate::formats::testing::Src;
use crate::io::Source;
use crate::limits::Limits;
use crate::tiff_builder::{IfdId, Order, TiffBuilder};
use std::io::Cursor;

/// The directory of the TIFF structure `bytes`, and the source to read its values
/// from.
pub(super) fn directory(bytes: Vec<u8>) -> (Src, Ifd) {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let block = Block::file(src.len());
    let header = parse_header(&mut src, &block).unwrap();
    let limits = Limits::default();
    let ifd = ifd_in(&mut src, &block, header.ifd0, header.order, &limits);
    let ifd = ifd.unwrap().expect("a sound directory");
    (src, ifd)
}

/// The directory that `note` writes, and the source to read its values from.
pub(super) fn written(note: impl FnOnce(&mut TiffBuilder, IfdId)) -> (Src, Ifd) {
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    note(&mut tiff, ifd);
    directory(tiff.build().bytes)
}

/// The record of the SHORTs `numbers`, read as CameraSettings is.
pub(super) fn record_of(numbers: &[u16]) -> Option<Record> {
    let (mut src, ifd) = written(|tiff, ifd| {
        tiff.short(ifd, super::CAMERA_SETTINGS, numbers);
    });
    Record::read(&mut src, &ifd, rules::CAMERA_SETTINGS).unwrap()
}

/// Checks that `read` gives the value beside each code, and `None` for every other of
/// a SHORT's 65,536.
pub(super) fn check_codes<T: PartialEq + std::fmt::Debug + Copy>(
    read: impl Fn(u32) -> Option<T>,
    named: &[(&[u32], T)],
) {
    for code in 0..=0xFFFF {
        let expected = named.iter().find(|(codes, _)| codes.contains(&code));
        assert_eq!(read(code), expected.map(|&(_, value)| value), "{code}");
    }
}
