// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of the raw data of the first ARW files, those of the
//! DSLR-A100, A200, A230, A290, A300, A330, A350, A380 and A390 (`docs/formats/arw/raw-data.md`,
//! "ARW1").
//!
//! It is one run of coded differences, and lossless. A code says how many
//! bits the difference takes, and the bits follow it. The differences add up
//! in one sum for the whole image, and the sum after each is a sample. The
//! samples go by columns, from the right to the left. In each column, those
//! of the even rows come first, and then those of the odd rows. So nearly
//! every difference is from a sample of the same color, two rows above.
//!
//! Every body but the DSLR-A100 has a raw directory for it ([`decode`]). That
//! body's data holds one column more than the image, the last one stored. It is
//! not read.

use std::io::{Read, Seek};

use super::bits::{BitReader, FILLED};
use super::strips::{Strip, Strips};
use super::{Damage, RawDirectory, contradiction_at, gains, pattern, sample_buffer, unsupported};
use crate::error::{Error, Result};
use crate::geometry::Size;
use crate::io::{Source, within};
use crate::limits::Limits;
use crate::raw_image::cfa_pattern::CfaPattern;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// The bits of a sample.
pub(in crate::formats) const BIT_DEPTH: u32 = 12;

/// The largest sample.
const LARGEST: i64 = (1 << BIT_DEPTH) - 1;

/// The length of the longest code that a difference of two samples needs, in
/// bits: the one that says [`BIT_DEPTH`] bits follow.
const LONGEST: u32 = 11;

/// The most bits one sample takes.
const MOST_BITS: u32 = LONGEST + BIT_DEPTH;

/// The fewest: a code of two bits with one after it, or one of three with
/// none.
const FEWEST_BITS: u64 = 3;

// One fill gives a whole sample, whatever its code.
const _: () = assert!(MOST_BITS <= FILLED);

/// Raw data of this layout: where it is and what it holds.
#[derive(Clone, Debug)]
pub(in crate::formats) struct Stream {
    /// Where the data is. It need not lie inside the file.
    pub(in crate::formats) strip: Strip,
    /// The size of the image, whose columns are the first the data stores.
    pub(in crate::formats) size: Size,
    /// The pattern of the color filter array.
    pub(in crate::formats) pattern: CfaPattern,
    /// The gains of the white balance as shot, red, green and blue, when the
    /// data comes with them and not a directory.
    pub(in crate::formats) white_balance: Option<[f64; 3]>,
    /// Where the directory is that led to it, for an error.
    pub(in crate::formats) described_at: u64,
}

/// The mosaic of the raw data that the directory `raw` describes, read from
/// `src`.
///
/// # Errors
///
/// - `Unsupported` when the file does not say how many rows the data holds,
///   and when the data is in more than one strip. No measured file does
///   either;
/// - as for [`Strips::read`], [`pattern::read`] and [`decode_stream`].
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    limits: &Limits,
) -> Result<Mosaic> {
    // The directory leaves rows out, and its own size would put every column
    // after the first in the wrong place.
    if raw.size == raw.stored {
        return Err(unsupported(
            "compressed as in the first ARW files, in rows whose number the file does not give",
        ));
    }
    let pattern = pattern::read(src, raw)?;
    let strips = Strips::read(src, raw)?;
    if strips.iter().count() != 1 {
        return Err(unsupported(
            "compressed as in the first ARW files, in more than one strip",
        ));
    }
    let stream = Stream {
        strip: strips.first(),
        size: raw.size,
        pattern,
        white_balance: None,
        described_at: raw.ifd.offset(),
    };
    decode_stream(src, &stream, limits)
}

/// The mosaic of `stream`, read from `src`.
///
/// What is not sound inside the data is on the image as its damage:
///
/// - A sum outside the range of 12 bits gives the nearest sample inside it,
///   and is counted as out of range. The sum goes on as it is.
/// - Where the data ends, or a code says that more than 12 bits follow, no
///   later sample can be found. That one and the rest stay zero, and are
///   counted as missing. They are the columns on the left.
///
/// Bytes after the last sample are not read. Every measured file has some.
///
/// # Errors
///
/// - `Malformed` when the data does not lie inside the file, and when it is too
///   short to hold a code for each sample, whatever the codes;
/// - `LimitExceeded`, before anything is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`];
/// - `Io` when the reader fails.
pub(super) fn decode_stream<R: Read + Seek>(
    src: &mut Source<R>,
    stream: &Stream,
    limits: &Limits,
) -> Result<Mosaic> {
    let Stream { strip, size, .. } = *stream;
    if within(strip.offset, strip.len, src.len()).is_none() {
        return Err(Error::malformed(
            "the raw data runs past the end of the file",
            strip.offset,
        ));
    }
    let count = size.area();
    // So the samples take under six bytes of memory for each byte of the
    // file, whatever it declares.
    if count > strip.len * 8 / FEWEST_BITS {
        return Err(Error::malformed(
            "the raw data is too short for its width and height",
            stream.described_at,
        ));
    }
    let mut samples = sample_buffer(count, limits, strip.offset)?;
    // The buffer has room for them all. What is not decoded stays zero.
    samples.resize(count as usize, 0);
    let mut damage = Damage::default();
    let mut reader = BitReader::new(src, strip);
    let decoded = decode_columns(&mut reader, size, &mut samples, &mut damage)?;
    if decoded < count {
        damage.missing(count - decoded, reader.offset(0));
    }
    let refused = contradiction_at(stream.described_at);
    let samples = Samples::U16(samples);
    let mut mosaic = Mosaic::new(size, samples, BIT_DEPTH, stream.pattern).map_err(&refused)?;
    if let Some(damage) = damage.report() {
        mosaic = mosaic.with_damage(damage).map_err(&refused)?;
    }
    match stream.white_balance {
        Some(levels) => gains::with_gains_over_green(mosaic, levels, stream.described_at),
        None => Ok(mosaic),
    }
}

/// Decodes `samples`, the rows of an image of `size` from the top, from the
/// bits of `reader`, and counts in `damage` those out of range. Returns how
/// many it decoded: all of them, or those before the first that cannot be
/// found.
///
/// # Errors
///
/// `Io` when the reader fails.
fn decode_columns<R: Read + Seek>(
    reader: &mut BitReader<'_, R>,
    size: Size,
    samples: &mut [u16],
    damage: &mut Damage,
) -> Result<u64> {
    let width = size.width as usize;
    // A difference is at most 12 bits, and a strip holds under 2^34 of them:
    // no sum comes near the end of an `i64`.
    let mut sum = 0_i64;
    let mut decoded = 0;
    for column in (0..width).rev() {
        for first in [column, column + width] {
            // Every second row. An image of one row has no odd ones.
            let rows = samples.get_mut(first..).unwrap_or_default();
            for sample in rows.iter_mut().step_by(2 * width) {
                let Some((difference, bits)) = next_difference(reader)? else {
                    return Ok(decoded);
                };
                sum += i64::from(difference);
                let in_range = sum.clamp(0, LARGEST);
                if in_range != sum {
                    damage.out_of_range(reader.offset(bits));
                }
                *sample = in_range as u16;
                decoded += 1;
            }
        }
    }
    Ok(decoded)
}

/// Takes the next difference from `reader`, and gives it with how many bits it
/// took. `None`, and nothing taken, when the strip ends before its last bit,
/// or when its code says that more bits follow than a difference of two
/// samples needs.
///
/// # Errors
///
/// `Io` when the reader fails.
#[inline]
fn next_difference<R: Read + Seek>(reader: &mut BitReader<'_, R>) -> Result<Option<(i32, u32)>> {
    if reader.held() < MOST_BITS {
        reader.fill()?;
    }
    let Some((length, rest)) = code(reader.peek(LONGEST)) else {
        return Ok(None);
    };
    let bits = length + rest;
    if bits > reader.held() {
        return Ok(None);
    }
    reader.take(length);
    Ok(Some((difference(rest, reader.take(rest)), bits)))
}

/// The code that `bits`, the next [`LONGEST`] of the data, start with: its
/// length, and how many bits of the difference follow it. `None` for the codes
/// that say more than 12.
///
/// The notes give the rule ("The category code"). No file stores it.
#[inline]
fn code(bits: u32) -> Option<(u32, u32)> {
    match bits >> (LONGEST - 3) {
        0b110 | 0b111 => Some((2, 1)),
        0b100 | 0b101 => Some((2, 2)),
        0b011 => Some((3, 0)),
        0b010 => Some((3, 3)),
        // At least two zeros. One more bit follows for each further zero.
        _ => {
            let zeros = bits.leading_zeros() - (u32::BITS - LONGEST);
            (bits != 0).then_some((zeros + 1, zeros + 2))
        }
    }
}

/// The difference that `rest`, a number of `bits` bits, stands for: itself
/// when its first bit is 1, and otherwise that much less than the largest
/// number of so many bits, as in JPEG.
#[inline]
fn difference(bits: u32, rest: u32) -> i32 {
    // At most 12 bits.
    let (rest, span) = (rest as i32, 1 << bits);
    // No bits stand for no difference.
    if rest * 2 < span - 1 {
        rest + 1 - span
    } else {
        rest
    }
}
