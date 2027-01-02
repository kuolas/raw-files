// SPDX-License-Identifier: GPL-3.0-or-later

//! The raw data of CR2 files, read by `CameraFile::read_raw_image` from tiny files
//! built in code ([`support::cr2`]), whose streams the tests' own writer makes
//! ([`support::lossless_jpeg`]).
//!
//! The header of the stream tells a mosaic from a small raw. Data of another shape is
//! refused by its name, and headers that do not hold together are malformed.

mod support;

use raw_files::{CameraFile, ErrorKind};
use support::cr2::{BITS, Cr2File, RAW_SIZE, cr2, stream};
use support::lossless_jpeg::LosslessJpeg;

/// The kind and the text of the error of reading the raw data of `file`, without the
/// offset, and the offset.
fn refused(file: &Cr2File) -> (ErrorKind, String, Option<u64>) {
    let bytes = file.bytes();
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(opened.raw_frames().len(), 1);
    let error = opened.read_raw_image().expect_err("no image");
    let text = error.to_string();
    let text = text.split(" at byte ").next().unwrap();
    (error.kind(), text.to_owned(), error.offset())
}

/// Checks that the raw data of `file` is refused as `name`.
fn refused_as(file: &Cr2File, name: &str) {
    let text = format!("the raw data is {name}, which this version does not decode");
    assert_eq!(refused(file), (ErrorKind::Unsupported, text, None));
}

/// A stream of 24 by 16 places of `sampling`, of `bits` bits, with samples of zero.
fn of_shape(sampling: &[u8], bits: u8) -> Vec<u8> {
    let (width, height) = RAW_SIZE;
    let jpeg = LosslessJpeg {
        precision: bits,
        width,
        height,
        sampling: sampling.to_vec(),
        ..LosslessJpeg::sony_tile()
    };
    jpeg.headers()
}

#[test]
fn a_stream_of_another_shape_is_refused_by_its_name() {
    let shapes: [(&[u8], u8, &str); 9] = [
        (&[0x11], 14, "14 bits with components sampled 1x1"),
        (&[0x11; 2], 10, "10 bits with components sampled 1x1, 1x1"),
        (&[0x11; 2], 15, "15 bits with components sampled 1x1, 1x1"),
        (
            &[0x11; 4],
            12,
            "12 bits with components sampled 1x1, 1x1, 1x1, 1x1",
        ),
        (
            &[0x11; 3],
            15,
            "15 bits with components sampled 1x1, 1x1, 1x1",
        ),
        (
            &[0x21, 0x11, 0x11],
            14,
            "14 bits with components sampled 2x1, 1x1, 1x1",
        ),
        (
            &[0x12, 0x11, 0x11],
            15,
            "15 bits with components sampled 1x2, 1x1, 1x1",
        ),
        (
            &[0x21, 0x21, 0x11],
            15,
            "15 bits with components sampled 2x1, 2x1, 1x1",
        ),
        (
            &[0x21, 0x11],
            14,
            "14 bits with components sampled 2x1, 1x1",
        ),
    ];
    for (sampling, bits, name) in shapes {
        let mut file = cr2();
        file.raw_strips(&[&of_shape(sampling, bits)]);
        refused_as(&file, &format!("a CR2's, in lossless JPEG of {name}"));
    }
}

#[test]
fn a_small_raw_is_refused_as_one() {
    for first in [0x21, 0x22] {
        let mut file = cr2();
        file.raw_strips(&[&of_shape(&[first, 0x11, 0x11], 15)]);
        refused_as(&file, "a CR2's small raw, in lossless JPEG");
    }
}

#[test]
fn a_jpeg_of_another_kind_is_refused_by_its_name() {
    // A baseline frame, and a lossless one with arithmetic codes.
    for marker in [0xC0, 0xCB] {
        let mut bytes = stream(RAW_SIZE, BITS);
        let header = bytes.windows(2).position(|at| at == [0xFF, 0xC3]).unwrap();
        bytes[header + 1] = marker;
        refused_as(
            cr2().raw_strips(&[&bytes]),
            "a CR2's, in JPEG of another kind than the lossless one with Huffman codes",
        );
    }
}

#[test]
fn headers_that_do_not_hold_together_are_malformed() {
    let sound = stream(RAW_SIZE, BITS);
    let scan = sound.windows(2).position(|at| at == [0xFF, 0xDA]).unwrap();
    // No JPEG, one that ends before its scan, and no data.
    for (bytes, at) in [
        (vec![0; 64], 0),
        (sound[..scan].to_vec(), scan),
        (vec![], 0),
    ] {
        let mut file = cr2();
        file.raw_strips(&[&bytes]);
        let (kind, text, offset) = refused(&file);
        assert_eq!(kind, ErrorKind::Malformed);
        assert_eq!(
            text,
            "the headers of the raw data's JPEG do not hold together"
        );
        let strip = file.build().blob_offset(file.pictures[3]);
        assert_eq!(offset, Some(strip + at as u64));
    }
}

#[test]
fn raw_data_in_several_strips_is_refused() {
    let sound = stream(RAW_SIZE, BITS);
    let (first, second) = sound.split_at(sound.len() / 2);
    refused_as(
        cr2().raw_strips(&[first, second]),
        "in a layout raw-files does not know",
    );
}
