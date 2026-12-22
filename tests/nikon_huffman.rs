// SPDX-License-Identifier: GPL-3.0-or-later

//! Nikon's compressed raw data, read by `CameraFile::read_raw_image` from
//! tiny files built in code ([`support::built_raw`]), whose strips the
//! tests' own encoder writes ([`support::nikon_codes`]).
//!
//! Each code of the six tables, each form of the curve and the split row
//! give back the samples that went in. Damage inside the data is counted,
//! at every place the data can end. A block that contradicts itself is
//! malformed, and one that no measured file shows is unsupported.

mod support;

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawDamage, RawImage};
use support::built_raw::{
    BITS_PER_SAMPLE, COMPRESSED_AT, COMPRESSION, CONTRAST_CURVE, LINEARIZATION_TABLE, RawFile,
};
use support::nikon_codes::{
    AFTER_SPLIT_12, AFTER_SPLIT_14, LOSSLESS_12, LOSSLESS_14, LOSSY_12, LOSSY_14, SEED, block,
    difference, encode, lossless_block,
};
use support::tiff_builder::{ORDERS, Order};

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

/// The size of a grid of `values` in rows of `width`.
fn grid(values: &[i32], width: usize) -> (u32, u32) {
    let height = values.len() / width;
    assert_eq!(width * height, values.len());
    (
        u32::try_from(width).unwrap(),
        u32::try_from(height).unwrap(),
    )
}

/// `values` as samples of a lossless file.
fn as_samples(values: &[i32]) -> Vec<u16> {
    let sample = |&value| u16::try_from(value).unwrap();
    values.iter().map(sample).collect()
}

/// Numbers with no pattern, the same on every run.
fn noise(seed: u32) -> impl Iterator<Item = u32> {
    let next = |state: &u32| Some(state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223));
    std::iter::successors(Some(seed), next).map(|state| state >> 8)
}

/// 257 anchors that rise ever faster from 0 to `last`, as a camera's do.
fn anchors(last: u32) -> Vec<u16> {
    (0..=256)
        .map(|i: u32| u16::try_from(i * i * last / 65_536).unwrap())
        .collect()
}

/// The sample for `value` on the curve through `anchors`, `step` apart: a
/// value past either end takes the end's.
fn on_curve(anchors: &[u16], step: i32, value: i32) -> u16 {
    let last = i32::try_from(anchors.len() - 1).unwrap() * step;
    let value = value.clamp(0, last);
    let (anchor, past) = (usize::try_from(value / step).unwrap(), value % step);
    if past == 0 {
        return anchors[anchor];
    }
    let (low, high) = (i32::from(anchors[anchor]), i32::from(anchors[anchor + 1]));
    u16::try_from((low * (step - past) + high * past) / step).unwrap()
}

/// A lossless file at `bits` bits of `values` in rows of `width`.
fn lossless(order: Order, bits: u16, values: &[i32], width: usize) -> RawFile {
    let codes = if bits == 12 { LOSSLESS_12 } else { LOSSLESS_14 };
    let strip = encode(values, width, codes, None).bytes();
    RawFile::nikon_compressed(
        order,
        grid(values, width),
        bits,
        strip,
        lossless_block(order),
    )
}

#[test]
fn every_code_gives_the_differences_it_stands_for() {
    // Five rows. In each, the first color goes from 0 up by a difference and
    // back down by the same, so both signs are read, and the second stays
    // at 0. The rows from 2 on are the ones in the codes under test.
    for (name, bits, codes, whole) in [
        ("0", 12, LOSSY_12, LOSSY_12),
        ("1", 12, AFTER_SPLIT_12, LOSSY_12),
        ("2", 12, LOSSLESS_12, LOSSLESS_12),
        ("3", 14, LOSSY_14, LOSSY_14),
        ("4", 14, AFTER_SPLIT_14, LOSSY_14),
        ("5", 14, LOSSLESS_14, LOSSLESS_14),
    ] {
        let split = [LOSSY_12, LOSSY_14, LOSSLESS_12, LOSSLESS_14]
            .iter()
            .all(|table| !std::ptr::eq(*table, codes));
        let mut rows = vec![0; 2 * (2 + 4 * codes.len())];
        for pick in 0..3 {
            rows.extend([0, 0]);
            for &(_, category, shift) in codes {
                let half = (1 << (category - shift)) / 2;
                // The least, the most and one between.
                let rest = [half, 2 * half - (half != 0) as u32, half + half / 3, half][pick];
                rows.extend([difference(category, shift, rest), 0, 0, 0]);
            }
        }
        let width = 2 + 4 * codes.len();
        let strip = encode(&rows, width, whole, split.then_some((2, codes)));
        // A curve that is the identity, so that a sample shows its value.
        let block = if bits == 12 && std::ptr::eq(whole, LOSSLESS_12)
            || bits == 14 && std::ptr::eq(whole, LOSSLESS_14)
        {
            lossless_block(Order::Big)
        } else {
            let last = (1u32 << bits) - 1;
            let straight: Vec<u16> = (0..=256u32)
                .map(|i| u16::try_from((i << bits >> 8).min(last)).unwrap())
                .collect();
            block(
                Order::Big,
                [0x44, 0x20],
                &straight,
                Some(if split { 2 } else { 0 }),
            )
        };
        let file =
            RawFile::nikon_compressed(Order::Big, grid(&rows, width), bits, strip.bytes(), block);
        let mosaic = mosaic(&file.build());
        assert_eq!(samples(&mosaic), as_samples(&rows), "table {name}");
        assert_eq!(mosaic.damage(), None, "table {name}");
        assert_eq!(mosaic.bit_depth(), u32::from(bits), "table {name}");
    }
}

#[test]
fn samples_are_told_from_the_ones_two_columns_or_two_rows_away() {
    for order in ORDERS {
        for (bits, width, height) in [(12, 7, 9), (14, 7, 9), (12, 2, 5), (14, 1, 7), (12, 9, 1)] {
            let values: Vec<i32> = noise(u32::from(bits))
                .take(width * height)
                .map(|value| i32::try_from(value >> 4 & ((1 << bits) - 1)).unwrap())
                .collect();
            let label = format!("{order:?}, {bits} bits, {width}x{height}");
            let mosaic = mosaic(&lossless(order, bits, &values, width).build());
            assert_eq!(samples(&mosaic), as_samples(&values), "{label}");
            assert_eq!(mosaic.bit_depth(), u32::from(bits), "{label}");
            assert_eq!(mosaic.pattern().to_string(), "RGGB", "{label}");
            assert_eq!(mosaic.damage(), None, "{label}");
        }
    }
}

#[test]
fn each_form_of_the_curve_gives_its_samples() {
    for order in ORDERS {
        // The curve of each version: what the block holds, and how far apart
        // its values stand.
        let full: Vec<u16> = (0..683u32)
            .map(|i| u16::try_from(i * i * 4095 / (682 * 682)).unwrap())
            .collect();
        for (version, bits, curve, step) in [
            ([0x44, 0x10], 12, full.clone(), 1),
            ([0x44, 0x58], 12, full, 1),
            ([0x44, 0x20], 12, anchors(4095), 16),
            ([0x44, 0x20], 14, anchors(16_383), 64),
            ([0x44, 0x40], 12, anchors(4095), 4),
            ([0x44, 0x40], 14, anchors(16_380), 16),
        ] {
            let end = i32::try_from(curve.len() - 1).unwrap() * step;
            // Up to 1000 or so apart, which every lossy table can tell.
            let mut values: Vec<i32> = noise(9)
                .take(60)
                .map(|value| i32::try_from(value % 600).unwrap())
                .collect();
            values.extend([
                600,
                600,
                end.min(1500),
                end.min(1500),
                end.min(2400),
                end.min(2400),
            ]);
            values.truncate(66);
            let codes = if bits == 12 { LOSSY_12 } else { LOSSY_14 };
            let split = (version[1] == 0x20 || version[1] == 0x40).then_some(0);
            let data = block(order, version, &curve, split);
            let strip = encode(&values, 6, codes, None).bytes();
            let mut file =
                RawFile::nikon_compressed(order, grid(&values, 6), bits, strip, Vec::new());
            // The D1X's block lies under the other tag, and is alone there.
            file.blocks = if version[1] == 0x58 {
                vec![(CONTRAST_CURVE, data)]
            } else {
                vec![
                    (CONTRAST_CURVE, vec![0x49, 0x30, 1, 2, 3]),
                    (LINEARIZATION_TABLE, data),
                ]
            };
            let expected: Vec<u16> = values
                .iter()
                .map(|&value| on_curve(&curve, step, value))
                .collect();
            let mosaic = mosaic(&file.build());
            let label = format!("{version:02x?} at {bits} bits, {order:?}");
            assert_eq!(samples(&mosaic), expected, "{label}");
            assert_eq!(mosaic.damage(), None, "{label}");
            assert_eq!(mosaic.bit_depth(), u32::from(bits), "{label}");
        }
    }
}

#[test]
fn the_codes_change_once_at_the_split_row() {
    // Differences of 31 at most, which every table tells exactly.
    let values: Vec<i32> = noise(4)
        .take(8 * 9)
        .map(|value| 290 + i32::try_from(value % 16).unwrap())
        .collect();
    let curve = anchors(4095);
    let expected: Vec<u16> = values.iter().map(|&v| on_curve(&curve, 16, v)).collect();
    // 0 is no split row, and one at or past the height is never met.
    for row in [0, 1, 2, 7, 8, 9, 10, 65_535] {
        let split = (row != 0).then_some((usize::from(row), AFTER_SPLIT_12));
        let strip = encode(&values, 8, LOSSY_12, split).bytes();
        let block = block(Order::Little, [0x44, 0x20], &curve, Some(row));
        let file = RawFile::nikon_compressed(Order::Little, (8, 9), 12, strip, block);
        let mosaic = mosaic(&file.build());
        assert_eq!(samples(&mosaic), expected, "row {row}");
        assert_eq!(mosaic.damage(), None, "row {row}");
    }
}

/// A row whose first color goes from SEED to `value` and one step back, and
/// whose second stays at SEED. No step is over 31, so every table tells them
/// exactly. With where `value` is in the row.
fn walk_to(value: i32) -> (Vec<i32>, usize) {
    let mut path = vec![SEED];
    while path.last() != Some(&value) {
        let at = path[path.len() - 1];
        path.push(at + (value - at).clamp(-31, 31));
    }
    let place = 2 * (path.len() - 1);
    path.push(value - value.signum() * 31);
    (path.into_iter().flat_map(|at| [at, SEED]).collect(), place)
}

#[test]
fn a_value_past_the_curve_is_sound_only_as_far_as_a_split_row_explains() {
    // The last anchor stands at 1024. From the split row on, a value up to
    // 16 past either end is sound: the middle of what its code could mean.
    let curve = anchors(4095);
    for (split_row, value, sound) in [
        (0, 1023, true),
        (0, 1024, true),
        (0, 1025, false),
        (0, 0, true),
        (0, -1, false),
        (1, 1024, true),
        (1, 1040, true),
        (1, 1041, false),
        (1, -16, true),
        (1, -17, false),
    ] {
        let (row, place) = walk_to(value);
        let width = row.len();
        let values = [vec![SEED; width], row].concat();
        let split = (split_row != 0).then_some((1, AFTER_SPLIT_12));
        let strip = encode(&values, width, LOSSY_12, split).bytes();
        let block = block(Order::Big, [0x44, 0x40], &curve, Some(split_row));
        let file = RawFile::nikon_compressed(Order::Big, grid(&values, width), 12, strip, block);
        let mosaic = mosaic(&file.build());
        let label = format!("{value}, split row {split_row}");
        let expected: Vec<u16> = values.iter().map(|&v| on_curve(&curve, 4, v)).collect();
        assert_eq!(samples(&mosaic), expected, "{label}");
        // On the way there, each value less than 31 inside the end is sound.
        let before = encode(&values[..width + place], width, LOSSY_12, split).len();
        let at = COMPRESSED_AT + u64::try_from(before / 8).unwrap();
        let expected = if sound { None } else { damage(1, 0, at) };
        assert_eq!(mosaic.damage(), expected.as_ref(), "{label}");
    }
}

#[test]
fn data_that_ends_early_keeps_every_sample_before_its_end() {
    let values: Vec<i32> = noise(77)
        .take(5 * 7)
        .map(|value| 280 + i32::try_from(value % 40).unwrap())
        .collect();
    let codes = LOSSLESS_14;
    let whole = encode(&values, 5, codes, None).bytes();
    // Where the bits of each sample end.
    let ends: Vec<usize> = (0..=values.len())
        .map(|count| encode(&values[..count], 5, codes, None).len())
        .collect();
    // 35 samples take 9 bytes at least, of two bits a code.
    for len in 0..9 {
        let block = lossless_block(Order::Little);
        let strip = whole[..len].to_vec();
        let file = RawFile::nikon_compressed(Order::Little, (5, 7), 14, strip, block);
        let (kind, text, offset) = refused(&file.build());
        assert_eq!(kind, ErrorKind::Malformed, "{len} bytes: {text}");
        assert!(offset.is_some(), "{len} bytes");
    }
    for len in 9..whole.len() + 3 {
        let mut strip = whole.clone();
        // Bytes after the last sample's are nobody's.
        strip.resize(len, 0xFF);
        let decoded = ends[1..].iter().filter(|&&end| end <= 8 * len).count();
        let block = lossless_block(Order::Little);
        let file = RawFile::nikon_compressed(Order::Little, (5, 7), 14, strip, block);
        let mosaic = mosaic(&file.build());
        let mut expected = as_samples(&values);
        expected[decoded..].fill(0);
        assert_eq!(samples(&mosaic), expected, "{len} bytes");
        let missing = u64::try_from(values.len() - decoded).unwrap();
        let expected = match missing {
            0 => None,
            _ => damage(0, missing, COMPRESSED_AT + (ends[decoded] / 8) as u64),
        };
        assert_eq!(mosaic.damage(), expected.as_ref(), "{len} bytes");
    }
}

#[test]
fn a_code_no_file_confirms_ends_the_samples() {
    // The notes' ten, each after three sound samples and before many bits.
    // Those of the tables after a split row come in the second row.
    let curve = anchors(4095);
    for (codes, bits, split_row, code) in [
        (LOSSY_12, 12, 0, "11111110"),
        (LOSSY_12, 12, 0, "1111111110"),
        (LOSSY_12, 12, 0, "1111111111"),
        (AFTER_SPLIT_12, 12, 1, "111111110"),
        (AFTER_SPLIT_12, 12, 1, "1111111110"),
        (AFTER_SPLIT_12, 12, 1, "1111111111"),
        (LOSSY_14, 14, 0, "1111111110"),
        (LOSSY_14, 14, 0, "1111111111"),
        (AFTER_SPLIT_14, 14, 1, "11111111110"),
        (AFTER_SPLIT_14, 14, 1, "11111111111"),
    ] {
        let whole = if bits == 12 { LOSSY_12 } else { LOSSY_14 };
        let split = (split_row != 0).then_some((1, codes));
        let sound = 7;
        let mut strip = encode(&vec![SEED; sound], 5, whole, split);
        let at = COMPRESSED_AT + (strip.len() / 8) as u64;
        strip.code(code).bits(0, 32).bits(0, 32);
        let block = block(Order::Big, [0x44, 0x20], &curve, Some(split_row));
        let file = RawFile::nikon_compressed(Order::Big, (5, 3), bits, strip.bytes(), block);
        let mosaic = mosaic(&file.build());
        let kept = on_curve(&curve, 1 << (bits - 8), SEED);
        assert_eq!(
            samples(&mosaic),
            [vec![kept; sound], vec![0; 15 - sound]].concat()
        );
        assert_eq!(
            mosaic.damage(),
            damage(0, 8, at).as_ref(),
            "{code}, {bits} bits"
        );
    }
}

#[test]
fn damage_starts_at_the_first_sample_of_either_kind() {
    // The third value is above 12 bits.
    let values = [SEED, SEED, 4100, SEED, 2000, SEED, SEED, SEED];
    let strip = encode(&values, 4, LOSSLESS_12, None).bytes();
    let block = lossless_block(Order::Little);
    // Without its last byte, the last sample's bits do not all fit.
    let cut = strip[..strip.len() - 1].to_vec();
    let file = RawFile::nikon_compressed(Order::Little, (4, 2), 12, cut, block);
    let mosaic = mosaic(&file.build());
    let first = encode(&values[..2], 4, LOSSLESS_12, None).len() / 8;
    let found = mosaic.damage().unwrap();
    assert_eq!(found.out_of_range_samples(), 1);
    assert!(found.missing_samples() > 0);
    assert_eq!(found.offset(), Some(COMPRESSED_AT + first as u64));
}

#[test]
fn a_strip_of_several_reads_loses_no_bit_between_them() {
    // Over 1 MiB, the most read at a time, and cut short after it.
    let (width, height) = (1000, 1000);
    let values: Vec<i32> = noise(5)
        .take(width * height)
        .map(|value| i32::try_from(value % 16_384).unwrap())
        .collect();
    let codes = encode(&values, width, LOSSLESS_14, None);
    assert!(codes.len() / 8 > 2 * 1024 * 1024);
    let mut strip = codes.bytes();
    // Without the last byte, the last sample's bits do not all fit.
    strip.pop();
    let at = (encode(&values[..999_999], width, LOSSLESS_14, None).len() / 8) as u64;
    let block = lossless_block(Order::Little);
    let file = RawFile::nikon_compressed(Order::Little, grid(&values, width), 14, strip, block);
    let mosaic = mosaic(&file.build());
    let mut expected = as_samples(&values);
    expected[999_999] = 0;
    assert!(samples(&mosaic) == expected, "a sample is out of its place");
    assert_eq!(mosaic.damage(), damage(0, 1, COMPRESSED_AT + at).as_ref());
}

/// A file of 6 by 4 samples at `bits` bits, all of SEED, that `block` says
/// how to read, in lossy codes.
fn constant(bits: u16, block: Vec<u8>) -> RawFile {
    let codes = if bits == 12 { LOSSY_12 } else { LOSSY_14 };
    let strip = encode(&[SEED; 24], 6, codes, None).bytes();
    RawFile::nikon_compressed(Order::Little, (6, 4), bits, strip, block)
}

#[test]
fn a_block_cut_short_is_malformed() {
    let order = Order::Little;
    let full: Vec<u16> = (0..600).collect();
    for (what, block, needed) in [
        (
            "44 10",
            block(order, [0x44, 0x10], &full, None),
            12 + 1200_usize,
        ),
        (
            "44 58",
            block(order, [0x44, 0x58], &full, None),
            2122 + 1200,
        ),
        (
            "44 20",
            block(order, [0x44, 0x20], &anchors(4095), Some(0)),
            564,
        ),
        (
            "44 40",
            block(order, [0x44, 0x40], &anchors(4095), Some(0)),
            564,
        ),
        ("46 30", lossless_block(order), 10),
    ] {
        for len in (0..=needed.min(16)).chain(needed.saturating_sub(60)..=needed) {
            let mut file = constant(12, block[..len].to_vec());
            if what == "44 58" {
                file.blocks[0].0 = CONTRAST_CURVE;
            }
            let bytes = file.build();
            if len == needed {
                assert!(
                    CameraFile::from_bytes(&bytes)
                        .unwrap()
                        .read_raw_image()
                        .is_ok()
                );
            } else if what == "44 58" && len < 2 {
                // Too short to be told from another kind of block.
                assert_eq!(refused(&bytes).0, ErrorKind::Unsupported);
            } else {
                let (kind, text, offset) = refused(&bytes);
                assert_eq!(kind, ErrorKind::Malformed, "{what}, {len} bytes: {text}");
                assert!(offset.is_some(), "{what}, {len} bytes");
            }
        }
    }
}

#[test]
fn a_block_that_contradicts_itself_is_malformed() {
    let order = Order::Little;
    let mut high = anchors(4095);
    high[200] = 4096;
    for (what, version, curve) in [
        ("no values", [0x44, 0x10], vec![]),
        ("no anchors", [0x44, 0x20], vec![]),
        ("one anchor", [0x44, 0x20], vec![0]),
        ("anchors that do not tile", [0x44, 0x20], vec![0; 256]),
        ("anchors that do not tile", [0x44, 0x40], vec![0; 258]),
        ("more anchors than values", [0x44, 0x40], vec![0; 1026]),
        ("a sample above the depth", [0x44, 0x20], high.clone()),
        ("a sample above the depth", [0x44, 0x10], high),
    ] {
        let mut block = block(order, version, &curve, None);
        block.resize(block.len().max(624), 0);
        let (kind, text, _) = refused(&constant(12, block).build());
        assert_eq!(kind, ErrorKind::Malformed, "{what}: {text}");
    }
}

#[test]
fn what_no_measured_file_holds_is_unsupported() {
    let order = Order::Little;
    let sparse = |version, count: usize| {
        let curve: Vec<u16> = (0..count).map(|i| i as u16).collect();
        let mut block = block(order, version, &curve, None);
        block.resize(block.len().max(624), 0);
        block
    };
    let mut files = vec![
        ("no known version", constant(12, sparse([0x44, 0x30], 257))),
        (
            "a version of 0x008C",
            constant(12, sparse([0x49, 0x30], 257)),
        ),
        (
            "a full curve at 14 bits",
            constant(14, sparse([0x44, 0x10], 683)),
        ),
        (
            "the D1X's at 14 bits",
            constant(14, sparse([0x44, 0x58], 567)),
        ),
        ("lossless at 13 bits", constant(13, lossless_block(order))),
        (
            "129 anchors, which tile",
            constant(12, sparse([0x44, 0x20], 129)),
        ),
        (
            "513 anchors, which tile",
            constant(12, sparse([0x44, 0x20], 513)),
        ),
    ];
    for at in [2, 4, 6, 8] {
        let mut unequal = lossless_block(order);
        unequal[at] ^= 1;
        files.push(("first values that differ", constant(12, unequal)));
    }
    let mut other = constant(12, sparse([0x49, 0x30], 257));
    other.blocks[0].0 = CONTRAST_CURVE;
    files.push(("0x008C alone, not the D1X's", other));
    let mut two = constant(12, lossless_block(order));
    two.strips.push(vec![0; 9]);
    files.push(("two strips", two));
    for (what, file) in files {
        let (kind, text, _) = refused(&file.build());
        assert_eq!(kind, ErrorKind::Unsupported, "{what}: {text}");
        assert!(text.contains("Nikon's Huffman codes"), "{what}: {text}");
    }
    // No depth, and no block at all.
    let file = constant(12, lossless_block(order));
    let no_depth = file.build_with(|builder, raw| {
        builder.remove(raw, BITS_PER_SAMPLE);
    });
    assert_eq!(refused(&no_depth).0, ErrorKind::Unsupported);
    let bare = RawFile::nikon(order, (6, 4), file.strips.clone());
    let no_block = bare.build_with(|builder, raw| {
        builder
            .remove(raw, COMPRESSION)
            .short(raw, COMPRESSION, &[34713]);
    });
    assert_eq!(refused(&no_block).0, ErrorKind::Unsupported);
}

#[test]
fn a_makernote_left_out_says_why_compressed_data_is_not_read() {
    let mut file = constant(12, lossless_block(Order::Little));
    // More entries than the raw data's directory has.
    file.blocks
        .extend((0..20).map(|i| (0x0100 + i, vec![0; 8])));
    let bytes = file.build();
    let limits = Limits::default().with_max_ifd_entries(20);
    let capped = Options::new()
        .with_limits(limits)
        .from_bytes(&bytes)
        .unwrap();
    let error = capped.read_raw_image().expect_err("no image");
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");

    // More entries than the MakerNote has room for, counted just before the
    // first one, tag 0x0001.
    let mut damaged = bytes.clone();
    let first = [1, 0, 7, 0, 4, 0, 0, 0];
    let at = bytes.windows(8).position(|bytes| bytes == first).unwrap();
    damaged[at - 2..at].copy_from_slice(&900u16.to_le_bytes());
    let left_out = CameraFile::from_bytes(&damaged).unwrap();
    let left_out = left_out.entries().skipped_directories()[0].offset();
    let (kind, text, offset) = refused(&damaged);
    assert_eq!((kind, offset), (ErrorKind::Malformed, left_out), "{text}");
}

#[test]
fn a_block_that_cannot_be_read_says_why() {
    let file = constant(12, lossless_block(Order::Little));
    let bytes = file.build();
    let read = |cap| {
        let limits = Limits::default().with_max_value_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image()
    };
    assert!(read(46).is_ok());
    let error = read(45).expect_err("no image");
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    assert!(error.offset().is_some());

    // The entry's offset leads out of the MakerNote, which still has the
    // 0x008C of every such file.
    let mut file = file;
    file.blocks
        .push((CONTRAST_CURVE, vec![0x49, 0x30, 1, 2, 3]));
    let bytes = file.build();
    let mut damaged = bytes.clone();
    let entry = [0x96, 0, 7, 0, 46, 0, 0, 0];
    let at = bytes.windows(8).position(|bytes| bytes == entry).unwrap();
    damaged[at + 8..at + 12].fill(0xFF);
    let (kind, text, offset) = refused(&damaged);
    assert_eq!(kind, ErrorKind::Malformed, "{text}");
    assert!(offset.is_some());
}

#[test]
fn the_sides_a_directory_declares_ask_for_no_more_than_the_data_can_hold() {
    // At the least a code takes two bits, so a byte holds four.
    let mut file = constant(12, lossless_block(Order::Little));
    let most = u32::try_from(file.strips[0].len() * 4).unwrap();
    file.size = (most, 1);
    let image = mosaic(&file.build());
    assert_eq!(samples(&image).len(), file.strips[0].len() * 4);
    for size in [
        (most + 1, 1),
        (1, most + 1),
        (16_384, 16_384),
        (u32::MAX, u32::MAX),
    ] {
        file.size = size;
        let (kind, text, _) = refused(&file.build());
        assert_eq!(kind, ErrorKind::Malformed, "{size:?}: {text}");
    }
}

#[test]
fn compressed_data_is_held_to_the_cap_on_a_raw_image() {
    let bytes = constant(12, lossless_block(Order::Little)).build();
    let read = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image()
    };
    assert!(read(48).is_ok());
    let error = read(47).expect_err("no image");
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
    assert_eq!(error.offset(), Some(COMPRESSED_AT));
}
