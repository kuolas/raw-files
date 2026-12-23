// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of Sony's lossless compressed raw data at its full size
//! (`docs/formats/arw/raw-data.md`, "Bayer tiles").
//!
//! The samples are in tiles of 512 by 512, listed in rows from the top. Each
//! tile is a lossless JPEG of its own ([`lossless_jpeg`](super::lossless_jpeg))
//! with four components and half the tile's size. One place of the JPEG is a
//! block of two by two samples, a component for each of its places. So each
//! sample is told from one of its own color, two columns to its left.
//!
//! No tile depends on another. So a damaged one costs its own samples.
//!
//! The tiles at the right and at the bottom reach past the raw data. What
//! they hold there is no part of the image.

use std::io::{Read, Seek};

use super::lossless_jpeg::{Header, LosslessJpeg, Refusal};
use super::strips::{Strip, Strips};
use super::{Damage, RawDirectory, contradiction, pattern, rules, sample_buffer, unsupported};
use crate::error::{Error, Result};
use crate::formats::arw::raw_layout::TILE_SIDE;
use crate::geometry::Size;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// The width and the height of a tile, in places of its JPEG.
const PLACES: usize = TILE_SIDE as usize / 2;

/// The components of a tile's JPEG: the places of a block of two by two
/// samples, in rows from the top.
const COMPONENTS: usize = 4;

/// The bits of a sample, on every measured file, and the largest that they
/// hold.
const BIT_DEPTH: u32 = 14;
const LARGEST: u16 = (1 << BIT_DEPTH) - 1;

/// The most bytes of a tile that are read. A sample takes at most 31 bits,
/// and a zero byte after each byte of ones at most doubles that. The rest is
/// for the headers, which take 76 bytes on every measured file. The largest
/// measured tile has 434,368 bytes.
const MOST_TILE_BYTES: u64 = 8 * (TILE_SIDE as u64).pow(2) + 0x1_0000;

/// The mosaic of the raw data `raw` describes, read from `src`.
///
/// What is not sound inside the data is on the image as its damage:
///
/// - Where a tile's samples end, or a code is none of its table, no later
///   sample of that tile can be found. Its other samples of the image stay
///   zero, and are counted as missing. So are all those of a tile whose
///   headers do not hold together.
/// - A sample above 14 bits is limited to them, and counted as out of range.
///
/// What a tile holds past the image is not counted, and nothing is read of
/// it below the image's last row.
///
/// # Errors
///
/// - `Unsupported` when the tiles are not of [`TILE_SIDE`], and when the
///   headers of one hold together and say anything else than those of the
///   measured files ([`is_measured`]);
/// - `Malformed` when there are not as many tiles as the size takes, when
///   they are too short to hold a bit for each sample, and as for
///   [`Strips::read_tiles`], [`Strips::check_overlap`] and [`pattern::read`];
/// - `LimitExceeded`, before anything is allocated, when the samples would
///   take more than [`Limits::max_raw_image_bytes`], and as for
///   [`Strips::read_tiles`];
/// - `Io` when the reader fails.
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    limits: &Limits,
) -> Result<Mosaic> {
    let pattern = pattern::read(src, raw)?;
    if [rules::TILE_WIDTH, rules::TILE_LENGTH].map(|side| raw.number(side)) != [Some(TILE_SIDE); 2]
    {
        return Err(unsupported(
            "compressed as lossless JPEG tiles that are not 512 by 512 samples",
        ));
    }
    let malformed = |message| Error::malformed(message, raw.ifd.offset());
    let tiles = Strips::read_tiles(src, raw)?;
    let grid = Size {
        width: raw.size.width.div_ceil(TILE_SIDE),
        height: raw.size.height.div_ceil(TILE_SIDE),
    };
    if tiles.iter().count() as u64 != grid.area() {
        return Err(malformed(
            "the raw data has not as many tiles as its width and height take",
        ));
    }
    tiles.check_overlap(src, raw)?;
    let count = raw.size.area();
    // No code is shorter than a bit. So the samples take at most 16 bytes of
    // memory for each byte of the file, whatever the directory declares.
    if count.div_ceil(8) > tiles.byte_len() {
        return Err(malformed(
            "the raw data is too short for its width and height",
        ));
    }
    let mut samples = sample_buffer(count, limits, tiles.first().offset)?;
    // The buffer has room for them all. What is not decoded stays zero.
    samples.resize(count as usize, 0);
    let width = raw.size.width as usize;
    let mut damage = Damage::default();
    let mut bytes = Vec::new();
    let mut tiles = tiles.iter();
    for rows in samples.chunks_mut(width.saturating_mul(TILE_SIDE as usize)) {
        for (left, tile) in (0..width).step_by(TILE_SIDE as usize).zip(&mut tiles) {
            src.read_into(tile.offset, tile.len.min(MOST_TILE_BYTES), &mut bytes)?;
            decode_tile(&bytes, tile, rows, width, left, &mut damage)?;
        }
    }
    let mosaic = Mosaic::new(raw.size, Samples::U16(samples), BIT_DEPTH, pattern)
        .map_err(contradiction(raw))?;
    match damage.report() {
        Some(damage) => mosaic.with_damage(damage).map_err(contradiction(raw)),
        None => Ok(mosaic),
    }
}

/// Decodes `bytes`, the first ones of `tile`, into the samples from the
/// column `left` on of `rows`, which are `width` samples long and at most as
/// many as a tile has. Counts in `damage` what is not sound.
///
/// # Errors
///
/// `Unsupported`, as for [`decode`].
fn decode_tile(
    bytes: &[u8],
    tile: Strip,
    rows: &mut [u16],
    width: usize,
    left: usize,
    damage: &mut Damage,
) -> Result<()> {
    let columns = (width - left).min(TILE_SIDE as usize);
    let in_image = (columns * (rows.len() / width)) as u64;
    let another_form =
        || unsupported("compressed as lossless JPEG tiles of another form than the known one");
    let jpeg = match LosslessJpeg::parse(bytes) {
        Ok(jpeg) if is_measured(&jpeg.header) => jpeg,
        Ok(_) | Err(Refusal::AnotherKind) => return Err(another_form()),
        Err(Refusal::Broken(at)) => {
            damage.missing(in_image, tile.offset + at as u64);
            return Ok(());
        }
    };
    let Some(mut differences) = jpeg.differences() else {
        damage.missing(in_image, tile.offset);
        return Ok(());
    };
    // The first place of the row above, which a row's first place is told
    // from. The very first is told from the middle of the range (T.81
    // H.1.2.1).
    let mut above = [1_u16 << (BIT_DEPTH - 1); COMPONENTS];
    let mut decoded = 0;
    // The last pair is one row where the image has an odd height.
    for pair in rows.chunks_mut(2 * width) {
        let (upper, lower) = pair.split_at_mut(width);
        let upper = &mut upper[left..left + columns];
        let lower = lower.get_mut(left..left + columns).unwrap_or_default();
        let mut last = above;
        for place in 0..PLACES {
            for (component, last) in last.iter_mut().enumerate() {
                let Some(difference) = differences.next(component) else {
                    // None are, where only padding is left.
                    if decoded < in_image {
                        let offset = tile.offset + differences.position() as u64;
                        damage.missing(in_image - decoded, offset);
                    }
                    return Ok(());
                };
                *last = last.wrapping_add(difference);
                let row = if component < 2 {
                    &mut *upper
                } else {
                    &mut *lower
                };
                // Past the image, it only tells the next one.
                let Some(sample) = row.get_mut(2 * place + component % 2) else {
                    continue;
                };
                if *last > LARGEST {
                    damage.out_of_range(tile.offset + differences.position() as u64);
                }
                *sample = (*last).min(LARGEST);
                decoded += 1;
            }
            if place == 0 {
                above = last;
            }
        }
    }
    Ok(())
}

/// Whether `header` says what that of every tile of the measured files says,
/// in all that decides the samples: 256 by 256 places of four components, one
/// sample of each a place, of 14 bits, told from the one to its left.
fn is_measured(header: &Header) -> bool {
    let Header {
        precision,
        width,
        height,
        ref components,
        predictor,
        point_transform,
        restart_interval,
    } = *header;
    u32::from(precision) == BIT_DEPTH
        && [width, height].map(usize::from) == [PLACES; 2]
        && components.len() == COMPONENTS
        && components
            .iter()
            .all(|component| component.sampling == (1, 1))
        && predictor == 1
        && point_transform == 0
        && restart_interval == 0
}
