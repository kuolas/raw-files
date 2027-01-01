// SPDX-License-Identifier: GPL-3.0-or-later

//! `CameraFile::read_raw_image` from outside the crate, on tiny files built
//! in code ([`support::built_raw`]) and on the stand-ins for whole files
//! that the format tests share.
//!
//! 16-bit words are decoded in either byte order, from one strip or from
//! several, with the pattern and the place of the picture. A word out of
//! range is limited and counted. Sony's lossless tiles have the size Sony
//! records. A file with no raw data gives none. A raw file lists its raw frame,
//! which reads as its raw image, and another file's is refused. Raw
//! data in a layout that is not decoded is refused by the layout's name, and
//! raw data that contradicts the file is malformed. Neither costs the file
//! anything else.

mod support;

use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use raw_files::{
    CameraFile, CfaColor, Directory, Error, ErrorKind, Limits, Mosaic, Options, Point, RawDamage,
    RawFrame, RawImage, Rectangle, Size,
};
use support::built_raw::{
    BITS_PER_SAMPLE, CFA_PATTERN, CFA_REPEAT_PATTERN_DIM, COMPRESSION, IMAGE_LENGTH, IMAGE_WIDTH,
    MadeBy, PHOTOMETRIC_INTERPRETATION, RAW_IMAGE_SIZE, RawFile, SAMPLES_PER_PIXEL,
    STRIP_BYTE_COUNTS, STRIP_OFFSETS, TILE_OFFSETS, words,
};
use support::raw_dng::{Cut, RawDng};
use support::samples::refusals;
use support::tiff_builder::{IfdId, ORDERS, Order, RawValue, TiffBuilder};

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
    assert_eq!(text, refusals::text(name));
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
        assert_eq!(frames(&bytes), [], "{what}");
    }
}

/// The raw frames the file `bytes` lists, each by its size and its directory.
fn frames(bytes: &[u8]) -> Vec<(Size, Option<Directory>)> {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let frames = file.raw_frames().iter();
    frames
        .map(|frame| (frame.size(), frame.directory()))
        .collect()
}

#[test]
fn a_nef_or_an_arw_has_one_raw_frame_which_is_its_raw_image() {
    let strip = vec![words(Order::Little, &ramp(8))];
    let nikon = RawFile::nikon(Order::Little, (4, 2), strip.clone());
    let sony = RawFile::sony((4, 2), strip);
    // Beside a reduced copy too, which is no raw frame.
    let with_copy = RawFile {
        small_copy_first: Some((2, 1)),
        reduced_copy: Some((2, 2)),
        ..nikon.clone()
    };
    for (what, file, directory) in [
        ("a NEF", nikon, Directory::SubIfd(0)),
        ("an ARW", sony, Directory::SubIfd(0)),
        ("a NEF with copies", with_copy, Directory::SubIfd(1)),
    ] {
        let bytes = file.build();
        let size = Size {
            width: 4,
            height: 2,
        };
        assert_eq!(frames(&bytes), [(size, Some(directory))], "{what}");
        let file = CameraFile::from_bytes(&bytes).unwrap();
        assert_eq!(file.metadata().raw_size(), Some(size), "{what}");
        // The directory is the one whose entries describe the raw data.
        let width = file.entries().entry(directory, IMAGE_WIDTH).unwrap();
        assert_eq!(file.read_value(&width).unwrap().display().to_string(), "4");
        let image = file.read_raw_frame(&file.raw_frames()[0]).unwrap();
        assert_eq!(Some(image), file.read_raw_image().unwrap(), "{what}");
    }
}

#[test]
fn a_raw_frame_of_another_file_reads_the_equal_one_or_is_malformed() {
    let built = |size, value: u16| {
        let strip = words(Order::Little, &[value; 8]);
        RawFile::nikon(Order::Little, size, vec![strip]).build()
    };
    let bytes = built((4, 2), 7);
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let frame_of =
        |bytes: &[u8]| -> RawFrame { CameraFile::from_bytes(bytes).unwrap().raw_frames()[0] };
    // Of the same size, in the same directory: this file's samples.
    let Ok(RawImage::Mosaic(mosaic)) = file.read_raw_frame(&frame_of(&built((4, 2), 9))) else {
        panic!("no mosaic");
    };
    assert_eq!(samples(&mosaic), [7; 8]);
    let foreign = frame_of(&built((2, 4), 9));
    let picture = support::jpeg_stub::stub((16, 8));
    let picture = CameraFile::from_bytes(&picture).unwrap();
    for (what, error) in [
        ("a raw file", file.read_raw_frame(&foreign)),
        ("a picture", picture.read_raw_frame(&foreign)),
    ] {
        let error = error.expect_err(what);
        assert_eq!(
            (error.kind(), error.offset(), error.to_string().as_str()),
            (
                ErrorKind::Malformed,
                None,
                "the raw frame is not one of this file's"
            ),
            "{what}"
        );
    }
}

#[test]
fn a_nikon_layout_that_is_not_decoded_is_refused_by_its_name() {
    // The compression, the size of the strip and the name.
    for (compression, len, name) in [
        (1, 20 * 4 * 3 / 2, "12-bit samples in 1.5 bytes each"),
        (1, 48 * 4, "14-bit samples in rows padded to 16 bytes"),
        (34713, 48 * 4 * 3, "three frames of packed 14-bit samples"),
        (
            1,
            20 * 4 * 3,
            "3 bytes a pixel, the size of a small raw in YCbCr",
        ),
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
fn a_nikon_bodys_words_are_decoded_only_where_it_says_14_bits() {
    for bits in [None, Some(12)] {
        let bytes = sized(NIKON, 20 * 4 * 2).build_with(|builder, raw| {
            builder.remove(raw, BITS_PER_SAMPLE);
            if let Some(bits) = bits {
                builder.short(raw, BITS_PER_SAMPLE, &[bits]);
            }
        });
        assert_unsupported(
            &bytes,
            "16-bit words other than uncompressed 14-bit samples",
        );
    }
}

#[test]
fn a_compact_cameras_words_hold_12_bits_low_or_high() {
    use Order::{Big, Little};
    let file = |compression, order, samples: &[u16]| RawFile {
        model: "COOLPIX P7800",
        bits: 12,
        compression: Some(compression),
        ..RawFile::nikon(Little, (4, 2), vec![words(order, samples)])
    };
    // The A1000's hold the sample as it is. One above 12 bits is damage.
    let low = [0, 1, 0x123, 0xFFF, 5, 6, 7, 8];
    let mosaic_of = |file: RawFile| mosaic(&file.build());
    let uncompressed = mosaic_of(file(1, Little, &low));
    assert_eq!(uncompressed.bit_depth(), 12);
    assert_eq!(uncompressed.samples().as_u16(), Some(&low[..]));
    assert_eq!(uncompressed.damage(), None);
    let high = mosaic_of(file(1, Little, &[0, 1, 0x1000, 0xFFF, 5, 6, 7, 0xFFFF]));
    let cut = [0, 1, 0xFFF, 0xFFF, 5, 6, 7, 0xFFF];
    assert_eq!(high.samples().as_u16(), Some(&cut[..]));
    let damage = RawDamage::new(2, 0).unwrap().with_offset(2048 + 4);
    assert_eq!(high.damage(), Some(&damage));

    // The P7800's are big-endian and hold it in the upper bits, some with a half
    // below. No number of 16 bits is out of range.
    let halves = [0, 0x10, 0x1238, 0xFFE0, 0xFFFF, 6, 7, 8];
    let compressed = mosaic_of(file(34713, Big, &halves));
    assert_eq!(compressed.bit_depth(), 16);
    assert_eq!(compressed.samples().as_u16(), Some(&halves[..]));
    assert_eq!(compressed.damage(), None);

    let name = "16-bit words other than uncompressed 14-bit samples";
    for unlike in [
        RawFile {
            order: Big,
            ..file(1, Big, &low)
        },
        RawFile {
            order: Big,
            ..file(34713, Big, &low)
        },
        RawFile {
            bits: 16,
            ..file(1, Little, &low)
        },
        RawFile {
            bits: 14,
            ..file(34713, Big, &low)
        },
        RawFile {
            model: "NIKON D850",
            ..file(34713, Big, &low)
        },
        RawFile {
            model: "E5700",
            small_copy_first: Some((2, 2)),
            ..file(1, Little, &low)
        },
    ] {
        assert_unsupported(&unlike.build(), name);
    }
}

#[test]
fn high_efficiency_is_refused_whatever_its_tags_say() {
    let refusal = if cfg!(feature = "jpeg-xs") {
        refusals::HIGH_EFFICIENCY_HEADER
    } else {
        refusals::HIGH_EFFICIENCY
    };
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
        assert_unsupported(&bytes, refusal);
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
        (32767, 101, "in a layout raw-files does not know"),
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
    // Four samples a pixel, and tiles of three samples and of one of YCbCr.
    for (compression, photometric, samples, name) in [
        (
            1,
            32892,
            4,
            "four samples a pixel, merged from several shots",
        ),
        (
            7,
            6,
            3,
            "a YCbCr raw in lossless JPEG tiles, of a chroma subsampling other than 4:2:2 and \
             4:2:0",
        ),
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
            assert_eq!(frames(&bytes), []);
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

/// The raw size and the image size of a file of `made_by` whose ImageWidth and
/// ImageLength are 1024 and 512, in tiles of lossless JPEG with a color filter
/// array, once `change` has changed its raw directory.
fn sizes_in_tiles(
    made_by: MadeBy,
    change: impl FnOnce(&mut TiffBuilder, IfdId),
) -> (Option<Size>, Option<Size>) {
    let file = RawFile {
        size: (1024, 512),
        compression: Some(7),
        ..sized(made_by, 16)
    };
    let bytes = file.build_with(|builder, raw| {
        builder.long(raw, TILE_OFFSETS, &[2048, 2048]);
        change(builder, raw);
    });
    let file = CameraFile::from_bytes(&bytes).unwrap();
    (file.metadata().raw_size(), file.metadata().image_size())
}

#[test]
fn lossless_tiles_have_the_size_sony_records_without_their_padding() {
    let size = |width, height| Some(Size { width, height });
    let raw_size = |recorded: [u32; 2]| {
        sizes_in_tiles(SONY, |builder, raw| {
            builder.long(raw, RAW_IMAGE_SIZE, &recorded);
        })
        .0
    };
    assert_eq!(raw_size([520, 510]), size(520, 510));
    assert_eq!(raw_size([513, 1]), size(513, 1));
    assert_eq!(raw_size([1024, 512]), size(1024, 512));
    // Not the size that the tiles are for: a tile fewer, more than they hold,
    // none and one that no number of tiles holds.
    for recorded in [
        [512, 510],
        [1025, 510],
        [520, 513],
        [0, 510],
        [520, 0],
        [u32::MAX, 510],
        [520, u32::MAX],
    ] {
        assert_eq!(raw_size(recorded), size(1024, 512), "{recorded:?}");
    }

    // The medium and small raws, of three samples a pixel.
    let (ycbcr, _) = sizes_in_tiles(SONY, |builder, raw| {
        builder
            .remove(raw, PHOTOMETRIC_INTERPRETATION)
            .remove(raw, SAMPLES_PER_PIXEL)
            .short(raw, PHOTOMETRIC_INTERPRETATION, &[6])
            .short(raw, SAMPLES_PER_PIXEL, &[3])
            .long(raw, RAW_IMAGE_SIZE, &[520, 510]);
    });
    assert_eq!(ycbcr, size(520, 510));
}

#[test]
fn a_picture_past_the_size_sony_records_is_not_trusted() {
    let size = |width, height| Some(Size { width, height });
    for (crop, image_size) in [([512, 500], size(512, 500)), ([513, 500], size(520, 510))] {
        let sizes = sizes_in_tiles(SONY, |builder, raw| {
            builder
                .long(raw, RAW_IMAGE_SIZE, &[520, 510])
                .long(raw, 0xC61F, &[8, 4])
                .long(raw, 0xC620, &crop);
        });
        assert_eq!(sizes, (size(520, 510), image_size), "{crop:?}");
    }
}

#[test]
fn only_lossless_tiles_of_sony_have_a_size_of_their_own() {
    type Change = fn(&mut TiffBuilder, IfdId);
    let stored = Some(Size {
        width: 1024,
        height: 512,
    });
    let cases: [(&str, MadeBy, Change); 7] = [
        ("no tag", SONY, |builder, raw| {
            builder.remove(raw, RAW_IMAGE_SIZE);
        }),
        ("SHORTs", SONY, |builder, raw| {
            builder
                .remove(raw, RAW_IMAGE_SIZE)
                .short(raw, RAW_IMAGE_SIZE, &[520, 510]);
        }),
        ("three numbers", SONY, |builder, raw| {
            builder
                .remove(raw, RAW_IMAGE_SIZE)
                .long(raw, RAW_IMAGE_SIZE, &[520, 510, 1]);
        }),
        ("no tiles", SONY, |builder, raw| {
            builder.remove(raw, TILE_OFFSETS);
        }),
        ("Sony's lossy compression", SONY, |builder, raw| {
            builder
                .remove(raw, COMPRESSION)
                .short(raw, COMPRESSION, &[32767]);
        }),
        ("two samples a pixel", SONY, |builder, raw| {
            builder
                .remove(raw, SAMPLES_PER_PIXEL)
                .short(raw, SAMPLES_PER_PIXEL, &[2]);
        }),
        ("a NEF", NIKON, |_, _| {}),
    ];
    for (what, made_by, change) in cases {
        let (raw_size, _) = sizes_in_tiles(made_by, |builder, raw| {
            builder.long(raw, RAW_IMAGE_SIZE, &[520, 510]);
            change(builder, raw);
        });
        assert_eq!(raw_size, stored, "{what}");
    }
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
fn an_e5700s_small_copy_does_not_stand_in_for_its_raw_data() {
    type Damage = fn(&mut TiffBuilder, IfdId);
    // Each leaves the small copy as the only raw data that can be read. The
    // first leaves the whole directory out, and the others keep it.
    let damages: [(&str, Damage); 3] = [
        ("an entry of no known type", |builder, raw| {
            builder.raw(raw, 0x9999, 0xEEEE, 1, RawValue::Offset(0));
        }),
        ("no width", |builder, raw| {
            builder.remove(raw, IMAGE_WIDTH);
        }),
        ("nothing that says it is raw data", |builder, raw| {
            builder
                .remove(raw, PHOTOMETRIC_INTERPRETATION)
                .remove(raw, BITS_PER_SAMPLE)
                .short(raw, BITS_PER_SAMPLE, &[14; 5]);
        }),
    ];
    let small = Size {
        width: 2,
        height: 2,
    };
    for model in ["E5700", "E5400"] {
        let file = RawFile {
            model,
            small_copy_first: Some((small.width, small.height)),
            ..RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 16]])
        };
        let raw_size = |bytes: &[u8]| {
            let file = CameraFile::from_bytes(bytes).unwrap();
            file.metadata().raw_size()
        };
        let whole = Size {
            width: 4,
            height: 2,
        };
        assert_eq!(raw_size(&file.build()), Some(whole), "{model}");
        for (what, damage) in damages {
            let bytes = file.build_with(damage);
            // No other body is known to write such a copy.
            if model != "E5700" {
                assert_eq!(raw_size(&bytes), Some(small), "{model}, {what}");
                continue;
            }
            assert_eq!(raw_size(&bytes), None, "{what}");
            let (kind, text, offset) = refused(&bytes);
            assert_eq!(kind, ErrorKind::Malformed, "{what}: {text}");
            assert!(offset.is_some(), "{what}");
        }
    }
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

/// The mosaic of the file `bytes`.
fn mosaic(bytes: &[u8]) -> Mosaic {
    match read(bytes) {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The samples of `mosaic`.
fn samples(mosaic: &Mosaic) -> &[u16] {
    mosaic.samples().as_u16().unwrap()
}

/// `count` samples of 14 bits, each unlike its neighbors, whose two bytes
/// differ, so that a word read in the wrong order shows.
fn ramp(count: usize) -> Vec<u16> {
    (0..count)
        .map(|i| u16::try_from((i * 257 + 3) % 16_384).unwrap())
        .collect()
}

/// `values`, a grid with rows of `width`, as strips of `rows` rows each in
/// byte order `order`.
fn strips(order: Order, values: &[u16], width: usize, rows: usize) -> Vec<Vec<u8>> {
    values
        .chunks(width * rows)
        .map(|strip| words(order, strip))
        .collect()
}

#[test]
fn words_are_read_in_the_files_byte_order_from_one_strip_or_several() {
    let values = ramp(4 * 6);
    for order in ORDERS {
        // One strip, two of three rows, and four rows then two.
        for rows in [6, 3, 4] {
            let file = RawFile::nikon(order, (4, 6), strips(order, &values, 4, rows));
            let mosaic = mosaic(&file.build());
            let label = format!("{order:?}, {rows} rows");
            assert_eq!(samples(&mosaic), values, "{label}");
            assert_eq!(
                mosaic.size(),
                Size {
                    width: 4,
                    height: 6
                },
                "{label}"
            );
            assert_eq!(mosaic.bit_depth(), 14, "{label}");
            assert_eq!(mosaic.pattern().to_string(), "RGGB", "{label}");
            assert_eq!(mosaic.damage(), None, "{label}");
            assert_eq!(mosaic.default_crop(), None, "{label}");
        }
    }
}

#[test]
fn a_sony_files_words_are_little_endian_but_an_sr2s() {
    let values = ramp(4 * 2);
    for (model, order) in [("ILCE-7M4", Order::Little), ("DSC-R1", Order::Big)] {
        let file = RawFile {
            model,
            ..RawFile::sony((4, 2), vec![words(order, &values)])
        };
        // BitsPerSample says 12 on files of 14-bit samples.
        for bits in [14, 12] {
            let bytes = file.build_with(|builder, raw| {
                builder
                    .remove(raw, BITS_PER_SAMPLE)
                    .short(raw, BITS_PER_SAMPLE, &[bits]);
            });
            let mosaic = mosaic(&bytes);
            assert_eq!(samples(&mosaic), values, "{model}, {bits} bits");
            assert_eq!(mosaic.bit_depth(), 14, "{model}, {bits} bits");
        }
    }
}

#[test]
fn an_sr2_whose_makernote_is_left_out_keeps_its_byte_order() {
    // The cap leaves out the sample's MakerNote, of 31 entries, and no
    // directory that the samples need. It leaves out the encrypted one that
    // holds the levels too.
    let Some(path) = support::samples::path("sony-dsc-r1.sr2") else {
        return;
    };
    let limits = Limits::default().with_max_ifd_entries(30);
    let capped = Options::new().with_limits(limits).open(&path).unwrap();
    assert_eq!(capped.entries().skipped_directories().len(), 1);
    let whole = CameraFile::open(&path).unwrap();
    let samples = |file: &CameraFile<_>| match file.read_raw_image() {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic.into_samples(),
        other => panic!("no mosaic: {other:?}"),
    };
    assert_eq!(samples(&capped), samples(&whole));
}

#[test]
fn an_image_of_several_reads_keeps_its_order_and_its_damages_place() {
    // 2.5 MiB in one strip, which is read in pieces, with two words out of
    // range in the last.
    let (width, height) = (1024_u32, 1280_u32);
    let mut values = ramp(1024 * 1280);
    let first = 1024 * 1100 + 7;
    values[first] = 16_384;
    values[first + 1] = 16_383;
    values[first + 2] = 65_535;
    let file = RawFile::nikon(
        Order::Big,
        (width, height),
        vec![words(Order::Big, &values)],
    );
    let mosaic = mosaic(&file.build());

    values[first] = 16_383;
    values[first + 2] = 16_383;
    assert!(samples(&mosaic) == values, "a sample is out of its place");
    // The strip starts at byte 2048, and each sample takes two.
    let at = 2048 + 2 * u64::try_from(first).unwrap();
    let damage = RawDamage::new(2, 0).unwrap().with_offset(at);
    assert_eq!(mosaic.damage(), Some(&damage));
}

#[test]
fn the_cap_on_a_raw_image_counts_two_bytes_a_sample() {
    let bytes = RawFile::sony((4, 2), vec![vec![0; 16]]).build();
    for (cap, reads) in [(16, true), (15, false), (0, false)] {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        let image = file.unwrap().read_raw_image();
        match image {
            Ok(image) => assert!(reads && image.is_some(), "a cap of {cap}"),
            Err(error) => {
                assert!(!reads, "a cap of {cap}: {error}");
                assert_eq!(error.kind(), ErrorKind::LimitExceeded, "a cap of {cap}");
                assert_eq!(error.offset(), Some(2048), "a cap of {cap}");
            }
        }
    }
}

#[test]
fn a_strip_that_does_not_hold_whole_rows_is_malformed() {
    // 10 bytes and 6: 16 together, as two rows of 8 take.
    let file = RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 10], vec![0; 6]]);
    assert_eq!(refused(&file.build()).0, ErrorKind::Malformed);
}

#[test]
fn strips_that_overlap_ask_for_no_more_than_the_file_holds() {
    // 64 strips on the same 4096 bytes, for a grid of 262,144 bytes.
    let file = RawFile::nikon(Order::Little, (4, 32_768), vec![vec![0; 4096]]);
    let bytes = file.build_with(|builder, raw| {
        builder
            .remove(raw, STRIP_OFFSETS)
            .remove(raw, STRIP_BYTE_COUNTS)
            .long(raw, STRIP_OFFSETS, &[2048; 64])
            .long(raw, STRIP_BYTE_COUNTS, &[4096; 64]);
    });
    assert_eq!(refused(&bytes).0, ErrorKind::Malformed);
}

#[test]
fn the_largest_sides_a_directory_can_declare_ask_for_no_memory() {
    for file in [
        RawFile::nikon(Order::Little, (u32::MAX, u32::MAX), vec![vec![0; 16]]),
        RawFile::sony((u32::MAX, u32::MAX), vec![vec![0; 16]]),
    ] {
        assert_unsupported(&file.build(), "in a layout raw-files does not know");
    }
}

/// A Nikon file of 4 by 2 zero samples whose pattern's two tags are what
/// `tags` adds.
fn patterned(tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
    RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 16]]).build_with(|builder, raw| {
        builder
            .remove(raw, CFA_REPEAT_PATTERN_DIM)
            .remove(raw, CFA_PATTERN);
        tags(builder, raw);
    })
}

#[test]
fn the_pattern_is_rows_by_columns_of_exifs_colors() {
    use CfaColor::{Blue, Green, Red};
    // One row of three columns, and three rows of one.
    let wide = patterned(|builder, raw| {
        builder
            .short(raw, CFA_REPEAT_PATTERN_DIM, &[1, 3])
            .byte(raw, CFA_PATTERN, &[0, 1, 2]);
    });
    let mosaic_of_three = mosaic(&wide);
    let pattern = mosaic_of_three.pattern();
    assert_eq!(
        pattern.size(),
        Size {
            width: 3,
            height: 1
        }
    );
    assert_eq!(
        [0, 1, 2, 3].map(|x| pattern.color_at(x, 1)),
        [Red, Green, Blue, Red]
    );

    // The four colors of the Coolpix E5700, in the type that seven other
    // Coolpix bodies write.
    let four = patterned(|builder, raw| {
        builder
            .short(raw, CFA_REPEAT_PATTERN_DIM, &[2, 2])
            .undefined(raw, CFA_PATTERN, &[5, 3, 1, 4]);
    });
    assert_eq!(mosaic(&four).pattern().to_string(), "YCGM");
}

#[test]
fn a_pattern_that_a_body_records_one_row_off_is_the_samples() {
    // The P6000's and the E5700's tags, and one that a program put right.
    for (model, tag, expected) in [
        ("COOLPIX P6000", [1, 2, 0, 1], "RGGB"),
        ("COOLPIX P6000", [0, 1, 1, 2], "RGGB"),
        ("COOLPIX P6000", [2, 1, 1, 0], "BGGR"),
        ("E5700", [5, 3, 1, 4], "GMYC"),
        ("E5700", [1, 4, 5, 3], "GMYC"),
        // No other body's tag is touched.
        ("COOLPIX P7000", [1, 2, 0, 1], "GBRG"),
        ("NIKON D80", [1, 2, 0, 1], "GBRG"),
        ("E5400", [5, 3, 1, 4], "YCGM"),
    ] {
        let file = RawFile {
            model,
            small_copy_first: Some((2, 2)),
            ..RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 16]])
        };
        let bytes = file.build_with(|builder, raw| {
            builder
                .remove(raw, CFA_PATTERN)
                .byte(raw, CFA_PATTERN, &tag);
        });
        let pattern = mosaic(&bytes).pattern().to_string();
        assert_eq!(pattern, expected, "{model}, {tag:?}");
    }
    // As wide a tag of another shape is none of theirs.
    let file = RawFile {
        model: "COOLPIX P6000",
        ..RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 16]])
    };
    let bytes = file.build_with(|builder, raw| {
        builder
            .remove(raw, CFA_REPEAT_PATTERN_DIM)
            .remove(raw, CFA_PATTERN)
            .short(raw, CFA_REPEAT_PATTERN_DIM, &[1, 4])
            .byte(raw, CFA_PATTERN, &[1, 2, 0, 1]);
    });
    let size = mosaic(&bytes).pattern().size();
    assert_eq!((size.width, size.height), (4, 1));
}

#[test]
fn a_pattern_that_contradicts_itself_is_malformed() {
    for (tile, colors) in [
        ([2, 2], &[0, 1, 1][..]),
        ([2, 3], &[0, 1, 1, 2]),
        ([0, 2], &[0, 1]),
        ([2, 2], &[0, 1, 1, 7]),
        ([2, 2], &[255, 255, 255, 255]),
    ] {
        let bytes = patterned(|builder, raw| {
            builder
                .short(raw, CFA_REPEAT_PATTERN_DIM, &tile)
                .byte(raw, CFA_PATTERN, colors);
        });
        let (kind, text, offset) = refused(&bytes);
        assert_eq!(kind, ErrorKind::Malformed, "{tile:?} {colors:?}: {text}");
        assert!(offset.is_some(), "{tile:?} {colors:?}");
    }
}

#[test]
fn a_pattern_the_types_cannot_hold_is_unsupported() {
    // No tags, a white filter, and a tile of seven columns.
    for (tile, colors) in [
        (None, vec![]),
        (Some([2, 2]), vec![0, 1, 6, 2]),
        (Some([1, 7]), vec![0, 1, 2, 0, 1, 2, 0]),
    ] {
        let bytes = patterned(|builder, raw| {
            if let Some(tile) = tile {
                builder
                    .short(raw, CFA_REPEAT_PATTERN_DIM, &tile)
                    .byte(raw, CFA_PATTERN, &colors);
            }
        });
        let (kind, text, _) = refused(&bytes);
        assert_eq!(kind, ErrorKind::Unsupported, "{tile:?} {colors:?}: {text}");
    }
}

/// The DNG tags of a crop's corner and of its size.
const DEFAULT_CROP_ORIGIN: u16 = 0xC61F;
const DEFAULT_CROP_SIZE: u16 = 0xC620;

/// The rectangle of `width` by `height` at (`x`, `y`).
fn rectangle([x, y, width, height]: [u32; 4]) -> Rectangle {
    Rectangle {
        top_left: Point { x, y },
        size: Size { width, height },
    }
}

#[test]
fn the_picture_lies_where_the_makers_crop_says() {
    let nikon = |crop_area| RawFile {
        made_by: MadeBy::Nikon { crop_area },
        ..RawFile::nikon(Order::Little, (20, 6), vec![vec![0; 240]])
    };
    let sony = RawFile::sony((20, 6), vec![vec![0; 240]]);
    let default_crop = |[x, y, width, height]: [u32; 4]| {
        move |builder: &mut TiffBuilder, raw| {
            builder.long(raw, DEFAULT_CROP_ORIGIN, &[x, y]).long(
                raw,
                DEFAULT_CROP_SIZE,
                &[width, height],
            );
        }
    };
    for (what, bytes, crop) in [
        (
            "CropArea",
            nikon(Some([2, 1, 4, 3])).build(),
            Some([2, 1, 4, 3]),
        ),
        // It would end a column past the grid.
        (
            "CropArea off the grid",
            nikon(Some([17, 1, 4, 3])).build(),
            None,
        ),
        (
            "DefaultCrop",
            sony.build_with(default_crop([1, 2, 6, 4])),
            Some([1, 2, 6, 4]),
        ),
        (
            "both",
            nikon(Some([2, 1, 4, 3])).build_with(default_crop([1, 2, 6, 4])),
            Some([1, 2, 6, 4]),
        ),
        (
            "DefaultCrop off the grid",
            sony.build_with(default_crop([1, 3, 6, 4])),
            None,
        ),
        ("neither", sony.build(), None),
    ] {
        let expected = crop.map(rectangle);
        assert_eq!(mosaic(&bytes).default_crop(), expected, "{what}");
        // The size of the picture is the same one the metadata gives.
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let raw_size = file.metadata().raw_size();
        assert_eq!(
            file.metadata().image_size(),
            expected.map(|crop| crop.size).or(raw_size),
            "{what}"
        );
    }
}

#[test]
fn a_raw_image_reads_twice_and_after_the_reader_was_used() {
    let values = ramp(4 * 2);
    let bytes = RawFile::sony((4, 2), vec![words(Order::Little, &values)]).build();
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let first = file.read_raw_image().unwrap();
    for entry in file.entries() {
        file.read_value(entry).unwrap();
    }
    assert_eq!(file.read_raw_image().unwrap(), first);
}

/// What a [`HoldsTheDecode`] was asked for, and what it does next.
struct Watch {
    /// Where the preview starts.
    preview_at: u64,
    /// Told of the first read of the decode; `None` until the file is open.
    under_way: Option<mpsc::Sender<()>>,
    /// The reads served since then: whether each was the preview's.
    served: Vec<bool>,
    /// When the decode was first held up.
    held_since: Option<Instant>,
}

/// A reader that serves the first read of a decode, and no other until the
/// preview has been read.
///
/// It holds the decode up with the error `Interrupted`, after which
/// `Read::read_exact` asks again. It cannot wait inside a read, since the
/// library then has the handle locked and the preview would wait too.
struct HoldsTheDecode {
    inner: Cursor<Vec<u8>>,
    watch: Arc<Mutex<Watch>>,
}

/// How long the decode is held up before the test fails. No test that passes
/// waits for it.
const AT_MOST: Duration = Duration::from_secs(30);

impl Read for HoldsTheDecode {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut watch = self.watch.lock().unwrap();
        if let Some(under_way) = &watch.under_way {
            let of_preview = self.inner.position() == watch.preview_at;
            if watch.served.is_empty() {
                under_way.send(()).unwrap();
            } else if !of_preview && !watch.served.contains(&true) {
                let since = *watch.held_since.get_or_insert_with(Instant::now);
                return Err(if since.elapsed() < AT_MOST {
                    io::ErrorKind::Interrupted.into()
                } else {
                    io::Error::other("no preview was read during the decode")
                });
            }
            watch.served.push(of_preview);
        }
        self.inner.read(buf)
    }
}

impl Seek for HoldsTheDecode {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.inner.seek(to)
    }
}

/// Checks that a preview is read between two reads of `decode`.
fn assert_a_preview_is_read_during(
    decode: impl Fn(&CameraFile<HoldsTheDecode>) -> Result<RawImage, Error> + Sync,
) {
    // A DNG of two strips, with a JPEG preview past them.
    let jpeg = support::jpeg_stub::stub((16, 8));
    let dng = RawDng::uncompressed(Order::Little, &ramp(8), 4, Cut::Strips(1), 16, 0);
    let bytes = dng.build_with(|builder, ifd0| {
        let preview = builder.ifd();
        let blob = builder.blob_at(300_000, &jpeg);
        builder
            .subifds(ifd0, &[preview])
            .long(preview, 0x00FE, &[1])
            .long(preview, IMAGE_WIDTH, &[16])
            .long(preview, IMAGE_LENGTH, &[8])
            .short(preview, BITS_PER_SAMPLE, &[8; 3])
            .short(preview, COMPRESSION, &[7])
            .short(preview, PHOTOMETRIC_INTERPRETATION, &[6])
            .short(preview, SAMPLES_PER_PIXEL, &[3])
            .long_blob(preview, STRIP_OFFSETS, blob)
            .long_blob_len(preview, STRIP_BYTE_COUNTS, blob);
    });
    let expected = read(&bytes).unwrap().unwrap();

    let (sender, under_way) = mpsc::channel();
    let watch = Arc::new(Mutex::new(Watch {
        preview_at: 0,
        under_way: None,
        served: Vec::new(),
        held_since: None,
    }));
    let file = CameraFile::from_reader(HoldsTheDecode {
        inner: Cursor::new(bytes),
        watch: Arc::clone(&watch),
    })
    .unwrap();
    let [preview] = file.previews() else {
        panic!("one preview: {:?}", file.previews());
    };
    {
        let mut watch = watch.lock().unwrap();
        watch.preview_at = preview.byte_range().start;
        watch.under_way = Some(sender);
    }

    let image = thread::scope(|scope| {
        let decoding = scope.spawn(|| decode(&file));
        under_way.recv_timeout(AT_MOST).expect("a decode under way");
        assert_eq!(file.read_preview(preview).unwrap(), jpeg);
        decoding.join().unwrap()
    });
    assert_eq!(image.unwrap(), expected);
    let served = &watch.lock().unwrap().served;
    let preview = served.iter().position(|&of_preview| of_preview);
    assert_eq!(preview, Some(1), "{served:?}");
    assert!(served.len() > 2, "the decode went on after it: {served:?}");
}

#[test]
fn a_preview_is_read_while_another_thread_decodes_the_raw_image() {
    assert_a_preview_is_read_during(|file| Ok(file.read_raw_image()?.expect("an image")));
}

#[test]
fn a_preview_is_read_while_another_thread_decodes_a_raw_frame() {
    assert_a_preview_is_read_during(|file| file.read_raw_frame(&file.raw_frames()[0]));
}
