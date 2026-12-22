// SPDX-License-Identifier: GPL-3.0-or-later

//! An encoder of Nikon's compressed raw data, for tiny strips whose every
//! sample a test knows, and the block of the MakerNote that goes with them.
//!
//! It is written from the NEF notes (`docs/formats/nef/raw-data.md`, "The
//! Huffman scheme"), as the decoder is, and shares nothing with it. The
//! codes are written out here once more, as the notes print them. So a slip
//! in one of the two lists does not pass.

use super::tiff_builder::Order;

/// The codes of one of the six tables: each with its category and its
/// shift. The codes no file confirms are not here.
pub type Codes = &'static [(&'static str, u32, u32)];

/// 12 bits, lossy.
pub const LOSSY_12: Codes = &[
    ("11110", 0, 0),
    ("1110", 1, 0),
    ("101", 2, 0),
    ("011", 3, 0),
    ("010", 4, 0),
    ("00", 5, 0),
    ("100", 6, 0),
    ("110", 7, 0),
    ("111110", 8, 0),
    ("1111110", 9, 0),
    ("111111110", 10, 0),
];

/// 12 bits, lossy, from the split row on.
pub const AFTER_SPLIT_12: Codes = &[
    ("11111110", 0, 0),
    ("1111110", 1, 0),
    ("111110", 2, 0),
    ("11110", 3, 0),
    ("1110", 4, 0),
    ("110", 5, 0),
    ("101", 6, 1),
    ("100", 7, 2),
    ("011", 8, 3),
    ("00", 9, 3),
    ("010", 10, 5),
];

/// 12 bits, lossless.
pub const LOSSLESS_12: Codes = &[
    ("11110", 0, 0),
    ("11100", 1, 0),
    ("1100", 2, 0),
    ("100", 3, 0),
    ("010", 4, 0),
    ("00", 5, 0),
    ("011", 6, 0),
    ("101", 7, 0),
    ("1101", 8, 0),
    ("11101", 9, 0),
    ("111110", 10, 0),
    ("1111110", 11, 0),
    ("1111111", 12, 0),
];

/// 14 bits, lossy.
pub const LOSSY_14: Codes = &[
    ("111110", 0, 0),
    ("11110", 1, 0),
    ("1110", 2, 0),
    ("1100", 3, 0),
    ("011", 4, 0),
    ("00", 5, 0),
    ("010", 6, 0),
    ("100", 7, 0),
    ("101", 8, 0),
    ("1101", 9, 0),
    ("1111110", 10, 0),
    ("11111110", 11, 0),
    ("111111110", 12, 0),
];

/// 14 bits, lossy, from the split row on.
pub const AFTER_SPLIT_14: Codes = &[
    ("1111111110", 0, 0),
    ("111111110", 1, 0),
    ("11111110", 2, 0),
    ("1111110", 3, 0),
    ("111110", 4, 0),
    ("11110", 5, 0),
    ("1110", 6, 0),
    ("110", 7, 0),
    ("00", 8, 0),
    ("101", 9, 2),
    ("100", 10, 3),
    ("011", 11, 4),
    ("010", 12, 5),
];

/// 14 bits, lossless.
pub const LOSSLESS_14: Codes = &[
    ("111110", 0, 0),
    ("1111110", 1, 0),
    ("111101", 2, 0),
    ("11100", 3, 0),
    ("1100", 4, 0),
    ("100", 5, 0),
    ("010", 6, 0),
    ("00", 7, 0),
    ("011", 8, 0),
    ("101", 9, 0),
    ("1101", 10, 0),
    ("11101", 11, 0),
    ("111100", 12, 0),
    ("11111110", 13, 0),
    ("11111111", 14, 0),
];

/// The value both seeds of a row have in every block built here, and in
/// every file: what the first sample of each color is told from.
pub const SEED: i32 = 300;

/// Writes bits, the most significant first.
#[derive(Clone, Default)]
pub struct BitWriter {
    bits: Vec<bool>,
}

impl BitWriter {
    /// Adds the bits `code` spells in zeros and ones.
    pub fn code(&mut self, code: &str) -> &mut Self {
        self.bits.extend(code.bytes().map(|bit| bit == b'1'));
        self
    }

    /// Adds the low `count` bits of `value`.
    pub fn bits(&mut self, value: u32, count: u32) -> &mut Self {
        let bits = (0..count).rev().map(|bit| value >> bit & 1 == 1);
        self.bits.extend(bits);
        self
    }

    /// How many bits were added.
    pub fn len(&self) -> usize {
        self.bits.len()
    }

    /// The bytes, the last filled up with ones.
    pub fn bytes(&self) -> Vec<u8> {
        self.bits
            .chunks(8)
            .map(|byte| {
                (0..8).fold(0, |value, bit| {
                    value << 1 | u8::from(*byte.get(bit).unwrap_or(&true))
                })
            })
            .collect()
    }
}

/// The difference that `rest`, the bits after a code of `category` and
/// `shift`, stands for.
pub fn difference(category: u32, shift: u32, rest: u32) -> i32 {
    if category == 0 {
        return 0;
    }
    let (rest, half) = (i32::try_from(rest).unwrap(), 1 << (category - 1));
    let magnitude = match shift {
        0 => rest,
        _ => (rest << shift) + (1 << (shift - 1)),
    };
    match (magnitude < half, shift) {
        (false, _) => magnitude,
        (true, 0) => magnitude - (1 << category) + 1,
        (true, _) => magnitude - (1 << category),
    }
}

/// The compressed data of a grid `width` samples wide whose values, before
/// the curve, are `values`. The rows are in `codes`, and from the row of
/// `split` on in the codes it gives.
///
/// # Panics
///
/// When a difference has no code in its table. Many have none in the tables
/// after a split row, which tell only some differences apart.
pub fn encode(
    values: &[i32],
    width: usize,
    codes: Codes,
    split: Option<(usize, Codes)>,
) -> BitWriter {
    let mut out = BitWriter::default();
    for (at, &value) in values.iter().enumerate() {
        let (row, column) = (at / width, at % width);
        let before = match (row, column) {
            (_, 2..) => values[at - 2],
            (2.., _) => values[at - 2 * width],
            _ => SEED,
        };
        let codes = match split {
            Some((first, after)) if row >= first => after,
            _ => codes,
        };
        let wanted = value - before;
        let found = codes.iter().find_map(|&(code, category, shift)| {
            // The bits kept of the magnitude, checked by the way back.
            let low = if shift == 0 { 1 } else { 0 };
            let magnitude = match wanted {
                ..0 => wanted + (1 << category) - low,
                _ => wanted,
            };
            let count = category - shift;
            let rest = u32::try_from(magnitude >> shift).ok()?;
            (rest < 1 << count && difference(category, shift, rest) == wanted)
                .then_some((code, rest, count))
        });
        let (code, rest, count) = found.unwrap_or_else(|| panic!("no code gives {wanted}"));
        out.code(code).bits(rest, count);
    }
    out
}

/// The block that says how the data is compressed, MakerNote tag 0x0096:
/// `version`, the four seeds, the number of values and `curve`, and
/// then the split row at its place, byte 562, when there is one.
pub fn block(order: Order, version: [u8; 2], curve: &[u16], split: Option<u16>) -> Vec<u8> {
    let mut block = version.to_vec();
    if version == [0x44, 0x58] {
        block.resize(2 + 2110, 0xA5);
    }
    let seed = u16::try_from(SEED).unwrap();
    let count = u16::try_from(curve.len()).unwrap();
    for number in [seed; 4].into_iter().chain([count]).chain(curve.to_vec()) {
        block.extend(order.u16(number));
    }
    if let Some(row) = split {
        assert!(block.len() <= 562);
        block.resize(562, 0);
        block.extend(order.u16(row));
        block.resize(624, 0);
    }
    block
}

/// The 46 bytes of a lossless file's block. Its count, 32, counts nothing.
pub fn lossless_block(order: Order) -> Vec<u8> {
    let mut block = block(order, [0x46, 0x30], &[], None);
    block[10..12].copy_from_slice(&order.u16(32));
    block.resize(46, 0);
    block
}
