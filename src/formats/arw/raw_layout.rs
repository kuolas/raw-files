// SPDX-License-Identifier: GPL-3.0-or-later

//! How an ARW file, or an SRF, SR2 or ARQ one, lays its raw samples out:
//! the table of the ARW notes (`docs/formats/arw/raw-data.md`, "Telling the
//! layouts apart").
//!
//! The directory's Compression comes first, and then the size of the data.
//! BitsPerSample decides nothing: a file of 14-bit samples can say 12, as
//! the notes measured.

use std::io::{Read, Seek};

use crate::containers::tiff::Link;
use crate::containers::tiff::tags::{STRIP_OFFSETS, TILE_OFFSETS};
use crate::error::Result;
use crate::formats::preview_finder::{CFA, YCBCR};
use crate::formats::raw_decoder::packed::Packing;
use crate::formats::raw_decoder::strips::Strips;
use crate::formats::raw_decoder::{Layout, RawDirectory, UNCOMPRESSED, rules};
use crate::io::{ByteOrder, Source};

/// The Compression of lossless JPEG.
const JPEG: u32 = 7;

/// The Compression of ARW 6.0.
const ARW_6: u32 = 32766;

/// The Compression of Sony's older layouts, which the size tells apart.
const SONY_COMPRESSED: u32 = 32767;

/// The Model of the one camera that wrote SR2 files.
const DSC_R1: &str = "DSC-R1";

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
    let samples = match raw.ifd.entry(rules::SAMPLES_PER_PIXEL.tag()) {
        // TIFF 6.0's default.
        None => Some(1),
        Some(_) => raw.number(rules::SAMPLES_PER_PIXEL),
    };
    // An SRF file describes its raw data in IFD0, but not where it is.
    if raw.link == Link::Ifd0 && raw.ifd.entry(STRIP_OFFSETS).is_none() {
        return Ok(Layout::SonyEncrypted);
    }
    let by_size = match raw.number(rules::COMPRESSION) {
        Some(ARW_6) => return Ok(Layout::SonyArw6),
        Some(JPEG) if raw.ifd.entry(TILE_OFFSETS).is_some() => {
            return Ok(match (photometric, samples) {
                (Some(CFA), Some(1)) => Layout::SonyLossless,
                (Some(YCBCR), Some(3)) => Layout::SonyLosslessYCbCr,
                _ => Layout::Unknown,
            });
        }
        Some(UNCOMPRESSED) if samples == Some(4) => return Ok(Layout::SonyFourSamples),
        Some(compression @ (UNCOMPRESSED | SONY_COMPRESSED))
            if photometric == Some(CFA) && samples == Some(1) =>
        {
            compression
        }
        _ => return Ok(Layout::Unknown),
    };
    // Twice the bytes, so that 1.5 a sample is a whole number too. No sum
    // of a file's strips comes near half of a `u64`'s range.
    let twice = u128::from(Strips::read(src, raw)?.byte_len()) * 2;
    let area = u128::from(raw.size.area());
    Ok(if by_size == UNCOMPRESSED {
        if twice != area * 4 {
            Layout::Unknown
        } else if model == Some(DSC_R1) {
            Layout::Words(ByteOrder::Big)
        } else {
            Layout::Words(ByteOrder::Little)
        }
    } else if twice == area * 2 {
        Layout::SonyBlocks
    } else if twice == area * 3 {
        Layout::Packed(Packing::TwelveBits(ByteOrder::Little))
    } else if twice == area * 4 {
        // The size of 16-bit words, which no file has under this
        // Compression.
        Layout::Unknown
    } else {
        Layout::SonyArw1
    })
}
