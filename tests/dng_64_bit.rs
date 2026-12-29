// SPDX-License-Identifier: GPL-3.0-or-later

//! DNG files in the 64-bit form of TIFF, which the specification has for files over
//! 4 GiB (DNG 1.7.1.0, pp. 18 and 19). No measured file has it, so it is checked here
//! alone, on small files built in code.
//!
//! Each file is compared with the same file in the 32-bit form, which the other
//! tests hold to the specification and to real files. Then everything but the header
//! is put past 4 GiB, so that an offset cut to 32 bits would show.

mod support;

use raw_files::{CameraFile, Directory, ErrorKind, FieldType, Format, RawImage, Value, tags};
use std::io::{Read, Seek};
use support::dng::{DngFile, dng_file, dng_file_in};
use support::far::FarFile;
use support::lossless_jpeg::LosslessJpeg;
use support::raw_dng::{Cut, RawDng};
use support::tiff_builder::{ORDERS, Order, RawValue, TiffBuilder};

/// Two holes. The low 32 bits of an offset past the first are its place in a file
/// without a hole. Past the second, they lead elsewhere.
const HOLES: [u64; 2] = [1 << 32, (5 << 30) + 6];

const STRIP_OFFSETS: u16 = 0x0111;
const STRIP_BYTE_COUNTS: u16 = 0x0117;
const TILE_OFFSETS: u16 = 0x0144;
const TILE_BYTE_COUNTS: u16 = 0x0145;

/// The JPEG that codes each piece of a [`RawDng`].
fn stream() -> LosslessJpeg {
    LosslessJpeg {
        width: 3,
        sampling: vec![0x11; 2],
        ..LosslessJpeg::sony_tile()
    }
}

/// Raw data of 12 by 8 samples of 12 bits, in strips and in tiles, uncompressed and
/// as lossless JPEG, each with more than one piece, and once in one strip.
fn raw_files_of(order: Order) -> Vec<RawDng> {
    let samples: Vec<u16> = (0..96).map(|i: u16| i * 641 % 4096).collect();
    let mut files = Vec::new();
    for cut in [Cut::Strips(3), Cut::Tiles(6, 4), Cut::Strips(8)] {
        files.push(RawDng::uncompressed(order, &samples, 12, cut, 12, 0));
        files.push(RawDng::uncompressed(order, &samples, 12, cut, 16, 0));
    }
    files.push(RawDng::new(
        order,
        &samples,
        12,
        Cut::Tiles(6, 4),
        &stream(),
        0,
    ));
    files
}

fn raw_image<R: Read + Seek>(file: &CameraFile<R>) -> RawImage {
    file.read_raw_image().unwrap().unwrap()
}

/// Checks that `file` gives what `small`, the same file in the 32-bit form, does.
/// `shift` is how much further each preview lies than in `near`, which has the
/// 64-bit form without a hole.
fn assert_same<R: Read + Seek>(file: &CameraFile<R>, near: &DngFile, shift: u64, small: &DngFile) {
    let expected = CameraFile::from_bytes(&small.bytes).unwrap();
    assert_eq!(file.format(), Format::Dng);
    assert_eq!(file.metadata(), expected.metadata());
    let directories = file.entries().directories();
    assert_eq!(directories, expected.entries().directories());
    assert_eq!(directories.len(), 4);
    assert_eq!(file.entries().skipped_directories(), []);

    let places: Vec<u64> = file
        .previews()
        .iter()
        .map(|preview| preview.byte_range().start)
        .collect();
    assert_eq!(places, [near.pixels + shift, near.jpeg + shift]);
    for (preview, other) in file.previews().iter().zip(expected.previews()) {
        assert_eq!(preview.format(), other.format());
        assert_eq!(preview.size(), other.size());
        assert_eq!(
            file.read_preview(preview).unwrap(),
            expected.read_preview(other).unwrap()
        );
    }
    // The values are the same but for the offsets and the lengths, whose types
    // differ too.
    for (entry, other) in file.entries().iter().zip(expected.entries()) {
        assert_eq!(entry.tag(), other.tag());
        let value = file.read_value(entry).unwrap();
        match value {
            Value::Long8(_) => assert_eq!(other.field_type(), FieldType::Long),
            Value::Ifd8(_) => assert_eq!(entry.tag(), tags::tiff::SUB_IFDS),
            _ => assert_eq!(value, expected.read_value(other).unwrap()),
        }
    }
}

#[test]
fn a_dng_gives_the_same_in_either_form() {
    for order in ORDERS {
        let small = dng_file(order, "SONY");
        let big = dng_file_in(TiffBuilder::big(order), "SONY");
        let file = CameraFile::from_bytes(&big.bytes).unwrap();
        assert_same(&file, &big, 0, &small);
    }
}

#[test]
fn a_dng_is_read_past_4_gib() {
    for order in ORDERS {
        let small = dng_file(order, "SONY");
        let near = dng_file_in(TiffBuilder::big(order), "SONY");
        for hole in HOLES {
            let mut builder = TiffBuilder::big(order);
            builder.hole(hole);
            let far = dng_file_in(builder, "SONY");
            let file = CameraFile::from_reader(FarFile::new(far.bytes, hole)).unwrap();
            assert_same(&file, &near, hole, &small);
            let place = file.entries().entry(Directory::Ifd(0), 0x02BC).unwrap();
            assert!(place.byte_range().unwrap().start > hole);
        }
    }
}

#[test]
fn raw_data_decodes_the_same_in_either_form_and_past_4_gib() {
    for order in ORDERS {
        for dng in raw_files_of(order) {
            let what = format!("{order:?} {:?} {}", dng.cut, dng.compression);
            let small = dng.build();
            let small = CameraFile::from_bytes(&small).unwrap();
            let expected = raw_image(&small);
            for hole in [0, HOLES[0], HOLES[1]] {
                let big = RawDng {
                    big: Some(hole),
                    ..dng.clone()
                };
                let file = CameraFile::from_reader(FarFile::new(big.build(), hole)).unwrap();
                assert_eq!(raw_image(&file), expected, "{what} {hole}");
                assert_eq!(file.metadata(), small.metadata(), "{what} {hole}");
            }
        }
    }
}

#[test]
fn the_64_bit_form_may_write_its_lists_in_fewer_bits() {
    for order in ORDERS {
        for dng in raw_files_of(order) {
            let expected = raw_image(&CameraFile::from_bytes(&dng.build()).unwrap());
            let lists = match dng.cut {
                Cut::Strips(_) => [STRIP_OFFSETS, STRIP_BYTE_COUNTS],
                Cut::Tiles(..) => [TILE_OFFSETS, TILE_BYTE_COUNTS],
            };
            let count = dng.pieces.len();
            let numbers = [
                (0..count).map(|at| dng.offset_of(at)).collect::<Vec<_>>(),
                dng.pieces.iter().map(|piece| piece.len() as u64).collect(),
            ];
            let big = RawDng {
                big: Some(0),
                ..dng.clone()
            };
            let of_longs = big.build_with(|builder, ifd| {
                for (tag, numbers) in lists.into_iter().zip(&numbers) {
                    let longs = numbers.iter().map(|&n| u32::try_from(n).unwrap());
                    builder
                        .remove(ifd, tag)
                        .long(ifd, tag, &longs.collect::<Vec<_>>());
                }
            });
            let of_shorts = big.build_with(|builder, ifd| {
                for (tag, numbers) in lists.into_iter().zip(&numbers) {
                    let shorts = numbers.iter().map(|&n| u16::try_from(n).unwrap());
                    builder
                        .remove(ifd, tag)
                        .short(ifd, tag, &shorts.collect::<Vec<_>>());
                }
            });
            for bytes in [of_longs, of_shorts] {
                let file = CameraFile::from_bytes(&bytes).unwrap();
                assert_eq!(raw_image(&file), expected, "{order:?} {:?}", dng.cut);
            }
        }
    }
}

#[test]
fn a_piece_past_the_end_of_the_file_is_malformed() {
    for order in ORDERS {
        let samples = [1; 16];
        let dng = RawDng {
            big: Some(0),
            ..RawDng::uncompressed(order, &samples, 4, Cut::Strips(2), 16, 0)
        };
        let [first, len] = [dng.offset_of(0), 16];
        // The low 32 bits of each are sound.
        for (offsets, lengths) in [
            ([first, first + (1 << 32)], [len, len]),
            ([first, first], [len, len + (1 << 32)]),
            ([first, u64::MAX], [len, len]),
            ([first, first], [len, u64::MAX]),
        ] {
            let bytes = dng.build_with(|builder, ifd| {
                builder
                    .remove(ifd, STRIP_OFFSETS)
                    .remove(ifd, STRIP_BYTE_COUNTS)
                    .long8(ifd, STRIP_OFFSETS, &offsets)
                    .long8(ifd, STRIP_BYTE_COUNTS, &lengths);
            });
            let file = CameraFile::from_bytes(&bytes).unwrap();
            let error = file.read_raw_image().unwrap_err();
            assert_eq!(
                error.kind(),
                ErrorKind::Malformed,
                "{offsets:?} {lengths:?}"
            );
        }
        // A list of more numbers than 32 bits count is left out as damaged.
        let bytes = dng.build_with(|builder, ifd| {
            builder.remove(ifd, STRIP_OFFSETS).raw8(
                ifd,
                STRIP_OFFSETS,
                16,
                (1 << 32) + 2,
                RawValue::Offset8(16),
            );
        });
        let file = CameraFile::from_bytes(&bytes).unwrap();
        assert_eq!(file.entries().skipped_entries(Directory::Ifd(0)), 1);
        let error = file.read_raw_image().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Malformed);
    }
}

#[test]
fn pieces_that_overlap_past_2_to_the_64th_are_malformed() {
    // Five strips of a quarter of that each, on the same bytes of a file that holds
    // them. Together they come to a quarter once 64 bits have wrapped round.
    const HOLE: u64 = 1 << 62;
    let samples = [1; 20];
    for order in ORDERS {
        let dng = RawDng {
            big: Some(HOLE),
            ..RawDng::uncompressed(order, &samples, 4, Cut::Strips(1), 16, 0)
        };
        let bytes = dng.build_with(|builder, ifd| {
            builder
                .remove(ifd, STRIP_OFFSETS)
                .remove(ifd, STRIP_BYTE_COUNTS)
                .long8(ifd, STRIP_OFFSETS, &[16; 5])
                .long8(ifd, STRIP_BYTE_COUNTS, &[HOLE; 5]);
        });
        let file = CameraFile::from_reader(FarFile::new(bytes, HOLE)).unwrap();
        let error = file.read_raw_image().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Malformed);
        assert!(error.to_string().contains("overlap"), "{error}");
    }
}

#[test]
fn a_file_of_the_64_bit_form_that_is_no_dng_is_of_unknown_format() {
    for order in ORDERS {
        for make in ["SONY", "NIKON CORPORATION", "Canon"] {
            let mut builder = TiffBuilder::big(order);
            let ifd = builder.ifd();
            builder.ascii(ifd, 0x010F, make).short(ifd, 0x0112, &[1]);
            let error = CameraFile::from_bytes(&builder.build().bytes).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::UnknownFormat, "{make} {order:?}");
            assert_eq!(
                error.to_string(),
                "the file is a BigTIFF file, which this version reads for DNG alone"
            );
        }
    }
}

#[test]
fn a_file_cut_short_gives_a_result() {
    for order in ORDERS {
        let whole = dng_file_in(TiffBuilder::big(order), "SONY").bytes;
        let mut opened = 0;
        for len in 0..whole.len() {
            if let Ok(file) = CameraFile::from_bytes(&whole[..len]) {
                opened += 1;
                let _ = file.read_raw_image();
                for preview in file.previews() {
                    file.read_preview(preview).unwrap();
                }
                for entry in file.entries() {
                    file.read_value(entry).unwrap();
                }
            }
        }
        assert!(opened > 0, "{order:?}");
    }
}
