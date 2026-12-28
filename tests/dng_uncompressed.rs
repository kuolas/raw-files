// SPDX-License-Identifier: GPL-3.0-or-later

//! The uncompressed mosaics of DNG files, read by `CameraFile::read_raw_image`
//! from tiny files built in code ([`support::raw_dng`]).
//!
//! Images of every depth from 8 to 16 bits, cut into strips and tiles, give back
//! the samples that went in. Public files have 8, 10, 12, 14 and 16 bits. The other
//! depths, and rows whose bits do not fill whole bytes, are checked here alone.
//!
//! A strip or tile may hold bytes past its samples, but fewer than it has rows.
//! With more, its layout is not known. One too short for its samples is malformed,
//! but for the one kind of file that states its length wrong.

mod support;

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawImage};
use support::raw_dng::{Cut, PIECES_AT, RawDng};
use support::tiff_builder::{ORDERS, Order};

const IMAGE_WIDTH: u16 = 0x0100;
const IMAGE_LENGTH: u16 = 0x0101;
const ROWS_PER_STRIP: u16 = 0x0116;
const STRIP_BYTE_COUNTS: u16 = 0x0117;
const TILE_BYTE_COUNTS: u16 = 0x0145;

/// The error of a piece that is too short.
const TOO_SHORT: &str = "a strip or tile of the raw data is too short for its samples";

/// `count` samples of `bits` bits that look like noise, none of them zero, so
/// that one that was not decoded shows. The first has every bit set.
fn noise(count: usize, bits: u16) -> Vec<u16> {
    let largest = u16::MAX >> (16 - bits);
    let mut state = 0x2545_F491_u32;
    let mut samples: Vec<u16> = (0..count)
        .map(|_| {
            // Marsaglia's xorshift.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            ((state >> 16) as u16 & largest).max(1)
        })
        .collect();
    samples[0] = largest;
    samples
}

fn read(bytes: &[u8]) -> Mosaic {
    match CameraFile::from_bytes(bytes).unwrap().read_raw_image() {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The samples of the file `bytes`, which has no damage.
fn sound(bytes: &[u8]) -> Vec<u16> {
    let mosaic = read(bytes);
    assert_eq!(mosaic.damage(), None);
    mosaic.samples().as_u16().unwrap().to_vec()
}

/// Checks that the raw data of `bytes` is malformed for a piece at `offset` that
/// is too short.
fn assert_too_short(bytes: &[u8], offset: u64) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    assert_eq!(error.kind(), ErrorKind::Malformed);
    assert_eq!(error.offset(), Some(offset));
    assert!(error.to_string().starts_with(TOO_SHORT), "{error}");
}

/// Checks that the raw data of `bytes` is refused as of a layout not known.
fn assert_unknown(bytes: &[u8]) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    let text = "the raw data is in a layout raw-files does not know";
    assert!(error.to_string().starts_with(text), "{error}");
}

/// The file of `dng` with the numbers `values` under `tag`, a LONG.
fn with_longs(dng: &RawDng, tag: u16, values: &[u32]) -> Vec<u8> {
    dng.build_with(|builder, ifd| {
        builder.remove(ifd, tag).long(ifd, tag, values);
    })
}

#[test]
fn samples_of_every_depth_are_read_from_strips_and_tiles() {
    let cuts = [
        Cut::Strips(10),
        // The last strip holds the rows that are left.
        Cut::Strips(4),
        Cut::Strips(4000),
        // Seven samples fill whole bytes at 8 and 16 bits alone.
        Cut::Tiles(7, 4),
        Cut::Tiles(8, 5),
        // One tile, larger than the image.
        Cut::Tiles(35, 12),
    ];
    for order in ORDERS {
        for bits in 8..=16 {
            // Of 21 columns, five samples are in no whole group.
            let samples = noise(210, bits);
            for cut in cuts {
                // What a tile holds past the image has every bit set.
                let dng = RawDng::uncompressed(order, &samples, 21, cut, bits, u16::MAX);
                let mosaic = read(&dng.build());
                let what = format!("{order:?}, {bits} bits, {cut:?}");
                assert_eq!(mosaic.samples().as_u16(), Some(&samples[..]), "{what}");
                assert_eq!(mosaic.bit_depth(), u32::from(bits), "{what}");
                assert_eq!(mosaic.damage(), None, "{what}");
            }
        }
    }
}

#[test]
fn samples_of_16_bits_are_in_the_files_byte_order_and_packed_ones_are_not() {
    let read_bytes = |order, bits, bytes: &[u8]| {
        let mut dng = RawDng::uncompressed(order, &[0; 2], 2, Cut::Strips(1), bits, 0);
        dng.pieces = vec![bytes.to_vec()];
        sound(&dng.build())
    };
    let words = [0x12, 0x34, 0x56, 0x78];
    assert_eq!(read_bytes(Order::Little, 16, &words), [0x3412, 0x7856]);
    assert_eq!(read_bytes(Order::Big, 16, &words), [0x1234, 0x5678]);
    for order in ORDERS {
        assert_eq!(read_bytes(order, 8, &[0x12, 0x34]), [0x12, 0x34]);
        assert_eq!(read_bytes(order, 12, &[0x12, 0x34, 0x56]), [0x123, 0x456]);
        // 00000001 0|0000000 11|000000: 2 and 3, and six bits of no sample.
        assert_eq!(read_bytes(order, 9, &[0x01, 0x00, 0xC0]), [2, 3]);
    }
}

#[test]
fn a_row_longer_than_what_is_read_at_once_is_read_whole() {
    // 1,125,002 bytes a row at 9 bits, whose last sample is in no whole group,
    // and 2,000,002 at 16, where 1 MiB is read at a time.
    for bits in [9, 16] {
        let samples = noise(2 * 1_000_001, bits);
        let dng = RawDng::uncompressed(Order::Little, &samples, 1_000_001, Cut::Strips(2), bits, 0);
        assert!(sound(&dng.build()) == samples, "{bits} bits");
    }
}

#[test]
fn a_piece_longer_than_what_is_read_at_once_is_read_whole() {
    // Rows of 1,252 bytes, 837 of which fit in 1 MiB, in one strip.
    let samples = noise(1001 * 900, 10);
    let dng = RawDng::uncompressed(Order::Big, &samples, 1001, Cut::Strips(900), 10, 0);

    assert_eq!(dng.pieces[0].len(), 1252 * 900);
    assert!(sound(&dng.build()) == samples);
    // A tile far wider than the image, of which 5 columns are in it.
    let samples = noise(10, 12);
    let dng = RawDng::uncompressed(
        Order::Big,
        &samples,
        5,
        Cut::Tiles(800_000, 2),
        12,
        u16::MAX,
    );
    assert_eq!(sound(&dng.build()), samples);
}

#[test]
fn fewer_bytes_past_the_samples_of_a_piece_than_its_rows_are_passed_over() {
    let samples = noise(200, 12);
    // A piece of each, and its rows: the last strip has those that are left.
    for (cut, at, rows) in [
        (Cut::Strips(10), 0, 10),
        (Cut::Strips(4), 0, 4),
        (Cut::Strips(4), 2, 2),
        (Cut::Tiles(8, 6), 0, 6),
        (Cut::Tiles(8, 6), 5, 6),
    ] {
        let whole = RawDng::uncompressed(Order::Little, &samples, 20, cut, 12, 0);
        let longer_by = |more: usize| {
            let mut dng = whole.clone();
            dng.pieces[at].extend(vec![0xFF; more]);
            dng.build()
        };
        for more in [1, rows - 1] {
            assert_eq!(sound(&longer_by(more)), samples, "{cut:?}, {more}");
        }
        assert_unknown(&longer_by(rows));
    }
}

#[test]
fn samples_in_wider_words_or_in_padded_rows_are_no_noise() {
    // 12 bits in words of 16, and packed rows of 30 bytes padded to 31.
    let samples = noise(20 * 20, 12);
    let cut = Cut::Strips(20);
    let mut words = RawDng::uncompressed(Order::Little, &samples, 20, cut, 16, 0);
    words.bits = 12;
    assert_unknown(&words.build());
    let mut padded = RawDng::uncompressed(Order::Little, &samples, 20, cut, 12, 0);
    let rows = padded.pieces[0].chunks(30);
    padded.pieces[0] = rows.flat_map(|row| [row, &[0]].concat()).collect();
    assert_unknown(&padded.build());
}

#[test]
fn a_piece_too_short_for_its_samples_is_malformed() {
    let samples = noise(200, 12);
    for cut in [Cut::Strips(4), Cut::Tiles(8, 6)] {
        let whole = RawDng::uncompressed(Order::Little, &samples, 20, cut, 12, 0);
        for at in 0..whole.pieces.len() {
            let mut dng = whole.clone();
            dng.pieces[at].pop();
            assert_too_short(&dng.build(), dng.offset_of(at));
        }
    }
    // No bytes at all, and so many samples that their bytes are past counting.
    let mut dng = RawDng::uncompressed(Order::Big, &samples, 20, Cut::Strips(10), 16, 0);
    let huge = dng.build_with(|builder, ifd| {
        for tag in [IMAGE_WIDTH, IMAGE_LENGTH, ROWS_PER_STRIP] {
            builder.remove(ifd, tag).long(ifd, tag, &[u32::MAX]);
        }
    });
    assert_too_short(&huge, PIECES_AT);
    dng.pieces[0].clear();
    assert_too_short(&dng.build(), PIECES_AT);
}

#[test]
fn one_strip_that_states_too_few_bytes_is_read_when_its_samples_end_with_the_file() {
    for bits in [8, 12, 16] {
        let samples = noise(200, bits);
        let dng = RawDng::uncompressed(Order::Little, &samples, 20, Cut::Strips(10), bits, 0);
        let len = u32::try_from(dng.pieces[0].len()).unwrap();
        for stated in [len - 1, len / 2, 0] {
            let mut bytes = with_longs(&dng, STRIP_BYTE_COUNTS, &[stated]);
            assert_eq!(bytes.len() as u64, PIECES_AT + u64::from(len));
            assert_eq!(sound(&bytes), samples, "{bits} bits, {stated} bytes");
            // The samples end one byte before the file does, or one after.
            bytes.push(0);
            assert_too_short(&bytes, PIECES_AT);
        }
        let mut dng = dng;
        dng.pieces[0].pop();
        assert_too_short(&dng.build(), PIECES_AT);
    }
}

#[test]
fn a_tile_or_one_of_several_strips_that_ends_with_the_file_is_no_exception() {
    let samples = noise(200, 12);
    let tile = RawDng::uncompressed(Order::Little, &samples, 20, Cut::Tiles(20, 10), 12, 0);
    let bytes = with_longs(&tile, TILE_BYTE_COUNTS, &[299]);
    assert_eq!(bytes.len() as u64, PIECES_AT + 300);
    assert_too_short(&bytes, PIECES_AT);
    // The first of two strips is the last in the file.
    let strips = RawDng::uncompressed(Order::Little, &samples, 20, Cut::Strips(5), 12, 0);
    let bytes = with_longs(&strips, STRIP_BYTE_COUNTS, &[149, 150]);
    assert_eq!(bytes.len() as u64, strips.offset_of(0) + 150);
    assert_too_short(&bytes, strips.offset_of(0));
}

#[test]
fn the_table_turns_each_stored_number_into_its_sample() {
    // A table of 200 entries for numbers of 8 bits: one past it is the last.
    let stored: Vec<u16> = (0..200).map(|at| at * 7 % 256).collect();
    let table: Vec<u16> = (0..200).map(|entry| entry * 20 + 3).collect();
    let mut dng = RawDng::uncompressed(Order::Big, &stored, 20, Cut::Tiles(8, 6), 8, 0);
    dng.table = Some(table.clone());
    let expected: Vec<u16> = stored
        .iter()
        .map(|&stored| table[usize::from(stored).min(199)])
        .collect();
    let mosaic = read(&dng.build());
    assert_eq!(mosaic.samples().as_u16(), Some(&expected[..]));
    // 3,983 takes 12 bits.
    assert_eq!(mosaic.bit_depth(), 12);
    // The white level is on the table's scale: its largest entry at or below the
    // recorded one.
    let with_white = dng.build_with(|builder, ifd| {
        builder.short(ifd, 0xC61D, &[4000]);
    });
    let mosaic = read(&with_white);
    assert_eq!(mosaic.recorded_white_level(), Some(4000.0));
    assert_eq!(mosaic.white_level(), Some(3983.0));
    // An entry that no number of 8 bits reaches is no sample.
    let mut longer: Vec<u16> = (0..=256).collect();
    longer[256] = 60_000;
    dng.table = Some(longer);
    let mosaic = read(&dng.build());
    assert_eq!(mosaic.samples().as_u16(), Some(&stored[..]));
    assert_eq!(mosaic.bit_depth(), 8);
}

#[test]
fn an_image_larger_than_the_cap_takes_no_memory() {
    let samples = noise(200, 8);
    let dng = RawDng::uncompressed(Order::Little, &samples, 20, Cut::Strips(10), 8, 0);
    let bytes = dng.build();
    let read = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image().map_err(|error| error.kind())
    };
    assert!(read(400).is_ok());
    assert_eq!(read(399).unwrap_err(), ErrorKind::LimitExceeded);
}
