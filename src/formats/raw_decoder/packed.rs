// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of raw data stored as packed samples: samples of 12 or 14
//! bits, one after the other with no bits between them. It is the
//! uncompressed raw of many Nikon bodies, compact cameras among them, and of
//! Sony's DSLR-A850 and A900
//! ([`decode`]), and the small raw of two Nikon bodies, whose samples are
//! luma and chroma ([`decode_ycbcr`]).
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
//! (`docs/formats/nef/raw-data.md`, "Uncompressed and packed layouts" and
//! "Small NEF (sNEF)", and
//! `docs/formats/arw/raw-data.md`, "12-bit packed").

use std::io::{Read, Seek};

use super::strips::Strips;
use super::{RawDirectory, contradiction, pattern, sample_buffer, sample_buffers, unsupported};
use crate::error::Result;
use crate::geometry::Size;
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::plane::Plane;
use crate::raw_image::samples::Samples;
use crate::raw_image::ycbcr::{ChromaSubsampling, YCbCr};

/// How the samples of a group lie in its bytes.
///
/// The order of the bits is not always the byte order of the file: the
/// Coolpix P340's little-endian file packs its samples as a big-endian DSLR
/// does (sample 619), and most compact cameras store 32-bit words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) enum Packing {
    /// Two samples of 12 bits in 3 bytes. Read from the most significant bit
    /// of each byte down when big-endian, and from the least significant one
    /// up when little-endian.
    TwelveBits(ByteOrder),
    /// Ten samples of 12 bits in 15 bytes, big-endian, and then a pad byte:
    /// the D100's.
    TwelveBitsWithPadByte,
    /// Eight samples of 12 bits in three little-endian words of 32 bits, read
    /// from the most significant bit of each word down: most of Nikon's compact
    /// cameras'.
    TwelveBitsInWords,
    /// Four samples of 14 bits in 7 bytes, little-endian.
    FourteenBits,
}

impl Packing {
    /// How many bytes a row takes of the `len` that the data has for a grid of
    /// `size`, whose height is not zero.
    ///
    /// It is the length over the height, so that it counts the padding of the
    /// rows. Of 32-bit words it is that of the samples alone. Their rows have no
    /// padding, but the data can have a tail after the last one, which is no
    /// row's.
    fn row(self, size: Size, len: u64) -> u64 {
        match self {
            Self::TwelveBitsInWords => u64::from(size.width) * 3 / 2,
            Self::TwelveBits(_) | Self::TwelveBitsWithPadByte | Self::FourteenBits => {
                len / u64::from(size.height)
            }
        }
    }
}

/// About how many bytes are read at a time, at the most: whole groups of
/// them.
const PIECE: usize = 1024 * 1024;

/// The mosaic of the raw data `raw` describes, read from `src` as `packing`
/// says.
///
/// [`Packing::row`] gives the length of a row. A width that does not fill a
/// row's last group leaves samples in it, which are not given. The D100's 3,034
/// columns are such. A tail after the last row is not looked at, as the padding
/// is not.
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
    // Read again after the layout's table: two short lists.
    let strips = Strips::read(src, raw)?;
    let row = packing.row(raw.size, strips.byte_len());
    let mut rows = Rows {
        strips,
        row,
        in_fields: false,
    };
    match packing {
        Packing::TwelveBits(ByteOrder::Big) => {
            decode_groups(src, raw, rows, 12, big_endian_12, limits)
        }
        Packing::TwelveBits(ByteOrder::Little) => {
            decode_groups(src, raw, rows, 12, little_endian_12, limits)
        }
        Packing::TwelveBitsWithPadByte => decode_groups(src, raw, rows, 12, padded_12, limits),
        Packing::TwelveBitsInWords => {
            let samples = row * u64::from(raw.size.height);
            rows.strips = rows.strips.without_tail(samples);
            decode_groups(src, raw, rows, 12, words_12, limits)
        }
        Packing::FourteenBits => decode_groups(src, raw, rows, 14, little_endian_14, limits),
    }
}

/// The mosaic of the raw data `raw` describes, read from `src`: samples of 12
/// bits, packed as [`Packing::TwelveBits`] of a big-endian file, in two fields.
/// All the even rows come first, from the top one, and then all the odd ones.
/// Nikon's first compact cameras store their raw data so.
///
/// # Errors
///
/// - `Unsupported` when the height is odd. No measured file shows how its
///   fields would divide the rows;
/// - as for [`decode`].
pub(super) fn decode_fields<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    limits: &Limits,
) -> Result<Mosaic> {
    if !raw.size.height.is_multiple_of(2) {
        return Err(unsupported("two fields of rows for an odd height"));
    }
    let strips = Strips::read(src, raw)?;
    let packing = Packing::TwelveBits(ByteOrder::Big);
    let rows = Rows {
        row: packing.row(raw.size, strips.byte_len()),
        strips,
        in_fields: true,
    };
    decode_groups(src, raw, rows, 12, big_endian_12, limits)
}

/// Where the rows of packed samples lie.
struct Rows {
    /// The strips, which hold whole rows once [`decode_groups`] has checked them.
    strips: Strips,
    /// How many bytes a row takes, its padding counted.
    row: u64,
    /// Whether the even rows come first and then the odd ones, of an even
    /// height, and not the rows from the top.
    in_fields: bool,
}

impl Rows {
    /// Which row of a grid of `height` rows is stored in place `at`, both counted
    /// from 0.
    fn place(&self, at: usize, height: usize) -> usize {
        let field = height / 2;
        if !self.in_fields {
            at
        } else if at < field {
            at * 2
        } else {
            (at - field) * 2 + 1
        }
    }
}

/// [`decode`] of `rows`, for groups of `BYTES` bytes, from which `unpack` takes
/// `SAMPLES` samples of `bit_depth` bits.
fn decode_groups<R: Read + Seek, const BYTES: usize, const SAMPLES: usize>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    rows: Rows,
    bit_depth: u32,
    unpack: impl Fn([u8; BYTES]) -> [u16; SAMPLES],
    limits: &Limits,
) -> Result<Mosaic> {
    let pattern = pattern::read(src, raw)?;
    let Rows { strips, row, .. } = &rows;
    let row = *row;
    // The size rules let through data of no whole number of rows only at an odd
    // width with no padding, and its rows are too short here.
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
    let [width, height] = [raw.size.width, raw.size.height].map(|side| side as usize);

    // Whole rows in every strip, and as many as the height together.
    read_rows(src, strips, row, groups as usize, |at, first, bytes| {
        let y = rows.place(at, height);
        if let Some(samples) = samples.chunks_exact_mut(width).nth(y) {
            unpack_groups(bytes, &unpack, &mut samples[first * SAMPLES..]);
        }
    })?;
    Mosaic::new(raw.size, Samples::U16(samples), bit_depth, pattern).map_err(contradiction(raw))
}

/// The bytes of a group of Nikon's small raw: two samples of luma side by side,
/// then the blue and the red chroma that go with both.
const YCBCR_GROUP: usize = 6;

/// The image of the raw data `raw` describes, Nikon's small raw, read from
/// `src`: samples of 12 bits, packed as [`Packing::TwelveBits`] of a
/// little-endian file.
///
/// The file records no number for no color, so the image gives none. As every
/// number of 12 bits is in range, this data never shows damage.
///
/// # Errors
///
/// - `Unsupported` when the width is odd, so that a row ends inside a group;
/// - `LimitExceeded`, before anything is allocated, when the three planes
///   together would take more than [`Limits::max_raw_image_bytes`];
/// - as for [`Strips::read`] and [`Strips::check_rows`];
/// - `Io` when the reader fails.
pub(super) fn decode_ycbcr<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    limits: &Limits,
) -> Result<YCbCr> {
    let size = raw.size;
    if !size.width.is_multiple_of(2) {
        return Err(unsupported("a small raw in YCbCr of an odd width"));
    }
    let chroma_size = Size {
        width: size.width / 2,
        ..size
    };
    let strips = Strips::read(src, raw)?;
    // The layout's rule is that the data has 3 bytes a pixel.
    let row = u64::from(size.width) * 3;
    strips.check_rows(src, raw, row)?;
    let counts = [size.area(), chroma_size.area(), chroma_size.area()];
    let mut planes = sample_buffers(counts, limits, strips.first().offset)?;
    for (samples, count) in planes.iter_mut().zip(counts) {
        // The buffer has room for them all, so also for a row.
        samples.resize(count as usize, 0);
    }
    let [luma, blue, red] = &mut planes;
    let groups = chroma_size.width as usize;
    read_rows(
        src,
        &strips,
        row,
        groups,
        |y, first, bytes: &[[u8; YCBCR_GROUP]]| {
            let from = y * groups + first;
            let (Some(luma), Some(blue), Some(red)) = (
                luma.as_chunks_mut::<2>().0.get_mut(from..),
                blue.get_mut(from..),
                red.get_mut(from..),
            ) else {
                return;
            };
            for (((group, luma), blue), red) in bytes.iter().zip(luma).zip(blue).zip(red) {
                let [a, b, c, d, e, f] = *group;
                *luma = little_endian_12([a, b, c]);
                [*blue, *red] = little_endian_12([d, e, f]);
            }
        },
    )?;
    let [luma, blue, red] = planes.map(Samples::U16);
    Plane::new(size, luma)
        .and_then(|luma| {
            let [blue, red] = [blue, red].map(|samples| Plane::new(chroma_size, samples));
            YCbCr::new(luma, blue?, red?, ChromaSubsampling::HalfWidth, 12)
        })
        .map_err(contradiction(raw))
}

/// Reads the rows of `strips`, each of `row` bytes, and gives `take` the first
/// `groups` groups of `BYTES` bytes of each. It gives the row's number in the
/// order they are stored, the first group's number in the row, and the groups.
/// What a row holds past them is passed over.
///
/// As many rows are read at once as a piece holds. A longer one is read, and
/// given, in several pieces.
///
/// # Errors
///
/// `Io` when the reader fails.
fn read_rows<R: Read + Seek, const BYTES: usize>(
    src: &mut Source<R>,
    strips: &Strips,
    row: u64,
    groups: usize,
    mut take: impl FnMut(usize, usize, &[[u8; BYTES]]),
) -> Result<()> {
    let rows_a_piece = (PIECE as u64 / row).max(1);
    let groups_a_piece = PIECE / BYTES;
    let mut rows = 0..;
    let mut piece = Vec::new();
    for strip in strips.iter() {
        let end = strip.offset + strip.len;
        let mut at = strip.offset;
        while at < end {
            let len = (rows_a_piece * row).min(end - at);
            if row <= PIECE as u64 {
                src.read_into(at, len, &mut piece)?;
                for (bytes, y) in piece.chunks_exact(row as usize).zip(&mut rows) {
                    take(y, 0, &bytes.as_chunks().0[..groups]);
                }
            } else if let Some(y) = rows.next() {
                for first in (0..groups).step_by(groups_a_piece) {
                    let len = groups_a_piece.min(groups - first) * BYTES;
                    let from = at + (first * BYTES) as u64;
                    src.read_into(from, len as u64, &mut piece)?;
                    take(y, first, piece.as_chunks().0);
                }
            }
            at += len;
        }
    }
    Ok(())
}

/// Gives each of `samples` its value from `groups`, which `unpack` takes
/// apart. What the groups hold past the last one is passed over.
#[inline]
fn unpack_groups<const BYTES: usize, const SAMPLES: usize>(
    groups: &[[u8; BYTES]],
    unpack: impl Fn([u8; BYTES]) -> [u16; SAMPLES],
    samples: &mut [u16],
) {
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

/// The eight samples of `bytes`, three little-endian words of 32 bits, the most
/// significant bit of each word first.
#[inline]
fn words_12(bytes: [u8; 12]) -> [u16; 8] {
    let [a, b, c, d, e, f, g, h, i, j, k, l] = bytes;
    // Each word turned around, they are samples in big-endian order.
    let turned = [d, c, b, a, h, g, f, e, l, k, j, i];
    let mut samples = [0; 8];
    let (pairs, _) = samples.as_chunks_mut::<2>();
    let (groups, _) = turned.as_chunks::<3>();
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
