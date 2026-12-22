// SPDX-License-Identifier: GPL-3.0-or-later

//! The six tables of codes of Nikon's compression (ADR027).
//!
//! No file holds them. They are written from the format notes
//! (`docs/formats/nef/raw-data.md`, "What each code means"), which say
//! where each fact comes from and which files confirm it. The tables here
//! have only the codes that files confirm. The bits of the ten others lead
//! to no code, so a decoder that meets one stops there.

/// The length of the shortest code, in bits.
pub(super) const SHORTEST: u32 = 2;

/// The length of the longest code, in bits.
pub(super) const LONGEST: u32 = 11;

/// The largest shift of a code. A difference told with a shift can be up to
/// half of 2 to that power away from the true one.
pub(super) const LARGEST_SHIFT: u32 = 5;

/// The most bits one sample takes: the longest code, and the most bits that
/// follow one.
pub(super) const MOST_BITS: u32 = LONGEST + 14;

/// What a code says: how many bits follow it, and how they give the
/// difference between a sample and the one it is told from.
///
/// The notes' category and shift are worked out once, into the numbers the
/// difference needs ("The difference after each code").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Code {
    /// The bits of the code itself. Zero for bits that start no code.
    pub(super) length: u8,
    /// How many bits follow the code: the category less the shift.
    pub(super) rest: u8,
    /// How many of the difference's low bits are not stored.
    shift: u8,
    /// What stands for the bits not stored: the middle of their range.
    middle: u16,
    /// The first magnitude that is positive as it stands.
    half: u16,
    /// What a magnitude below `half` has taken from it.
    span: u16,
}

impl Code {
    /// Bits that start no code.
    const NONE: Self = Self {
        length: 0,
        rest: 0,
        shift: 0,
        middle: 0,
        half: 0,
        span: 0,
    };

    /// The difference that the bits `rest` after this code give.
    #[inline]
    pub(super) fn difference(self, rest: u32) -> i32 {
        // At most 14 bits, with the shift: far inside an `i32`.
        let magnitude = (rest << self.shift) as i32 + i32::from(self.middle);
        if magnitude < i32::from(self.half) {
            magnitude - i32::from(self.span)
        } else {
            magnitude
        }
    }
}

/// One of the six tables, by the next [`LONGEST`] bits of the data: the code
/// they start with, whatever the bits after it.
pub(super) struct CodeTable([Code; 1 << LONGEST]);

impl CodeTable {
    /// The table of the codes in `written`, whose place in the list is the
    /// category: each code's length, its bits, and its shift.
    const fn new(written: &[(u8, u16, u8)]) -> Self {
        let mut table = [Code::NONE; 1 << LONGEST];
        let mut category = 0;
        while category < written.len() {
            let (length, bits, shift) = written[category];
            let code = Code {
                length,
                rest: category as u8 - shift,
                shift,
                middle: if shift == 0 { 0 } else { 1 << (shift - 1) },
                half: if category == 0 {
                    0
                } else {
                    1 << (category - 1)
                },
                span: (1 << category) - (shift == 0) as u16,
            };
            let after = LONGEST - length as u32;
            let mut at = (bits as usize) << after;
            let end = at + (1 << after);
            while at < end {
                assert!(table[at].length == 0, "a code starts another");
                table[at] = code;
                at += 1;
            }
            category += 1;
        }
        Self(table)
    }

    /// The code that `bits`, the next [`LONGEST`] bits of the data, start
    /// with. `None` when they start with one that no file confirms.
    #[inline]
    pub(super) fn find(&self, bits: u32) -> Option<Code> {
        let code = self.0[bits as usize % self.0.len()];
        (code.length != 0).then_some(code)
    }
}

/// The notes' table 0: 12 bits, lossy.
pub(super) static LOSSY_12: CodeTable = CodeTable::new(&[
    (5, 0b11110, 0),
    (4, 0b1110, 0),
    (3, 0b101, 0),
    (3, 0b011, 0),
    (3, 0b010, 0),
    (2, 0b00, 0),
    (3, 0b100, 0),
    (3, 0b110, 0),
    (6, 0b11_1110, 0),
    (7, 0b111_1110, 0),
    (9, 0b1_1111_1110, 0),
]);

/// The notes' table 1: 12 bits, lossy, from the split row on.
pub(super) static AFTER_SPLIT_12: CodeTable = CodeTable::new(&[
    (8, 0b1111_1110, 0),
    (7, 0b111_1110, 0),
    (6, 0b11_1110, 0),
    (5, 0b11110, 0),
    (4, 0b1110, 0),
    (3, 0b110, 0),
    (3, 0b101, 1),
    (3, 0b100, 2),
    (3, 0b011, 3),
    (2, 0b00, 3),
    (3, 0b010, 5),
]);

/// The notes' table 2: 12 bits, lossless.
pub(super) static LOSSLESS_12: CodeTable = CodeTable::new(&[
    (5, 0b11110, 0),
    (5, 0b11100, 0),
    (4, 0b1100, 0),
    (3, 0b100, 0),
    (3, 0b010, 0),
    (2, 0b00, 0),
    (3, 0b011, 0),
    (3, 0b101, 0),
    (4, 0b1101, 0),
    (5, 0b11101, 0),
    (6, 0b11_1110, 0),
    (7, 0b111_1110, 0),
    (7, 0b111_1111, 0),
]);

/// The notes' table 3: 14 bits, lossy.
pub(super) static LOSSY_14: CodeTable = CodeTable::new(&[
    (6, 0b11_1110, 0),
    (5, 0b11110, 0),
    (4, 0b1110, 0),
    (4, 0b1100, 0),
    (3, 0b011, 0),
    (2, 0b00, 0),
    (3, 0b010, 0),
    (3, 0b100, 0),
    (3, 0b101, 0),
    (4, 0b1101, 0),
    (7, 0b111_1110, 0),
    (8, 0b1111_1110, 0),
    (9, 0b1_1111_1110, 0),
]);

/// The notes' table 4: 14 bits, lossy, from the split row on.
pub(super) static AFTER_SPLIT_14: CodeTable = CodeTable::new(&[
    (10, 0b11_1111_1110, 0),
    (9, 0b1_1111_1110, 0),
    (8, 0b1111_1110, 0),
    (7, 0b111_1110, 0),
    (6, 0b11_1110, 0),
    (5, 0b11110, 0),
    (4, 0b1110, 0),
    (3, 0b110, 0),
    (2, 0b00, 0),
    (3, 0b101, 2),
    (3, 0b100, 3),
    (3, 0b011, 4),
    (3, 0b010, 5),
]);

/// The notes' table 5: 14 bits, lossless.
pub(super) static LOSSLESS_14: CodeTable = CodeTable::new(&[
    (6, 0b11_1110, 0),
    (7, 0b111_1110, 0),
    (6, 0b11_1101, 0),
    (5, 0b11100, 0),
    (4, 0b1100, 0),
    (3, 0b100, 0),
    (3, 0b010, 0),
    (2, 0b00, 0),
    (3, 0b011, 0),
    (3, 0b101, 0),
    (4, 0b1101, 0),
    (5, 0b11101, 0),
    (6, 0b11_1100, 0),
    (8, 0b1111_1110, 0),
    (8, 0b1111_1111, 0),
]);

#[cfg(test)]
mod tests;
