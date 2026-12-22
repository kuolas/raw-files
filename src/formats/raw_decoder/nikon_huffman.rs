// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of Nikon's compressed raw data, lossless and lossy
//! (`docs/formats/nef/raw-data.md`, "The Huffman scheme").
//!
//! Each sample is stored as a difference: from the sample two columns to
//! its left, or, in the first two columns, from the one two rows above.
//! Both have its color. A code says how many bits the difference takes, the
//! bits follow it, and a curve gives the sample for the sum. The parts, in
//! the order they are used:
//!
//! - [`parameters`] reads the MakerNote's block: the first values, the
//!   curve, and which codes the data is in;
//! - [`curve`] holds the curve, in the three forms a block has;
//! - [`codes`] holds the six tables of codes, which no file stores;
//! - [`decode`] reads the samples.

mod codes;
mod curve;
mod parameters;

use std::io::{Read, Seek};

use super::bits::{BitReader, FILLED};
use super::strips::Strips;
use super::{Damage, RawDirectory, contradiction, pattern, rules, sample_buffer, unsupported};
use crate::error::{Error, Result};
use crate::formats::makernote::nikon::compression_block::CompressionBlock;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;
use codes::{CodeTable, LARGEST_SHIFT, LONGEST, MOST_BITS, SHORTEST};
use parameters::Parameters;

/// How far a value from the split row on can lie outside the curve and be
/// sound. The codes there leave out up to [`LARGEST_SHIFT`] of a
/// difference's low bits, and give the middle of what those could be. So
/// the value of a clipped highlight can come out above the curve's end.
const AFTER_SPLIT_SLACK: i64 = 1 << (LARGEST_SHIFT - 1);

/// How many samples a byte of the data can hold at the most, if each took
/// the shortest code and nothing after it. Real files hold fewer than two.
const MOST_SAMPLES_A_BYTE: u64 = 8 / SHORTEST as u64;

// One fill gives a whole sample, whatever its code.
const _: () = assert!(MOST_BITS <= FILLED);

/// A difference read from the data, and how many bits it took.
struct Difference {
    value: i32,
    bits: u32,
}

/// The mosaic of the raw data `raw` describes, read from `src`, where
/// `block` is the MakerNote's block that says how it is compressed.
///
/// What is not sound inside the data is on the image as its damage:
///
/// - A value outside the curve takes the sample of the curve's nearer end,
///   and is counted as out of range.
/// - Where the data ends, or a code is one no file confirms, no later
///   sample can be found. That one and the rest stay zero, and are counted
///   as missing. The last two or three samples of three public Nikon 1
///   files are, since the camera left out their last bits.
///
/// Bytes after the last sample are not read. 21 public files have some.
///
/// # Errors
///
/// - `Unsupported` when there is no block, when the data is in more than
///   one strip, and as for [`Parameters::parse`] and [`pattern::read`];
/// - `Malformed` when the strip is too short to hold a code for each
///   sample, whatever the codes, and as for [`Parameters::parse`],
///   [`Strips::read`] and [`pattern::read`];
/// - `LimitExceeded`, before anything is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`];
/// - `Io` when the reader fails.
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    block: Option<&CompressionBlock>,
    limits: &Limits,
) -> Result<Mosaic> {
    let pattern = pattern::read(src, raw)?;
    let block = block.ok_or_else(|| {
        unsupported("compressed with Nikon's Huffman codes by settings the file does not give")
    })?;
    let parameters = Parameters::parse(block, raw.number(rules::BITS_PER_SAMPLE))?;
    let strips = Strips::read(src, raw)?;
    if strips.iter().count() != 1 {
        return Err(unsupported(
            "compressed with Nikon's Huffman codes in more than one strip",
        ));
    }
    let strip = strips.first();
    let count = raw.size.area();
    // So the samples take at most eight bytes of memory for each byte of
    // the file, whatever the directory declares.
    if count.div_ceil(MOST_SAMPLES_A_BYTE) > strip.len {
        return Err(Error::malformed(
            "the raw data is too short for its width and height",
            raw.ifd.offset(),
        ));
    }
    let mut samples = sample_buffer(count, limits, strip.offset)?;
    // The buffer has room for them all. What is not decoded stays zero.
    samples.resize(count as usize, 0);
    let mut damage = Damage::default();
    let mut reader = BitReader::new(src, strip);
    let decoded = decode_rows(
        &mut reader,
        raw.size.width,
        &parameters,
        &mut samples,
        &mut damage,
    )?;
    if decoded < count {
        damage.missing(count - decoded, reader.offset(0));
    }
    let mosaic = Mosaic::new(
        raw.size,
        Samples::U16(samples),
        parameters.bit_depth,
        pattern,
    )
    .map_err(contradiction(raw))?;
    match damage.report() {
        Some(damage) => mosaic.with_damage(damage).map_err(contradiction(raw)),
        None => Ok(mosaic),
    }
}

/// Decodes `samples`, rows of `width` samples, from the bits of `reader`,
/// and counts in `damage` those out of range. Returns how many it decoded:
/// all of them, or those before the first that cannot be found.
///
/// # Errors
///
/// `Io` when the reader fails.
fn decode_rows<R: Read + Seek>(
    reader: &mut BitReader<'_, R>,
    width: u32,
    parameters: &Parameters,
    samples: &mut [u16],
    damage: &mut Damage,
) -> Result<u64> {
    let (mut codes, mut slack) = (parameters.codes, 0);
    // The values of the first two columns, in the last even row and the last
    // odd one. A sum of differences is at most 2^14 a sample, and a strip
    // holds under 2^35 samples: no sum comes near the end of an `i64`.
    let mut above = [[i64::from(parameters.seed); 2]; 2];
    let mut decoded = 0;
    for (row, samples) in samples.chunks_mut(width as usize).enumerate() {
        if let Some((_, after)) = parameters.split.filter(|&(first, _)| first == row) {
            (codes, slack) = (after, AFTER_SPLIT_SLACK);
        }
        let above = &mut above[row % 2];
        // The last value of each of the row's two colors.
        let mut last = *above;
        for (column, sample) in samples.iter_mut().enumerate() {
            let Some(difference) = next_difference(reader, codes)? else {
                return Ok(decoded);
            };
            let value = last[column % 2] + i64::from(difference.value);
            last[column % 2] = value;
            if column < 2 {
                above[column] = value;
            }
            let in_range;
            (*sample, in_range) = parameters.curve.sample(value, slack);
            if !in_range {
                damage.out_of_range(reader.offset(difference.bits));
            }
            decoded += 1;
        }
    }
    Ok(decoded)
}

/// Takes the next difference, in `codes`, from `reader`. `None`, and
/// nothing taken, when the strip ends before its last bit or when its code
/// is one no file confirms.
///
/// # Errors
///
/// `Io` when the reader fails.
#[inline]
fn next_difference<R: Read + Seek>(
    reader: &mut BitReader<'_, R>,
    codes: &CodeTable,
) -> Result<Option<Difference>> {
    if reader.held() < MOST_BITS {
        reader.fill()?;
    }
    let Some(code) = codes.find(reader.peek(LONGEST)) else {
        return Ok(None);
    };
    let (length, rest) = (u32::from(code.length), u32::from(code.rest));
    let bits = length + rest;
    if bits > reader.held() {
        return Ok(None);
    }
    reader.take(length);
    Ok(Some(Difference {
        value: code.difference(reader.take(rest)),
        bits,
    }))
}
