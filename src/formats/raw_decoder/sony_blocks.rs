// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of Sony's lossy compressed raw data, which the cameras' menus
//! call "Compressed" (`docs/formats/arw/raw-data.md`, "cRAW").
//!
//! Each sample takes one byte. Every 32 samples of a row are in two blocks
//! of 16 bytes: the even columns in the first, and the odd ones in the
//! second, so that a block holds samples of one color. A block gives the
//! largest and the smallest of its 16 codes, where each stands, and how many
//! steps each other code is above the smallest. The curve of the file
//! ([`curve`]) gives the sample for a code.
//!
//! No block depends on another. So a damaged one costs its own 16 samples.

pub(in crate::formats) mod curve;

use std::io::{Read, Seek};

use super::strips::Strips;
use super::{Damage, RawDirectory, contradiction, pattern, sample_buffer, unsupported};
use crate::error::Result;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;
use curve::{Curve, LARGEST_CODE};

/// How many samples a block holds, and how many bytes it takes.
const BLOCK: usize = 16;

/// The same of two blocks, which hold neighboring samples of a row.
const SPAN: usize = 2 * BLOCK;

/// How many bytes are read at a time: whole spans, so that no block is split
/// between two reads.
const PIECE: u64 = 1024 * 1024;

const _: () = assert!(PIECE.is_multiple_of(SPAN as u64));

/// The mosaic of the raw data `raw` describes, read from `src`, whose codes
/// stand for samples of `curve`.
///
/// The caller has checked that the strips together hold one byte a sample.
/// What is not sound inside the data is on the image as its damage:
///
/// - A block that contradicts itself, as [`codes`] says, leaves its 16
///   samples zero, and they are counted as missing.
/// - A code above [`LARGEST_CODE`] takes the sample of that one, and is
///   counted as out of range.
///
/// # Errors
///
/// - `Unsupported` when a row is no whole number of spans, or when the data
///   is in more than one strip. No measured file has either;
/// - `LimitExceeded`, before anything is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`];
/// - as for [`Strips::read`] and [`pattern::read`];
/// - `Io` when the reader fails.
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    curve: &Curve,
    limits: &Limits,
) -> Result<Mosaic> {
    let pattern = pattern::read(src, raw)?;
    if !raw.size.width.is_multiple_of(SPAN as u32) {
        return Err(unsupported(
            "compressed in Sony's blocks in rows that do not fill them",
        ));
    }
    let strips = Strips::read(src, raw)?;
    if strips.iter().count() != 1 {
        return Err(unsupported(
            "compressed in Sony's blocks in more than one strip",
        ));
    }
    let strip = strips.first();
    let count = raw.size.area();
    // The strip has a byte for each sample and lies inside the file. So the
    // samples take at most twice the file's length, whatever the directory
    // declares.
    let mut samples = sample_buffer(count, limits, strip.offset)?;
    // The buffer has room for them all. What is not decoded stays zero.
    samples.resize(count as usize, 0);
    let mut damage = Damage::default();
    let mut decoded = samples.as_chunks_mut::<SPAN>().0.iter_mut();
    let end = strip.offset + strip.len;
    let mut piece = Vec::new();
    for at in (strip.offset..end).step_by(PIECE as usize) {
        src.read_into(at, PIECE.min(end - at), &mut piece)?;
        let (blocks, _) = piece.as_chunks::<BLOCK>();
        let (spans, _) = blocks.as_chunks::<2>();
        let offsets = (at..).step_by(SPAN);
        for ((offset, [even, odd]), samples) in offsets.zip(spans).zip(&mut decoded) {
            decode_block(*even, offset, curve, &mut samples[..], &mut damage);
            let offset = offset + BLOCK as u64;
            decode_block(*odd, offset, curve, &mut samples[1..], &mut damage);
        }
    }
    let mosaic = Mosaic::new(raw.size, Samples::U16(samples), curve.bit_depth(), pattern)
        .map_err(contradiction(raw))?;
    match damage.report() {
        Some(damage) => mosaic.with_damage(damage).map_err(contradiction(raw)),
        None => Ok(mosaic),
    }
}

/// Gives every second one of `samples`, from the first on, its sample of
/// `block`, which is at byte `offset` of the file. Counts in `damage` what
/// is not sound.
#[inline]
fn decode_block(
    block: [u8; BLOCK],
    offset: u64,
    curve: &Curve,
    samples: &mut [u16],
    damage: &mut Damage,
) {
    let Some(codes) = codes(block) else {
        damage.missing(BLOCK as u64, offset);
        return;
    };
    for (sample, code) in samples.iter_mut().step_by(2).zip(codes) {
        if code > LARGEST_CODE {
            damage.out_of_range(offset);
        }
        *sample = curve.sample(code);
    }
}

/// The 16 codes of `block`. A damaged one can give codes above
/// [`LARGEST_CODE`].
///
/// `None` when the block contradicts itself: when its largest code is below
/// its smallest, or when both stand at one place, which leaves 15 places for
/// 14 steps.
///
/// A code above the largest that the block gives is sound. Nearly every
/// measured file has some.
#[inline]
fn codes(block: [u8; BLOCK]) -> Option<[u16; BLOCK]> {
    let mut rest = u128::from_le_bytes(block);
    // The fields follow one another from the lowest bit up.
    let mut take = |bits: u32| {
        let field = rest & ((1 << bits) - 1);
        rest >>= bits;
        // No field is longer than 11 bits.
        field as u16
    };
    let (largest, smallest) = (take(11), take(11));
    let (largest_at, smallest_at) = (usize::from(take(4)), usize::from(take(4)));
    if largest_at == smallest_at {
        return None;
    }
    let span = largest.checked_sub(smallest)?;
    // The smallest step, a power of two, with which 7 bits can span them.
    let shift = (u16::BITS - span.leading_zeros()).saturating_sub(7);
    let mut codes = [0; BLOCK];
    for (at, code) in codes.iter_mut().enumerate() {
        *code = if at == largest_at {
            largest
        } else if at == smallest_at {
            smallest
        } else {
            // At most 2047 and 127 steps of 16.
            smallest + (take(7) << shift)
        };
    }
    Some(codes)
}
