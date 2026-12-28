// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of a DNG's strips or tiles of uncompressed samples
//! (`docs/formats/dng/raw-data.md`, sections 2, 3 and 5).
//!
//! Samples of 16 bits are words in the byte order of the file. Those of any
//! other depth follow one another with no bits between them, from the highest
//! bit of each byte down, whatever that order is. A row starts at a whole byte.
//!
//! Every number that fits in a sample's bits is a sample, and a piece that is
//! too short gives no image. So this data never shows damage.

use std::array;
use std::io::{Read, Seek};

use super::super::{Layout, RawDirectory, contradiction, pattern, sample_buffer, unsupported};
use super::curve::Curve;
use super::{Piece, Pieces};
use crate::error::{Error, Result};
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// About how many bytes are read at a time, at the most: whole rows, or whole
/// groups of a row that is longer.
const WINDOW: u64 = 1024 * 1024;

/// How many samples a group has. Of a depth of any number of bits, eight samples
/// fill as many bytes.
const GROUP: usize = 8;

/// Gives samples their values from the bytes of a row, or of whole groups of
/// one. There are as many bytes as the samples take.
type Unpack = fn(&[u8], &mut [u16]);

/// The mosaic of the raw data `raw` describes, read from `src`, whose samples
/// are stored in `bits` bits each. With it is the table that gave its samples,
/// when the file has one, whose entries are those that a stored number reaches.
///
/// The depth is `bits`. Where the file has a table, it is that of the table's
/// samples ([`Curve::bit_depth`]).
///
/// [`check_lengths`] says how many bytes a strip or tile may have.
///
/// # Errors
///
/// - `Unsupported` when `bits` is not 8 to 16, and as for
///   [`pattern::read_dng`] and [`check_lengths`];
/// - `Malformed` as for [`pattern::read_dng`], [`Curve::read`], [`Pieces::read`]
///   and [`check_lengths`];
/// - `LimitExceeded`, before their memory is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`], and as for
///   [`Pieces::read`] and [`Curve::read`];
/// - `Io` when the reader fails.
pub(in crate::formats::raw_decoder) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    bits: u32,
    limits: &Limits,
) -> Result<(Mosaic, Option<Curve>)> {
    let unpack =
        unpacker(bits, raw.ifd.order()).ok_or_else(|| unsupported(Layout::DngOtherDepth.name()))?;
    let pattern = pattern::read_dng(src, raw)?;
    let curve = Curve::read(src, &raw.ifd)?.map(|curve| curve.within(bits));
    let pieces = Pieces::read(src, raw)?;
    // So the samples take at most twice the file's length, whatever the
    // directory declares.
    check_lengths(src, &pieces, bits)?;
    let count = raw.size.area();
    let mut samples = sample_buffer(count, limits, pieces.first().offset)?;
    // The buffer has room for them all.
    samples.resize(count as usize, 0);
    let mut decoder = Decoder {
        bits,
        unpack,
        curve,
        bytes: Vec::new(),
        stored: Vec::new(),
    };
    for piece in pieces.iter() {
        decoder.decode(src, &piece, &mut samples, raw.size.width as usize)?;
    }
    let curve = decoder.curve;
    let bit_depth = curve.as_ref().map_or(bits, Curve::bit_depth);
    let mosaic = Mosaic::new(raw.size, Samples::U16(samples), bit_depth, pattern)
        .map_err(contradiction(raw))?;
    Ok((mosaic, curve))
}

/// How many bytes a row of `columns` samples of `bits` bits takes.
fn row_len(columns: u32, bits: u32) -> u64 {
    (u64::from(columns) * u64::from(bits)).div_ceil(8)
}

/// Checks that each of `pieces` holds its samples, of `bits` bits, and little
/// more.
///
/// Nine public files have 8 to 224 bytes past their samples, always fewer than
/// their rows. A piece with a byte or more for each of its rows is refused. Its
/// rows may be padded, or its samples lie in wider words, and would then come out
/// in wrong places without a word.
///
/// One strip may state too few bytes, when the samples counted from its start
/// end where the file does. Sample 5140, of a Hasselblad L2D-20c, is such a file:
/// its picture goes on past the stated end.
///
/// # Errors
///
/// - `Malformed`, at the piece's offset, when one is too short;
/// - `Unsupported` when one holds as many bytes past its samples as it has rows.
fn check_lengths<R: Read + Seek>(src: &Source<R>, pieces: &Pieces, bits: u32) -> Result<()> {
    let one_strip = !pieces.tiled && pieces.iter().count() == 1;
    for piece in pieces.iter() {
        let rows = u64::from(piece.size.height);
        let len = row_len(piece.size.width, bits).checked_mul(rows);
        let holds_them = len.filter(|&len| {
            len <= piece.bytes.len
                || one_strip && piece.bytes.offset.checked_add(len) == Some(src.len())
        });
        let Some(len) = holds_them else {
            return Err(Error::malformed(
                "a strip or tile of the raw data is too short for its samples",
                piece.bytes.offset,
            ));
        };
        if piece.bytes.len.saturating_sub(len) >= rows {
            return Err(unsupported(Layout::Unknown.name()));
        }
    }
    Ok(())
}

/// What decodes the pieces of one image, with the buffers it uses for each.
struct Decoder {
    /// The bits of a stored sample.
    bits: u32,
    unpack: Unpack,
    curve: Option<Curve>,
    /// The bytes read last, and the numbers that some of them store.
    bytes: Vec<u8>,
    stored: Vec<u16>,
}

impl Decoder {
    /// Decodes `piece` from `src` into its places in `image`, whose rows are
    /// `width` samples long. [`check_lengths`] has passed the piece.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn decode<R: Read + Seek>(
        &mut self,
        src: &mut Source<R>,
        piece: &Piece,
        image: &mut [u16],
        width: usize,
    ) -> Result<()> {
        let mut places = piece.places(image, width);
        let row = row_len(piece.size.width, self.bits);
        let len = row * u64::from(piece.size.height);
        // As many bytes as a sample has bits hold a whole group.
        let whole_groups = WINDOW - WINDOW % u64::from(self.bits);
        let whole_rows = WINDOW - WINDOW % row;
        let mut at = 0;
        while at < len && !places.are_filled() {
            let window = if row <= WINDOW {
                whole_rows.min(len - at)
            } else {
                whole_groups.min(row - at % row)
            };
            let offset = piece.bytes.offset + at;
            src.read_into(offset, window, &mut self.bytes)?;
            // A row, or the part of one that was read.
            for bytes in self.bytes.chunks(row.min(window) as usize) {
                // The bits that fill up a row's last byte are fewer than a
                // sample's.
                let count = bytes.len() * 8 / self.bits as usize;
                self.stored.resize(count, 0);
                (self.unpack)(bytes, &mut self.stored);
                match &self.curve {
                    Some(curve) => places.put(&self.stored, |_, stored| curve.sample(stored)),
                    None => places.put(&self.stored, |_, stored| stored),
                }
            }
            at += window;
        }
        Ok(())
    }
}

/// What takes samples of `bits` bits apart, in a file of byte order `order`.
/// `None` for a depth that is not 8 to 16.
fn unpacker(bits: u32, order: ByteOrder) -> Option<Unpack> {
    Some(match bits {
        8 => unpack::<8>,
        9 => unpack::<9>,
        10 => unpack::<10>,
        11 => unpack::<11>,
        12 => unpack::<12>,
        13 => unpack::<13>,
        14 => unpack::<14>,
        15 => unpack::<15>,
        16 => match order {
            ByteOrder::Big => unpack::<16>,
            ByteOrder::Little => little_endian_words,
        },
        _ => return None,
    })
}

/// [`Unpack`] of samples of `BITS` bits, 8 to 16, from the highest bit of each
/// byte down.
fn unpack<const BITS: usize>(bytes: &[u8], samples: &mut [u16]) {
    let (groups, rest) = bytes.as_chunks::<BITS>();
    let (whole, last) = samples.as_chunks_mut::<GROUP>();
    for (samples, group) in whole.iter_mut().zip(groups) {
        *samples = group_of(*group);
    }
    // The last samples of a row can be fewer than a group.
    let mut group = [0; BITS];
    for (byte, &rest) in group.iter_mut().zip(rest) {
        *byte = rest;
    }
    last.copy_from_slice(&group_of(group)[..last.len()]);
}

/// The samples of a group of `BITS` bytes, whose bits are as many as those of
/// eight samples.
#[inline]
fn group_of<const BITS: usize>(bytes: [u8; BITS]) -> [u16; GROUP] {
    const { assert!(8 <= BITS && BITS <= 16) };
    let mut wide = [0; 16];
    wide[..BITS].copy_from_slice(&bytes);
    let wide = u128::from_be_bytes(wide);
    let largest = u16::MAX >> (16 - BITS);
    // Cut to the lowest 16 bits, of which `BITS` are the sample's.
    array::from_fn(|at| (wide >> (128 - (at + 1) * BITS)) as u16 & largest)
}

/// [`Unpack`] of little-endian words.
fn little_endian_words(bytes: &[u8], samples: &mut [u16]) {
    let (words, _) = bytes.as_chunks::<2>();
    for (sample, word) in samples.iter_mut().zip(words) {
        *sample = u16::from_le_bytes(*word);
    }
}
