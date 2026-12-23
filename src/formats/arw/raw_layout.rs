// SPDX-License-Identifier: GPL-3.0-or-later

//! How an ARW file, or an SRF, SR2 or ARQ one, lays its raw samples out:
//! the table of the ARW notes (`docs/formats/arw/raw-data.md`, "Telling the
//! layouts apart").
//!
//! The directory's Compression comes first, and then the size of the data. The
//! layout of the first ARW files has no size of its own, so SonyRawFileType
//! tells it.
//! BitsPerSample decides nothing: a file of 14-bit samples can say 12, as
//! the notes measured.

use std::io::{Read, Seek};

use super::minolta_block;
use crate::containers::tiff::tags::{STRIP_OFFSETS, TILE_OFFSETS};
use crate::containers::tiff::{FieldType, Held, Ifd, Link, Rule};
use crate::error::Result;
use crate::formats::preview_finder::{CFA, YCBCR};
use crate::formats::raw_decoder::packed::Packing;
use crate::formats::raw_decoder::strips::Strips;
use crate::formats::raw_decoder::words::Words;
use crate::formats::raw_decoder::{Layout, RawDirectory, UNCOMPRESSED, rules};
use crate::formats::standard_tags::Candidate;
use crate::geometry::Size;
use crate::io::{ByteOrder, Source};

/// The Compression of lossless JPEG.
const JPEG: u32 = 7;

/// The Compression of ARW 6.0.
const ARW_6: u32 = 32766;

/// The Compression of three of Sony's layouts, which SonyRawFileType and the
/// size tell apart.
const SONY_COMPRESSED: u32 = 32767;

/// SonyRawFileType, which names the layout.
const RAW_FILE_TYPE: Held<[u32; 1]> = Held::new(0x7000, &[FieldType::Short]);

/// The SonyRawFileType of the layout of the first ARW files, on every measured
/// file that has a raw directory, and on no other.
const ARW_1: u32 = 3;

/// How many rows more than its raw directory says such a file stores.
const ROWS_MORE: u32 = 8;

/// The Model of the one camera that wrote SR2 files.
const DSC_R1: &str = "DSC-R1";

/// The width and the height of a tile of lossless JPEG, on every measured
/// file.
pub(in crate::formats) const TILE_SIDE: u32 = 512;

/// SonyRawImageSize: the width and the height of the raw data in lossless
/// tiles, without what the tiles hold past it.
const SONY_RAW_IMAGE_SIZE: Rule<[u32; 2]> = Rule::new(0x7038, &[FieldType::Long]);

/// The layout of the raw data that `raw` describes, read from `src`, in a
/// file whose Model is `model`.
///
/// The words of an SR2 file are big-endian in a little-endian file, and no
/// tag of the directory says so. Every other file's are little-endian. The
/// MakerNote's FileFormat names an SR2 too, but the Model is in IFD0, so a
/// damaged MakerNote does not cost the samples.
///
/// # Errors
///
/// As for [`Strips::read`], for a Compression whose layouts the size of the
/// data tells apart. The other layouts are told by the tags alone.
pub(in crate::formats) fn layout<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    model: Option<&str>,
) -> Result<Layout> {
    let photometric = raw.number(rules::PHOTOMETRIC_INTERPRETATION);
    let samples = samples_per_pixel(&raw.ifd);
    // An SRF file describes its raw data in IFD0, but not where it is.
    if raw.link == Link::Ifd0 && raw.ifd.entry(STRIP_OFFSETS).is_none() {
        return Ok(Layout::SonyEncrypted);
    }
    let by_size = match raw.number(rules::COMPRESSION) {
        Some(ARW_6) => return Ok(Layout::SonyArw6),
        Some(JPEG) => return Ok(lossless_tiles(&raw.ifd).unwrap_or(Layout::Unknown)),
        Some(UNCOMPRESSED) if samples == Some(4) => return Ok(Layout::SonyFourSamples),
        Some(compression @ (UNCOMPRESSED | SONY_COMPRESSED))
            if photometric == Some(CFA) && samples == Some(1) =>
        {
            compression
        }
        _ => return Ok(Layout::Unknown),
    };
    // Data of this layout can have any size, that of another layout too. And
    // compressed data whose length is wrong must not be read as it.
    if is_arw1(&raw.ifd) {
        return Ok(Layout::SonyArw1);
    }
    // Twice the bytes, so that 1.5 a sample is a whole number too. No sum
    // of a file's strips comes near half of a `u64`'s range.
    let twice = u128::from(Strips::read(src, raw)?.byte_len()) * 2;
    let area = u128::from(raw.size.area());
    Ok(if by_size == UNCOMPRESSED {
        if twice != area * 4 {
            Layout::Unknown
        } else if model == Some(DSC_R1) {
            Layout::Words(Words::of_14_bits(ByteOrder::Big))
        } else {
            Layout::Words(Words::of_14_bits(ByteOrder::Little))
        }
    } else if twice == area * 2 {
        Layout::SonyBlocks
    } else if twice == area * 3 {
        Layout::Packed(Packing::TwelveBits(ByteOrder::Little))
    } else {
        Layout::Unknown
    })
}

/// Whether the raw data `ifd` describes is laid out as in the first ARW files.
fn is_arw1(ifd: &Ifd) -> bool {
    ifd.held(rules::COMPRESSION) == Some([SONY_COMPRESSED])
        && ifd.held(RAW_FILE_TYPE) == Some([ARW_1])
}

/// How many samples a pixel of the image `ifd` describes has.
fn samples_per_pixel(ifd: &Ifd) -> Option<u32> {
    match ifd.entry(rules::SAMPLES_PER_PIXEL.tag()) {
        // TIFF 6.0's default.
        None => Some(1),
        Some(_) => ifd.held(rules::SAMPLES_PER_PIXEL).map(|[count]| count),
    }
}

/// The layout of the raw data `ifd` describes, when it is one of the two in
/// tiles of lossless JPEG.
fn lossless_tiles(ifd: &Ifd) -> Option<Layout> {
    let tiled = ifd.held(rules::COMPRESSION) == Some([JPEG]) && ifd.entry(TILE_OFFSETS).is_some();
    let photometric = ifd.held(rules::PHOTOMETRIC_INTERPRETATION);
    match (photometric, samples_per_pixel(ifd)) {
        (Some([CFA]), Some(1)) if tiled => Some(Layout::SonyLossless),
        (Some([YCBCR]), Some(3)) if tiled => Some(Layout::SonyLosslessYCbCr),
        _ => None,
    }
}

/// The size of the raw data that `candidate` describes. There always is one.
///
/// It is the IFD's ImageWidth and ImageLength, `stored`, but for two layouts:
///
/// - **Tiles of lossless JPEG.** Sony rounds the size of those up to whole
///   tiles, and gives the raw data's own in SonyRawImageSize. What the tiles
///   hold past it is no part of the raw data: a few columns close to copies of
///   the last two, and then zeros. The tag counts only when `stored` is its
///   size rounded up so, as on every measured file that has it.
/// - **That of the first ARW files.** Their data holds [`ROWS_MORE`] rows more
///   than ImageLength says, ordinary samples. The size of the sensor in
///   the block of the private directory ([`minolta_block`]) counts them. It
///   counts only when it is that much larger, as on every measured file.
///
/// [`minolta_block`]: super::minolta_block
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn raw_size<R: Read + Seek>(
    src: &mut Source<R>,
    candidate: Candidate<'_>,
) -> Result<Option<Size>> {
    let Candidate {
        ifd,
        stored,
        private,
        ..
    } = candidate;
    if is_arw1(ifd) {
        let block = match private {
            Some(private) => minolta_block::of_private(src, private)?,
            None => None,
        };
        let whole = stored.height.checked_add(ROWS_MORE).map(|height| Size {
            width: stored.width,
            height,
        });
        let sensor = block.map(|block| block.sensor);
        return Ok(sensor.filter(|_| sensor == whole).or(Some(stored)));
    }
    if lossless_tiles(ifd).is_none() {
        return Ok(Some(stored));
    }
    let Some([width, height]) = ifd.get(src, SONY_RAW_IMAGE_SIZE)? else {
        return Ok(Some(stored));
    };
    let in_tiles = |side: u32| side.checked_next_multiple_of(TILE_SIDE);
    let rounded = in_tiles(width) == Some(stored.width) && in_tiles(height) == Some(stored.height);
    Ok(Some(if rounded {
        Size { width, height }
    } else {
        stored
    }))
}
