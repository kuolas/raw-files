// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of raw data stored as samples in 16-bit words: the uncompressed
//! raw of Nikon's DSLRs and of Sony's cameras.
//!
//! A row is two bytes a sample with no padding, and the strips hold whole
//! rows (`docs/formats/nef/raw-data.md`, "Uncompressed and packed layouts",
//! and `docs/formats/arw/raw-data.md`, "Uncompressed data").

use std::io::{Read, Seek};

use super::strips::Strips;
use super::{Damage, RawDirectory, contradiction, pattern, sample_buffer};
use crate::error::Result;
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// How the samples lie in their words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) struct Words {
    /// The byte order of the words, which is not always the file's.
    pub(in crate::formats) order: ByteOrder,
    /// How many bits a sample has, from the word's lowest: 1 to 16.
    pub(in crate::formats) bit_depth: u32,
}

impl Words {
    /// Words of 14-bit samples, in byte order `order`. A Sony file that says 12
    /// holds samples on the scale of 14 all the same (sample 1311).
    pub(in crate::formats) fn of_14_bits(order: ByteOrder) -> Self {
        Self {
            order,
            bit_depth: 14,
        }
    }
}

/// How many bytes are read at a time: an even number, so that no word is
/// split between two reads.
const PIECE: u64 = 1024 * 1024;

/// The mosaic of the raw data `raw` describes, read from `src` as `words`
/// says.
///
/// The caller has checked that the strips together hold one word a sample.
/// A word above the samples' depth is given the largest sample, and counted as
/// out of range. The D5100's sample 1598 ends in 1,248 of them, where the camera
/// never wrote the last of its data.
///
/// # Errors
///
/// - `LimitExceeded`, before anything is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`];
/// - as for [`Strips::read`], [`Strips::check_rows`] and [`pattern::read`];
/// - `Io` when the reader fails.
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    words: Words,
    limits: &Limits,
) -> Result<Mosaic> {
    let Words { order, bit_depth } = words;
    let largest = u16::MAX >> (u16::BITS - bit_depth);
    let pattern = pattern::read(src, raw)?;
    // Read again after the layout's table: two short lists.
    let strips = Strips::read(src, raw)?;
    let row = u64::from(raw.size.width) * 2;
    // So the samples take no more memory than the file is long, whatever
    // the directory declares.
    strips.check_rows(src, raw, row)?;
    let mut samples = sample_buffer(raw.size.area(), limits, strips.first().offset)?;
    let mut damage = Damage::default();
    let mut piece = Vec::new();
    for strip in strips.iter() {
        let end = strip.offset + strip.len;
        let mut at = strip.offset;
        while at < end {
            let len = (end - at).min(PIECE);
            src.read_into(at, len, &mut piece)?;
            let start = samples.len();
            // A whole row and `PIECE` are even, so no byte is left over.
            let (words, _) = piece.as_chunks::<2>();
            match order {
                ByteOrder::Little => samples.extend(words.iter().map(|&w| u16::from_le_bytes(w))),
                ByteOrder::Big => samples.extend(words.iter().map(|&w| u16::from_be_bytes(w))),
            }
            limit(&mut samples[start..], largest, at, &mut damage);
            at += len;
        }
    }
    let mosaic = Mosaic::new(raw.size, Samples::U16(samples), bit_depth, pattern)
        .map_err(contradiction(raw))?;
    match damage.report() {
        Some(damage) => mosaic.with_damage(damage).map_err(contradiction(raw)),
        None => Ok(mosaic),
    }
}

/// Gives every one of `samples` above `largest`, whose bits are all set, that
/// value, and counts it in `damage`. The first sample's word is at byte `at` of
/// the file.
fn limit(samples: &mut [u16], largest: u16, at: u64, damage: &mut Damage) {
    // A bit set in any sample is set in them all joined by OR: one test for
    // the whole piece, which nearly every piece of every file passes.
    if samples.iter().fold(0, |bits, sample| bits | sample) <= largest {
        return;
    }
    for (offset, sample) in (at..).step_by(2).zip(samples) {
        if *sample > largest {
            *sample = largest;
            damage.out_of_range(offset);
        }
    }
}
