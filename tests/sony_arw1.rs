// SPDX-License-Identifier: GPL-3.0-or-later

//! The raw data of the first ARW files, read by
//! `CameraFile::read_raw_image` from tiny files built in code
//! ([`support::built_raw`]), whose strips the tests' own encoder writes
//! ([`support::sony_arw1`]).
//!
//! Every category gives back the samples that went in, in the format's order
//! of columns and rows, with the rows the raw directory leaves out. A sum that
//! leaves its range costs the samples it touches. Where the data ends, or a
//! code has no meaning, the samples after it are counted as missing.
//!
//! A DSLR-A100's file has no raw directory. Its data is read only where all
//! that stands in for one is as in the measured file.

mod support;

use raw_files::{
    CameraFile, CfaColor, ErrorKind, Limits, Mosaic, Options, RawCompression, RawDamage, RawImage,
};
use support::built_raw::{RawFile, SONY_RAW_FILE_TYPE, STRIPS_AT};
use support::sony_arw1::{A100_DATA_AT, Bits, CODES, MinoltaBlock, a100_raw_file, order};
use support::tiff_builder::SUB_IFDS;

/// The mosaic of the file `bytes`.
fn mosaic(bytes: &[u8]) -> Mosaic {
    let image = CameraFile::from_bytes(bytes).unwrap().read_raw_image();
    match image {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The kind and the text of the error of reading `bytes`.
fn refused(bytes: &[u8]) -> (ErrorKind, String) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    (error.kind(), error.to_string())
}

/// The samples of `mosaic`.
fn samples(mosaic: &Mosaic) -> &[u16] {
    mosaic.samples().as_u16().unwrap()
}

/// Damage to samples out of range and to missing ones, first at `offset`.
fn damage(out_of_range: u64, missing: u64, offset: u64) -> Option<RawDamage> {
    let damage = RawDamage::new(out_of_range, missing).unwrap();
    Some(damage.with_offset(offset))
}

/// The file whose image is `width` by `height`, 9 rows or more, of the data in
/// `strip`.
fn file(width: usize, height: usize, strip: Vec<u8>) -> RawFile {
    let size = [width, height].map(|side| u32::try_from(side).unwrap());
    RawFile::sony_arw1((size[0], size[1]), strip)
}

/// `count` samples that look like noise, none of them zero, so that one that
/// was not decoded shows.
fn noise(count: usize) -> Vec<u16> {
    let mut state = 0x2545_F491_u32;
    (0..count)
        .map(|_| {
            // Marsaglia's xorshift.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            ((state >> 20) as u16).max(1)
        })
        .collect()
}

/// Checks that the image `expected`, rows of `width`, comes back.
fn assert_round_trip(expected: &[u16], width: usize) {
    let height = expected.len() / width;
    let strip = Bits::of(expected, width).bytes_with_end();
    let bytes = file(width, height, strip).build();
    let mosaic = mosaic(&bytes);
    // Not `assert_eq!`, which would print every sample.
    let differ = samples(&mosaic)
        .iter()
        .zip(expected)
        .position(|(a, b)| a != b);
    assert_eq!(differ, None, "{width} wide: the first sample that differs");
    assert_eq!(samples(&mosaic).len(), expected.len());
    assert_eq!(mosaic.size().width as usize, width);
    // The metadata has the rows the raw directory leaves out too.
    let file = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(file.metadata().raw_size(), Some(mosaic.size()));
    assert_eq!(file.metadata().image_size(), Some(mosaic.size()));
    assert_eq!(mosaic.bit_depth(), 12);
    assert_eq!(mosaic.damage(), None);
}

#[test]
fn every_category_gives_back_its_differences() {
    // From the middle of the range, each category's smallest and largest
    // difference, up and down, and back.
    let mut stream = Vec::new();
    for category in 0..=11 {
        let largest = (1_i32 << category) - 1;
        for difference in [(largest + 1) / 2, largest] {
            stream.extend([2048 + difference, 2048, 2048 - difference, 2048]);
        }
    }
    // The twelfth, which only the ends of the range reach.
    stream.extend([0, 4095, 0, 2048, 0, 4095]);
    // In the order of the format.
    let height = 10;
    stream.resize(stream.len().next_multiple_of(height), 1000);
    let width = stream.len() / height;
    let mut stored = vec![0; stream.len()];
    for (at, sample) in order(width, height).zip(stream) {
        stored[at] = u16::try_from(sample).unwrap();
    }
    assert_round_trip(&stored, width);
}

#[test]
fn columns_go_from_the_right_and_even_rows_come_first() {
    // Odd sides too, whose last even row has no odd one after it.
    for (width, height) in [(1, 9), (2, 10), (5, 11), (4, 15), (33, 28)] {
        assert_round_trip(&noise(width * height), width);
    }
}

#[test]
fn data_of_several_reads_keeps_its_order() {
    // Over a mebibyte.
    let (width, height) = (700, 1100);
    let stored = noise(width * height);
    assert!(Bits::of(&stored, width).len() / 8 > 1024 * 1024);
    assert_round_trip(&stored, width);
}

#[test]
fn a_sum_out_of_range_gives_the_nearest_sample_and_goes_on() {
    // One column of 9 rows: rows 0, 2, 4, 6 and 8, and then 1, 3, 5 and 7.
    let mut bits = Bits::default();
    for difference in [4000, 200, -50, -100, 0, -4060, 10, 20, 0] {
        bits.difference(difference);
    }
    let mosaic = mosaic(&file(1, 9, bits.bytes()).build());
    // The sums are 4000, 4200, 4150, 4050 and 4050, and -10, 0, 20 and 20.
    let expected = [4000, 0, 4095, 0, 4095, 20, 4050, 20, 4050];
    assert_eq!(samples(&mosaic), expected);
    // Row 2's is the first out of range: its code starts after row 0's 11 bits
    // and the 12 after them.
    assert_eq!(mosaic.damage().cloned(), damage(3, 0, STRIPS_AT + 23 / 8));
}

#[test]
fn a_strip_cut_at_any_byte_keeps_the_samples_before_the_cut() {
    let (width, height) = (3, 11);
    let stored = noise(width * height);
    // Where the bits of each sample end.
    let mut bits = Bits::default();
    let mut last = 0;
    let mut ends = Vec::new();
    for at in order(width, height) {
        let sample = i32::from(stored[at]);
        bits.difference(sample - last);
        last = sample;
        ends.push(bits.len());
    }
    let strip = bits.bytes();
    let mut damaged = 0;
    for len in (0..strip.len()).rev() {
        let bytes = file(width, height, strip[..len].to_vec()).build();
        // Below 3 bits a sample, no codes could fill the image.
        if len * 8 < stored.len() * 3 {
            let (kind, text) = refused(&bytes);
            assert_eq!(kind, ErrorKind::Malformed, "{len} bytes: {text}");
            assert!(text.contains("too short"), "{len} bytes: {text}");
            continue;
        }
        let mosaic = mosaic(&bytes);
        let whole = ends.iter().take_while(|&&end| end <= len * 8).count();
        let mut expected = vec![0; width * height];
        let mut missing = 0;
        for (turn, at) in order(width, height).enumerate() {
            if turn < whole {
                expected[at] = stored[at];
            } else {
                missing += 1;
            }
        }
        assert_eq!(samples(&mosaic), expected, "{len} bytes");
        let start = if whole == 0 { 0 } else { ends[whole - 1] };
        let offset = STRIPS_AT + u64::try_from(start / 8).unwrap();
        assert_eq!(
            mosaic.damage().cloned(),
            damage(0, missing, offset),
            "{len} bytes"
        );
        damaged += 1;
    }
    assert!(damaged > 20, "{damaged}");
}

#[test]
fn a_code_for_more_than_twelve_bits_ends_the_data() {
    for category in 13..CODES.len() {
        let mut bits = Bits::default();
        bits.difference(700);
        bits.code(category);
        // Ones, which are codes of their own, and bits enough for any
        // category.
        let mut strip = bits.bytes();
        strip.resize(40, 0xFF);
        // One column: its row 0, and then the bad code.
        let mosaic = mosaic(&file(1, 9, strip).build());
        assert_eq!(samples(&mosaic)[..3], [700, 0, 0], "category {category}");
        // 700 takes a code of 9 bits and 10 more.
        let offset = STRIPS_AT + 19 / 8;
        assert_eq!(mosaic.damage().cloned(), damage(0, 8, offset));
    }
}

#[test]
fn the_image_is_held_to_the_cap_on_a_raw_image() {
    let bytes = file(4, 11, Bits::of(&noise(44), 4).bytes_with_end()).build();
    let read = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image()
    };
    assert!(read(88).is_ok());
    assert_eq!(read(87).unwrap_err().kind(), ErrorKind::LimitExceeded);
    // Sides far beyond the data ask for no memory.
    for size in [(1 << 15, 1 << 15), (0xFFFF, 0xFFFF), (1, 0xFFFF)] {
        let (kind, text) = refused(&RawFile::sony_arw1(size, vec![0xFF; 40]).build());
        assert_eq!(kind, ErrorKind::Malformed, "{size:?}: {text}");
    }
}

#[test]
fn data_in_more_than_one_strip_is_unsupported() {
    let strip = Bits::of(&noise(44), 4).bytes_with_end();
    let (first, second) = strip.split_at(20);
    let file = RawFile {
        strips: vec![first.to_vec(), second.to_vec()],
        ..file(4, 11, Vec::new())
    };
    let (kind, text) = refused(&file.build());
    assert_eq!(kind, ErrorKind::Unsupported, "{text}");
    assert!(text.contains("in more than one strip"), "{text}");
}

#[test]
fn data_of_another_size_is_read_only_where_the_file_says_what_it_is() {
    let compression = |bytes: &[u8]| {
        let file = CameraFile::from_bytes(bytes).unwrap();
        file.metadata().camera_settings().raw_compression()
    };
    let sound = file(4, 11, Bits::of(&noise(44), 4).bytes_with_end());
    assert_eq!(samples(&mosaic(&sound.build())).len(), 44);
    assert_eq!(compression(&sound.build()), Some(RawCompression::Lossless));
    // SonyRawFileType, 3 in every such file. 2 is that of compressed data, whose
    // length a damaged file could give wrong.
    for file_type in [None, Some(2)] {
        let bytes = sound.build_with(|builder, raw| {
            builder.remove(raw, SONY_RAW_FILE_TYPE);
            if let Some(number) = file_type {
                builder.short(raw, SONY_RAW_FILE_TYPE, &[number]);
            }
        });
        let (kind, text) = refused(&bytes);
        assert_eq!(kind, ErrorKind::Unsupported, "{file_type:?}: {text}");
        assert!(
            text.contains("in a layout raw-files does not know"),
            "{text}"
        );
        assert_eq!(compression(&bytes), None, "{file_type:?}");
    }
}

#[test]
fn the_rows_the_directory_leaves_out_must_be_counted_somewhere() {
    let sound = file(4, 11, Bits::of(&noise(44), 4).bytes_with_end());
    let block = MinoltaBlock::of_directory((4, 11));
    let zeros = vec![0; block.bytes().len()];
    let mut cut = block.bytes();
    cut.truncate(20);
    let other = |sensor| Some(MinoltaBlock { sensor, ..block }.bytes());
    let blocks = [
        None,
        Some(zeros),
        Some(cut),
        other((4, 3)),
        other((4, 10)),
        other((4, 12)),
        other((5, 11)),
    ];
    for (case, minolta) in blocks.into_iter().enumerate() {
        let bytes = RawFile {
            minolta,
            ..sound.clone()
        }
        .build();
        let (kind, text) = refused(&bytes);
        assert_eq!(kind, ErrorKind::Unsupported, "case {case}: {text}");
        assert!(text.contains("in rows whose number"), "case {case}: {text}");
        // The metadata keeps what the directory says.
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let size = file.metadata().raw_size().unwrap();
        assert_eq!((size.width, size.height), (4, 3), "case {case}");
    }
}

#[test]
fn no_other_body_is_read_without_a_raw_directory() {
    let block = MinoltaBlock::a100(64).bytes();
    let bytes = a100_raw_file(&[0; 64], &block, |builder, ifd0| {
        builder
            .remove(ifd0, 0x0110)
            .ascii(ifd0, 0x0110, "DSLR-A200");
    });
    let (kind, text) = refused(&bytes);
    assert_eq!(kind, ErrorKind::Malformed, "{text}");
    assert!(text.contains("no directory of the raw file"), "{text}");
    let file = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(file.metadata().raw_size(), None);
}

/// The size of the DSLR-A100's image.
const A100: (usize, usize) = (3880, 2608);

#[test]
fn a_dslr_a100s_first_columns_are_its_image() {
    let (width, height) = A100;
    // The two columns on the right are noise. The others repeat its last
    // sample, by a code of three bits: 8 of them take 3 bytes.
    let right = noise(2 * height);
    let last = right[2 * (height - 1)];
    let mut bits = Bits::of(&right, 2);
    while !bits.len().is_multiple_of(8) {
        bits.difference(0);
    }
    let mut data = bits.bytes();
    let rest = width * height - 2 * height;
    data.extend([0b0110_1101, 0b1011_0110, 0b1101_1011].repeat(rest / 8));
    // The data ends here, before the column that is no part of the image.
    let bytes = a100_raw_file(&data, &MinoltaBlock::a100(data.len()).bytes(), |_, _| {});
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let mosaic = mosaic(&bytes);
    assert_eq!(mosaic.damage(), None);
    for (row, read) in samples(&mosaic).chunks(width).enumerate() {
        let (left, two) = read.split_at(width - 2);
        assert_eq!(two, &right[2 * row..][..2], "row {row}");
        assert!(left.iter().all(|&sample| sample == last), "row {row}");
    }
    let size = mosaic.size();
    assert_eq!((size.width, size.height), (3880, 2608));
    assert_eq!(file.metadata().raw_size(), Some(size));
    assert_eq!(file.metadata().image_size(), Some(size));
    let [frame] = file.raw_frames() else {
        panic!("{:?}", file.raw_frames());
    };
    // No directory describes it.
    assert_eq!((frame.size(), frame.directory()), (size, None));
    let RawImage::Mosaic(read) = file.read_raw_frame(frame).unwrap() else {
        panic!("no mosaic");
    };
    assert!(read == mosaic, "the raw frame is not the raw image");
    let settings = file.metadata().camera_settings();
    assert_eq!(settings.raw_bit_depth(), Some(12));
    assert_eq!(settings.raw_compression(), Some(RawCompression::Lossless));
    assert_eq!(mosaic.bit_depth(), 12);
    assert_eq!(mosaic.pattern().to_string(), "RGGB");
    let gains = mosaic.white_balance_gains().unwrap();
    let gain = |color| gains.gain(color).unwrap();
    assert_eq!(gain(CfaColor::Red), 401.0 / 256.0);
    assert_eq!(gain(CfaColor::Green), 1.0);
    assert_eq!(gain(CfaColor::Blue), 574.0 / 256.0);
    assert_eq!(mosaic.black_levels(), None);
    assert_eq!(mosaic.white_level(), None);
    assert_eq!(mosaic.default_crop(), None);
}

#[test]
fn a_dslr_a100s_data_must_lie_in_the_file_and_be_long_enough() {
    let data = vec![0xFF; 64];
    for (len, name, offset) in [
        (64, "too short", 8),
        (65, "past the end of the file", A100_DATA_AT),
    ] {
        let block = MinoltaBlock::a100(len).bytes();
        let bytes = a100_raw_file(&data, &block, |_, _| {});
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let error = file.read_raw_image().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Malformed, "{error}");
        assert!(error.to_string().contains(name), "{error}");
        assert_eq!(error.offset(), Some(offset), "{error}");
    }
}

#[test]
fn a_dslr_a100s_data_is_read_only_as_the_measured_file_has_it() {
    let data = vec![0xFF; 64];
    let sound = MinoltaBlock::a100(64);
    let blocks = [
        MinoltaBlock {
            sensor: (3872, 2592),
            ..sound
        },
        MinoltaBlock {
            bit_depth: 14,
            ..sound
        },
        MinoltaBlock {
            pattern: 1,
            ..sound
        },
        MinoltaBlock {
            data_len: None,
            ..sound
        },
    ]
    .map(|block| block.bytes());
    let mut files: Vec<Vec<u8>> = blocks
        .iter()
        .map(|block| a100_raw_file(&data, block, |_, _| {}))
        .collect();
    files.push(a100_raw_file(&data, &[0; 184], |_, _| {}));
    files.push(a100_raw_file(&data, &sound.bytes(), |builder, ifd0| {
        builder.remove(ifd0, SUB_IFDS);
    }));
    for (case, bytes) in files.iter().enumerate() {
        let (kind, text) = refused(bytes);
        assert_eq!(kind, ErrorKind::Unsupported, "case {case}: {text}");
        assert!(text.contains("as only the DSLR-A100 stores it"), "{text}");
        let file = CameraFile::from_bytes(bytes).unwrap();
        assert_eq!(file.metadata().raw_size(), None, "case {case}");
        assert_eq!(file.raw_frames(), [], "case {case}");
        let settings = file.metadata().camera_settings();
        assert_eq!(settings.raw_bit_depth(), None, "case {case}");
        assert_eq!(settings.raw_compression(), None, "case {case}");
    }
}
