// SPDX-License-Identifier: GPL-3.0-or-later

//! The linear raw of DNG files, read by `CameraFile::read_raw_image` from tiny
//! files built in code ([`support::raw_dng`]): three samples a pixel, as a
//! `LinearRaw`, and one with no color filter, as a `Monochrome`.
//!
//! The same decoders read mosaics, whose tests go through every depth and shape
//! (`dng_mosaics.rs`, `dng_uncompressed.rs` and `dng_levels.rs`). Here is what
//! several samples a pixel change: where each lies, its levels and its color.
//!
//! No measured file has the colors in another order than red, green and blue, or
//! levels that differ from one sample of a pixel to the next. These are checked
//! here alone.

mod support;

use raw_files::{
    BlackLevels, CameraFile, CfaColor, ErrorKind, Limits, LinearRaw, Monochrome, Options, Point,
    RawDamage, RawImage, Rectangle, Size,
};
use support::lossless_jpeg::LosslessJpeg;
use support::raw_dng::{Cut, PIECES_AT, RawDng, samples_of_pieces, stream_of};
use support::tiff_builder::{IfdId, ORDERS, Order, RawValue, TiffBuilder};

use CfaColor::{Blue, Green, Red};

const BITS_PER_SAMPLE: u16 = 0x0102;
const SAMPLES_PER_PIXEL: u16 = 0x0115;
const PLANAR_CONFIGURATION: u16 = 0x011C;
const TILE_WIDTH: u16 = 0x0142;
const SAMPLE_FORMAT: u16 = 0x0153;
const CFA_PLANE_COLOR: u16 = 0xC616;
const CFA_LAYOUT: u16 = 0xC617;
const BLACK_LEVEL_REPEAT_DIM: u16 = 0xC619;
const BLACK_LEVEL: u16 = 0xC61A;
const BLACK_LEVEL_DELTA_H: u16 = 0xC61B;
const BLACK_LEVEL_DELTA_V: u16 = 0xC61C;
const WHITE_LEVEL: u16 = 0xC61D;
const DEFAULT_CROP_ORIGIN: u16 = 0xC61F;
const DEFAULT_CROP_SIZE: u16 = 0xC620;
const AS_SHOT_NEUTRAL: u16 = 0xC628;

/// The columns of most images here, in pixels, and the samples in a row of
/// three a pixel.
const COLUMNS: u32 = 7;
const ROW: u32 = 3 * COLUMNS;

/// `count` samples of `bits` bits that look like noise, none of them zero, so
/// that one that was not decoded shows.
fn noise(count: u32, bits: u16) -> Vec<u16> {
    let mut state = 0x2545_F491_u32;
    (0..count)
        .map(|_| {
            // Marsaglia's xorshift.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            ((state >> 16) as u16 & (u16::MAX >> (16 - bits))).max(1)
        })
        .collect()
}

/// A stream of `components` components of 14 bits, `width` places wide.
fn stream(components: usize, width: u16) -> LosslessJpeg {
    LosslessJpeg {
        width,
        sampling: vec![0x11; components],
        ..LosslessJpeg::sony_tile()
    }
}

/// An image of 7 by 10 pixels of three samples, in tiles of 4 by 6, and its file,
/// uncompressed at 12 bits.
fn tiled() -> (Vec<u16>, RawDng) {
    let samples = noise(ROW * 10, 12);
    let cut = Cut::Tiles(12, 6);
    let dng = RawDng::uncompressed(Order::Little, &samples, ROW, cut, 12, 0);
    (samples, dng.linear(3))
}

fn image_of(bytes: &[u8]) -> RawImage {
    let file = CameraFile::from_bytes(bytes).unwrap();
    file.read_raw_image().unwrap().unwrap()
}

fn linear(bytes: &[u8]) -> LinearRaw {
    match image_of(bytes) {
        RawImage::LinearRaw(image) => image,
        other => panic!("no linear raw: {other:?}"),
    }
}

fn monochrome(bytes: &[u8]) -> Monochrome {
    match image_of(bytes) {
        RawImage::Monochrome(image) => image,
        other => panic!("not of one sample a pixel: {other:?}"),
    }
}

/// The linear raw of [`tiled`] with the tags that `add` adds.
fn with(add: impl FnOnce(&mut TiffBuilder, IfdId)) -> LinearRaw {
    linear(&tiled().1.build_with(add))
}

/// The kind and the text of the error of reading `bytes`, without the offset.
fn refused(bytes: &[u8]) -> (ErrorKind, String) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    let text = error.to_string();
    let text = text.split(" at byte ").next().unwrap();
    (error.kind(), text.to_owned())
}

/// The level of each sample of a pixel at `(x, y)`.
fn levels_at(levels: Option<&[BlackLevels]>, (x, y): (u32, u32)) -> Option<Vec<f32>> {
    levels.map(|levels| levels.iter().map(|levels| levels.level_at(x, y)).collect())
}

#[test]
fn three_samples_a_pixel_are_read_at_every_depth() {
    for order in ORDERS {
        for bits in 8..=16 {
            let samples = noise(ROW * 10, bits);
            // Rows of whole pixels: strips, a last strip of what is left, tiles
            // past the image and one tile.
            for cut in [
                Cut::Strips(10),
                Cut::Strips(4),
                Cut::Tiles(12, 6),
                Cut::Tiles(3, 5),
                Cut::Tiles(30, 12),
            ] {
                let dng = RawDng::uncompressed(order, &samples, ROW, cut, bits, u16::MAX);
                let image = linear(&dng.linear(3).build());
                let what = format!("{order:?}, {bits} bits, {cut:?}");
                assert_eq!(image.samples().as_u16(), Some(&samples[..]), "{what}");
                assert_eq!(image.bit_depth(), u32::from(bits), "{what}");
                let size = Size {
                    width: COLUMNS,
                    height: 10,
                };
                assert_eq!(image.size(), size, "{what}");
                assert_eq!(image.colors(), [Red, Green, Blue], "{what}");
                assert_eq!(image.damage(), None, "{what}");
            }
        }
    }
}

#[test]
fn three_samples_a_pixel_are_read_from_streams_of_any_shape() {
    let samples = noise(ROW * 10, 14);
    let restarts = LosslessJpeg {
        // After every second row, as phones write them after every sixteenth.
        restart_interval: Some(14),
        ..stream(3, 7)
    };
    for (cut, jpeg) in [
        (Cut::Strips(10), stream(3, 7)),
        (Cut::Strips(4), stream(3, 7)),
        (Cut::Strips(5), restarts),
        (Cut::Tiles(12, 6), stream(3, 4)),
        // One component of three times the columns, and two of rows of half as
        // many samples.
        (Cut::Tiles(12, 6), stream(1, 12)),
        (Cut::Tiles(12, 6), stream(2, 3)),
    ] {
        for order in ORDERS {
            let dng = RawDng::new(order, &samples, ROW, cut, &jpeg, 0x3FFF).linear(3);
            let image = linear(&dng.build());
            assert_eq!(image.samples().as_u16(), Some(&samples[..]), "{cut:?}");
            assert_eq!((image.bit_depth(), image.damage()), (14, None), "{cut:?}");
        }
    }
}

#[test]
fn one_sample_a_pixel_and_no_filter_is_monochrome() {
    let samples = noise(200, 14);
    for order in ORDERS {
        for cut in [Cut::Strips(10), Cut::Strips(1), Cut::Tiles(8, 6)] {
            let plain = RawDng::uncompressed(order, &samples, 20, cut, 14, 0);
            let jpeg = match cut {
                Cut::Strips(_) => stream(2, 10),
                Cut::Tiles(..) => stream(2, 4),
            };
            let coded = RawDng::new(order, &samples, 20, cut, &jpeg, 0);
            for dng in [plain, coded] {
                let image = monochrome(&dng.linear(1).build());
                assert_eq!(image.samples().as_u16(), Some(&samples[..]), "{cut:?}");
                assert_eq!((image.bit_depth(), image.damage()), (14, None));
            }
        }
    }
    // When no tag says how many samples a pixel has, it is one.
    let dng = RawDng::uncompressed(Order::Big, &samples, 20, Cut::Strips(10), 14, 0).linear(1);
    let bytes = dng.build_with(|builder, ifd| {
        builder.remove(ifd, SAMPLES_PER_PIXEL);
    });
    assert_eq!(monochrome(&bytes).samples().as_u16(), Some(&samples[..]));
}

#[test]
fn damage_is_counted_in_samples() {
    let mut samples = noise(ROW * 10, 14);
    // The third sample of the second pixel of the first row, in the first tile.
    samples[5] = 20_000;
    let cut = Cut::Tiles(12, 6);
    let mut dng = RawDng::new(Order::Little, &samples, ROW, cut, &stream(3, 4), 0).linear(3);
    let image = linear(&dng.build());
    samples[5] = 0x3FFF;
    assert_eq!(image.samples().as_u16(), Some(&samples[..]));
    let damage = image.damage().unwrap();
    assert_eq!(damage.out_of_range_samples(), 1);
    assert_eq!(damage.missing_samples(), 0);
    // The second tile has 3 of its 4 columns in the image, and is lost whole.
    dng.pieces[1] = vec![0; 40];
    let image = linear(&dng.build());
    let lost = |at: usize| at % 21 >= 12 && at / 21 < 6;
    for (at, sample) in samples.iter_mut().enumerate().filter(|&(at, _)| lost(at)) {
        *sample = 0;
        assert_eq!(image.samples().as_u16().unwrap()[at], 0);
    }
    assert_eq!(image.samples().as_u16(), Some(&samples[..]));
    let expected = RawDamage::new(1, 3 * 3 * 6).unwrap();
    let offset = image.damage().unwrap().offset().unwrap();
    assert_eq!(image.damage(), Some(&expected.with_offset(offset)));
}

#[test]
fn a_stream_of_another_count_of_samples_is_malformed() {
    let samples = noise(ROW * 10, 14);
    let cut = Cut::Tiles(12, 6);
    let mut dng = RawDng::new(Order::Little, &samples, ROW, cut, &stream(3, 4), 0).linear(3);
    // As many places as the tile has pixels, and one sample at each.
    let piece = &samples_of_pieces(&samples, ROW, cut, 0)[2][..24];
    dng.pieces[2] = stream_of(&stream(1, 4), piece).encode(piece);
    let (kind, text) = refused(&dng.build());
    assert_eq!(kind, ErrorKind::Malformed, "{text}");
}

#[test]
fn the_table_gives_every_sample_and_puts_each_white_level_on_its_steps() {
    let stored: Vec<u16> = (0..ROW * 10).map(|at| (at * 7 % 256) as u16).collect();
    let table: Vec<u16> = (0..200).map(|entry| entry * 20 + 3).collect();
    let cut = Cut::Tiles(12, 6);
    let mut dng = RawDng::uncompressed(Order::Big, &stored, ROW, cut, 8, 0).linear(3);
    dng.table = Some(table.clone());
    let image = linear(&dng.build_with(|builder, ifd| {
        builder.short(ifd, WHITE_LEVEL, &[4000, 1000, 23]);
    }));
    let of_table = |&stored: &u16| table[usize::from(stored).min(199)];
    let expected: Vec<u16> = stored.iter().map(of_table).collect();
    assert_eq!(image.samples().as_u16(), Some(&expected[..]));
    assert_eq!(image.bit_depth(), 12);
    let recorded = image.recorded_white_levels();
    assert_eq!(recorded, Some(&[4000.0, 1000.0, 23.0][..]));
    assert_eq!(image.white_levels(), Some(&[3983.0, 983.0, 23.0][..]));
    // Without a recorded level there is none.
    let image = linear(&dng.build());
    assert_eq!(
        (image.white_levels(), image.recorded_white_levels()),
        (None, None)
    );
}

#[test]
fn a_black_levels_tile_holds_the_levels_of_a_place_together() {
    // Two rows of three places, from an area that starts at column 1, row 1.
    let image = with(|builder, ifd| {
        builder
            .long(ifd, 0xC68D, &[1, 1, 10, 7])
            .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[2, 3])
            .short(
                ifd,
                BLACK_LEVEL,
                &[
                    1, 2, 3, 11, 12, 13, 21, 22, 23, // the first row
                    101, 102, 103, 111, 112, 113, 121, 122, 123,
                ],
            );
    });
    for (place, expected) in [
        ((1, 1), [1.0, 2.0, 3.0]),
        ((2, 1), [11.0, 12.0, 13.0]),
        ((3, 1), [21.0, 22.0, 23.0]),
        ((4, 2), [101.0, 102.0, 103.0]),
        ((0, 0), [121.0, 122.0, 123.0]),
    ] {
        for levels in [image.black_levels(), image.recorded_black_levels()] {
            assert_eq!(levels_at(levels, place).unwrap(), expected, "{place:?}");
        }
    }
    let area = image.active_area().unwrap();
    assert_eq!(area.top_left, Point { x: 1, y: 1 });
    let size = Size {
        width: 6,
        height: 9,
    };
    assert_eq!(area.size, size);
}

#[test]
fn each_sample_of_a_pixel_has_its_own_levels() {
    for dim in [None, Some(&[1_u16, 1])] {
        let image = with(|builder, ifd| {
            if let Some(dim) = dim {
                builder.short(ifd, BLACK_LEVEL_REPEAT_DIM, dim);
            }
            builder
                .rational(ifd, BLACK_LEVEL, &[(5, 2), (64, 1), (0, 1)])
                .srational(
                    ifd,
                    BLACK_LEVEL_DELTA_H,
                    &[(0, 1), (1, 1), (0, 1), (0, 1), (0, 1), (0, 1), (-1, 2)],
                )
                .long(ifd, WHITE_LEVEL, &[4000, 70_000, 3000]);
        });
        let levels = image.black_levels();
        assert_eq!(levels, image.recorded_black_levels());
        assert_eq!(levels_at(levels, (0, 0)).unwrap(), [2.5, 64.0, 0.0]);
        assert_eq!(levels_at(levels, (1, 9)).unwrap(), [3.5, 65.0, 1.0]);
        assert_eq!(levels_at(levels, (6, 0)).unwrap(), [2.0, 63.5, -0.5]);
        let white = Some(&[4000.0, 70_000.0, 3000.0][..]);
        assert_eq!(image.white_levels(), white);
        assert_eq!(image.recorded_white_levels(), white);
    }
}

#[test]
fn levels_that_are_not_recorded_are_the_specifications_for_every_sample() {
    let image = with(|_, _| {});
    assert_eq!(levels_at(image.black_levels(), (3, 3)), Some(vec![0.0; 3]));
    assert_eq!(image.recorded_black_levels(), None);
    assert_eq!(image.white_levels(), Some(&[4095.0; 3][..]));
    assert_eq!(image.recorded_white_levels(), None);
    assert_eq!(image.active_area(), None);
    let samples = noise(200, 10);
    let dng = RawDng::uncompressed(Order::Big, &samples, 20, Cut::Strips(10), 10, 0).linear(1);
    let image = monochrome(&dng.build());
    assert_eq!(
        image.black_levels().map(|levels| levels.level_at(0, 0)),
        Some(0.0)
    );
    assert_eq!(image.recorded_black_levels(), None);
    assert_eq!(image.white_level(), Some(1023.0));
    assert_eq!(image.recorded_white_level(), None);
}

#[test]
fn levels_that_are_not_one_for_each_sample_are_none() {
    for (tag, levels) in [
        (BLACK_LEVEL, &[64_u16][..]),
        (BLACK_LEVEL, &[64; 2]),
        (BLACK_LEVEL, &[64; 4]),
        (WHITE_LEVEL, &[4000]),
        (WHITE_LEVEL, &[4000; 2]),
        (WHITE_LEVEL, &[4000; 4]),
        // A white level of zero is none, and costs those beside it.
        (WHITE_LEVEL, &[4000, 0, 4000]),
    ] {
        let image = with(|builder, ifd| {
            builder.short(ifd, tag, levels);
        });
        let black = (image.black_levels(), image.recorded_black_levels());
        let white = (image.white_levels(), image.recorded_white_levels());
        if tag == BLACK_LEVEL {
            assert_eq!(black, (None, None), "{levels:?}");
            assert!(white.0.is_some());
        } else {
            assert_eq!(white, (None, None), "{levels:?}");
            assert!(black.0.is_some());
        }
    }
    // Cut short, as in a file of one sample a pixel, whose level is one.
    let image = with(|builder, ifd| {
        builder
            .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[1])
            .short(ifd, BLACK_LEVEL, &[64; 3]);
    });
    assert_eq!(image.black_levels(), None);
    // Four places of one level each, where each place has three samples.
    let image = with(|builder, ifd| {
        builder
            .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[2, 2])
            .short(ifd, BLACK_LEVEL, &[64; 4]);
    });
    assert_eq!(image.black_levels(), None);
}

#[test]
fn a_monochrome_image_has_its_levels_area_and_crop() {
    let samples = noise(200, 14);
    let dng = RawDng::uncompressed(Order::Little, &samples, 20, Cut::Strips(10), 14, 0).linear(1);
    let image = monochrome(&dng.build_with(|builder, ifd| {
        builder
            .long(ifd, 0xC68D, &[1, 2, 9, 18])
            // One number where two are due, as a public file has it.
            .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[1])
            .short(ifd, BLACK_LEVEL, &[64])
            .srational(ifd, BLACK_LEVEL_DELTA_V, &[(1, 1); 8])
            .short(ifd, WHITE_LEVEL, &[16_378])
            .long(ifd, DEFAULT_CROP_ORIGIN, &[3, 1])
            .long(ifd, DEFAULT_CROP_SIZE, &[10, 5]);
    }));
    let level = |levels: Option<&BlackLevels>| levels.map(|levels| levels.level_at(4, 4));
    assert_eq!(level(image.black_levels()), Some(65.0));
    assert_eq!(level(image.recorded_black_levels()), Some(65.0));
    assert_eq!(image.white_level(), Some(16_378.0));
    assert_eq!(image.recorded_white_level(), Some(16_378.0));
    let rectangle = |[x, y, width, height]: [u32; 4]| Rectangle {
        top_left: Point { x, y },
        size: Size { width, height },
    };
    assert_eq!(image.active_area(), Some(rectangle([2, 1, 16, 8])));
    assert_eq!(image.default_crop(), Some(rectangle([5, 2, 10, 5])));
}

#[test]
fn the_colors_and_their_gains_are_in_the_order_of_the_planes() {
    let neutral = |builder: &mut TiffBuilder, ifd| {
        builder.rational(ifd, AS_SHOT_NEUTRAL, &[(1, 2), (1, 1), (1, 4)]);
    };
    let gains = |image: &LinearRaw| {
        let gains = image.white_balance_gains().unwrap();
        [Red, Green, Blue].map(|color| gains.gain(color).unwrap())
    };
    let image = with(neutral);
    assert_eq!(image.colors(), [Red, Green, Blue]);
    assert_eq!(gains(&image), [2.0, 1.0, 4.0]);
    let image = with(|builder, ifd| {
        neutral(builder, ifd);
        builder.byte(ifd, CFA_PLANE_COLOR, &[2, 1, 0]);
    });
    assert_eq!(image.colors(), [Blue, Green, Red]);
    assert_eq!(gains(&image), [4.0, 1.0, 2.0]);
    assert_eq!(with(|_, _| {}).white_balance_gains(), None);
}

#[test]
fn colors_that_are_not_one_for_each_sample_are_refused() {
    let (_, dng) = tiled();
    let read = |codes: &[u8]| {
        refused(&dng.build_with(|builder, ifd| {
            builder.byte(ifd, CFA_PLANE_COLOR, codes);
        }))
    };
    let malformed = |text: &str| (ErrorKind::Malformed, text.to_owned());
    let count = malformed("the raw data has not one color for each sample of a pixel");
    assert_eq!(read(&[0, 1]), count);
    assert_eq!(read(&[0, 1, 2, 1]), count);
    let number = "the raw data's color filter pattern has a color of no known number";
    assert_eq!(read(&[0, 1, 7]), malformed(number));
    assert_eq!(read(&[0, 6, 2]).0, ErrorKind::Unsupported);
    let unreadable = dng.build_with(|builder, ifd| {
        builder.raw(ifd, CFA_PLANE_COLOR, 1, 9, RawValue::Offset(0xFFFF_0000));
    });
    assert_eq!(refused(&unreadable).0, ErrorKind::Unsupported);
}

#[test]
fn an_active_area_that_cannot_be_used_costs_itself_and_the_black_level() {
    // It ends past the last of the 10 rows, so nothing says where the black
    // level's tile starts. The colors are at every pixel, whatever it says.
    let image = with(|builder, ifd| {
        builder
            .long(ifd, 0xC68D, &[0, 0, 11, 7])
            .short(ifd, BLACK_LEVEL, &[64; 3])
            .short(ifd, WHITE_LEVEL, &[4000; 3])
            .rational(ifd, AS_SHOT_NEUTRAL, &[(1, 2), (1, 1), (1, 4)]);
    });
    assert_eq!(image.active_area(), None);
    assert_eq!(
        (image.black_levels(), image.recorded_black_levels()),
        (None, None)
    );
    assert_eq!(image.white_levels(), Some(&[4000.0; 3][..]));
    assert!(image.white_balance_gains().is_some());
}

#[test]
fn linear_raw_that_is_not_known_is_refused_by_its_name() {
    let (samples, dng) = tiled();
    let refusal = |bytes: &[u8]| {
        let (kind, text) = refused(bytes);
        assert_eq!(kind, ErrorKind::Unsupported, "{text}");
        text
    };
    let short = |tag: u16, values: &'static [u16]| {
        refusal(&dng.build_with(|builder, ifd| {
            builder.remove(ifd, tag).short(ifd, tag, values);
        }))
    };
    let named = |name| format!("the raw data is {name}, which this version does not decode");
    let unknown = named("in a layout raw-files does not know");
    for count in [&[0], &[2], &[4]] {
        assert_eq!(short(SAMPLES_PER_PIXEL, count), unknown, "{count:?}");
    }
    assert_eq!(short(BITS_PER_SAMPLE, &[12, 12, 14]), unknown);
    assert_eq!(short(SAMPLE_FORMAT, &[1, 1, 3]), unknown);
    let floating = named("a DNG's, in floating-point numbers");
    assert_eq!(short(SAMPLE_FORMAT, &[3; 3]), floating);
    let depth = named("a DNG's, of a depth other than 8 to 16 bits");
    assert_eq!(short(BITS_PER_SAMPLE, &[32; 3]), depth);
    let planes = named("a DNG's, with each color in a plane of its own");
    assert_eq!(short(PLANAR_CONFIGURATION, &[2]), planes);
    assert_eq!(short(PLANAR_CONFIGURATION, &[3]), unknown);
    let reordered = named("a DNG's, in interleaved rows, columns or blocks");
    assert_eq!(short(0xC71F, &[2]), reordered);
    // What is written out where it changes nothing. There is no pattern whose
    // places could lie in another way.
    let plain = linear(&dng.build_with(|builder, ifd| {
        builder
            .short(ifd, PLANAR_CONFIGURATION, &[1])
            .short(ifd, SAMPLE_FORMAT, &[1; 3])
            .byte(ifd, CFA_PLANE_COLOR, &[0, 1, 2])
            .short(ifd, CFA_LAYOUT, &[77]);
    }));
    assert_eq!(plain.samples().as_u16(), Some(&samples[..]));
    // One sample a pixel is in one plane, whatever the tag says.
    let samples = noise(200, 12);
    let dng = RawDng::uncompressed(Order::Big, &samples, 20, Cut::Strips(10), 12, 0).linear(1);
    let bytes = dng.build_with(|builder, ifd| {
        builder.short(ifd, PLANAR_CONFIGURATION, &[2]);
    });
    assert_eq!(monochrome(&bytes).samples().as_u16(), Some(&samples[..]));
}

#[test]
fn a_piece_too_short_for_three_samples_a_pixel_is_malformed() {
    let samples = noise(ROW * 10, 16);
    let cut = Cut::Strips(10);
    let mut dng = RawDng::uncompressed(Order::Little, &samples, ROW, cut, 16, 0).linear(3);
    // Bytes for one sample a pixel.
    dng.pieces[0].truncate(140);
    let bytes = dng.build();
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let error = file.read_raw_image().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Malformed);
    assert_eq!(error.offset(), Some(PIECES_AT));
}

#[test]
fn the_cap_counts_every_sample_of_a_pixel() {
    let (_, dng) = tiled();
    let bytes = dng.build();
    let read = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image().map_err(|error| error.kind())
    };
    assert!(read(420).is_ok());
    assert_eq!(read(419).unwrap_err(), ErrorKind::LimitExceeded);
    // More samples in a row of a tile than a `u32` counts.
    let wide = dng.build_with(|builder, ifd| {
        let columns = u32::MAX / 3 + 1;
        builder
            .remove(ifd, TILE_WIDTH)
            .long(ifd, TILE_WIDTH, &[columns])
            .remove(ifd, 0x0100)
            .long(ifd, 0x0100, &[2 * columns]);
    });
    assert_eq!(refused(&wide).0, ErrorKind::LimitExceeded);
}
