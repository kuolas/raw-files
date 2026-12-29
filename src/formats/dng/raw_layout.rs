// SPDX-License-Identifier: GPL-3.0-or-later

//! How a DNG lays its raw samples out, by the tags of its raw directory
//! (`docs/formats/dng/raw-data.md`, section 1).
//!
//! The specification gives each layout its tags, so nothing is told by the
//! size of the data, nor by the camera. The decoder of uncompressed samples
//! still refuses data so long that its rows may be padded.

use std::io::{Read, Seek};
use std::ops::RangeInclusive;

use super::{JPEG, LOSSY_JPEG};
use crate::containers::tiff::{FieldType, Held, Ifd, Rule, tags};
use crate::error::Result;
use crate::formats::preview_finder::{CFA, LINEAR_RAW};
use crate::formats::raw_decoder::dng_pieces::places::Order;
use crate::formats::raw_decoder::dng_pieces::{Coding, DngLayout, Kind};
use crate::formats::raw_decoder::{Layout, RawDirectory, UNCOMPRESSED, rules};
use crate::geometry::{Point, Size};
use crate::io::Source;
use crate::raw_image::cfa_layout::CfaLayout;

/// The Compression of VC-5 in the files of GoPro's cameras. The specification
/// has no such code.
const VC5: u32 = 9;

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

/// How the numbers of the samples are written, one for each sample of a pixel.
const SAMPLE_FORMAT: Rule<Vec<u32>> = Rule::new(tags::SAMPLE_FORMAT, NUMBER);

/// The bits of each sample of a pixel.
const BITS_PER_SAMPLE: Rule<Vec<u32>> = Rule::new(tags::BITS_PER_SAMPLE, NUMBER);

/// Whether the samples of a pixel lie together, or each color in a plane of its
/// own.
const PLANAR_CONFIGURATION: Held<[u32; 1]> = Held::new(tags::PLANAR_CONFIGURATION, NUMBER);
const TOGETHER: u32 = 1;
const IN_PLANES: u32 = 2;

/// The tags that put the samples in another order than row by row ([`Order`]).
/// Every one is 1 where it does not, and where it is missing.
const ROW_INTERLEAVE_FACTOR: Held<[u32; 1]> = Held::new(tags::ROW_INTERLEAVE_FACTOR, NUMBER);
const COLUMN_INTERLEAVE_FACTOR: Held<[u32; 1]> = Held::new(tags::COLUMN_INTERLEAVE_FACTOR, NUMBER);
const SUB_TILE_BLOCK_SIZE: Rule<[u32; 2]> = Rule::new(tags::SUB_TILE_BLOCK_SIZE, NUMBER);

/// How the places of the pattern lie ([`cfa_layout`]).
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
        Some(VC5) => return Ok(Layout::DngVc5),
        _ => {}
    }
    let records = |tag| raw.ifd.records(tag);
    if records(SAMPLE_FORMAT.tag()) {
        match one_number(src, raw, SAMPLE_FORMAT)? {
            Some(UNSIGNED) => {}
            Some(FLOATING_POINT) => return Ok(Layout::DngFloatingPoint),
            _ => return Ok(Layout::Unknown),
        }
    }
    let Some(bits) = bits_per_sample(src, raw)? else {
        return Ok(Layout::Unknown);
    };
    if !BITS.contains(&bits) {
        return Ok(Layout::DngOtherDepth);
    }
    let coding = match compression {
        Some(UNCOMPRESSED) => Coding::Uncompressed,
        Some(JPEG) => Coding::LosslessJpeg,
        _ => return Ok(Layout::Unknown),
    };
    // Each is 1 where the tag is missing, the default of TIFF 6.0 and of the DNG
    // specification. One that cannot be read may say anything.
    let number = |rule: Held<[u32; 1]>| {
        if records(rule.tag()) {
            raw.number(rule)
        } else {
            Some(1)
        }
    };
    let photometric = raw.number(rules::PHOTOMETRIC_INTERPRETATION);
    let kind = match (photometric, number(rules::SAMPLES_PER_PIXEL)) {
        (Some(CFA), Some(1)) => Kind::Mosaic,
        (Some(LINEAR_RAW), Some(1)) => Kind::Monochrome,
        (Some(LINEAR_RAW), Some(3)) => Kind::LinearRaw,
        _ => return Ok(Layout::Unknown),
    };
    // From any corner: a number that names no layout names none.
    if kind == Kind::Mosaic && cfa_layout(&raw.ifd, Point { x: 0, y: 0 }).is_none() {
        return Ok(Layout::Unknown);
    }
    let in_planes = match (kind, number(PLANAR_CONFIGURATION)) {
        // One plane is the same in either configuration.
        (Kind::Mosaic | Kind::Monochrome, _) | (_, Some(TOGETHER)) => false,
        (Kind::LinearRaw, Some(IN_PLANES)) => true,
        _ => return Ok(Layout::Unknown),
    };
    let [height, width] = if records(SUB_TILE_BLOCK_SIZE.tag()) {
        let sides = raw.ifd.get(src, SUB_TILE_BLOCK_SIZE)?;
        // Zero is no size, as for a tag that cannot be read.
        sides.unwrap_or_default()
    } else {
        [1, 1]
    };
    let block = Size { width, height };
    let fields = |factor| number(factor).filter(|&fields| fields > 0);
    let (Some(row_fields), Some(column_fields), 1..) = (
        fields(ROW_INTERLEAVE_FACTOR),
        fields(COLUMN_INTERLEAVE_FACTOR),
        block.area(),
    ) else {
        return Ok(Layout::Unknown);
    };
    let order = Order {
        row_fields,
        column_fields,
        block: Some(block).filter(|block| block.area() > 1),
        in_planes,
    };
    Ok(Layout::Dng(DngLayout {
        kind,
        coding,
        bits,
        order,
    }))
}

/// BitsPerSample of `raw`, when it gives the same number of bits for each sample
/// of a pixel.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn bits_per_sample<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
) -> Result<Option<u32>> {
    one_number(src, raw, BITS_PER_SAMPLE)
}

/// The number that the tag of `rule` in `raw` gives for each sample of a pixel,
/// when it gives the same one for them all. `None` when they differ, since no
/// public file has samples that differ in kind or depth, and when the tag is
/// missing or cannot be read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn one_number<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    rule: Rule<Vec<u32>>,
) -> Result<Option<u32>> {
    let numbers = raw.ifd.get(src, rule)?.unwrap_or_default();
    let first = numbers.first().copied();
    Ok(first.filter(|first| numbers.iter().all(|number| number == first)))
}

/// How the places of the pattern lie on the sensor, by the CFALayout of `ifd`,
/// whose active area starts at `corner` of the grid. Rectangular where the tag is
/// missing. `None` when it holds no number that the specification names, 1 to 9
/// (1.7.1.0, p. 26).
///
/// The specification numbers the rows and the columns that it calls even, and
/// does not say from where. raw-files counts them from the corner of the active
/// area, where the pattern starts too. Its [`CfaLayout`] counts from the corner
/// of the grid. Where an odd number of columns lies between the two, the columns
/// that are even from one are odd from the other. Odd columns that are shifted
/// down lie as even ones that are shifted up do. So the names change places in
/// pairs, and the same goes for the rows. No measured file has a staggered
/// layout.
pub(super) fn cfa_layout(ifd: &Ifd, corner: Point) -> Option<CfaLayout> {
    use CfaLayout::{
        Rectangular, StaggeredA, StaggeredB, StaggeredC, StaggeredD, StaggeredE, StaggeredF,
        StaggeredG, StaggeredH,
    };
    if !ifd.records(CFA_LAYOUT.tag()) {
        return Some(Rectangular);
    }
    let [number] = ifd.held(CFA_LAYOUT)?;
    let [other_columns, other_rows] = [corner.x, corner.y].map(|side| side % 2 == 1);
    // Each layout, and what it is with the columns, the rows or both exchanged.
    let [as_named, by_columns, by_rows, by_both] = match number {
        1 => [Rectangular; 4],
        2 => [StaggeredA, StaggeredB, StaggeredA, StaggeredB],
        3 => [StaggeredB, StaggeredA, StaggeredB, StaggeredA],
        4 => [StaggeredC, StaggeredC, StaggeredD, StaggeredD],
        5 => [StaggeredD, StaggeredD, StaggeredC, StaggeredC],
        6 => [StaggeredE, StaggeredF, StaggeredG, StaggeredH],
        7 => [StaggeredF, StaggeredE, StaggeredH, StaggeredG],
        8 => [StaggeredG, StaggeredH, StaggeredE, StaggeredF],
        9 => [StaggeredH, StaggeredG, StaggeredF, StaggeredE],
        _ => return None,
    };
    Some(match (other_columns, other_rows) {
        (false, false) => as_named,
        (true, false) => by_columns,
        (false, true) => by_rows,
        (true, true) => by_both,
    })
}
