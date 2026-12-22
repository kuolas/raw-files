// SPDX-License-Identifier: GPL-3.0-or-later

//! What the MakerNote's block says of Nikon's compressed raw data
//! (`docs/formats/nef/raw-data.md`, "The 0x0096 block"), checked whole
//! before a sample is decoded.

use super::codes::{self, CodeTable};
use super::curve::Curve;
use crate::error::{Error, Result};
use crate::formats::makernote::nikon::compression_block::CompressionBlock;
use crate::formats::raw_decoder::unsupported;

/// Where the fields after the version bytes start.
const FIELDS_AT: usize = 2;

/// How many bytes the D1X's block holds before those fields, whose meaning
/// is not known.
const D1X_BYTES: usize = 2110;

/// Where a sparse curve's block holds the split row, from its start.
const SPLIT_ROW_AT: usize = 562;

/// How many anchors every sparse curve has. With more of them the curve
/// would run into the split row.
const ANCHORS: usize = 257;

/// What the decoder needs to know of a file's compressed raw data.
pub(super) struct Parameters {
    /// How many bits a sample has: 12 or 14.
    pub(super) bit_depth: u32,
    /// What the first two samples of the first two rows are told from.
    pub(super) seed: u16,
    /// The sample for each value the codes give.
    pub(super) curve: Curve,
    /// The codes of the data, up to the split row if there is one.
    pub(super) codes: &'static CodeTable,
    /// The row that the codes change at, and those from there on.
    pub(super) split: Option<(usize, &'static CodeTable)>,
}

/// The curve a block holds, by its version bytes.
#[derive(Clone, Copy)]
enum Form {
    /// A sample for each value.
    Full,
    /// Anchors for the values 0 to this one.
    Sparse(u32),
    /// None: each value is the sample.
    Lossless,
}

impl Parameters {
    /// The parameters that `block` holds, for samples whose BitsPerSample
    /// is `bits`.
    ///
    /// # Errors
    ///
    /// `Unsupported` when the version bytes, the depth, the four first values
    /// or the number of anchors are not as measured files have them.
    ///
    /// `Malformed` when:
    ///
    /// - the block ends before its last field;
    /// - a full curve has no values;
    /// - the anchors of a sparse one do not tile its range;
    /// - the curve gives a sample above the depth.
    pub(super) fn parse(block: &CompressionBlock, bits: Option<u32>) -> Result<Self> {
        let malformed = |message| Error::malformed(message, block.offset);
        let two_bytes = |at: usize| {
            let bytes = block.bytes.get(at..).and_then(|bytes| bytes.first_chunk());
            bytes.copied().ok_or_else(|| {
                malformed("the block that says how the raw data is compressed is cut short")
            })
        };
        let number = |at| two_bytes(at).map(|bytes| block.order.u16(bytes));
        let unknown = || {
            unsupported("compressed with Nikon's Huffman codes by settings raw-files does not know")
        };
        let bit_depth = bits.ok_or_else(unknown)?;
        let (form, at) = match (two_bytes(0)?, bit_depth) {
            ([0x44, 0x10], 12) => (Form::Full, FIELDS_AT),
            ([0x44, 0x58], 12) => (Form::Full, FIELDS_AT + D1X_BYTES),
            ([0x44, 0x20], 12 | 14) => (Form::Sparse(1 << bit_depth), FIELDS_AT),
            // Its anchors stand a quarter as far apart.
            ([0x44, 0x40], 12 | 14) => (Form::Sparse(1 << (bit_depth - 2)), FIELDS_AT),
            ([0x46, 0x30], 12 | 14) => (Form::Lossless, FIELDS_AT),
            _ => return Err(unknown()),
        };
        // Four of them, one for each row and column of the pattern, in an
        // order no file shows: they are the same in every one.
        let seed = number(at)?;
        for other in [at + 2, at + 4, at + 6] {
            if number(other)? != seed {
                return Err(unknown());
            }
        }
        let samples = || -> Result<Vec<u16>> {
            let count = usize::from(number(at + 8)?);
            (0..count).map(|i| number(at + 10 + 2 * i)).collect()
        };
        let mut split = None;
        let curve = match form {
            Form::Full => {
                Curve::full(samples()?).ok_or_else(|| malformed("the raw data's curve is empty"))?
            }
            Form::Sparse(end) => {
                let anchors = samples()?;
                let curve = Curve::sparse(&anchors, end).ok_or_else(|| {
                    malformed("the points of the raw data's curve do not cover its range")
                })?;
                if anchors.len() != ANCHORS {
                    return Err(unknown());
                }
                let row = usize::from(number(SPLIT_ROW_AT)?);
                split = (row != 0).then_some(row);
                curve
            }
            Form::Lossless => Curve::identity(bit_depth),
        };
        if u32::from(curve.largest()) >> bit_depth != 0 {
            return Err(malformed(
                "the raw data's curve gives samples above their bit depth",
            ));
        }
        let twelve = bit_depth == 12;
        let codes = match (form, twelve) {
            (Form::Lossless, true) => &codes::LOSSLESS_12,
            (Form::Lossless, false) => &codes::LOSSLESS_14,
            (_, true) => &codes::LOSSY_12,
            (_, false) => &codes::LOSSY_14,
        };
        let after_split = if twelve {
            &codes::AFTER_SPLIT_12
        } else {
            &codes::AFTER_SPLIT_14
        };
        Ok(Self {
            bit_depth,
            seed,
            curve,
            codes,
            split: split.map(|row| (row, after_split)),
        })
    }
}
