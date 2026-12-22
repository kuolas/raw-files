// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of raw data stored as 14-bit samples in 16-bit words: the
//! uncompressed raw of Nikon's DSLRs and of Sony's cameras.
//!
//! A row is two bytes a sample with no padding, and the strips hold whole
//! rows (`docs/formats/nef/raw-data.md`, "Uncompressed and packed layouts",
//! and `docs/formats/arw/raw-data.md`, "Uncompressed data").

use std::io::{Read, Seek};

use super::strips::Strips;
use super::{Damage, RawDirectory, contradiction, pattern, sample_buffer};
use crate::error::{Error, Result};
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// How many bits a sample has. A Sony file that says 12 holds samples on
/// the scale of 14 all the same (sample 1311).
const BIT_DEPTH: u32 = 14;

/// The largest sample.
const LARGEST: u16 = (1 << BIT_DEPTH) - 1;

/// How many bytes are read at a time: an even number, so that no word is
/// split between two reads.
const PIECE: u64 = 1024 * 1024;

/// The mosaic of the raw data `raw` describes, read from `src` as words in
/// byte order `order`.
///
/// The caller has checked that the strips together hold one word a sample.
/// A word above 14 bits is given the largest sample, and counted as out of
/// range. The D5100's sample 1598 ends in 1,248 of them, where the camera
/// never wrote the last of its data.
///
/// # Errors
///
/// - `Malformed` when a strip does not hold whole rows, or when the strips
///   take more bytes than the file has, which only strips that overlap can;
/// - `LimitExceeded`, before anything is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`];
/// - as for [`Strips::read`] and [`pattern::read`];
/// - `Io` when the reader fails.
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    order: ByteOrder,
    limits: &Limits,
) -> Result<Mosaic> {
    let pattern = pattern::read(src, raw)?;
    // Read again after the layout's table: two short lists.
    let strips = Strips::read(src, raw)?;
    let row = u64::from(raw.size.width) * 2;
    if let Some(strip) = strips.iter().find(|strip| strip.len % row != 0) {
        return Err(Error::malformed(
            "a strip of the raw data does not hold whole rows",
            strip.offset,
        ));
    }
    // So the samples take no more memory than the file is long, whatever
    // the directory declares.
    if strips.byte_len() > src.len() {
        return Err(Error::malformed(
            "the strips of the raw data take more bytes than the file has",
            raw.ifd.offset(),
        ));
    }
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
            limit(&mut samples[start..], at, &mut damage);
            at += len;
        }
    }
    let mosaic = Mosaic::new(raw.size, Samples::U16(samples), BIT_DEPTH, pattern)
        .map_err(contradiction(raw))?;
    match damage.report() {
        Some(damage) => mosaic.with_damage(damage).map_err(contradiction(raw)),
        None => Ok(mosaic),
    }
}

/// Gives every one of `samples` above [`LARGEST`] that value, and counts it
/// in `damage`. The first sample's word is at byte `at` of the file.
fn limit(samples: &mut [u16], at: u64, damage: &mut Damage) {
    // A bit set in any sample is set in them all joined by OR: one test for
    // the whole piece, which nearly every piece of every file passes.
    if samples.iter().fold(0, |bits, sample| bits | sample) <= LARGEST {
        return;
    }
    for (offset, sample) in (at..).step_by(2).zip(samples) {
        if *sample > LARGEST {
            *sample = LARGEST;
            damage.out_of_range(offset);
        }
    }
}
