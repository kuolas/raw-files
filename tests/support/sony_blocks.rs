// SPDX-License-Identifier: GPL-3.0-or-later

//! An encoder of Sony's compressed raw data, for tiny strips whose every
//! sample a test knows, and the sample that each code stands for.
//!
//! It is written from the ARW notes (`docs/formats/arw/raw-data.md`, "cRAW"),
//! as the decoder is, and shares nothing with it. It writes a block one bit
//! at a time, where the decoder takes fields from one number. It works a
//! curve's value out from the lengths of its five segments, where the decoder
//! builds a table.

/// The knots, as the tag 0x7010 holds them, of nearly every measured file.
pub const USUAL_KNOTS: [u16; 4] = [8000, 10400, 12900, 14100];

/// Those of the NEX-3 and the NEX-5.
pub const NEX_KNOTS: [u16; 4] = [0, 9824, 11512, 16362];

/// The fields of one block, in the order of their bits.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub largest: u16,
    pub smallest: u16,
    pub largest_at: usize,
    pub smallest_at: usize,
    pub deltas: [u16; 14],
}

impl Block {
    /// The block that holds exactly `codes`. Its step is the smallest that
    /// spans them, and every code must be a whole number of steps above the
    /// smallest, but for the largest, which the block holds as it is.
    pub fn of(codes: &[u16; 16]) -> Self {
        let largest_at = position(codes, codes.iter().max().unwrap(), None);
        let smallest_at = position(codes, codes.iter().min().unwrap(), Some(largest_at));
        let (largest, smallest) = (codes[largest_at], codes[smallest_at]);
        let step = step(largest - smallest);
        let mut deltas = [0; 14];
        let others = (0..16).filter(|&at| at != largest_at && at != smallest_at);
        for (delta, at) in deltas.iter_mut().zip(others) {
            let above = codes[at] - smallest;
            assert_eq!(above % step, 0, "{codes:?} at {at}: a step of {step}");
            *delta = above / step;
            assert!(*delta < 128);
        }
        Self {
            largest,
            smallest,
            largest_at,
            smallest_at,
            deltas,
        }
    }

    /// The 16 bytes of the block, its fields from the lowest bit up.
    pub fn bytes(&self) -> [u8; 16] {
        let position = |at: usize| u16::try_from(at).unwrap();
        let mut fields = vec![
            (self.largest, 11),
            (self.smallest, 11),
            (position(self.largest_at), 4),
            (position(self.smallest_at), 4),
        ];
        fields.extend(self.deltas.map(|delta| (delta, 7)));
        let mut bytes = [0; 16];
        let mut at = 0;
        for (value, bits) in fields {
            assert!(value < 1 << bits);
            for bit in 0..bits {
                bytes[at / 8] |= u8::try_from(value >> bit & 1).unwrap() << (at % 8);
                at += 1;
            }
        }
        assert_eq!(at, 128);
        bytes
    }
}

/// The first place of `code` in `codes` that is not `taken`.
fn position(codes: &[u16; 16], code: &u16, taken: Option<usize>) -> usize {
    (0..16)
        .find(|&at| codes[at] == *code && Some(at) != taken)
        .unwrap()
}

/// The step between two codes of a block whose largest is `span` above its
/// smallest: 1, 2, 4, 8 or 16.
pub fn step(span: u16) -> u16 {
    [1, 2, 4, 8]
        .into_iter()
        .find(|step| span < 128 * step)
        .unwrap_or(16)
}

/// The strip that holds `codes`, rows of a multiple of 32: of each 32, the
/// even columns in one block, and then the odd ones.
pub fn encode(codes: &[u16]) -> Vec<u8> {
    let (spans, []) = codes.as_chunks::<32>() else {
        panic!("{} codes are no whole spans", codes.len());
    };
    let mut strip = Vec::new();
    for span in spans {
        for first in [0, 1] {
            strip.extend(Block::of(&std::array::from_fn(|at| span[2 * at + first])).bytes());
        }
    }
    strip
}

/// The sample `code` stands for on the curve of `knots`: twice the code
/// counts up through five segments, each of which rises twice as fast as the
/// one before.
pub fn sample(knots: [u16; 4], code: u16) -> u16 {
    let [a, b, c, d] = knots.map(|knot| u32::from(knot >> 2));
    let at = u32::from(code) * 2;
    let ends = [(0, a), (a, b), (b, c), (c, d), (d, 4095)];
    let sample: u32 = ends
        .into_iter()
        .zip([1, 2, 4, 8, 16])
        .map(|((start, end), rise)| at.clamp(start, end).saturating_sub(start) * rise)
        .sum();
    u16::try_from(sample).unwrap()
}
