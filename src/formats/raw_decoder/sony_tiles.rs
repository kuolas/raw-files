// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoders of Sony's lossless compressed raw data
//! (`docs/formats/arw/raw-data.md`, "Lossless compressed").
//!
//! The samples are in tiles of 512 by 512 places, listed in rows from the top.
//! Each tile is a lossless JPEG of its own
//! ([`lossless_jpeg`](super::lossless_jpeg)). No tile depends on another. So a
//! damaged one costs its own samples.
//!
//! The tiles at the right and at the bottom reach past the raw data. What
//! they hold there is no part of the image.
//!
//! [`mosaic`] decodes the raw data at its full size, and [`ycbcr`] the medium
//! and small raws. Here is what does not depend on what the samples are: the
//! list of the tiles, and the headers of one.

pub(super) mod mosaic;
pub(super) mod ycbcr;

use std::io::{Read, Seek};

use super::lossless_jpeg::{Differences, Header, LosslessJpeg, Refusal};
use super::strips::{Strip, Strips};
use super::{Damage, RawDirectory, rules, unsupported};
use crate::error::{Error, Result};
use crate::formats::arw::raw_layout::TILE_SIDE;
use crate::geometry::Size;
use crate::io::Source;

/// The most bytes of a tile of `samples` samples that are read. A sample takes
/// at most 31 bits, and a zero byte after each byte of ones at most doubles
/// that. The rest is for the headers, which take fewer than 200 bytes on every
/// measured file.
const fn most_bytes(samples: u64) -> u64 {
    8 * samples + 0x1_0000
}

/// The tiles of the raw data `raw` describes, whose image has `samples`
/// samples.
///
/// # Errors
///
/// - `Unsupported` when the tiles are not of [`TILE_SIDE`];
/// - `Malformed` when there are not as many tiles as the size takes, when
///   they are too short to hold a bit for each sample, and as for
///   [`Strips::read_tiles`] and [`Strips::check_overlap`];
/// - `LimitExceeded` as for [`Strips::read_tiles`];
/// - `Io` when the reader fails.
fn tiles<R: Read + Seek>(src: &mut Source<R>, raw: &RawDirectory, samples: u64) -> Result<Strips> {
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
    // No code is shorter than a bit. So the samples take at most 16 bytes of
    // memory for each byte of the file, whatever the directory declares.
    if samples.div_ceil(8) > tiles.byte_len() {
        return Err(malformed(
            "the raw data is too short for its width and height",
        ));
    }
    Ok(tiles)
}

/// The differences that `bytes`, the first ones of `tile`, hold, once `check`
/// has accepted the headers. `None` for a tile whose headers do not hold
/// together: its `in_image` samples of the image are counted in `damage` as
/// missing.
///
/// # Errors
///
/// `Unsupported` when the tile is a JPEG of another kind, and as for `check`.
fn differences<'a>(
    bytes: &'a [u8],
    tile: Strip,
    in_image: u64,
    damage: &mut Damage,
    check: impl FnOnce(&Header) -> Result<()>,
) -> Result<Option<Differences<'a>>> {
    let jpeg = match LosslessJpeg::parse(bytes) {
        Ok(jpeg) => jpeg,
        Err(Refusal::AnotherKind) => return Err(another_form()),
        Err(Refusal::Broken(at)) => {
            damage.missing(in_image, tile.offset + at as u64);
            return Ok(None);
        }
    };
    check(&jpeg.header)?;
    let differences = jpeg.differences();
    if differences.is_none() {
        damage.missing(in_image, tile.offset);
    }
    Ok(differences)
}

/// The error of a tile whose headers hold together and say anything else than
/// those of the measured files.
fn another_form() -> Error {
    unsupported("compressed as lossless JPEG tiles of another form than the known one")
}
