// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of a DNG's strips or tiles of lossless JPEG
//! (`docs/formats/dng/raw-data.md`, sections 2 to 6).
//!
//! Each strip or tile is a JPEG of its own ([`rows`](super::super::lossless_jpeg::rows)).
//! No piece depends on another. So a damaged one costs its own samples.
//!
//! The JPEG's width, height and components need not be the piece's. Only their
//! product must be, and the samples follow one another in the same order in
//! both. Files use that to have each sample told from one of its own color.

use std::io::{Read, Seek};

use super::super::lossless_jpeg::rows::{Buffers, Rows};
use super::super::lossless_jpeg::{HighestCategory, Refusal};
use super::super::{
    Damage, RawDirectory, contradiction, pattern, rules, sample_buffer, unsupported,
};
use super::curve::Curve;
use super::{Piece, Pieces};
use crate::error::{Error, Result};
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// The mosaic of the raw data `raw` describes, read from `src`, a file whose
/// codes of the highest category are followed by `highest`. With it is the
/// table that gave its samples, when the file has one, whose entries are those
/// that a stored number reaches.
///
/// What is not sound inside the data is on the image as its damage:
///
/// - Where a piece's samples end, or a code is none of its table, no later
///   sample of that piece can be found. Its other samples of the image stay
///   zero, and are counted as missing. So are all those of a piece whose
///   headers do not hold together.
/// - A sample above the precision of its JPEG is limited to it, and counted as
///   out of range.
///
/// What a tile holds past the image is not counted.
///
/// The depth is the precision of the JPEGs, the largest if they differ, and not
/// BitsPerSample, which can be above it. Where the file has a table, it is that
/// of the table's samples ([`Curve::bit_depth`]).
///
/// # Errors
///
/// - `Unsupported` when a piece is a JPEG of another process than the lossless
///   one with Huffman codes, and as for [`pattern::read_dng`];
/// - `Malformed` when a piece holds more or fewer samples than its size, and as
///   for [`pattern::read_dng`], [`Pieces::read`], [`Pieces::check_bytes`] and
///   [`Curve::read`];
/// - `LimitExceeded`, before their memory is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`], and as for
///   [`Pieces::read`] and [`Curve::read`];
/// - `Io` when the reader fails.
pub(in crate::formats::raw_decoder) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    highest: HighestCategory,
    limits: &Limits,
) -> Result<(Mosaic, Option<Curve>)> {
    let pattern = pattern::read_dng(src, raw)?;
    let curve = Curve::read(src, &raw.ifd)?;
    let pieces = Pieces::read(src, raw)?;
    let mut decoder = Decoder {
        highest,
        curve,
        bits: None,
        damage: Damage::default(),
        buffers: Buffers::default(),
    };
    // A JPEG with loss can be shorter than any lossless one, and is no damage.
    if let Err(Refusal::AnotherKind) =
        Rows::read(src, pieces.first(), highest, &mut decoder.buffers)?
    {
        return Err(another_kind());
    }
    // No code is shorter than a bit. So the samples take at most 16 bytes of
    // memory for each byte of the file, whatever the directory says.
    let count = raw.size.area();
    pieces.check_bytes(raw, count.div_ceil(8))?;
    let mut samples = sample_buffer(count, limits, pieces.first().offset)?;
    // The buffer has room for them all. What is not decoded stays zero.
    samples.resize(count as usize, 0);
    for piece in pieces.iter() {
        decoder.decode(src, &piece, &mut samples, raw.size.width as usize)?;
    }
    // The layout has a BitsPerSample of up to 16. It is for an image of no
    // piece that could be read.
    let bits = decoder.bits.or(raw.number(rules::BITS_PER_SAMPLE));
    let bits = bits.unwrap_or(u16::BITS);
    let curve = decoder.curve.map(|curve| curve.within(bits));
    let bit_depth = curve.as_ref().map_or(bits, Curve::bit_depth);
    let mut mosaic = Mosaic::new(raw.size, Samples::U16(samples), bit_depth, pattern)
        .map_err(contradiction(raw))?;
    if let Some(damage) = decoder.damage.report() {
        mosaic.set_damage(damage).map_err(contradiction(raw))?;
    }
    Ok((mosaic, curve))
}

/// What decodes the pieces of one image, and what it found so far.
struct Decoder {
    highest: HighestCategory,
    curve: Option<Curve>,
    /// The most bits of a stored number, of the pieces read so far.
    bits: Option<u32>,
    damage: Damage,
    buffers: Buffers,
}

/// The error of a strip or tile that is a JPEG, and not a lossless one with
/// Huffman codes.
fn another_kind() -> Error {
    unsupported("a DNG's, in JPEG of another kind than the lossless one with Huffman codes")
}

impl Decoder {
    /// Decodes `piece` from `src` into its places in `image`, whose rows are
    /// `width` samples long.
    ///
    /// # Errors
    ///
    /// As [`decode`] says of a piece, and `Io` when the reader fails.
    fn decode<R: Read + Seek>(
        &mut self,
        src: &mut Source<R>,
        piece: &Piece,
        image: &mut [u16],
        width: usize,
    ) -> Result<()> {
        let start = piece.bytes.offset;
        let mut places = piece.places(image, width);
        let mut rows = match Rows::read(src, piece.bytes, self.highest, &mut self.buffers)? {
            Ok(rows) => rows,
            Err(Refusal::AnotherKind) => return Err(another_kind()),
            Err(Refusal::Broken(at)) => {
                self.damage.missing(places.in_image(), start + at as u64);
                return Ok(());
            }
        };
        let header = rows.header();
        let area = u64::from(header.width) * u64::from(header.height);
        if area * header.components.len() as u64 != piece.stored() {
            return Err(Error::malformed(
                "a JPEG of the raw data holds another number of samples than its strip or tile",
                start,
            ));
        }
        let bits = u32::from(header.precision);
        let left_out = header.point_transform;
        self.bits = self.bits.max(Some(bits));
        let largest = u16::MAX >> (u16::BITS - bits);
        while !places.are_filled()
            && let Some(row) = rows.next()?
        {
            // How many samples of the row are above the largest, and which is
            // the first.
            let mut above: (u64, usize) = (0, 0);
            places.put(row, |at, coded| {
                let whole = u32::from(coded) << left_out;
                let stored = if whole > largest.into() {
                    if above.0 == 0 {
                        above.1 = at;
                    }
                    above.0 += 1;
                    largest
                } else {
                    whole as u16
                };
                match &self.curve {
                    Some(curve) => curve.sample(stored),
                    None => stored,
                }
            });
            let (count, first) = above;
            if count > 0 {
                let offset = || rows.position_in_row(first);
                self.damage.several_out_of_range(count, offset);
            }
        }
        if !places.are_filled() {
            self.damage.missing(places.missing(), rows.position());
        }
        Ok(())
    }
}
