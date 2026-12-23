// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of raw data stored as packed samples: samples of 12 or 14
//! bits, one after the other with no bits between them. It is the
//! uncompressed raw of many Nikon bodies and of Sony's DSLR-A850 and A900.
//!
//! A few samples fill a few bytes exactly, and that group is what a
//! [`Packing`] describes. A row starts at a whole byte. Some bodies pad it to
//! 16 bytes, which the row's length says and no tag does. What fills the
//! padding is not looked at: it holds no sample.
//!
//! Every value of 12 or 14 bits is a sample in range, so this data never
//! shows damage.
//!
//! The format notes give each form and the files that show it
//! (`docs/formats/nef/raw-data.md`, "Uncompressed and packed layouts", and
//! `docs/formats/arw/raw-data.md`, "12-bit packed").

use std::io::{Read, Seek};

use super::strips::Strips;
use super::{RawDirectory, contradiction, pattern, sample_buffer, unsupported};
use crate::error::Result;
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// How the samples of a group lie in its bytes.
///
/// The order of the bits is not always the byte order of the file: the
/// Coolpix P340's little-endian file packs its samples as a big-endian DSLR
/// does (sample 619).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) enum Packing {
    /// Two samples of 12 bits in 3 bytes. Read from the most significant bit
    /// of each byte down when big-endian, and from the least significant one
    /// up when little-endian.
    TwelveBits(ByteOrder),
    /// Ten samples of 12 bits in 15 bytes, big-endian, and then a pad byte:
    /// the D100's.
    TwelveBitsWithPadByte,
    /// Four samples of 14 bits in 7 bytes, little-endian.
    FourteenBits,
}

/// About how many bytes are read at a time, at the most: whole groups of
/// them.
const PIECE: usize = 1024 * 1024;

/// The mosaic of the raw data `raw` describes, read from `src` as `packing`
/// says.
///
/// The length of a row is that of the data over the height. A width that
/// does not fill a row's last group leaves samples in it, which are not
/// given. The D100's 3,034 columns are such.
///
/// # Errors
///
/// - `Unsupported` when a row ends before the last group that the width
///   takes. Every measured file has rows that hold whole groups;
/// - `LimitExceeded`, before anything is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`];
/// - as for [`Strips::read`], [`Strips::check_rows`] and [`pattern::read`];
/// - `Io` when the reader fails.
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    packing: Packing,
    limits: &Limits,
) -> Result<Mosaic> {
    match packing {
        Packing::TwelveBits(ByteOrder::Big) => decode_groups(src, raw, 12, big_endian_12, limits),
        Packing::TwelveBits(ByteOrder::Little) => {
            decode_groups(src, raw, 12, little_endian_12, limits)
        }
        Packing::TwelveBitsWithPadByte => decode_groups(src, raw, 12, padded_12, limits),
        Packing::FourteenBits => decode_groups(src, raw, 14, little_endian_14, limits),
    }
}

/// [`decode`] for groups of `BYTES` bytes, from which `unpack` takes
/// `SAMPLES` samples of `bit_depth` bits.
fn decode_groups<R: Read + Seek, const BYTES: usize, const SAMPLES: usize>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    bit_depth: u32,
    unpack: impl Fn([u8; BYTES]) -> [u16; SAMPLES],
    limits: &Limits,
) -> Result<Mosaic> {
    let pattern = pattern::read(src, raw)?;
    // Read again after the layout's table: two short lists.
    let strips = Strips::read(src, raw)?;
    // The height is not zero. The size rules let through data of no whole
    // number of rows only at an odd width with no padding, and its rows are
    // too short here.
    let row = strips.byte_len() / u64::from(raw.size.height);
    let groups = u64::from(raw.size.width).div_ceil(SAMPLES as u64);
    if row < groups * BYTES as u64 {
        return Err(unsupported(
            "packed samples in rows that end inside a group of them",
        ));
    }
    // So the samples take at most four thirds of the file's length, whatever
    // the directory declares.
    strips.check_rows(src, raw, row)?;
    let count = raw.size.area();
    let mut samples = sample_buffer(count, limits, strips.first().offset)?;
    // The buffer has room for them all, so also for a row.
    samples.resize(count as usize, 0);
    let width = raw.size.width as usize;

    // Whole rows in every strip, and as many as the height together. As many
    // are read at once as a piece holds, and a longer one in several pieces.
    let rows_a_piece = (PIECE as u64 / row).max(1);
    let groups_a_piece = PIECE / BYTES;
    let mut rows = samples.chunks_exact_mut(width);
    let mut piece = Vec::new();
    for strip in strips.iter() {
        let end = strip.offset + strip.len;
        let mut at = strip.offset;
        while at < end {
            let len = (rows_a_piece * row).min(end - at);
            if row <= PIECE as u64 {
                src.read_into(at, len, &mut piece)?;
                for (bytes, samples) in piece.chunks_exact(row as usize).zip(&mut rows) {
                    unpack_groups(bytes, &unpack, samples);
                }
            } else if let Some(samples) = rows.next() {
                let pieces = samples.chunks_mut(groups_a_piece * SAMPLES);
                for (at, samples) in (at..).step_by(groups_a_piece * BYTES).zip(pieces) {
                    let len = samples.len().div_ceil(SAMPLES) * BYTES;
                    src.read_into(at, len as u64, &mut piece)?;
                    unpack_groups(&piece, &unpack, samples);
                }
            }
            at += len;
        }
    }
    Mosaic::new(raw.size, Samples::U16(samples), bit_depth, pattern).map_err(contradiction(raw))
}

/// Gives each of `samples` its value from the groups of `bytes`, which
/// `unpack` takes apart. What the groups hold past the last one, and the bytes
/// after them, are passed over.
#[inline]
fn unpack_groups<const BYTES: usize, const SAMPLES: usize>(
    bytes: &[u8],
    unpack: impl Fn([u8; BYTES]) -> [u16; SAMPLES],
    samples: &mut [u16],
) {
    let (groups, _) = bytes.as_chunks::<BYTES>();
    let (whole, left) = samples.as_chunks_mut::<SAMPLES>();
    for (samples, group) in whole.iter_mut().zip(groups) {
        *samples = unpack(*group);
    }
    if let Some(last) = groups.get(whole.len()) {
        left.copy_from_slice(&unpack(*last)[..left.len()]);
    }
}

/// The two samples of `bytes`, the most significant bit first.
#[inline]
fn big_endian_12([a, b, c]: [u8; 3]) -> [u16; 2] {
    let [a, b, c] = [a, b, c].map(u16::from);
    [a << 4 | b >> 4, (b & 0xF) << 8 | c]
}

/// The two samples of `bytes`, the least significant bit first.
#[inline]
fn little_endian_12([a, b, c]: [u8; 3]) -> [u16; 2] {
    let [a, b, c] = [a, b, c].map(u16::from);
    [a | (b & 0xF) << 8, b >> 4 | c << 4]
}

/// The ten samples of `bytes`, whose last byte is padding.
#[inline]
fn padded_12(bytes: [u8; 16]) -> [u16; 10] {
    let mut samples = [0; 10];
    let (pairs, _) = samples.as_chunks_mut::<2>();
    let (groups, _) = bytes.as_chunks::<3>();
    for (pair, group) in pairs.iter_mut().zip(groups) {
        *pair = big_endian_12(*group);
    }
    samples
}

/// The four samples of `bytes`, the least significant bit first.
#[inline]
fn little_endian_14([a, b, c, d, e, f, g]: [u8; 7]) -> [u16; 4] {
    let bits = u64::from_le_bytes([a, b, c, d, e, f, g, 0]);
    // Cut to its lowest 16 bits, of which 14 are the sample's.
    [0, 14, 28, 42].map(|shift| (bits >> shift) as u16 & 0x3FFF)
}
