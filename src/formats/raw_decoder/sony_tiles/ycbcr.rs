// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of Sony's lossless compressed medium and small raws, which the
//! camera already demosaiced (`docs/formats/arw/raw-data.md`, "M and S sizes:
//! YCbCr tiles").
//!
//! Each tile is a JPEG of three components: the luma, the blue chroma and the
//! red. Its samples come in units: two places of luma side by side, one line of
//! them or two, then the one sample of each chroma that goes with them.
//!
//! A sample is told from the one to its left, and the first of a row from the
//! row above, as T.81 has it. One prediction is Sony's own. Where a unit has
//! two lines, the first sample of its upper one is told from the upper line of
//! the unit above, and not from the line right above it.

use std::io::{Read, Seek};

use super::super::lossless_jpeg::{Differences, Header};
use super::super::strips::Strip;
use super::super::{Damage, RawDirectory, contradiction, sample_buffers, unsupported};
use super::{another_form, differences, most_bytes, tiles};
use crate::error::{Error, Result};
use crate::formats::arw::raw_layout::TILE_SIDE;
use crate::geometry::Size;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::plane::Plane;
use crate::raw_image::samples::Samples;
use crate::raw_image::ycbcr::{ChromaSubsampling, YCbCr};

/// The rules of the two tags of the raw directory that say how the chroma is
/// stored.
mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, Held, Rule};
    use crate::rational::Rational;

    /// How many places of luma go with one sample of chroma, across and down.
    pub(super) const SUBSAMPLING: Held<[u32; 2]> =
        Held::new(tags::Y_CB_CR_SUB_SAMPLING, &[FieldType::Short]);
    /// A pair for the luma and for each chroma. The first number of a pair is
    /// that of black, or of no color.
    pub(super) const REFERENCE_BLACK_WHITE: Rule<[Rational; 6]> =
        Rule::new(tags::REFERENCE_BLACK_WHITE, &[FieldType::Rational]);
}

/// The places of luma that a unit has side by side.
const ACROSS: usize = 2;

/// The width and the height of a tile, in places of luma.
const SIDE: usize = TILE_SIDE as usize;

/// The bits of a sample, and the largest that they hold. The JPEG says 16, but
/// no sample of the measured files is above 15, and the number of no color is
/// the middle of 15.
const BIT_DEPTH: u32 = 15;
const LARGEST: u16 = (1 << BIT_DEPTH) - 1;

/// The bits of a sample as the JPEG has them, which decide its predictions.
const PRECISION: u8 = 16;

/// The most bytes of a tile that are read. A tile has at most two samples a
/// place, one of them of luma. The largest measured one has 759,184.
const MOST_TILE_BYTES: u64 = most_bytes(2 * (TILE_SIDE as u64).pow(2));

/// The image of the raw data `raw` describes, read from `src`.
///
/// What is not sound inside the data is on the image as its damage, counted
/// over the three planes as [`mosaic`](super::mosaic) counts it.
///
/// # Errors
///
/// - `Unsupported` when the subsampling is not one of the two that files have;
/// - `Unsupported` when it halves an odd side of the luma;
/// - `Unsupported` when the headers of a tile hold together, and are not those
///   of the measured files ([`subsampling_of`]);
/// - `Malformed` when a tile has another subsampling than the directory says;
/// - `LimitExceeded`, before anything is allocated, when the three planes
///   together would take more than [`Limits::max_raw_image_bytes`];
/// - as for [`tiles`];
/// - `Io` when the reader fails.
pub(in crate::formats) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    limits: &Limits,
) -> Result<YCbCr> {
    let (subsampling, down) = match raw.ifd.held(rules::SUBSAMPLING) {
        Some([2, 1]) => (ChromaSubsampling::HalfWidth, 1),
        Some([2, 2]) => (ChromaSubsampling::HalfWidthAndHeight, 2),
        _ => {
            return Err(unsupported(
                "a YCbCr raw in lossless JPEG tiles, of a chroma subsampling other than \
                 4:2:2 and 4:2:0",
            ));
        }
    };
    let size = raw.size;
    if !size.width.is_multiple_of(ACROSS as u32) || !size.height.is_multiple_of(down) {
        return Err(unsupported(
            "a YCbCr raw of an odd width or height, which its chroma halves",
        ));
    }
    let chroma_size = Size {
        width: size.width / ACROSS as u32,
        height: size.height / down,
    };
    let counts = [size.area(), chroma_size.area(), chroma_size.area()];
    let total = counts.iter().fold(0, |sum: u64, &n| sum.saturating_add(n));
    let tiles = tiles(src, raw, total)?;
    let mut planes = sample_buffers(counts, limits, tiles.first().offset)?;
    for (samples, count) in planes.iter_mut().zip(counts) {
        // The buffer has room for them all. What is not decoded stays zero.
        samples.resize(count as usize, 0);
    }
    let [luma, blue, red] = &mut planes;
    let (width, down) = (size.width as usize, down as usize);
    let chroma_width = width / ACROSS;
    let chroma_rows = chroma_width.saturating_mul(SIDE / down);
    let mut damage = Damage::default();
    let mut bytes = Vec::new();
    let mut tiles = tiles.iter();
    for ((luma, blue), red) in luma
        .chunks_mut(width.saturating_mul(SIDE))
        .zip(blue.chunks_mut(chroma_rows))
        .zip(red.chunks_mut(chroma_rows))
    {
        for (left, tile) in (0..width).step_by(SIDE).zip(&mut tiles) {
            src.read_into(tile.offset, tile.len.min(MOST_TILE_BYTES), &mut bytes)?;
            let part = Part {
                luma: &mut *luma,
                chroma: [&mut *blue, &mut *red],
                width,
                left,
                down,
            };
            decode_tile(&bytes, tile, part, subsampling, &mut damage)?;
        }
    }
    let [luma, blue, red] = planes.map(Samples::U16);
    let contradiction = contradiction(raw);
    let mut image = Plane::new(size, luma)
        .and_then(|luma| {
            let [blue, red] = [blue, red].map(|samples| Plane::new(chroma_size, samples));
            YCbCr::new(luma, blue?, red?, subsampling, BIT_DEPTH)
        })
        .map_err(&contradiction)?;
    if let Some(zero) = chroma_zero(src, raw)? {
        image = image.with_chroma_zero(zero).map_err(&contradiction)?;
    }
    match damage.report() {
        Some(damage) => image.with_damage(damage).map_err(contradiction),
        None => Ok(image),
    }
}

/// The number of no color that ReferenceBlackWhite of `raw` gives. `None` when
/// it gives none, two that differ, or one that no sample can have.
///
/// # Errors
///
/// `Io` when the reader fails.
fn chroma_zero<R: Read + Seek>(src: &mut Source<R>, raw: &RawDirectory) -> Result<Option<f32>> {
    let recorded = raw.ifd.get(src, rules::REFERENCE_BLACK_WHITE)?;
    Ok(recorded.and_then(|[_, _, blue, _, red, _]| {
        let [blue, red] = [blue, red].map(|zero| zero.to_f64() as f32);
        (blue == red && blue <= f32::from(LARGEST)).then_some(blue)
    }))
}

/// The part of the image that a row of tiles gives, and where in it a tile is.
struct Part<'a> {
    /// The rows of luma, `width` samples long and at most as many as a tile
    /// has.
    luma: &'a mut [u16],
    /// The rows of the blue and of the red chroma that go with them, half as
    /// long.
    chroma: [&'a mut [u16]; 2],
    width: usize,
    /// The first column of the tile, in the luma.
    left: usize,
    /// How many lines of luma a unit has.
    down: usize,
}

impl Part<'_> {
    /// How many places of the image a row of the tile has.
    fn columns(&self) -> usize {
        (self.width - self.left).min(SIDE)
    }

    /// How many samples of the image the tile has, in the three planes.
    fn samples(&self) -> u64 {
        let luma = self.columns() * (self.luma.len() / self.width);
        (luma + 2 * (luma / (ACROSS * self.down))) as u64
    }
}

/// Decodes `bytes`, the first ones of `tile`, into `part` of an image of
/// `subsampling`. Counts in `damage` what is not sound.
///
/// # Errors
///
/// `Unsupported` and `Malformed`, as for [`decode`].
fn decode_tile(
    bytes: &[u8],
    tile: Strip,
    part: Part<'_>,
    subsampling: ChromaSubsampling,
    damage: &mut Damage,
) -> Result<()> {
    let in_image = part.samples();
    let check = |header: &Header| {
        if subsampling_of(header).ok_or_else(another_form)? == subsampling {
            return Ok(());
        }
        Err(Error::malformed(
            "a tile of the raw data has another chroma subsampling than its directory says",
            tile.offset,
        ))
    };
    let Some(mut differences) = differences(bytes, tile, in_image, damage, check)? else {
        return Ok(());
    };
    let decoded = decode_units(&mut differences, tile, part, damage);
    if decoded < in_image {
        let offset = tile.offset + differences.position() as u64;
        damage.missing(in_image - decoded, offset);
    }
    Ok(())
}

/// Puts the samples that `differences`, those of `tile`, give into `part`, up
/// to where they end, and says how many of them are the image's. Counts in
/// `damage` those out of range.
fn decode_units(
    differences: &mut Differences<'_>,
    tile: Strip,
    part: Part<'_>,
    damage: &mut Damage,
) -> u64 {
    let units = part.columns() / ACROSS;
    let Part {
        luma,
        chroma: [blue, red],
        width,
        left,
        down,
    } = part;
    let chroma_width = width / ACROSS;
    let chroma_left = left / ACROSS;
    let mut decoded = 0;
    // A sample past the image only tells the next one.
    let mut put = |place: Option<&mut u16>, sample: u16, position: usize| {
        let Some(place) = place else {
            return;
        };
        if sample > LARGEST {
            damage.out_of_range(tile.offset + position as u64);
        }
        *place = sample.min(LARGEST);
        decoded += 1;
    };
    // The first samples of the units above: that of the luma's upper line, and
    // one of each chroma. The very first are told from the middle of the range
    // (T.81 H.1.2.1).
    let mut above = [1_u16 << (PRECISION - 1); 3];
    for ((luma, blue), red) in luma
        .chunks_mut(down * width)
        .zip(blue.chunks_mut(chroma_width))
        .zip(red.chunks_mut(chroma_width))
    {
        let mut chroma = [blue, red].map(|row| &mut row[chroma_left..chroma_left + units]);
        // The last sample of each line of luma, then of each chroma.
        let mut lines = [above[0]; 2];
        let mut chroma_last = [above[1], above[2]];
        for unit in 0..SIDE / ACROSS {
            for line in 0..down {
                for column in 0..ACROSS {
                    let Some(difference) = differences.next(0) else {
                        return decoded;
                    };
                    let sample = lines[line].wrapping_add(difference);
                    lines[line] = sample;
                    if unit == 0 && line == 0 && column == 0 {
                        // It tells the first one of the lower line, and of the
                        // unit below.
                        lines[1] = sample;
                        above[0] = sample;
                    }
                    let at = line * width + left + unit * ACROSS + column;
                    let place = if unit < units { luma.get_mut(at) } else { None };
                    put(place, sample, differences.position());
                }
            }
            for (component, (row, last)) in chroma.iter_mut().zip(&mut chroma_last).enumerate() {
                let Some(difference) = differences.next(1 + component) else {
                    return decoded;
                };
                *last = last.wrapping_add(difference);
                if unit == 0 {
                    above[1 + component] = *last;
                }
                put(row.get_mut(unit), *last, differences.position());
            }
        }
    }
    decoded
}

/// The subsampling that `header` gives. `None` when it differs from that of the
/// measured files in anything that decides the samples. Theirs has a luma of 512
/// by 512 places and two chromas. They are of 16 bits, and told from the sample
/// to the left.
fn subsampling_of(header: &Header) -> Option<ChromaSubsampling> {
    let Header {
        precision,
        width,
        height,
        ref components,
        predictor,
        point_transform,
        restart_interval,
    } = *header;
    let measured = precision == PRECISION
        && [width, height].map(usize::from) == [SIDE; 2]
        && predictor == 1
        && point_transform == 0
        && restart_interval == 0;
    let [luma, blue, red] = &components[..] else {
        return None;
    };
    if !measured || [blue.sampling, red.sampling] != [(1, 1); 2] {
        return None;
    }
    match luma.sampling {
        (2, 1) => Some(ChromaSubsampling::HalfWidth),
        (2, 2) => Some(ChromaSubsampling::HalfWidthAndHeight),
        _ => None,
    }
}
