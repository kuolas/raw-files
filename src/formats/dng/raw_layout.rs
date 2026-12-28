// SPDX-License-Identifier: GPL-3.0-or-later

//! How a DNG lays its raw samples out, by the tags of its raw directory
//! (`docs/formats/dng/raw-data.md`, section 1).
//!
//! The specification gives each layout its tags, so nothing is told by the
//! size of the data, nor by the camera.

use std::io::{Read, Seek};
use std::ops::RangeInclusive;

use super::{JPEG, LOSSY_JPEG};
use crate::containers::tiff::{FieldType, First, Held, Rule, tags};
use crate::error::Result;
use crate::formats::preview_finder::{CFA, LINEAR_RAW};
use crate::formats::raw_decoder::{Layout, RawDirectory, UNCOMPRESSED, rules};
use crate::io::Source;

/// The Compression of JPEG XL.
const JPEG_XL: u32 = 52546;

/// The SampleFormat of whole numbers without a sign, as when the tag is missing.
const UNSIGNED: u32 = 1;

/// The SampleFormat of floating-point numbers.
const FLOATING_POINT: u32 = 3;

/// The bits a sample may have. The specification has 8 to 32, and the crate
/// decodes those that fit in 16.
const BITS: RangeInclusive<u32> = 8..=16;

/// One unsigned number, a SHORT or a LONG.
const NUMBER: &[FieldType] = &[FieldType::Short, FieldType::Long];

/// How the numbers of the samples are written, of the first sample of a pixel.
const SAMPLE_FORMAT: Rule<First<u32>> = Rule::new(tags::SAMPLE_FORMAT, NUMBER);

/// The bits of the first sample of a pixel.
const BITS_PER_SAMPLE: Rule<First<u32>> = Rule::new(tags::BITS_PER_SAMPLE, NUMBER);

/// The tags that put the samples in another order than row by row. Every one is 1
/// where it does not, and where it is missing.
const ROW_INTERLEAVE_FACTOR: Held<[u32; 1]> = Held::new(tags::ROW_INTERLEAVE_FACTOR, NUMBER);
const COLUMN_INTERLEAVE_FACTOR: Held<[u32; 1]> = Held::new(tags::COLUMN_INTERLEAVE_FACTOR, NUMBER);
const SUB_TILE_BLOCK_SIZE: Rule<[u32; 2]> = Rule::new(tags::SUB_TILE_BLOCK_SIZE, NUMBER);

/// Whether the places of the pattern are in a rectangular grid, 1, or in a
/// staggered one. It is 1 where the tag is missing.
const CFA_LAYOUT: Held<[u32; 1]> = Held::new(tags::CFA_LAYOUT, NUMBER);

/// The layout of the raw data that `raw` describes.
///
/// Whether a JPEG is a lossless one is in its own header, which its decoder
/// reads.
///
/// # Errors
///
/// `Io` when the reader of `src` fails.
pub(in crate::formats) fn layout<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
) -> Result<Layout> {
    let compression = raw.number(rules::COMPRESSION);
    match compression {
        Some(LOSSY_JPEG) => return Ok(Layout::DngLossyJpeg),
        Some(JPEG_XL) => return Ok(Layout::DngJpegXl),
        _ => {}
    }
    // Whether the directory has the tag, sound or not.
    let records = |tag| raw.ifd.entry(tag).is_some() || raw.ifd.has_only_invalid(tag);
    if records(SAMPLE_FORMAT.tag()) {
        match raw.ifd.get(src, SAMPLE_FORMAT)? {
            Some(UNSIGNED) => {}
            Some(FLOATING_POINT) => return Ok(Layout::DngFloatingPoint),
            _ => return Ok(Layout::Unknown),
        }
    }
    let bits = raw.ifd.get(src, BITS_PER_SAMPLE)?;
    if bits.is_some_and(|bits| !BITS.contains(&bits)) {
        return Ok(Layout::DngOtherDepth);
    }
    let photometric = raw.number(rules::PHOTOMETRIC_INTERPRETATION);
    let known = matches!(compression, Some(UNCOMPRESSED | JPEG));
    if photometric == Some(LINEAR_RAW) && known {
        return Ok(Layout::DngLinearRaw);
    }
    let samples = if records(rules::SAMPLES_PER_PIXEL.tag()) {
        raw.number(rules::SAMPLES_PER_PIXEL)
    } else {
        // TIFF 6.0's default.
        Some(1)
    };
    if photometric != Some(CFA) || samples != Some(1) || bits.is_none() {
        return Ok(Layout::Unknown);
    }
    // One that cannot be read may say anything.
    let interleaved = [ROW_INTERLEAVE_FACTOR, COLUMN_INTERLEAVE_FACTOR]
        .into_iter()
        .any(|factor| records(factor.tag()) && raw.number(factor) != Some(1));
    let in_blocks = records(SUB_TILE_BLOCK_SIZE.tag())
        && raw.ifd.get(src, SUB_TILE_BLOCK_SIZE)? != Some([1, 1]);
    let staggered = records(CFA_LAYOUT.tag()) && raw.number(CFA_LAYOUT) != Some(1);
    Ok(match compression {
        Some(UNCOMPRESSED | JPEG) if interleaved || in_blocks => Layout::DngReordered,
        Some(UNCOMPRESSED | JPEG) if staggered => Layout::DngStaggered,
        Some(UNCOMPRESSED) => Layout::DngUncompressedMosaic,
        Some(JPEG) => Layout::DngLosslessMosaic,
        _ => Layout::Unknown,
    })
}
