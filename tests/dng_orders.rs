// SPDX-License-Identifier: GPL-3.0-or-later

//! DNG files that store their samples in another order than rows of whole pixels,
//! read by `CameraFile::read_raw_image` from tiny files built in code
//! ([`support::raw_dng`]).
//!
//! The specification has four such orders: rows and columns in interleaved fields,
//! the pixels of a tile in blocks, and a plane for each color. No measured file has
//! any of them, so they are checked here alone.
//!
//! The first tests give the stored order of small images as numbers, worked out by
//! hand from the text of the specification. The others take the orders together, at
//! many sizes, from a writer that lists what comes next in the file. What the text
//! leaves open is refused by its name.

mod support;

use raw_files::{CameraFile, CfaColor, ErrorKind, Limits, Options, RawDamage, RawImage};
use support::lossless_jpeg::LosslessJpeg;
use support::raw_dng::{Coder, Cut, RawDng, Stored};
use support::tiff_builder::{ORDERS, Order, RawValue};

const CFA_PLANE_COLOR: u16 = 0xC616;
const SUB_TILE_BLOCK_SIZE: u16 = 0xC71E;
const ROW_INTERLEAVE_FACTOR: u16 = 0xC71F;
const COLUMN_INTERLEAVE_FACTOR: u16 = 0xCD43;

/// The order of every measured file.
const PLAIN: Stored = Stored {
    row_fields: 1,
    column_fields: 1,
    block: (1, 1),
    in_planes: false,
};

fn image_of(bytes: &[u8]) -> RawImage {
    let file = CameraFile::from_bytes(bytes).unwrap();
    file.read_raw_image().unwrap().unwrap()
}

/// The samples of `image`, whichever kind it is, and its damage.
fn parts(image: &RawImage) -> (&[u16], Option<&RawDamage>) {
    let (samples, damage) = match image {
        RawImage::Mosaic(image) => (image.samples(), image.damage()),
        RawImage::LinearRaw(image) => (image.samples(), image.damage()),
        RawImage::Monochrome(image) => (image.samples(), image.damage()),
        other => panic!("no image of a DNG: {other:?}"),
    };
    (samples.as_u16().unwrap(), damage)
}

/// The kind and the text of the error of reading `bytes`, without the offset.
fn refused(bytes: &[u8]) -> (ErrorKind, String) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    let text = error.to_string();
    let text = text.split(" at byte ").next().unwrap();
    (error.kind(), text.to_owned())
}

fn assert_open(bytes: &[u8], what: &str) {
    let name = "the raw data is a DNG's, in blocks that its specification does not describe, \
                which this version does not decode";
    let expected = (ErrorKind::Unsupported, name.to_owned());
    assert_eq!(refused(bytes), expected, "{what}");
}

fn assert_unknown(bytes: &[u8], what: &str) {
    let name = "the raw data is in a layout raw-files does not know, \
                which this version does not decode";
    let expected = (ErrorKind::Unsupported, name.to_owned());
    assert_eq!(refused(bytes), expected, "{what}");
}

/// Checks that the image of `size` pixels whose strips or tiles hold `pieces`, one
/// byte a sample, has the samples 1, 2, 3 and so on.
fn assert_in_turn(
    size: (u32, u32),
    per_pixel: Option<u16>,
    cut: Cut,
    stored: Stored,
    pieces: &[&[u16]],
) {
    let pieces: Vec<Vec<u16>> = pieces.iter().map(|piece| piece.to_vec()).collect();
    let dng = RawDng {
        per_pixel,
        stored,
        ..RawDng::of_pieces(Order::Little, size, cut, &pieces, Coder::Packed(8))
    };
    let count = u16::try_from(size.0 * size.1).unwrap() * per_pixel.unwrap_or(1);
    let image = image_of(&dng.build());
    let in_turn: Vec<u16> = (1..=count).collect();
    assert_eq!(parts(&image), (&in_turn[..], None), "{stored:?}");
}

#[test]
fn rows_and_columns_in_fields_go_back_to_their_places() {
    // Five rows: the first field has one more than the second.
    let rows = Stored {
        row_fields: 2,
        ..PLAIN
    };
    let stored = [1, 2, 3, 7, 8, 9, 13, 14, 15, 4, 5, 6, 10, 11, 12];
    assert_in_turn((3, 5), None, Cut::Strips(5), rows, &[&stored]);
    // The fields are of the image, whatever its strips are.
    let strips = [&stored[..6], &stored[6..12], &stored[12..]];
    assert_in_turn((3, 5), None, Cut::Strips(2), rows, &strips);
    // The columns 0 and 3, then 1 and 4, then 2.
    let columns = Stored {
        column_fields: 3,
        ..PLAIN
    };
    let stored = [1, 4, 2, 5, 3, 6, 9, 7, 10, 8];
    assert_in_turn((5, 2), None, Cut::Strips(2), columns, &[&stored]);
    // Three samples a pixel stay together.
    let columns = Stored {
        column_fields: 2,
        ..PLAIN
    };
    let stored = [1, 2, 3, 7, 8, 9, 4, 5, 6];
    assert_in_turn((3, 1), Some(3), Cut::Strips(1), columns, &[&stored]);
}

#[test]
fn a_mosaic_can_be_four_smaller_images_of_one_color_each() {
    // The specification's example (p. 97), with a tile for each.
    let stored = Stored {
        row_fields: 2,
        column_fields: 2,
        ..PLAIN
    };
    let tiles: [&[u16]; 4] = [
        &[1, 3, 9, 11],
        &[2, 4, 10, 12],
        &[5, 7, 13, 15],
        &[6, 8, 14, 16],
    ];
    assert_in_turn((4, 4), None, Cut::Tiles(2, 2), stored, &tiles);
    // The pattern is that of the image put back in order: the first tile is red.
    let reds = [9, 3, 7, 5];
    let pieces = [reds, [100; 4], [101; 4], [50; 4]].map(|tile| tile.to_vec());
    let dng = RawDng {
        stored,
        ..RawDng::of_pieces(
            Order::Little,
            (4, 4),
            Cut::Tiles(2, 2),
            &pieces,
            Coder::Packed(8),
        )
    };
    let RawImage::Mosaic(mosaic) = image_of(&dng.build()) else {
        panic!("no mosaic");
    };
    let samples = mosaic.samples().as_u16().unwrap();
    let red: Vec<u16> = (0..16_u32)
        .filter(|at| mosaic.pattern().color_at(at % 4, at / 4) == CfaColor::Red)
        .map(|at| samples[at as usize])
        .collect();
    assert_eq!(red, reds);
}

#[test]
fn the_pixels_of_a_tile_come_block_after_block() {
    let blocks = |rows, columns| Stored {
        block: (rows, columns),
        ..PLAIN
    };
    let stored = [1, 2, 5, 6, 3, 4, 7, 8, 9, 10, 13, 14, 11, 12, 15, 16];
    assert_in_turn((4, 4), None, Cut::Tiles(4, 4), blocks(2, 2), &[&stored]);
    // Tiles that reach past the image, whose blocks do too.
    let tiles: [&[u16]; 4] = [
        &[1, 2, 6, 7, 11, 12, 3, 4, 8, 9, 13, 14],
        &[5, 0, 10, 0, 15, 0, 0, 0, 0, 0, 0, 0],
        &[16, 17, 0, 0, 0, 0, 18, 19, 0, 0, 0, 0],
        &[20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    ];
    assert_in_turn((5, 4), None, Cut::Tiles(4, 3), blocks(3, 2), &tiles);
    // A block counts pixels, not samples.
    let stored = [1, 2, 3, 7, 8, 9, 4, 5, 6, 10, 11, 12];
    assert_in_turn((2, 2), Some(3), Cut::Tiles(2, 2), blocks(2, 1), &[&stored]);
}

#[test]
fn each_color_can_have_a_plane_of_its_own() {
    let planes = Stored {
        in_planes: true,
        ..PLAIN
    };
    let stored: [&[u16]; 3] = [&[1, 4, 7, 10], &[2, 5, 8, 11], &[3, 6, 9, 12]];
    assert_in_turn((2, 2), Some(3), Cut::Strips(2), planes, &stored);
    // All the strips of a plane come before those of the next.
    let stored: [&[u16]; 6] = [&[1, 4], &[7, 10], &[2, 5], &[8, 11], &[3, 6], &[9, 12]];
    assert_in_turn((2, 2), Some(3), Cut::Strips(1), planes, &stored);
}

#[test]
fn the_colors_of_the_planes_are_in_the_order_of_the_tag() {
    let stored = Stored {
        in_planes: true,
        ..PLAIN
    };
    let samples: Vec<u16> = (1..=12).collect();
    let (cut, coder) = (Cut::Strips(2), Coder::Packed(8));
    let dng = RawDng::stored_as(Order::Big, &samples, 2, Some(3), cut, stored, coder);
    let image = image_of(&dng.build_with(|builder, ifd| {
        builder.byte(ifd, CFA_PLANE_COLOR, &[2, 1, 0]);
    }));
    let RawImage::LinearRaw(image) = image else {
        panic!("no linear raw");
    };
    use CfaColor::{Blue, Green, Red};
    assert_eq!(image.colors(), [Blue, Green, Red]);
    assert_eq!(image.samples().as_u16(), Some(&samples[..]));
}

#[test]
fn the_four_orders_go_together() {
    let stored = Stored {
        row_fields: 2,
        column_fields: 2,
        block: (2, 1),
        in_planes: true,
    };
    let tiles: [&[u16]; 12] = [
        &[1, 19, 7, 25],
        &[4, 22, 0, 0],
        &[10, 0, 16, 0],
        &[13, 0, 0, 0],
        &[2, 20, 8, 26],
        &[5, 23, 0, 0],
        &[11, 0, 17, 0],
        &[14, 0, 0, 0],
        &[3, 21, 9, 27],
        &[6, 24, 0, 0],
        &[12, 0, 18, 0],
        &[15, 0, 0, 0],
    ];
    assert_in_turn((3, 3), Some(3), Cut::Tiles(2, 2), stored, &tiles);
}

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

/// A stream of one component of 14 bits, `width` places wide.
fn stream(width: u16) -> LosslessJpeg {
    LosslessJpeg {
        width,
        sampling: vec![0x11],
        ..LosslessJpeg::sony_tile()
    }
}

/// Every order that tiles of 4 by 6 pixels can have, at the factors that `fields`
/// holds.
fn orders(fields: &[u32], in_planes: bool) -> Vec<Stored> {
    let blocks = [(1, 1), (2, 2), (3, 4), (6, 2), (1, 2), (6, 4), (2, 1)];
    let mut orders = Vec::new();
    for &row_fields in fields {
        for &column_fields in fields {
            for block in blocks {
                orders.push(Stored {
                    row_fields,
                    column_fields,
                    block,
                    in_planes,
                });
            }
        }
    }
    orders
}

#[test]
fn every_order_is_read_from_every_coding_and_kind() {
    let (columns, rows) = (7, 10);
    // 11 is more than there are rows or columns.
    for in_planes in [false, true] {
        for stored in orders(&[1, 2, 3, 11], in_planes) {
            for per_pixel in [None, Some(1), Some(3)] {
                if in_planes && per_pixel != Some(3) {
                    continue;
                }
                let count = columns * rows * u32::from(per_pixel.unwrap_or(1));
                // A stream may have another shape than its tile. A row of three
                // samples ends inside a block, and one of four inside a pixel.
                for (bits, jpeg) in [(8, None), (16, None), (14, Some(4)), (14, Some(3))] {
                    let samples = noise(count, bits);
                    let jpeg = jpeg.map(stream);
                    let coder = jpeg.as_ref().map_or(Coder::Packed(bits), Coder::Jpeg);
                    for order in ORDERS {
                        let cut = Cut::Tiles(4, 6);
                        let dng = RawDng::stored_as(
                            order, &samples, columns, per_pixel, cut, stored, coder,
                        );
                        let image = image_of(&dng.build());
                        let what = format!("{stored:?}, {per_pixel:?}, {bits} bits, {jpeg:?}");
                        assert_eq!(parts(&image), (&samples[..], None), "{what}");
                    }
                }
            }
        }
    }
}

#[test]
fn packed_samples_are_read_in_fields_and_planes_at_every_depth() {
    // Seven pixels fill whole bytes at 8 and 16 bits alone, so each row of a plane is
    // filled up to a whole byte.
    for bits in 8..=16 {
        let samples = noise(7 * 10 * 3, bits);
        for cut in [Cut::Strips(4), Cut::Strips(10), Cut::Tiles(5, 4)] {
            for in_planes in [false, true] {
                let stored = Stored {
                    row_fields: 3,
                    column_fields: 2,
                    in_planes,
                    ..PLAIN
                };
                let coder = Coder::Packed(bits);
                let dng = RawDng::stored_as(Order::Big, &samples, 7, Some(3), cut, stored, coder);
                let image = image_of(&dng.build());
                let what = format!("{bits} bits, {cut:?}, in planes: {in_planes}");
                assert_eq!(parts(&image), (&samples[..], None), "{what}");
            }
        }
    }
}

/// A mosaic of 8 by 6 in 12 bits, in tiles of 4 by 6 or in strips, stored in blocks
/// of `block` rows and columns.
fn in_blocks(cut: Cut, block: (u32, u32), bits: u16) -> Vec<u8> {
    let samples = noise(48, bits);
    let coder = Coder::Packed(bits);
    let dng = RawDng::stored_as(Order::Little, &samples, 8, None, cut, PLAIN, coder);
    dng.build_with(|builder, ifd| {
        builder.long(ifd, SUB_TILE_BLOCK_SIZE, &[block.0, block.1]);
    })
}

#[test]
fn blocks_that_the_specification_leaves_open_are_refused_by_name() {
    let tiles = Cut::Tiles(4, 6);
    // A block that ends past its tile: nothing says whether it is cut.
    for block in [
        (1, 3),
        (4, 1),
        (5, 4),
        (2, 8),
        (12, 4),
        (u32::MAX, u32::MAX),
    ] {
        assert_open(&in_blocks(tiles, block, 16), &format!("{block:?}"));
    }
    // A block counts pixels in linear raw too. A tile's row has 12 samples, which 3
    // and 12 divide, and 4 pixels, which they do not.
    let samples = noise(8 * 6 * 3, 8);
    let coder = Coder::Packed(8);
    let linear = RawDng::stored_as(Order::Little, &samples, 8, Some(3), tiles, PLAIN, coder);
    for block in [[1, 3], [2, 3], [2, 12]] {
        let bytes = linear.build_with(|builder, ifd| {
            builder.long(ifd, SUB_TILE_BLOCK_SIZE, &block);
        });
        assert_open(&bytes, &format!("{block:?} of linear raw"));
    }
    // The text speaks of tiles alone.
    for cut in [Cut::Strips(6), Cut::Strips(2)] {
        assert_open(&in_blocks(cut, (2, 2), 16), &format!("{cut:?}"));
    }
    // A row of the block that does not fill whole bytes: nothing says whether the
    // next one starts at a byte of its own. Four samples of 14 bits do fill them, as
    // the whole row of a tile does.
    assert_open(&in_blocks(tiles, (2, 2), 14), "2 of 14 bits");
    assert_open(&in_blocks(tiles, (2, 1), 12), "1 of 12 bits");
    for (block, bits) in [((2, 4), 14), ((2, 2), 12), ((3, 1), 8), ((3, 4), 9)] {
        let image = image_of(&in_blocks(tiles, block, bits));
        assert_eq!(parts(&image).0.len(), 48, "{block:?}, {bits} bits");
    }
}

#[test]
fn an_order_that_cannot_be_read_is_refused_and_one_that_changes_nothing_is_not() {
    let samples = noise(48, 8);
    let cut = Cut::Tiles(4, 6);
    let dng = RawDng::uncompressed(Order::Little, &samples, 8, cut, 8, 0);
    for tag in [ROW_INTERLEAVE_FACTOR, COLUMN_INTERLEAVE_FACTOR] {
        let with = |values: &[u32]| {
            dng.build_with(|builder, ifd| {
                builder.long(ifd, tag, values);
            })
        };
        assert_unknown(&with(&[0]), "no field");
        assert_unknown(&with(&[2, 2]), "two numbers");
        for same in [1, 8, u32::MAX] {
            let image = image_of(&with(&[same]));
            assert_eq!(parts(&image), (&samples[..], None), "{same}");
        }
    }
    let blocks = |values: &[u32]| {
        dng.build_with(|builder, ifd| {
            builder.long(ifd, SUB_TILE_BLOCK_SIZE, values);
        })
    };
    for none in [&[0, 2][..], &[2, 0], &[2], &[2, 2, 2]] {
        assert_unknown(&blocks(none), &format!("{none:?}"));
    }
    for same in [&[1, 1], &[1, 2], &[1, 4], &[6, 4]] {
        let image = image_of(&blocks(same));
        assert_eq!(parts(&image), (&samples[..], None), "{same:?}");
    }
    let unreadable = dng.build_with(|builder, ifd| {
        builder.raw(
            ifd,
            SUB_TILE_BLOCK_SIZE,
            4,
            2,
            RawValue::Offset(0xFFFF_0000),
        );
    });
    assert_unknown(&unreadable, "a value past the end of the file");
}

#[test]
fn a_damaged_tile_costs_its_own_samples_wherever_they_go() {
    let stored = Stored {
        row_fields: 2,
        column_fields: 3,
        block: (3, 2),
        in_planes: true,
    };
    let samples = noise(7 * 10 * 3, 14);
    let jpeg = stream(4);
    let cut = Cut::Tiles(4, 6);
    let mut dng = RawDng::stored_as(
        Order::Little,
        &samples,
        7,
        Some(3),
        cut,
        stored,
        Coder::Jpeg(&jpeg),
    );
    // The second tile of the green plane has 3 of its 4 columns in the image, and is
    // lost whole. Those are the stored columns 4 to 6: 4, 2 and 5 of the image.
    dng.pieces[5] = vec![0; 40];
    let image = image_of(&dng.build());
    // The stored rows 0 to 5: the even rows, and the first odd one.
    let lost = |at: usize| {
        let (row, column) = (at / 21, at % 21 / 3);
        at % 3 == 1 && [0, 2, 4, 6, 8, 1].contains(&row) && [4, 2, 5].contains(&column)
    };
    let expected: Vec<u16> = samples
        .iter()
        .enumerate()
        .map(|(at, &sample)| if lost(at) { 0 } else { sample })
        .collect();
    let (samples, damage) = parts(&image);
    assert_eq!(samples, expected);
    let damage = damage.unwrap();
    assert_eq!(damage.missing_samples(), 3 * 6);
    assert_eq!(damage.out_of_range_samples(), 0);
    assert_eq!(damage.offset(), Some(dng.offset_of(5)));
}

#[test]
fn a_stream_cut_short_inside_a_block_counts_what_is_missing() {
    let stored = Stored {
        block: (3, 2),
        ..PLAIN
    };
    let samples = noise(24, 14);
    let (cut, jpeg) = (Cut::Tiles(4, 6), stream(4));
    let coder = Coder::Jpeg(&jpeg);
    let mut dng = RawDng::stored_as(Order::Little, &samples, 4, None, cut, stored, coder);
    let whole = dng.pieces[0].len();
    dng.pieces[0].truncate(whole - 12);
    let image = image_of(&dng.build());
    let (decoded, damage) = parts(&image);
    let missing = decoded.iter().filter(|&&sample| sample == 0).count();
    assert!(0 < missing && missing < 24, "{missing}");
    assert_eq!(damage.unwrap().missing_samples(), missing as u64);
    // Each of the others is where it was, the first block's among them.
    for (decoded, sample) in decoded.iter().zip(&samples) {
        assert!([0, *sample].contains(decoded));
    }
    assert_eq!(decoded[..2], samples[..2]);
    assert_eq!(decoded[4..6], samples[4..6]);
}

#[test]
fn planes_need_the_pieces_of_every_color() {
    let samples = noise(8 * 6 * 3, 8);
    let planes = Stored {
        in_planes: true,
        ..PLAIN
    };
    let read = |stored: Stored, tagged: Stored| {
        let coder = Coder::Packed(8);
        let cut = Cut::Strips(3);
        let dng = RawDng {
            stored: tagged,
            ..RawDng::stored_as(Order::Big, &samples, 8, Some(3), cut, stored, coder)
        };
        refused(&dng.build())
    };
    let count = "the raw data has not as many strips or tiles as its width and height take";
    let malformed = (ErrorKind::Malformed, count.to_owned());
    // Two strips where the three planes take six, and the other way round.
    assert_eq!(read(PLAIN, planes), malformed);
    assert_eq!(read(planes, PLAIN), malformed);
}

#[test]
fn the_cap_counts_the_samples_of_every_plane() {
    let samples = noise(8 * 6 * 3, 8);
    let planes = Stored {
        in_planes: true,
        row_fields: 2,
        ..PLAIN
    };
    let (cut, coder) = (Cut::Strips(3), Coder::Packed(8));
    let bytes = RawDng::stored_as(Order::Big, &samples, 8, Some(3), cut, planes, coder).build();
    let read = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image().map_err(|error| error.kind())
    };
    // Two bytes a sample.
    assert!(read(288).is_ok());
    assert_eq!(read(287).unwrap_err(), ErrorKind::LimitExceeded);
}
