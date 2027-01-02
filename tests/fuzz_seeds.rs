// SPDX-License-Identifier: GPL-3.0-or-later

//! The seeds of the `open`, `jpeg_segments`, `boxes`, `raw_image`, `lossless_jpeg`,
//! `high_efficiency`, `opcode_list`, `xmp`, `iim` and `photoshop` fuzz targets, written from the integration tests' fixtures: the RAW
//! files into `fuzz/seeds/open/`, the JPEG files into
//! `fuzz/seeds/jpeg_segments/`, the CR3 files into `fuzz/seeds/boxes/`, the tiny raw files into
//! `fuzz/seeds/raw_image/`, the streams into `fuzz/seeds/lossless_jpeg/` and
//! `fuzz/seeds/high_efficiency/`, the opcode lists into `fuzz/seeds/opcode_list/`, the
//! XMP packets into `fuzz/seeds/xmp/`,
//! the IIM blocks into `fuzz/seeds/iim/` and the lists of Photoshop's
//! image resources into `fuzz/seeds/photoshop/`.
//!
//! A fuzzer reaches the Nikon, Sony or Canon reader only by building a layout that
//! the format detection accepts, which it does by luck. Likewise, it builds
//! an Exif segment that holds a TIFF structure, an MPF segment that holds
//! an index, or a maker's MakerNote only by luck. So each target starts
//! from files that hold them:
//!
//! - files built in code: for `open`, the NEF layouts of
//!   `tests/support/nef.rs`, a NEF file whose menu settings come from a Z 9
//!   menu block, the files of each generation of Sony's family of
//!   `tests/support/arw.rs`, the DNG files of `tests/support/dng.rs`, and a TIFF
//!   picture with a Nikon MakerNote of
//!   `tests/support/nikon_tiff.rs`, big-endian only, as the Exif
//!   standard's sample is; for `jpeg_segments`, the JPEG files
//!   of `tests/support/jpeg_files.rs`, all but the RX100 IV's and the
//!   ILCE-6000's. Each is in both byte orders, but the two JPEG files with
//!   neither a TIFF structure nor an MPF index;
//! - real files committed in `tests/fixtures/`, which its README lists,
//!   copied as they are, in their own byte order: for `open`, the Z 9's
//!   three NEF files and frames 4, 42 and 49 of the D600 session; for
//!   `jpeg_segments`, the Z 9's four JPEG files and frame 4's JPEG.
//!
//! The `boxes` target starts from the small CR3 files of `tests/support/cr3.rs`, and
//! from one with a Canon MakerNote. That one, a JPEG and two DNG files with such a
//! MakerNote are of `tests/support/canon_files.rs`.
//!
//! The `raw_image` target starts from the raw files of
//! `tests/support/built_raw.rs` and `tests/support/raw_dng.rs`, one for each
//! layout that is decoded and one for each way its data can be damaged. The
//! `lossless_jpeg` target starts from streams of
//! `tests/support/lossless_jpeg.rs`, the `high_efficiency` target from streams of
//! `tests/support/high_efficiency.rs`, and the `opcode_list` target from short lists
//! built here.
//!
//! The `xmp` target starts from the packets of `tests/support/xmp_packets.rs`:
//! one of each form a value takes, one of the XML features the reader
//! reads, and three in the shapes measured files show. The `iim` and
//! `photoshop` targets start from the blocks and resource lists of
//! `tests/support/iim_blocks.rs`.
//!
//! The `open` and the `tiff_walk` targets have the two small CR2 files of
//! `tests/support/cr2.rs`.
//!
//! [`open_seeds`], [`cr2_seeds`], [`jpeg_segments_seeds`], [`boxes_seeds`], [`raw_image_seeds`],
//! [`lossless_jpeg_seeds`], [`high_efficiency_seeds`], [`opcode_list_seeds`],
//! [`xmp_seeds`], [`iim_seeds`] and [`photoshop_seeds`] list them. The `open` target
//! takes the `jpeg_segments` and the `boxes` seeds too, as JPEG and CR3 files are
//! something it must open, and reaches the Nikon, Sony and Canon MakerNote readers through
//! them.
//!
//! The fixtures live in `tests/`, outside the library, so this test writes
//! and checks the seed files, as the unit tests of the TIFF reader do for
//! theirs. The ignored test `write_fuzz_seeds` regenerates the files after
//! a fixture changes, and `the_open_fuzz_seeds_match_the_fixtures`,
//! `the_jpeg_segments_fuzz_seeds_match_the_fixtures`,
//! `the_cr2_seeds_of_tiff_walk_match_the_files`,
//! `the_boxes_fuzz_seeds_match_the_builder` and
//! `the_raw_image_fuzz_seeds_match_the_files`,
//! `the_lossless_jpeg_fuzz_seeds_match_the_streams`,
//! `the_high_efficiency_fuzz_seeds_match_the_streams`,
//! `the_opcode_list_fuzz_seeds_match_the_lists`,
//! `the_xmp_fuzz_seeds_match_the_packets` and
//! `the_iim_and_photoshop_fuzz_seeds_match_the_blocks` fail when a file
//! is missing or has gone stale.

mod support;

use std::path::{Path, PathBuf};

use raw_files::{
    CameraFile, ErrorKind, MenuItem, MenuSettingOrigin, Opcode, PreviewFormat, RawImage,
};

use support::arw::{
    a100_file, arq_file, arw2_file, arw4_file, arw4_medium_file, sr2_file, srf_file,
};
use support::built_raw::{MadeBy, RawFile, words};
use support::canon::{color_data, older, rf};
use support::canon_files;
use support::cr2::{RAW_SIZE, cr2, cr2_with_large_thumbnail, in_slices};
use support::cr3::{self, SizeForm};
use support::dng::{converted_file, dng_file, dng_file_in};
use support::fixtures::{
    D600_FRAME_4_JPEG, Z9_1X1, Z9_16X9_JPEG, Z9_DX, Z9_DX_JPEG, Z9_FX_JPEG, Z9_PINPOINT,
    Z9_PINPOINT_JPEG, d600_frame, read_fixture,
};
use support::high_efficiency::{Coding, HighEfficiency};
use support::jpeg_builder::JpegBuilder;
use support::jpeg_files::{
    CAMERA_MAKE, ILCE7M3_MAIN, MAIN, Z9Mode, a100_jpeg, camera_jpeg, camera_jpeg_with_metadata,
    d1h_jpeg, d70_jpeg, d5300_jpeg, exif_jpeg, ilce7m3_jpeg, ilce7m4_jpeg, padded_jpeg, plain_jpeg,
    z9_jpeg,
};
use support::lossless_jpeg::{
    LosslessJpeg, even_codes, places_of_tiles, uneven_codes, units_of_tiles,
};
use support::nef::{
    IN_TABLE, TABLE_KEY, d1h_file, d1h_file_with, d300_file, nikon_apply, z6iii_file, z9_file,
    z9_menu_block_file, z9_menu_block_file_with,
};
use support::nikon_codes::{AFTER_SPLIT_12, LOSSLESS_14, LOSSY_12, block, encode, lossless_block};
use support::nikon_tiff::nikon_tiff;
use support::packed::{Packed, in_two_fields};
use support::raw_dng::{Coder, Cut, RawDng, Stored, opcode_list};
use support::sony_arw1::Bits;
use support::sony_blocks::{USUAL_KNOTS, encode as encode_blocks};
use support::sony_private::{EncryptedBlock, KEY};
use support::tiff_builder::{ORDERS, Order, SHORT, SSHORT, TiffBuilder};
use support::{iim_blocks, xmp_packets};

/// The picture's size in the TIFF picture's seed: 16 by 10 pixels, 480
/// bytes, where the standard's sample takes 921,600.
const TIFF_SEED_PICTURE: (u32, u32) = (16, 10);

/// A layout built in code, once: the stem and extension of its file names,
/// and a builder for the fixture in a given byte order.
type Layout = (&'static str, &'static str, fn(Order) -> Vec<u8>);

/// Each of `layouts` in both byte orders: each file name, the stem, `le`
/// or `be` and the extension, with the bytes of the fixture it holds.
fn in_both_orders(layouts: &[Layout]) -> Vec<(String, Vec<u8>)> {
    let mut seeds = Vec::new();
    for order in ORDERS {
        let suffix = match order {
            Order::Little => "le",
            Order::Big => "be",
        };
        for (stem, extension, build) in layouts {
            seeds.push((format!("{stem}-{suffix}.{extension}"), build(order)));
        }
    }
    seeds
}

/// The RAW fixtures and a TIFF picture as starting inputs for the `open`
/// target: each file name with the bytes of the fixture it holds, in both
/// byte orders for those built in code but the TIFF picture, and once for
/// the TIFF picture, the three stripped Z 9 files and the three stripped
/// D600 frames.
fn open_seeds() -> Vec<(String, Vec<u8>)> {
    let mut seeds = in_both_orders(&[
        ("nikon-z9", "nef", |order| z9_file(order, 1).bytes),
        ("nikon-z6iii-1x1", "nef", |order| z6iii_file(order, 1).bytes),
        ("nikon-d300", "nef", |order| d300_file(order, 1).bytes),
        ("nikon-d1h", "nef", |order| d1h_file(order).bytes),
        // The D1H's MakerNote IFD after the short header of the earliest
        // Coolpix bodies, which is read only in a little-endian file.
        ("nikon-d1h-short-header", "nef", |order| {
            d1h_file_with(order, b"Nikon\0\x01\0", None).0.bytes
        }),
        ("sony-arw4", "arw", |order| arw4_file(order, 1).0.bytes),
        ("sony-arw4-medium", "arw", |order| {
            arw4_medium_file(order).0.bytes
        }),
        ("sony-arw2", "arw", |order| arw2_file(order, 1).0.bytes),
        ("sony-arq", "arq", |order| arq_file(order).0.bytes),
        ("sony-sr2", "sr2", |order| sr2_file(order).0.bytes),
        ("sony-srf", "srf", |order| srf_file(order).0.bytes),
        ("sony-a100", "arw", |order| a100_file(order).0.bytes),
        ("nikon-z9-menu-block", "nef", z9_menu_block_file),
        ("dng", "dng", |order| dng_file(order, "SONY").bytes),
        ("dng-64-bit", "dng", |order| {
            dng_file_in(TiffBuilder::big(order), "SONY").bytes
        }),
        ("dng-of-a-nef", "dng", |order| {
            converted_file(order, &z9_file(order, 1).bytes, |_, _, _| {})
        }),
        ("dng-of-an-arw", "dng", |order| {
            converted_file(order, &arw4_file(order, 1).0.bytes, |_, _, _| {})
        }),
    ]);
    // A TIFF picture, laid out as the Exif standard's sample, which is
    // big-endian, so in one byte order only. Its picture is small, so that
    // the seed is: the MakerNote and its JPEG are what the target needs.
    seeds.push((
        "tiff-picture-nikon.tif".to_owned(),
        nikon_tiff(TIFF_SEED_PICTURE).0,
    ));
    // A Canon MakerNote under Exif's tag and in the private data. Canon writes its
    // files in one byte order.
    seeds.push((
        "canon-merged.dng".to_owned(),
        canon_files::merged_dng(older),
    ));
    seeds.push((
        "canon-converted.dng".to_owned(),
        canon_files::converted_dng(rf),
    ));
    seeds.extend(cr2_seeds());
    // Real files, so in one byte order only, and under the names they are
    // committed by.
    for name in [Z9_DX, Z9_1X1, Z9_PINPOINT] {
        seeds.push((name.to_owned(), read_fixture(name)));
    }
    // The D600 frames lie in a folder of their own, so the folder's name
    // goes into the seed's: `nikon-d600-frame-04.nef`.
    for frame in [4, 42, 49] {
        let name = d600_frame(frame);
        seeds.push((name.replace('/', "-"), read_fixture(&name)));
    }
    seeds
}

/// The small CR2 files of `tests/support/cr2.rs` as starting inputs, in the one byte
/// order that Canon writes: for the `open` target, and for the `tiff_walk` target, whose
/// other seeds have no chain as long as a CR2's.
fn cr2_seeds() -> Vec<(String, Vec<u8>)> {
    vec![
        ("canon.cr2".to_owned(), cr2().bytes()),
        (
            "canon-large-thumbnail.cr2".to_owned(),
            cr2_with_large_thumbnail().bytes(),
        ),
    ]
}

/// The JPEG files as starting inputs for the `jpeg_segments` target, and
/// for the `open` target too: each file name with the bytes of the file it
/// holds, in both byte orders for those built in code with a TIFF
/// structure and an MPF index, once for those with neither, and once for
/// the four stripped Z 9 JPEGs and the stripped JPEG of frame 4 of the
/// D600 session.
fn jpeg_segments_seeds() -> Vec<(String, Vec<u8>)> {
    let mut seeds = in_both_orders(&[
        ("exif", "jpg", |order| exif_jpeg(order).0.bytes),
        ("camera", "jpg", |order| {
            camera_jpeg_with_metadata(order).0.bytes
        }),
        ("camera-jfif-first", "jpg", |order| {
            camera_jpeg(order, true).0.bytes
        }),
        ("nikon-z9", "jpg", |order| {
            z9_jpeg(order, order, Z9Mode::Fx, MAIN, false).built.bytes
        }),
        ("nikon-z9-1x1", "jpg", |order| {
            z9_jpeg(order, order, Z9Mode::Square, (2752, 2752), false)
                .built
                .bytes
        }),
        ("nikon-d5300", "jpg", |order| d5300_jpeg(order).built.bytes),
        ("nikon-d70", "jpg", |order| {
            d70_jpeg(order, false).0.built.bytes
        }),
        ("nikon-d1h", "jpg", |order| {
            d1h_jpeg(order, CAMERA_MAKE, |_, _| {}).0.built.bytes
        }),
        ("sony-ilce7m3", "jpg", |order| {
            ilce7m3_jpeg(order, ILCE7M3_MAIN).built.bytes
        }),
        ("sony-ilce7m4", "jpg", |order| {
            ilce7m4_jpeg(order).built.bytes
        }),
        ("sony-a100", "jpg", |order| a100_jpeg(order).built.bytes),
    ]);
    seeds.push(("canon.jpg".to_owned(), canon_files::jpeg(older)));
    seeds.push(("plain.jpg".to_owned(), plain_jpeg().bytes));
    seeds.push(("padded.jpg".to_owned(), padded_jpeg().bytes));
    seeds.push(("photoshop-split.jpg".to_owned(), photoshop_split_jpeg()));
    // Real files, so in one byte order only, and under the names they are
    // committed by.
    for name in [Z9_FX_JPEG, Z9_DX_JPEG, Z9_16X9_JPEG, Z9_PINPOINT_JPEG] {
        seeds.push((name.to_owned(), read_fixture(name)));
    }
    // The D600's lies in the session's folder, so the folder's name goes
    // into the seed's: `nikon-d600-frame-04.jpg`.
    seeds.push((
        D600_FRAME_4_JPEG.replace('/', "-"),
        read_fixture(D600_FRAME_4_JPEG),
    ));
    seeds
}

/// A JPEG file whose list of Photoshop's image resources is split over two
/// APP13 segments, the cut inside the block, with an Exif segment between
/// them.
fn photoshop_split_jpeg() -> Vec<u8> {
    let resources = iim_blocks::resources_with_others();
    let (first, second) = resources.split_at(resources.len() / 2);
    let mut exif = TiffBuilder::new(Order::Little);
    let ifd0 = exif.ifd();
    exif.ascii(ifd0, 0x010F, "Canon");
    let mut builder = JpegBuilder::new();
    builder
        .photoshop(first)
        .exif(&exif.build().bytes)
        .photoshop(second);
    builder.build().bytes
}

/// The IIM blocks as starting inputs for the `iim` target: each file name
/// with the block's bytes.
fn iim_seeds() -> Vec<(String, Vec<u8>)> {
    vec![
        ("editor.iim".to_owned(), iim_blocks::editor()),
        (
            "every-core-dataset.iim".to_owned(),
            iim_blocks::every_core_dataset(),
        ),
        ("latin1-padded.iim".to_owned(), iim_blocks::latin1_padded()),
    ]
}

/// The resource lists as starting inputs for the `photoshop` target: each
/// file name with the list's bytes.
fn photoshop_seeds() -> Vec<(String, Vec<u8>)> {
    vec![
        (
            "with-others.8bim".to_owned(),
            iim_blocks::resources_with_others(),
        ),
        ("two-blocks.8bim".to_owned(), iim_blocks::two_blocks()),
    ]
}

/// Tiny raw files as starting inputs for the `raw_image` target: each file
/// name with the bytes of the file. They hold 14-bit samples in 16-bit
/// words, in each byte order and from one strip or several, with a crop of
/// each maker's, and one has words out of range. Seven hold packed samples, one
/// for each form that a DSLR, a Z body or the Coolpix P340 writes. Six are of the
/// other layouts of Nikon's compact cameras. One of those has the record of the
/// levels, and two a pattern that is one row off. Three record what develops
/// the samples: a Nikon black level with gains from ColorBalance, Nikon gains
/// from WB_RBLevels, and Sony's levels and gains from its encrypted
/// directory. Two hold Sony's lossless tiles, one of them damaged. Those of CR2 files
/// are [`cr2_mosaic_seeds`], and those of DNG files [`dng_seeds`].
fn raw_image_seeds() -> Vec<(String, Vec<u8>)> {
    let samples: Vec<u16> = (0..24).map(|i| i * 641 + 5).collect();
    let mut damaged = samples.clone();
    damaged[22..].fill(u16::MAX);
    let strips = |order, samples: &[u16]| -> Vec<Vec<u8>> {
        samples
            .chunks(12)
            .map(|strip| words(order, strip))
            .collect()
    };
    let nikon = |order, samples: &[u16]| RawFile {
        made_by: MadeBy::Nikon {
            crop_area: Some([1, 1, 2, 4]),
        },
        ..RawFile::nikon(order, (4, 6), strips(order, samples))
    };
    let sr2 = RawFile {
        model: "DSC-R1",
        ..RawFile::sony((4, 6), vec![words(Order::Big, &samples)])
    };
    let arw = RawFile::sony((4, 6), vec![words(Order::Little, &samples)]);
    // Compressed: lossless, and lossy with a split row, whole and cut short.
    let values: Vec<i32> = (0..24).map(|i| 290 + i * 7 % 20).collect();
    let compressed = |bits, strip, block| RawFile {
        made_by: MadeBy::Nikon {
            crop_area: Some([1, 1, 2, 4]),
        },
        ..RawFile::nikon_compressed(Order::Little, (4, 6), bits, strip, block)
    };
    let lossless = compressed(
        14,
        encode(&values, 4, LOSSLESS_14, None).bytes(),
        lossless_block(Order::Little),
    );
    let split = Some((3, AFTER_SPLIT_12));
    let strip = encode(&values, 4, LOSSY_12, split).bytes();
    let anchors: Vec<u16> = (0..=256).map(|i| (i * 16).min(4095)).collect();
    let lossy = |strip| {
        let block = block(Order::Little, [0x44, 0x20], &anchors, Some(3));
        compressed(12, strip, block)
    };
    let high_efficiency_file = RawFile {
        compression: Some(34713),
        made_by: MadeBy::Nikon {
            crop_area: Some([2, 2, 36, 4]),
        },
        ..RawFile::nikon(
            Order::Little,
            (40, 8),
            vec![
                high_efficiency((40, 8), |_| Coding::new(4, 12))
                    .write()
                    .bytes,
            ],
        )
    };
    // The black level and the gains, these from an encrypted record.
    let mut color_balance = b"0205".to_vec();
    color_balance.resize(18, 0);
    color_balance.extend([583, 264, 264, 349].iter().flat_map(|&n| Order::Big.u16(n)));
    nikon_apply(TABLE_KEY, &mut color_balance, 4);
    let levels = nikon(Order::Big, &samples).build_with_makernote(|builder, makernote| {
        builder
            .ascii(makernote, 0x001D, IN_TABLE)
            .short(makernote, 0x003D, &[600; 4])
            .undefined(makernote, 0x0097, &color_balance)
            .long(makernote, 0x00A7, &[0]);
    });
    let wb_rb_levels = nikon(Order::Little, &samples).build_with_makernote(|builder, makernote| {
        let levels = [(424, 256), (437, 256), (256, 256), (256, 256)];
        builder.rational(makernote, 0x000C, &levels);
    });
    let sony_levels = RawFile {
        encrypted: Some(EncryptedBlock::new(
            4098,
            KEY,
            &[
                (0x7310, SHORT, &[512; 4]),
                (0x7313, SSHORT, &[2516, 1024, 1024, 1600]),
                (0x787F, SHORT, &[15360; 3]),
            ],
        )),
        ..arw.clone()
    }
    .build_with(|builder, raw| {
        builder
            .short(raw, 0xC61D, &[16383])
            .long(raw, 0xC61F, &[1, 1])
            .long(raw, 0xC620, &[2, 4]);
    });
    // Compressed: a block at each of the five steps, on the curve of nearly
    // every file, and the same with a block of zeros and one of ones.
    let codes: Vec<u16> = (0..192)
        .map(|at| 300 + (at / 2 % 16) * [1, 16, 32, 64, 96, 1][usize::from(at / 32)])
        .collect();
    let blocks = encode_blocks(&codes);
    let in_blocks = |strip| {
        RawFile::sony_compressed((32, 6), strip, USUAL_KNOTS).build_with(|builder, raw| {
            builder
                .long(raw, 0xC61F, &[1, 1])
                .long(raw, 0xC620, &[30, 4]);
        })
    };
    let mut damaged_blocks = blocks.clone();
    damaged_blocks[32..48].fill(0);
    damaged_blocks[64..80].fill(0xFF);
    // Its two positions differ, so that its codes are read: above the curve.
    damaged_blocks[67] = 0xC3;
    // Packed: 102 samples a row, which fill no last group of 4 or 10 and
    // whose bytes tell each form from the others. The big-endian DSLR's are
    // in strips of two rows.
    let packed = |form: Packed, rows| {
        let most = u16::MAX >> (16 - form.bits());
        let samples: Vec<u16> = (0..102 * 6)
            .map(|i: u16| i.wrapping_mul(641) & most)
            .collect();
        let file = form.file(&samples, 102, rows);
        match file.made_by {
            MadeBy::Nikon { .. } => RawFile {
                made_by: MadeBy::Nikon {
                    crop_area: Some([1, 1, 100, 4]),
                },
                ..file
            }
            .build(),
            MadeBy::Sony => file.build_with(|builder, raw| {
                builder
                    .long(raw, 0xC61F, &[1, 1])
                    .long(raw, 0xC620, &[100, 4]);
            }),
        }
    };
    // Lossless: a picture two tiles wide, whole, and with a sample above 14
    // bits in the first tile and the second one cut short. Each tile has the
    // one row of places that the picture reaches.
    let mut picture: Vec<u16> = (0..514 * 2).map(|i: u16| 512 + i * 13 % 4096).collect();
    let in_tiles = |picture: &[u16], cut| {
        let jpeg = LosslessJpeg::sony_tile();
        let mut tiles: Vec<Vec<u8>> = places_of_tiles(picture, 514, |_, _| 0)
            .iter()
            .map(|places| jpeg.encode(places))
            .collect();
        if cut {
            tiles[1].truncate(jpeg.headers().len() + 3);
        }
        RawFile::sony_lossless((514, 2), tiles).build_with(|builder, raw| {
            builder
                .long(raw, 0xC61F, &[1, 1])
                .long(raw, 0xC620, &[512, 1]);
        })
    };
    let lossless_tiles = in_tiles(&picture, false);
    picture[7] = 20_000;
    let damaged_tiles = in_tiles(&picture, true);
    // YCbCr: such a picture in both subsamplings, one of them with a sample above
    // 15 bits and the second tile cut short, and a small raw of Nikon's.
    let in_units = |sampling: (u8, u8), damaged| {
        let mut luma: Vec<u16> = (0..514 * 2).map(|i: u16| 1100 + i * 13 % 4096).collect();
        if damaged {
            luma[7] = 40_000;
        }
        let places = (usize::from(sampling.0), usize::from(sampling.1));
        let chroma: Vec<u16> = (0..1028 / places.0 / places.1)
            .map(|i| 16_384 + i as u16 % 97)
            .collect();
        let jpeg = LosslessJpeg::sony_ycbcr_tile(sampling);
        let units = units_of_tiles(&luma, [&chroma; 2], 514, places, |_, _| 0);
        let mut tiles: Vec<Vec<u8>> = units.iter().map(|units| jpeg.encode(units)).collect();
        if damaged {
            tiles[1].truncate(jpeg.headers().len() + 3);
        }
        let subsampling = [sampling.0, sampling.1].map(u16::from);
        RawFile::sony_ycbcr((514, 2), subsampling, tiles).build_with(|builder, raw| {
            builder
                .long(raw, 0xC61F, &[2, 0])
                .long(raw, 0xC620, &[512, 2]);
        })
    };
    // The first ARW files: an image of 5 by 11, whole, and with a sum out of
    // range and an end before the last column.
    let first: Vec<u16> = (0..55).map(|i: u16| i * 641 % 4096).collect();
    let mut damaged_first = Bits::default();
    for difference in [4000, 200, -4500, 900].into_iter().cycle().take(44) {
        damaged_first.difference(difference);
    }
    let first_arw = |strip| RawFile::sony_arw1((5, 11), strip).build();
    // The compact cameras': 32-bit words with a tail and without, 16-bit words
    // with the sample in the upper bits, and in the lower ones with one out of
    // range, and two fields. At 64 columns no other layout has their sizes.
    let of_12_bits: Vec<u16> = (0..64 * 6)
        .map(|i: u16| i.wrapping_mul(641) & 0xFFF)
        .collect();
    let mut nrw_record = b"NRW 0102".to_vec();
    nrw_record.resize(72, 0);
    nrw_record[32] = 200;
    for (field, level) in nrw_record[56..].chunks_mut(4).zip([278_u32, 512, 510, 868]) {
        field.copy_from_slice(&level.to_le_bytes());
    }
    let in_words = Packed::Words32.file(&of_12_bits, 64, 6);
    let mut with_tail = RawFile {
        model: "COOLPIX P6000",
        ..in_words.clone()
    };
    with_tail.strips[0].resize(4096, 0xFF);
    let one_row_off = |file: &RawFile, tag: [u8; 4]| {
        file.build_with(|builder, raw| {
            builder.remove(raw, 0x828E).undefined(raw, 0x828E, &tag);
        })
    };
    let compact_words = |model, compression, order, samples: &[u16]| {
        RawFile {
            model,
            bits: 12,
            compression: Some(compression),
            ..RawFile::nikon(Order::Little, (64, 6), vec![words(order, samples)])
        }
        .build()
    };
    let upper: Vec<u16> = of_12_bits.iter().map(|sample| sample << 4 | 8).collect();
    let mut lower = of_12_bits.clone();
    lower[7] = 0x1000;
    let in_fields = in_two_fields(&of_12_bits, 64, 6);
    let four_colors = RawFile {
        model: "E5700",
        small_copy_first: Some((2, 2)),
        ..in_fields.clone()
    };
    let small = RawFile {
        bits: 12,
        compression: Some(34713),
        ..RawFile::nikon(
            Order::Little,
            (4, 6),
            vec![(0..72_u16).map(|i| (i * 7) as u8).collect()],
        )
    };
    [
        (
            "sony-first-arw.arw",
            first_arw(Bits::of(&first, 5).bytes_with_end()),
        ),
        (
            "sony-first-arw-damaged.arw",
            first_arw(damaged_first.bytes()),
        ),
        ("sony-ycbcr-420.arw", in_units((2, 2), false)),
        ("sony-ycbcr-422-damaged.arw", in_units((2, 1), true)),
        ("nikon-small.nef", small.build()),
        (
            "nikon-compact-32-bit-words-levels.nrw",
            in_words.build_with_makernote(|builder, makernote| {
                builder.undefined(makernote, 0x0014, &nrw_record);
            }),
        ),
        (
            "nikon-compact-tail.nrw",
            one_row_off(&with_tail, [1, 2, 0, 1]),
        ),
        (
            "nikon-compact-upper-bits.nrw",
            compact_words("COOLPIX P7800", 34713, Order::Big, &upper),
        ),
        (
            "nikon-compact-lower-bits-damaged.nrw",
            compact_words("COOLPIX A1000", 1, Order::Little, &lower),
        ),
        ("nikon-compact-fields.nef", in_fields.build()),
        (
            "nikon-compact-four-colors.nef",
            one_row_off(&four_colors, [5, 3, 1, 4]),
        ),
        ("nikon-packed-p340.nrw", packed(Packed::P340, 6)),
        ("sony-lossless.arw", lossless_tiles),
        ("sony-lossless-damaged.arw", damaged_tiles),
        ("nikon-packed-dslr.nef", packed(Packed::BigEndianDslr, 2)),
        ("nikon-packed-d100.nef", packed(Packed::D100, 6)),
        ("nikon-packed-12.nef", packed(Packed::Uncompressed12, 6)),
        (
            "nikon-packed-12-padded.nef",
            packed(Packed::Uncompressed12Padded, 6),
        ),
        ("nikon-packed-14.nef", packed(Packed::Uncompressed14, 6)),
        ("sony-packed-12.arw", packed(Packed::Sony12, 6)),
        ("sony-blocks.arw", in_blocks(blocks)),
        ("sony-blocks-damaged.arw", in_blocks(damaged_blocks)),
        ("sony-levels.arw", sony_levels),
        ("nikon-levels-color-balance.nef", levels),
        ("nikon-levels-wb-rb.nef", wb_rb_levels),
        ("nikon-lossless.nef", lossless.build()),
        ("nikon-high-efficiency.nef", high_efficiency_file.build()),
        ("nikon-lossy-split.nef", lossy(strip.clone()).build()),
        (
            "nikon-lossy-damaged.nef",
            lossy(strip[..strip.len() - 2].to_vec()).build(),
        ),
        ("nikon-words-le.nef", nikon(Order::Little, &samples).build()),
        ("nikon-words-be.nef", nikon(Order::Big, &samples).build()),
        (
            "nikon-words-damaged.nef",
            nikon(Order::Big, &damaged).build(),
        ),
        (
            "sony-words.arw",
            arw.build_with(|builder, raw| {
                builder
                    .long(raw, 0xC61F, &[1, 1])
                    .long(raw, 0xC620, &[2, 4]);
            }),
        ),
        ("sony-sr2-words.sr2", sr2.build()),
    ]
    .map(|(name, bytes)| (name.to_owned(), bytes))
    .into_iter()
    .chain(cr2_mosaic_seeds())
    .chain(dng_seeds())
    .collect()
}

/// The CR2 files among the [`raw_image_seeds`], whose mosaics are of 24 by 16: one for
/// each count of slices that the public files have, and one without a list of them.
/// Their streams have two and four components, of 12 and 14 bits. The lines of a stream
/// are as long as a row, twice as long, or end inside a slice. One file has a second raw
/// frame, and the levels and the gains of both. The last has a sample out of range, and
/// its stream is cut short.
fn cr2_mosaic_seeds() -> Vec<(String, Vec<u8>)> {
    let sound: Vec<u16> = (0..384).map(|at| 40 + at * 10).collect();
    let mut damaged = sound.clone();
    damaged[100] = 0x5000;
    let jpeg = |components: usize, width: u16, height: u16, precision: u8| LosslessJpeg {
        precision,
        width,
        height,
        sampling: vec![0x11; components],
        codes: vec![uneven_codes(), even_codes()],
        ..LosslessJpeg::sony_tile()
    };
    let file = |name: &str, list: Option<&[u16]>, widths: &[usize], stream: &LosslessJpeg| {
        let cut = name.contains("damaged");
        let samples = if cut { &damaged } else { &sound };
        let mut bytes = stream.encode(&in_slices(samples, widths));
        if cut {
            bytes.truncate(bytes.len() - 20);
        }
        let mut file = cr2();
        file.slices(list).raw_strips(&[&bytes]);
        (format!("canon-{name}.cr2"), file.bytes())
    };
    let two_frames = {
        let mut file = cr2();
        let second = file.second_raw(Some(RAW_SIZE));
        let strip = jpeg(2, 12, 16, 14).encode(&in_slices(&sound, &[12, 12]));
        file.strip_of(second, &strip);
        let numbers = [(63, 2048), (66, 1536), (231, 1024), (697, 14000)];
        file.color_data(&color_data(4, 702, &numbers));
        ("canon-two-frames-levels.cr2".to_owned(), file.bytes())
    };
    vec![
        two_frames,
        file("no-slices", None, &[24], &jpeg(2, 12, 16, 12)),
        // The width of the one slice is wrong, as on two public files.
        file("one-slice", Some(&[0, 0, 20]), &[24], &jpeg(2, 64, 3, 12)),
        file(
            "two-slices",
            Some(&[1, 10, 14]),
            &[10, 14],
            &jpeg(4, 12, 8, 14),
        ),
        file(
            "three-slices",
            Some(&[2, 8, 8]),
            &[8; 3],
            &jpeg(4, 6, 16, 14),
        ),
        file(
            "damaged",
            Some(&[1, 12, 12]),
            &[12; 2],
            &jpeg(2, 12, 16, 14),
        ),
    ]
}

/// The DNG files among the [`raw_image_seeds`], of 10 by 8. First the mosaics:
///
/// - As lossless JPEG, in tiles and strips, whose streams have each shape that
///   files show, with a table, with restarts, of DNG 1.0, and damaged. One also
///   has every tag that develops its raw data.
/// - Uncompressed, in 16-bit words, packed in 12 and in 11 bits, in 8 with a
///   table, and in one strip that states too few bytes.
///
/// Then linear raw: of three samples a pixel, in tiles of lossless JPEG, in strips
/// with restarts and one damaged, and uncompressed with levels of its own for each
/// sample; and of one sample a pixel. Last, the orders that no measured file has: a
/// mosaic in fields and blocks, in tiles of lossless JPEG, and linear raw in fields
/// and planes, uncompressed; and the 64-bit form of TIFF, of the first mosaic.
fn dng_seeds() -> Vec<(String, Vec<u8>)> {
    let mut samples: Vec<u16> = (0..80).map(|i: u16| 300 + i * 641 % 3000).collect();
    let stream = |components, width| LosslessJpeg {
        width,
        sampling: vec![0x11; components],
        ..LosslessJpeg::sony_tile()
    };
    let tiles = Cut::Tiles(6, 4);
    let dng = |order, samples: &[u16], cut, jpeg: &LosslessJpeg| RawDng {
        active_area: Some([1, 1, 8, 10]),
        ..RawDng::new(order, samples, 10, cut, jpeg, 0)
    };
    let double_rows = LosslessJpeg {
        precision: 8,
        predictor: 6,
        ..stream(1, 12)
    };
    let of_8_bits: Vec<u16> = samples.iter().map(|sample| sample % 256).collect();
    let with_table = RawDng {
        table: Some((0..200).map(|entry| entry * 20).collect()),
        ..dng(Order::Little, &of_8_bits, tiles, &double_rows)
    };
    let restarts = LosslessJpeg {
        predictor: 7,
        restart_interval: Some(10),
        ..stream(2, 5)
    };
    let sixteen_bits = LosslessJpeg {
        precision: 16,
        sixteen_bits: true,
        ..stream(2, 3)
    };
    let far_apart: Vec<u16> = (0..80)
        .map(|at| [0, u16::MAX, 700, 40_000][at % 4])
        .collect();
    let first_version = RawDng {
        version: [1, 0, 0, 0],
        ..dng(Order::Little, &far_apart, tiles, &sixteen_bits)
    };
    let sound = dng(Order::Little, &samples, tiles, &stream(2, 3));
    let with_levels = sound.clone();
    let of_64_bits = RawDng {
        big: Some(0),
        ..sound.clone()
    };
    samples[7] = 20_000;
    let mut damaged = dng(Order::Little, &samples, tiles, &stream(2, 3));
    let len = damaged.pieces[2].len();
    damaged.pieces[2].truncate(len - 9);
    let strips = Cut::Strips(5);
    let uncompressed = |order, samples: &[u16], cut, bits| RawDng {
        active_area: Some([1, 1, 8, 10]),
        ..RawDng::uncompressed(order, samples, 10, cut, bits, 0)
    };
    samples[7] = 700;
    let bytes_with_table = RawDng {
        table: with_table.table.clone(),
        ..uncompressed(Order::Little, &of_8_bits, Cut::Strips(8), 8)
    };
    let in_colors: Vec<u16> = (0..240).map(|i: u16| 300 + i * 241 % 3000).collect();
    let linear = |cut, jpeg: &LosslessJpeg| RawDng {
        active_area: Some([1, 1, 8, 10]),
        ..RawDng::new(Order::Big, &in_colors, 30, cut, jpeg, 0).linear(3)
    };
    let linear_restarts = LosslessJpeg {
        restart_interval: Some(20),
        ..stream(3, 10)
    };
    let mut linear_damaged = linear(Cut::Strips(4), &linear_restarts);
    linear_damaged.pieces[0].truncate(200);
    let linear_words = RawDng {
        active_area: Some([1, 1, 8, 10]),
        ..RawDng::uncompressed(Order::Big, &in_colors, 30, Cut::Strips(3), 16, 0).linear(3)
    };
    let in_fields = Stored {
        row_fields: 2,
        column_fields: 2,
        ..Stored::default()
    };
    let in_blocks = Stored {
        block: (2, 3),
        ..in_fields
    };
    let in_planes = Stored {
        in_planes: true,
        ..in_fields
    };
    let one_component = stream(1, 6);
    let mosaic_in_blocks = RawDng::stored_as(
        Order::Little,
        &samples,
        10,
        None,
        tiles,
        in_blocks,
        Coder::Jpeg(&one_component),
    );
    let linear_in_planes = RawDng::stored_as(
        Order::Big,
        &in_colors,
        10,
        Some(3),
        Cut::Strips(5),
        in_planes,
        Coder::Packed(12),
    );
    [
        ("dng-tiles.dng", sound),
        ("dng-64-bit.dng", of_64_bits),
        ("dng-fields-and-blocks.dng", mosaic_in_blocks),
        ("dng-fields-and-planes.dng", linear_in_planes),
        ("dng-tiles-damaged.dng", damaged),
        ("dng-double-rows-table.dng", with_table),
        (
            "dng-strips.dng",
            dng(Order::Big, &of_8_bits, strips, &stream(1, 10)),
        ),
        (
            "dng-strips-restarts.dng",
            dng(Order::Big, &of_8_bits, Cut::Strips(8), &restarts),
        ),
        ("dng-version-1-0.dng", first_version),
        ("dng-levels.dng", with_levels),
        (
            "dng-words.dng",
            uncompressed(Order::Big, &samples, Cut::Strips(3), 16),
        ),
        (
            "dng-packed-12.dng",
            uncompressed(Order::Little, &samples, tiles, 12),
        ),
        (
            "dng-packed-11.dng",
            uncompressed(Order::Little, &of_8_bits, Cut::Tiles(7, 8), 11),
        ),
        ("dng-8-bits-table.dng", bytes_with_table),
        (
            "dng-short-strip.dng",
            uncompressed(Order::Little, &samples, Cut::Strips(8), 16),
        ),
        (
            "dng-linear-tiles.dng",
            linear(Cut::Tiles(18, 5), &stream(3, 6)),
        ),
        (
            "dng-linear-restarts.dng",
            linear(Cut::Strips(8), &linear_restarts),
        ),
        ("dng-linear-damaged.dng", linear_damaged),
        ("dng-linear-levels.dng", linear_words),
        (
            "dng-monochrome.dng",
            dng(Order::Little, &samples, tiles, &stream(2, 3)).linear(1),
        ),
        (
            "dng-opcode-lists.dng",
            uncompressed(Order::Little, &samples, Cut::Strips(8), 12),
        ),
    ]
    .map(|(name, dng)| {
        let bytes = dng.build_with(|builder, ifd| {
            builder
                .long(ifd, 0xC61F, &[1, 1])
                .long(ifd, 0xC620, &[7, 5]);
            if name == "dng-short-strip.dng" {
                // The strip has 160 bytes, and the file ends with it.
                builder.remove(ifd, 0x0117).long(ifd, 0x0117, &[144]);
            }
            if name == "dng-opcode-lists.dng" {
                let list = opcode_list(&seed_opcodes());
                builder
                    .undefined(ifd, 0xC740, &list[..list.len() - 5])
                    .undefined(ifd, 0xC741, &list)
                    .undefined(ifd, 0xC74E, &[0; 4]);
            }
            if name == "dng-linear-levels.dng" {
                builder
                    .byte(ifd, 0xC616, &[2, 1, 0])
                    .short(ifd, 0xC619, &[1, 2])
                    .short(ifd, 0xC61A, &[64, 65, 66, 67, 68, 69])
                    .srational(ifd, 0xC61B, &[(-1, 2); 9])
                    .short(ifd, 0xC61D, &[4000, 4001, 4002])
                    .rational(ifd, 0xC628, &[(1, 2), (1, 1), (4, 5)]);
            }
            if name == "dng-levels.dng" {
                // As many differences as the active area has columns and rows.
                builder
                    .byte(ifd, 0xC616, &[0, 1, 2])
                    .short(ifd, 0xC617, &[6])
                    .short(ifd, 0xC619, &[2, 2])
                    .rational(ifd, 0xC61A, &[(64, 1), (257, 4), (63, 1), (64, 1)])
                    .srational(ifd, 0xC61B, &[(-1, 2); 9])
                    .srational(ifd, 0xC61C, &[(1, 4); 7])
                    .short(ifd, 0xC61D, &[4000])
                    .rational(ifd, 0xC628, &[(1, 2), (1, 1), (4, 5)]);
            }
        });
        (name.to_owned(), bytes)
    })
    .to_vec()
}

/// Two opcodes, the first with parameters and optional, for the seeds that hold a
/// list.
fn seed_opcodes() -> [Opcode; 2] {
    [
        Opcode::new(4, [1, 3, 0, 0], vec![0, 0, 0, 5, 0, 0, 0, 0]).with_flags(1),
        Opcode::new(6, [1, 3, 0, 0], vec![0; 16]),
    ]
}

/// An opcode of each kind whose parameters are read.
fn seed_opcodes_of_each_kind() -> [Opcode; 6] {
    let longs = |numbers: &[u32]| -> Vec<u8> {
        numbers.iter().copied().flat_map(u32::to_be_bytes).collect()
    };
    let doubles = |numbers: &[f64]| -> Vec<u8> {
        numbers.iter().copied().flat_map(f64::to_be_bytes).collect()
    };
    let area = [0, 0, 6, 8, 0, 1, 1, 1];
    [
        (
            1,
            [
                longs(&[1]),
                doubles(&[1.0, 0.1, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5]),
            ]
            .concat(),
        ),
        (3, doubles(&[0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5])),
        (4, longs(&[0, 1])),
        (5, longs(&[0, 1, 1, 2, 3, 4, 4, 5, 6])),
        (7, [longs(&area), longs(&[2]), vec![0, 1, 0, 9]].concat()),
        (
            9,
            [
                longs(&area),
                longs(&[1, 2]),
                doubles(&[1.0, 1.0, 0.0, 0.0]),
                longs(&[1]),
                [1.0_f32, 2.0]
                    .into_iter()
                    .flat_map(f32::to_be_bytes)
                    .collect(),
            ]
            .concat(),
        ),
    ]
    .map(|(id, parameters)| Opcode::new(id, [1, 3, 0, 0], parameters))
}

/// The inputs of the `opcode_list` target: a whole list, the same cut inside its
/// second opcode, a list of none, and one with an opcode of each kind whose
/// parameters are read.
fn opcode_list_seeds() -> Vec<(String, Vec<u8>)> {
    let whole = opcode_list(&seed_opcodes());
    let cut = whole[..whole.len() - 5].to_vec();
    let opcodes = seed_opcodes_of_each_kind();
    assert!(opcodes.iter().all(|opcode| opcode.parameters().is_some()));
    [
        ("whole", whole),
        ("cut", cut),
        ("empty", vec![0; 4]),
        ("parameters", opcode_list(&opcodes)),
    ]
    .map(|(name, bytes)| (name.to_owned(), bytes))
    .to_vec()
}

/// The inputs of the `lossless_jpeg` target: a first byte that says whether 16
/// bits follow a code of the highest category, then a stream. There is one for
/// each count of components and each predictor, one with restarts, one with left
/// out bits, one of DNG 1.0's kind, and one cut short.
fn lossless_jpeg_seeds() -> Vec<(String, Vec<u8>)> {
    let samples: Vec<u16> = (0..96).map(|i: u16| i.wrapping_mul(7919) >> 2).collect();
    let stream = |components: usize, predictor| LosslessJpeg {
        width: u16::try_from(24 / components).unwrap(),
        height: 4,
        sampling: vec![0x11; components],
        predictor,
        ..LosslessJpeg::sony_tile()
    };
    let restarts = LosslessJpeg {
        restart_interval: Some(12),
        ..stream(2, 1)
    };
    let left_out = LosslessJpeg {
        point_transform: 3,
        ..stream(2, 6)
    };
    let sixteen_bits = LosslessJpeg {
        precision: 16,
        sixteen_bits: true,
        ..stream(2, 1)
    };
    let far_apart: Vec<u16> = (0..96)
        .map(|at| [0, u16::MAX, 700, 40_000][at % 4])
        .collect();
    let mut cut = stream(2, 1).encode(&samples);
    cut.truncate(cut.len() - 40);
    let mut seeds = vec![
        ("restarts", 0, restarts.encode(&samples)),
        ("left-out-bits", 0, left_out.encode(&samples)),
        ("sixteen-bits", 1, sixteen_bits.encode(&far_apart)),
        ("cut", 0, cut),
    ];
    let shapes = [
        ("predictor-1", 1, 1),
        ("predictor-2", 2, 2),
        ("predictor-3", 3, 3),
        ("predictor-4", 4, 4),
        ("predictor-5", 1, 5),
        ("predictor-6", 2, 6),
        ("predictor-7", 3, 7),
    ];
    for (name, components, predictor) in shapes {
        seeds.push((name, 0, stream(components, predictor).encode(&samples)));
    }
    seeds
        .into_iter()
        .map(|(name, first, stream)| (format!("{name}.bin"), [vec![first], stream].concat()))
        .collect()
}

/// A small High Efficiency stream of `size` with indices of up to five bits, each
/// precinct coded as `coding` says.
fn high_efficiency(size: (u16, u16), coding: impl Fn(usize) -> Coding) -> HighEfficiency {
    HighEfficiency::of_indices(size, &coding, |precinct, packet, band, place| {
        let drawn = (precinct * 31 + packet * 17 + band * 7 + place) * 7919 % 199;
        // Most are small, and a stretch of every band is zero.
        let size = if place % 40 < 8 {
            0
        } else {
            (drawn % 32) >> (drawn % 5)
        };
        // A bitplane count is 15 at the most.
        let bits = 15 - coding(precinct).truncation(band);
        let size = i32::try_from(size).unwrap() & ((1 << bits) - 1);
        if drawn % 2 == 0 { size } else { -size }
    })
}

/// The streams of the `high_efficiency` target, each with its name and its size:
///
/// - two in the files' way of coding, one of two slices and a wide one;
/// - one of every other way of coding, and one of many quantizations;
/// - two with a fault, the second of which also loses the slice after it.
fn high_efficiency_streams() -> [(&'static str, HighEfficiency); 6] {
    let as_in_files = |_| Coding::new(4, 12);
    let two_slices = high_efficiency((40, 72), as_in_files);
    let mut damaged = two_slices.clone();
    damaged.precincts[3].quantization = 32;
    let mut lost = two_slices.clone();
    lost.precincts[3].length_off_by = 1;
    let every_way = |precinct: usize| {
        let mut coding = Coding::new(3, 9);
        coding.modes = std::array::from_fn(|band| ((band + precinct) % 4) as u8);
        // The two packets of component 2 agree.
        coding.raw_modes = std::array::from_fn(|packet| (packet % 4 + precinct) % 3 == 0);
        coding
    };
    let every_quantization = |precinct: usize| Coding::new(precinct as u8 * 2, 24);
    [
        ("two-slices", two_slices),
        ("wide", high_efficiency((288, 16), as_in_files)),
        ("codings", high_efficiency((64, 48), every_way)),
        (
            "quantizations",
            high_efficiency((48, 64), every_quantization),
        ),
        ("damaged", damaged),
        ("damaged-and-lost", lost),
    ]
}

/// The inputs of the `high_efficiency` target: two bytes that pick the size, then a
/// stream without the 149 bytes of its header.
fn high_efficiency_seeds() -> Vec<(String, Vec<u8>)> {
    high_efficiency_streams()
        .into_iter()
        .map(|(name, stream)| {
            let (width, height) = stream.size;
            let steps = [(width - 40) / 8, (height - 8) / 8];
            let steps = steps.map(|steps| u8::try_from(steps).unwrap());
            let bytes = [&steps[..], &stream.write().bytes[149..]].concat();
            (format!("{name}.bin"), bytes)
        })
        .collect()
}

/// The small CR3 files as starting inputs for the `boxes` target, and for the
/// `open` target too: each file name with the bytes of the file it holds. The
/// first two are the builder's files. The `mdat` of the third runs to the end of
/// the file, the one form of a size they lack. A box inside its `moov` goes past
/// it.
fn boxes_seeds() -> Vec<(String, Vec<u8>)> {
    let mut sizes = cr3::cr3();
    cr3::first_mut(&mut sizes, b"mdat").size = SizeForm::Stated32(0);
    cr3::first_mut(&mut sizes, b"moov").child_mut(b"trak").size = SizeForm::Stated64(1 << 40);
    let mut seeds: Vec<(String, Vec<u8>)> = [
        ("jpeg.cr3", cr3::cr3()),
        ("hevc.cr3", cr3::hevc_cr3()),
        ("sizes.cr3", sizes),
    ]
    .map(|(name, boxes)| (name.to_owned(), cr3::file(&boxes)))
    .into();
    seeds.push(("makernote.cr3".to_owned(), canon_files::cr3(rf)));
    seeds
}

/// The XMP packets as starting inputs for the `xmp` target: each file
/// name with the packet's bytes.
fn xmp_seeds() -> Vec<(String, Vec<u8>)> {
    vec![
        ("simple.xmp".to_owned(), xmp_packets::simple().into_bytes()),
        (
            "structures.xmp".to_owned(),
            xmp_packets::structures().into_bytes(),
        ),
        ("arrays.xmp".to_owned(), xmp_packets::arrays().into_bytes()),
        (
            "qualifiers.xmp".to_owned(),
            xmp_packets::qualifiers().into_bytes(),
        ),
        (
            "xml-features.xmp".to_owned(),
            xmp_packets::xml_features().into_bytes(),
        ),
        ("nikon-z9.xmp".to_owned(), xmp_packets::nikon_z9()),
        (
            "darktable.xmp".to_owned(),
            xmp_packets::darktable_sidecar().into_bytes(),
        ),
        (
            "lightroom-jpeg.xmp".to_owned(),
            xmp_packets::lightroom_jpeg(),
        ),
    ]
}

/// Where the seed files of the fuzz target `target` live, under the
/// crate's root.
fn seeds_dir(target: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fuzz/seeds")
        .join(target)
}

/// Writes the fixtures to `fuzz/seeds/open/`, the CR2 files among them to
/// `fuzz/seeds/tiff_walk/` too, the JPEG files to
/// `fuzz/seeds/jpeg_segments/`, the CR3 files to `fuzz/seeds/boxes/`, the tiny
/// raw files to
/// `fuzz/seeds/raw_image/`, the streams to `fuzz/seeds/lossless_jpeg/` and
/// `fuzz/seeds/high_efficiency/`, the XMP packets to `fuzz/seeds/xmp/`, the
/// IIM blocks to `fuzz/seeds/iim/` and the resource lists to
/// `fuzz/seeds/photoshop/`, where the fuzz targets start from them.
/// Ignored, as it writes to the source tree; run it after changing a
/// fixture: `cargo test write_fuzz_seeds -- --ignored`, which also writes
/// the TIFF reader's seeds and the JPEG search's.
#[test]
#[ignore = "writes the seed files; run it to regenerate them"]
fn write_fuzz_seeds() {
    for (target, seeds) in [
        ("open", open_seeds()),
        ("tiff_walk", cr2_seeds()),
        ("jpeg_segments", jpeg_segments_seeds()),
        ("boxes", boxes_seeds()),
        ("raw_image", raw_image_seeds()),
        ("lossless_jpeg", lossless_jpeg_seeds()),
        ("high_efficiency", high_efficiency_seeds()),
        ("opcode_list", opcode_list_seeds()),
        ("xmp", xmp_seeds()),
        ("iim", iim_seeds()),
        ("photoshop", photoshop_seeds()),
    ] {
        let dir = seeds_dir(target);
        std::fs::create_dir_all(&dir).unwrap();
        for (name, bytes) in seeds {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
    }
}

/// Checks that each of `seeds` is committed in the seeds directory of the
/// fuzz target `target` and holds the bytes of its fixture.
///
/// Unlike the library's two seed tests, this has no skip. Those ship in the
/// package, which leaves out `fuzz/`, so they skip when it is absent; this
/// file is not packaged, so it only ever runs in the repository, where a
/// missing `fuzz/` or seeds directory is a failure to report.
fn assert_committed(target: &str, seeds: Vec<(String, Vec<u8>)>) {
    let dir = seeds_dir(target);
    assert!(
        dir.is_dir(),
        "{} does not exist: the seed files are committed there",
        dir.display()
    );
    for (name, bytes) in seeds {
        let path = dir.join(&name);
        let committed = std::fs::read(&path).ok();
        assert!(
            committed.as_deref() == Some(&bytes[..]),
            "fuzz/seeds/{target}/{name} is missing or differs from its fixture: \
             regenerate it with `cargo test write_fuzz_seeds -- --ignored`"
        );
    }
}

/// The committed seed files of the `open` target hold the fixtures' bytes,
/// so that a changed fixture cannot leave the fuzzer starting from a stale
/// file.
#[test]
fn the_open_fuzz_seeds_match_the_fixtures() {
    assert_committed("open", open_seeds());
}

/// The same of the CR2 files among the `tiff_walk` target's. The unit tests of the TIFF
/// reader check its other seeds.
#[test]
fn the_cr2_seeds_of_tiff_walk_match_the_files() {
    assert_committed("tiff_walk", cr2_seeds());
}

/// The `open` seed of a TIFF picture opens as TIFF, with its MakerNote's
/// JPEG and its picture and thumbnail as pixels for previews: so the seed
/// reaches the TIFF reader, the Nikon MakerNote reader through it, and
/// the rule that makes pixels a preview.
#[test]
fn the_tiff_picture_seed_opens_as_tiff_with_its_makernotes_jpeg_and_its_pixels() {
    let path = seeds_dir("open").join("tiff-picture-nikon.tif");
    let file = CameraFile::open(&path).unwrap();
    assert_eq!(file.format(), raw_files::Format::Tiff);
    let formats: Vec<_> = file.previews().iter().map(|p| p.format()).collect();
    assert_eq!(
        formats,
        [
            PreviewFormat::Rgb8,
            PreviewFormat::Rgb8,
            PreviewFormat::Jpeg
        ]
    );
}

/// The `open` seed built with a Z 9 menu block gives its menu settings
/// from the block, every one of them, though the file holds 0x004E too:
/// so the seed reaches the step that takes a file's list from the block
/// or else from 0x004E, and the fuzz target's check that a list has one
/// origin. A reader that added 0x004E's setting to the block's list
/// would fail here, and so would a block that failed its gate or its
/// check, which leaves 0x004E's list and no diffraction compensation, the
/// block's own item.
#[test]
fn the_menu_block_seed_gives_its_settings_from_the_block() {
    for order in ORDERS {
        let bytes = z9_menu_block_file(order);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let metadata = file.metadata();
        let settings = metadata.menu_settings();
        assert!(!settings.is_empty(), "{order:?}: no menu settings");
        assert!(
            settings
                .iter()
                .all(|setting| setting.origin() == MenuSettingOrigin::MenuBlock),
            "{order:?}: {settings:?}"
        );
        assert_eq!(
            metadata.camera_settings().diffraction_compensation(),
            Some(false),
            "{order:?}"
        );
    }
}

/// The same file with a block that fails its gate, its settings' start
/// moved, gives its menu settings from 0x004E: its one setting, the
/// maximum sensitivity.
#[test]
fn the_menu_block_seed_with_a_failing_block_gives_0x004e_s_list() {
    for order in ORDERS {
        let bytes = z9_menu_block_file_with(order, 240);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let metadata = file.metadata();
        let settings: Vec<_> = metadata
            .menu_settings()
            .iter()
            .map(|setting| (setting.item(), setting.value(), setting.origin()))
            .collect();
        assert_eq!(
            settings,
            [(
                MenuItem::MaximumSensitivity,
                3,
                MenuSettingOrigin::SettingsRecord
            )],
            "{order:?}"
        );
        assert_eq!(
            metadata.camera_settings().diffraction_compensation(),
            None,
            "{order:?}"
        );
    }
}

/// The committed seed files of the `jpeg_segments` target hold the JPEG
/// files' bytes, so that a changed file cannot leave the fuzzer starting
/// from a stale one.
#[test]
fn the_jpeg_segments_fuzz_seeds_match_the_fixtures() {
    assert_committed("jpeg_segments", jpeg_segments_seeds());
}

/// The same of the `boxes` target. Each seed opens, so that the fuzzer starts
/// from files whose boxes are read.
#[test]
fn the_boxes_fuzz_seeds_match_the_builder() {
    for (name, bytes) in boxes_seeds() {
        let file = CameraFile::from_bytes(&bytes).unwrap_or_else(|err| panic!("{name}: {err}"));
        assert_eq!(file.boxes().len(), 5, "{name}");
    }
    assert_committed("boxes", boxes_seeds());
}

/// The committed seed files of the `raw_image` target hold the bytes of the
/// files built for it, so that a changed file cannot leave the fuzzer
/// starting from a stale one.
#[test]
fn the_raw_image_fuzz_seeds_match_the_files() {
    assert_committed("raw_image", raw_image_seeds());
}

/// The same of the `lossless_jpeg` target, whose streams the tests' own writer
/// makes.
#[test]
fn the_lossless_jpeg_fuzz_seeds_match_the_streams() {
    assert_committed("lossless_jpeg", lossless_jpeg_seeds());
}

/// The same of the `high_efficiency` target. Its streams are written in a build
/// without the decoder too.
#[test]
fn the_high_efficiency_fuzz_seeds_match_the_streams() {
    assert_committed("high_efficiency", high_efficiency_seeds());
}

/// Each of those streams is whole, or damaged where its name says so.
#[cfg(feature = "jpeg-xs")]
#[test]
fn every_high_efficiency_seed_decodes() {
    for (name, stream) in high_efficiency_streams() {
        let (width, height) = stream.size;
        let file = RawFile {
            compression: Some(34713),
            ..RawFile::nikon(
                Order::Little,
                (width.into(), height.into()),
                vec![stream.write().bytes],
            )
        };
        let image = CameraFile::from_bytes(&file.build())
            .unwrap()
            .read_raw_image();
        let image = image.unwrap().unwrap();
        // Of the slice, all rows but the first eight. Then those of the next slice.
        let missing = image.damage().map(|damage| damage.missing_samples() / 40);
        let expected = match name {
            "damaged" => Some(62),
            "damaged-and-lost" => Some(60),
            _ => None,
        };
        assert_eq!(missing, expected, "{name}");
    }
}

/// The same of the `opcode_list` target.
#[test]
fn the_opcode_list_fuzz_seeds_match_the_lists() {
    assert_committed("opcode_list", opcode_list_seeds());
}

#[test]
fn every_raw_image_seed_decodes() {
    // A seed that is refused would leave the decoder unfuzzed.
    for (name, bytes) in raw_image_seeds() {
        let image = CameraFile::from_bytes(&bytes).unwrap().read_raw_image();
        if name.contains("high-efficiency") && !cfg!(feature = "jpeg-xs") {
            assert_eq!(image.unwrap_err().kind(), ErrorKind::Unsupported, "{name}");
            continue;
        }
        let image = image.unwrap().unwrap();
        let damaged = name.contains("damaged");
        assert_eq!(image.damage().is_some(), damaged, "{name}");
        // Those of the files that record no place of the picture.
        let no_crop = ["sony-first-arw", "nikon-small.nef", "nikon-compact"];
        let no_crop = no_crop.iter().any(|start| name.starts_with(start)) || name.ends_with("sr2");
        assert_eq!(image.default_crop().is_none(), no_crop, "{name}");
        let gains = match image {
            RawImage::Mosaic(mosaic) => mosaic.white_balance_gains(),
            RawImage::LinearRaw(image) => image.white_balance_gains(),
            RawImage::Monochrome(_) => None,
            RawImage::YCbCr(image) => {
                let zero = image.chroma_zero();
                assert_eq!(zero.is_some(), name.contains("ycbcr"), "{name}");
                continue;
            }
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(gains.is_some(), name.contains("levels"), "{name}");
    }
}

/// The committed seed files of the `xmp` target hold the packets' bytes,
/// so that a changed packet cannot leave the fuzzer starting from a stale
/// file.
#[test]
fn the_xmp_fuzz_seeds_match_the_packets() {
    assert_committed("xmp", xmp_seeds());
}

/// The committed seed files of the `iim` and `photoshop` targets hold the
/// blocks' and the lists' bytes, so that a changed block cannot leave the
/// fuzzer starting from a stale file.
#[test]
fn the_iim_and_photoshop_fuzz_seeds_match_the_blocks() {
    assert_committed("iim", iim_seeds());
    assert_committed("photoshop", photoshop_seeds());
}

/// Every IIM seed reads, with IPTC Core values, and every resource list
/// gives a block, so that the fuzzers start from what the readers accept
/// rather than from damage.
#[test]
fn every_iim_and_photoshop_seed_reads() {
    for (name, bytes) in iim_seeds() {
        let iim = raw_files::Iim::from_bytes(&bytes).unwrap_or_else(|err| panic!("{name}: {err}"));
        assert!(!iim.is_empty(), "{name}");
        assert_ne!(*iim.iptc_core(), raw_files::IptcCore::default(), "{name}");
    }
    // Each list wrapped in a JPEG's APP13 segment gives its first block.
    for (name, bytes) in photoshop_seeds() {
        let mut builder = JpegBuilder::new();
        builder.photoshop(&bytes);
        let jpeg = builder.build().bytes;
        let file =
            raw_files::CameraFile::from_bytes(&jpeg).unwrap_or_else(|err| panic!("{name}: {err}"));
        assert!(file.metadata().iim().is_some(), "{name}");
    }
    let jpeg = photoshop_split_jpeg();
    let file = raw_files::CameraFile::from_bytes(&jpeg).expect("a JPEG");
    let iim = file.metadata().iim().expect("the split block");
    assert_eq!(iim.iptc_core().creators(), ["Claude Monet"]);
}

/// Every XMP seed reads, with properties, so that the fuzzer starts from
/// packets the reader accepts rather than from damage.
#[test]
fn every_xmp_seed_reads() {
    for (name, bytes) in xmp_seeds() {
        let xmp = raw_files::Xmp::from_bytes(&bytes).unwrap_or_else(|err| panic!("{name}: {err}"));
        assert!(!xmp.is_empty(), "{name}");
    }
}

/// The three measured shapes read as their files do: a Z 9's packet its
/// three values and the 18 defaults, a darktable sidecar its attributes
/// and arrays, Lightroom's packet its history as structures.
#[test]
fn the_measured_shapes_read_as_the_files_hold_them() {
    use raw_files::{XmpArrayKind, XmpForm, XmpValue, namespaces};

    let z9 = raw_files::Xmp::from_bytes(&xmp_packets::nikon_z9()).expect("a Z 9 packet");
    assert_eq!(z9.len(), 3 + 18);
    assert_eq!(z9.toolkit(), None);
    let rating = z9
        .property(namespaces::XMP, "Rating")
        .and_then(XmpValue::text);
    assert_eq!(rating, Some("0"));
    let crd = "http://ns.adobe.com/camera-raw-defaults/1.0/";
    assert_eq!(z9.in_namespace(crd).count(), 18);

    let darktable = raw_files::Xmp::from_bytes(xmp_packets::darktable_sidecar().as_bytes())
        .expect("a darktable sidecar");
    assert_eq!(darktable.toolkit(), Some("XMP Core 4.4.0-Exiv2"));
    let subject = darktable
        .property(namespaces::DC, "subject")
        .expect("subject");
    assert!(
        matches!(subject.form(), XmpForm::Array { kind: XmpArrayKind::Unordered, items } if items.len() == 3)
    );
    let rights = darktable
        .property(namespaces::DC, "rights")
        .expect("rights");
    assert_eq!(rights.items()[0].language(), Some("x-default"));
    let history = darktable
        .property("http://darktable.sf.net/", "history")
        .expect("history");
    assert!(history.items().is_empty());

    let lightroom =
        raw_files::Xmp::from_bytes(&xmp_packets::lightroom_jpeg()).expect("a Lightroom packet");
    let history = lightroom
        .property("http://ns.adobe.com/xap/1.0/mm/", "History")
        .expect("History");
    let actions: Vec<&str> = history
        .items()
        .iter()
        .filter_map(|event| {
            event.field("http://ns.adobe.com/xap/1.0/sType/ResourceEvent#", "action")
        })
        .filter_map(XmpValue::text)
        .collect();
    assert_eq!(actions, ["derived", "saved"]);
    let derived = lightroom
        .property("http://ns.adobe.com/xap/1.0/mm/", "DerivedFrom")
        .expect("DerivedFrom");
    assert_eq!(derived.fields().len(), 2);
    let description = lightroom
        .property(namespaces::DC, "description")
        .expect("description");
    assert_eq!(description.items()[0].text().map(str::trim), Some(""));
}
