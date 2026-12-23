// SPDX-License-Identifier: GPL-3.0-or-later

//! Sony's compressed raw data, read by `CameraFile::read_raw_image` from
//! tiny files built in code ([`support::built_raw`]), whose strips the
//! tests' own encoder writes ([`support::sony_blocks`]).
//!
//! Every step and every pair of positions of a block give back the samples
//! that went in, on both curves that files have. A block that contradicts
//! itself costs its 16 samples alone, and a code above the curve takes its
//! last sample: both are counted. Knots that do not follow one another are
//! malformed, and what no measured file shows is unsupported.

mod support;

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawDamage, RawImage};
use support::built_raw::{IMAGE_WIDTH, RawFile, STRIPS_AT, TONE_CURVE};
use support::sony_blocks::{Block, NEX_KNOTS, USUAL_KNOTS, encode, sample, step};
use support::sony_private::{BLACK_LEVEL, EncryptedBlock, KEY};
use support::tiff_builder::SHORT;

/// The mosaic of the file `bytes`.
fn mosaic(bytes: &[u8]) -> Mosaic {
    let image = CameraFile::from_bytes(bytes).unwrap().read_raw_image();
    match image {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The kind, the text and the offset of the error of reading `bytes`.
fn refused(bytes: &[u8]) -> (ErrorKind, String, Option<u64>) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    (error.kind(), error.to_string(), error.offset())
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

/// The file of `codes`, in rows of `width`, on the curve of `knots`.
fn file(codes: &[u16], width: usize, knots: [u16; 4]) -> RawFile {
    assert_eq!(codes.len() % width, 0);
    let size = [width, codes.len() / width].map(|side| u32::try_from(side).unwrap());
    RawFile::sony_compressed((size[0], size[1]), encode(codes), knots)
}

/// Checks that `codes`, in rows of `width`, come back as their samples on
/// both curves.
fn assert_round_trip(codes: &[u16], width: usize) {
    for (knots, bit_depth) in [(USUAL_KNOTS, 15), (NEX_KNOTS, 14)] {
        let mosaic = mosaic(&file(codes, width, knots).build());
        let expected: Vec<u16> = codes.iter().map(|&code| sample(knots, code)).collect();
        // Not `assert_eq!`, which would print every sample.
        let differ = samples(&mosaic)
            .iter()
            .zip(&expected)
            .position(|(a, b)| a != b);
        assert_eq!(differ, None, "{knots:?}: the first sample that differs");
        assert_eq!(samples(&mosaic).len(), expected.len());
        assert_eq!(mosaic.bit_depth(), bit_depth, "{knots:?}");
        assert_eq!(mosaic.damage(), None, "{knots:?}");
    }
}

#[test]
fn every_step_gives_the_codes_it_can_reach() {
    // At both ends of each step's spans, and at the top of the codes.
    let mut codes = Vec::new();
    for (span, expected) in [
        (0, 1),
        (127, 1),
        (128, 2),
        (255, 2),
        (256, 4),
        (511, 4),
        (512, 8),
        (1023, 8),
        (1024, 16),
        (2047, 16),
    ] {
        let step = step(span);
        assert_eq!(step, expected, "{span}");
        for smallest in [0, 2047 - span] {
            // Of the steps below the largest code, sixteen spread evenly.
            let most = span / step;
            let mut block: [u16; 16] =
                std::array::from_fn(|at| smallest + most * u16::try_from(at).unwrap() / 15 * step);
            block[15] = smallest + span;
            codes.push(block);
        }
    }
    // Each block's neighbor in the row is another, so that swapped blocks or
    // columns show.
    let codes: Vec<u16> = codes
        .chunks(2)
        .flat_map(|pair| (0..32).map(|column| pair[column % 2][column / 2]))
        .collect();
    assert_round_trip(&codes, 32);
    assert_round_trip(&codes, 64);
}

#[test]
fn the_largest_and_the_smallest_code_stand_anywhere_in_a_block() {
    let mut codes = Vec::new();
    for largest_at in 0..16 {
        for smallest_at in (0..16).filter(|&at| at != largest_at) {
            let mut block: [u16; 16] = std::array::from_fn(|at| 1000 + 7 * at as u16);
            block[largest_at] = 1110;
            block[smallest_at] = 990;
            codes.extend(block.iter().flat_map(|&code| [code, 2037 - code]));
        }
    }
    assert_round_trip(&codes, 32);
    assert_round_trip(&codes, 96);
}

#[test]
fn a_code_may_be_above_the_largest_its_block_gives() {
    // A step of 16 reaches 1040 from 0, past the largest, 1030.
    let block = Block {
        largest: 1030,
        smallest: 0,
        largest_at: 0,
        smallest_at: 1,
        deltas: [65; 14],
    };
    let strip = [block.bytes(), block.bytes()].concat();
    let mosaic = mosaic(&RawFile::sony_compressed((32, 1), strip, USUAL_KNOTS).build());
    let read = samples(&mosaic);
    let expected = [1030, 1030, 0, 0, 1040, 1040].map(|code| sample(USUAL_KNOTS, code));
    assert_eq!(read[..6], expected);
    assert_eq!(mosaic.damage(), None);
}

/// The strip of a grid of three rows of 64, each code 500 or 600, and the
/// block of it at `block` replaced by `with`.
fn strip_with(block: usize, with: Block) -> Vec<u8> {
    let codes: Vec<u16> = (0..192).map(|at| 500 + at / 2 % 2 * 100).collect();
    let mut strip = encode(&codes);
    strip[block * 16..][..16].copy_from_slice(&with.bytes());
    strip
}

#[test]
fn a_block_that_contradicts_itself_costs_its_own_samples() {
    let sound = Block {
        largest: 700,
        smallest: 600,
        largest_at: 3,
        smallest_at: 9,
        deltas: [1; 14],
    };
    let one_place = Block {
        smallest_at: 3,
        ..sound
    };
    let upside_down = Block {
        largest: 599,
        ..sound
    };
    for (what, bad) in [("one place", one_place), ("upside down", upside_down)] {
        // In the second row, the odd columns of its second half.
        let strip = strip_with(7, bad);
        let mosaic = mosaic(&RawFile::sony_compressed((64, 3), strip, USUAL_KNOTS).build());
        let at = STRIPS_AT + 7 * 16;
        assert_eq!(mosaic.damage().cloned(), damage(0, 16, at), "{what}");
        for (at, &read) in samples(&mosaic).iter().enumerate() {
            let missing = (96..128).contains(&at) && at % 2 == 1;
            assert_eq!(read == 0, missing, "{what}: sample {at}");
        }
    }
    // Nothing but zeros gives both codes the same place.
    let empty = RawFile::sony_compressed((32, 2), vec![0; 64], USUAL_KNOTS);
    let mosaic = mosaic(&empty.build());
    assert_eq!(mosaic.damage().cloned(), damage(0, 64, STRIPS_AT));
}

#[test]
fn a_code_above_the_curve_takes_its_last_sample() {
    let mut deltas = [0; 14];
    deltas[..2].copy_from_slice(&[126, 127]);
    let block = Block {
        largest: 2047,
        smallest: 24,
        largest_at: 0,
        smallest_at: 1,
        deltas,
    };
    let strip = strip_with(2, block);
    let mosaic = mosaic(&RawFile::sony_compressed((64, 3), strip, USUAL_KNOTS).build());
    let last = sample(USUAL_KNOTS, 2047);
    assert_eq!(last, 17204);
    let read = samples(&mosaic);
    assert_eq!(read[32], last);
    // 126 steps of 16 above 24 are 2040, and one more is above the curve.
    assert_eq!(read[36], sample(USUAL_KNOTS, 2040));
    assert_eq!(read[38], last);
    assert_eq!(mosaic.damage().cloned(), damage(1, 0, STRIPS_AT + 2 * 16));
}

#[test]
fn a_strip_of_several_reads_keeps_its_order_and_its_damages_place() {
    // Over two pieces of a mebibyte, in rows that do not divide one.
    let (width, height) = (96, 23_000);
    let codes: Vec<u16> = (0..width * height)
        .map(|at| 200 + u16::try_from(at / 32 % 1500).unwrap() + u16::try_from(at % 32).unwrap())
        .collect();
    assert_round_trip(&codes, width);
    let mut strip = encode(&codes);
    let at = strip.len() - 16;
    strip[at..].fill(0);
    let size = (u32::try_from(width).unwrap(), 23_000);
    let mosaic = mosaic(&RawFile::sony_compressed(size, strip, USUAL_KNOTS).build());
    let offset = STRIPS_AT + u64::try_from(at).unwrap();
    assert_eq!(mosaic.damage().cloned(), damage(0, 16, offset));
}

/// A sound file of one row of 32 samples.
fn row() -> RawFile {
    file(&[700; 32], 32, USUAL_KNOTS)
}

#[test]
fn knots_that_do_not_follow_one_another_are_malformed() {
    for knots in [
        [10400, 8000, 12900, 14100],
        [8000, 10400, 14100, 12900],
        // Past the last place of the curve.
        [8000, 10400, 12900, 16384],
    ] {
        let (kind, text, offset) = refused(&file(&[700; 32], 32, knots).build());
        assert_eq!(kind, ErrorKind::Malformed, "{knots:?}");
        assert!(text.contains("knots"), "{text}");
        assert!(offset.is_some(), "{knots:?}");
    }
    // Two at one place are sound: the segment between them has no length.
    let mosaic = mosaic(&file(&[700; 32], 32, [8000, 8000, 12900, 16380]).build());
    assert_eq!(samples(&mosaic), [1400; 32]);
}

#[test]
fn what_no_measured_file_holds_is_unsupported() {
    let assert_unsupported = |bytes: &[u8], name: &str| {
        let (kind, text, _) = refused(bytes);
        assert_eq!(kind, ErrorKind::Unsupported, "{text}");
        assert!(text.contains(name), "{text}");
    };
    let no_curve = "by a curve the file does not give";
    assert_unsupported(
        &row().build_with(|builder, raw| {
            builder.remove(raw, TONE_CURVE);
        }),
        no_curve,
    );
    assert_unsupported(
        &row().build_with(|builder, raw| {
            builder
                .remove(raw, TONE_CURVE)
                .short(raw, TONE_CURVE, &USUAL_KNOTS[..3]);
        }),
        no_curve,
    );
    // Widths that are no whole number of spans, below one and above it.
    for width in [16, 30, 33, 48] {
        let file = RawFile::sony_compressed((width, 2), vec![0; width as usize * 2], USUAL_KNOTS);
        assert_unsupported(&file.build(), "in rows that do not fill them");
    }
    let strip = encode(&[700; 32]);
    let two = RawFile {
        size: (32, 2),
        strips: vec![strip.clone(), strip],
        ..row()
    };
    assert_unsupported(&two.build(), "in more than one strip");
}

#[test]
fn a_strip_one_byte_short_is_not_sonys_blocks() {
    // The size alone tells the layouts of this Compression apart.
    let mut strip = encode(&[700; 32]);
    strip.pop();
    let file = RawFile::sony_compressed((32, 1), strip, USUAL_KNOTS);
    let (kind, text, _) = refused(&file.build());
    assert_eq!(kind, ErrorKind::Unsupported);
    assert!(
        text.contains("in a layout raw-files does not know"),
        "{text}"
    );
}

#[test]
fn compressed_data_is_held_to_the_cap_on_a_raw_image() {
    let bytes = row().build();
    let read = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image()
    };
    assert!(read(64).is_ok());
    assert_eq!(read(63).unwrap_err().kind(), ErrorKind::LimitExceeded);
    // Sides far beyond the data are another layout, and ask for no memory.
    let wide = row().build_with(|builder, raw| {
        builder
            .remove(raw, IMAGE_WIDTH)
            .long(raw, IMAGE_WIDTH, &[u32::MAX - 31]);
    });
    assert_eq!(refused(&wide).0, ErrorKind::Unsupported);
}

#[test]
fn the_levels_are_on_the_scale_of_the_curves_samples() {
    let with = |knots, white: u16| {
        let file = RawFile {
            encrypted: Some(EncryptedBlock::new(
                4098,
                KEY,
                &[(BLACK_LEVEL, SHORT, &[512, 513, 514, 515])],
            )),
            ..file(&[700; 32], 32, knots)
        };
        mosaic(&file.build_with(|builder, raw| {
            builder.short(raw, 0xC61D, &[white]);
        }))
    };
    for white in [16383, 16380] {
        let mosaic = with(USUAL_KNOTS, white);
        assert_eq!(mosaic.recorded_white_level(), Some(f32::from(white)));
        assert_eq!(mosaic.white_level(), Some(16372.0), "{white}");
        let levels = mosaic.black_levels().unwrap();
        assert_eq!(levels.levels(), [512.0, 513.0, 514.0, 515.0]);
        assert_eq!(mosaic.recorded_black_levels(), Some(levels));
    }
    // Above every sample of the other curve.
    let mosaic = with(NEX_KNOTS, 16383);
    assert_eq!(mosaic.recorded_white_level(), Some(16383.0));
    assert_eq!(mosaic.white_level(), None);
    assert!(mosaic.black_levels().is_some());
}
