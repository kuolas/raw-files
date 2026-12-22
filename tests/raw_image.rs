// SPDX-License-Identifier: GPL-3.0-or-later

//! `CameraFile::read_raw_image` from outside the crate, on tiny files built
//! in code ([`support::built_raw`]) and on the stand-ins for whole files
//! that the format tests share.
//!
//! A file with no raw data gives none. Raw data in a layout that is not
//! decoded is refused by the layout's name, and raw data that contradicts
//! the file is malformed. Neither costs the file anything else.

mod support;

use raw_files::{CameraFile, Error, ErrorKind, Limits, Options, RawImage, Size};
use support::built_raw::{
    COMPRESSION, IMAGE_LENGTH, IMAGE_WIDTH, MadeBy, PHOTOMETRIC_INTERPRETATION, RawFile,
    SAMPLES_PER_PIXEL, STRIP_BYTE_COUNTS, STRIP_OFFSETS, TILE_OFFSETS,
};
use support::tiff_builder::{ORDERS, Order, RawValue};

/// What reading the raw data of the file `bytes` gives, which must open.
fn read(bytes: &[u8]) -> Result<Option<RawImage>, Error> {
    CameraFile::from_bytes(bytes).unwrap().read_raw_image()
}

/// The error of reading the raw data of the file `bytes`: its kind, its
/// text and its offset.
fn refused(bytes: &[u8]) -> (ErrorKind, String, Option<u64>) {
    let error = read(bytes).expect_err("no image");
    (error.kind(), error.to_string(), error.offset())
}

/// Checks that the raw data of `bytes` is refused as `name`, a layout, and
/// that the file opened all the same, with its raw size.
fn assert_unsupported(bytes: &[u8], name: &str) {
    let (kind, text, offset) = refused(bytes);
    assert_eq!((kind, offset), (ErrorKind::Unsupported, None), "{text}");
    assert_eq!(
        text,
        format!("the raw data is {name}, which this version does not decode")
    );
}

/// A file of `made_by`, whose one strip is `len` zero bytes for a grid of
/// 20 by 4.
fn sized(made_by: MadeBy, len: usize) -> RawFile {
    RawFile {
        made_by,
        ..RawFile::nikon(Order::Little, (20, 4), vec![vec![0; len]])
    }
}

const NIKON: MadeBy = MadeBy::Nikon { crop_area: None };
const SONY: MadeBy = MadeBy::Sony;

#[test]
fn a_picture_holds_no_raw_data() {
    for (what, bytes) in [
        (
            "a TIFF picture",
            support::nikon_tiff::nikon_tiff((16, 10)).0,
        ),
        ("a JPEG", support::jpeg_stub::stub((16, 8))),
    ] {
        assert!(matches!(read(&bytes), Ok(None)), "{what}");
    }
}

#[test]
fn a_nikon_layout_that_is_not_decoded_is_refused_by_its_name() {
    // The compression, the size of the strip and the name.
    for (compression, len, name) in [
        (34713, 123, "compressed with Nikon's Huffman codes"),
        (34713, 20 * 4 * 3 / 2, "12-bit samples in 1.5 bytes each"),
        (1, 20 * 4 * 3 / 2, "12-bit samples in 1.5 bytes each"),
        (34713, 48 * 4, "14-bit samples in rows padded to 16 bytes"),
        (34713, 48 * 4 * 3, "three frames of packed 14-bit samples"),
        (34713, 20 * 4 * 3, "a small raw in YCbCr"),
        (
            34713,
            20 * 4 * 2,
            "16-bit words other than uncompressed 14-bit samples",
        ),
        (1, 123, "in a layout raw-files does not know"),
    ] {
        let bytes = sized(NIKON, len).build_with(|builder, raw| {
            builder
                .remove(raw, COMPRESSION)
                .short(raw, COMPRESSION, &[compression]);
        });
        assert_unsupported(&bytes, name);
    }
    // 20 samples take 32 bytes both in two groups of ten and in one row of
    // 12 bits padded to 16 bytes, so the size cannot tell.
    let several = "of a size that fits more than one known layout";
    assert_unsupported(&sized(NIKON, 32 * 4).build(), several);
}

#[test]
fn high_efficiency_is_refused_whatever_its_tags_say() {
    let mut strip = vec![0xFF, 0x10, 0xFF, 0x50];
    strip.resize(20 * 4 * 2, 0);
    for (compression, photometric) in [(34713, 32803), (1, 32803), (34713, 2)] {
        let file = RawFile::nikon(Order::Little, (20, 4), vec![strip.clone()]);
        let bytes = file.build_with(|builder, raw| {
            builder
                .remove(raw, COMPRESSION)
                .remove(raw, PHOTOMETRIC_INTERPRETATION)
                .short(raw, COMPRESSION, &[compression])
                .short(raw, PHOTOMETRIC_INTERPRETATION, &[photometric]);
        });
        assert_unsupported(&bytes, "compressed as High Efficiency");
    }
}

#[test]
fn a_film_scanners_pixels_are_no_small_raw() {
    // 3 bytes a pixel, as a small raw has too.
    let bytes = sized(NIKON, 20 * 4 * 3).build_with(|builder, raw| {
        builder.remove(raw, PHOTOMETRIC_INTERPRETATION).short(
            raw,
            PHOTOMETRIC_INTERPRETATION,
            &[2],
        );
    });
    assert_unsupported(&bytes, "a film scanner's RGB pixels");
}

#[test]
fn a_sony_layout_that_is_not_decoded_is_refused_by_its_name() {
    for (compression, len, name) in [
        (32766, 50, "compressed as ARW 6.0"),
        (32767, 20 * 4, "compressed in Sony's blocks of 16 samples"),
        (32767, 20 * 4 * 3 / 2, "12-bit samples in 1.5 bytes each"),
        (32767, 101, "compressed as in the first ARW files"),
        (32767, 20 * 4 * 2, "in a layout raw-files does not know"),
        (1, 20 * 4, "in a layout raw-files does not know"),
        (7, 20 * 4, "in a layout raw-files does not know"),
    ] {
        let bytes = sized(SONY, len).build_with(|builder, raw| {
            builder
                .remove(raw, COMPRESSION)
                .short(raw, COMPRESSION, &[compression]);
        });
        assert_unsupported(&bytes, name);
    }
    // Four samples a pixel, and tiles of one or of three.
    for (compression, photometric, samples, name) in [
        (
            1,
            32892,
            4,
            "four samples a pixel, merged from several shots",
        ),
        (7, 32803, 1, "compressed as lossless JPEG tiles"),
        (7, 6, 3, "a YCbCr raw in lossless JPEG tiles"),
        (7, 6, 1, "in a layout raw-files does not know"),
    ] {
        let bytes = sized(SONY, 20 * 4 * 8).build_with(|builder, raw| {
            for tag in [COMPRESSION, PHOTOMETRIC_INTERPRETATION, SAMPLES_PER_PIXEL] {
                builder.remove(raw, tag);
            }
            builder
                .short(raw, COMPRESSION, &[compression])
                .short(raw, PHOTOMETRIC_INTERPRETATION, &[photometric])
                .short(raw, SAMPLES_PER_PIXEL, &[samples]);
            if compression == 7 {
                builder.long(raw, TILE_OFFSETS, &[64]);
            }
        });
        assert_unsupported(&bytes, name);
    }
}

#[test]
fn the_early_sony_files_are_refused_by_their_names() {
    let order = Order::Little;
    assert_unsupported(
        &support::arw::srf_file(order).0.bytes,
        "encrypted, as in SRF files",
    );
    assert_unsupported(
        &support::arw::a100_file(order).0.bytes,
        "stored as only the DSLR-A100 stores it",
    );
}

#[test]
fn a_strip_that_runs_past_the_file_is_malformed() {
    for order in ORDERS {
        let whole = RawFile::nikon(order, (4, 2), vec![vec![0; 16]]).build();
        let cut = &whole[..whole.len() - 1];
        let (kind, text, offset) = refused(cut);
        assert_eq!((kind, offset), (ErrorKind::Malformed, Some(2048)), "{text}");
    }
}

#[test]
fn lists_of_strips_that_disagree_are_malformed() {
    let file = RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 8], vec![0; 8]]);
    // One count for two offsets, no count, no offset, and offsets that are
    // no numbers.
    for case in 0..4 {
        let bytes = file.build_with(|builder, raw| match case {
            0 => {
                builder
                    .remove(raw, STRIP_BYTE_COUNTS)
                    .long(raw, STRIP_BYTE_COUNTS, &[8]);
            }
            1 => {
                builder.remove(raw, STRIP_BYTE_COUNTS);
            }
            2 => {
                builder.remove(raw, STRIP_OFFSETS);
            }
            _ => {
                builder
                    .remove(raw, STRIP_OFFSETS)
                    .byte(raw, STRIP_OFFSETS, &[8, 8]);
            }
        });
        let (kind, text, offset) = refused(&bytes);
        assert_eq!(kind, ErrorKind::Malformed, "case {case}: {text}");
        assert!(offset.is_some(), "case {case}");
    }
}

#[test]
fn raw_data_without_a_width_or_a_height_is_malformed() {
    let file = RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 16]]);
    for tag in [IMAGE_WIDTH, IMAGE_LENGTH] {
        for value in [None, Some(0)] {
            let bytes = file.build_with(|builder, raw| {
                builder.remove(raw, tag);
                if let Some(value) = value {
                    builder.long(raw, tag, &[value]);
                }
            });
            let (kind, text, _) = refused(&bytes);
            assert_eq!(kind, ErrorKind::Malformed, "{tag:#06X} {value:?}: {text}");
        }
    }
}

#[test]
fn a_limit_that_hides_the_raw_directory_is_named_as_one() {
    let bytes = RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 16]]).build();
    let limits = Limits::default().with_max_ifd_depth(0);
    let file = Options::new().with_limits(limits).from_bytes(&bytes);
    let error = file.unwrap().read_raw_image().expect_err("no image");
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    assert!(error.offset().is_some());
}

#[test]
fn a_reduced_copy_does_not_stand_in_for_raw_data_that_cannot_be_read() {
    let file = RawFile {
        reduced_copy: Some((2, 2)),
        ..RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 16]])
    };
    let whole = CameraFile::from_bytes(&file.build())
        .unwrap()
        .metadata()
        .raw_size();
    assert_eq!(
        whole,
        Some(Size {
            width: 4,
            height: 2
        })
    );

    // An entry of no known type leaves the raw data's directory out.
    let bytes = file.build_with(|builder, raw| {
        builder.raw(raw, 0x9999, 0xEEEE, 1, RawValue::Offset(0));
    });
    let file = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(file.metadata().raw_size(), None);
    let left_out = file.entries().skipped_directories()[0].offset();
    let (kind, text, offset) = refused(&bytes);
    assert_eq!((kind, offset), (ErrorKind::Malformed, left_out), "{text}");
    assert!(offset.is_some());
}

#[test]
fn a_list_of_strips_over_the_cap_on_one_value_is_a_limit() {
    // Ten offsets take 40 bytes, more than any other value of the file.
    let file = RawFile::nikon(Order::Little, (4, 10), vec![vec![0; 8]; 10]);
    let limits = Limits::default().with_max_value_bytes(39);
    let bytes = file.build();
    let file = Options::new().with_limits(limits).from_bytes(&bytes);
    let error = file.unwrap().read_raw_image().expect_err("no image");
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
}
