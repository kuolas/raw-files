// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of a CR2's mosaic (`docs/formats/cr2/raw-data.md`, sections 1 to 3).
//!
//! The stream is one lossless JPEG, whose rows [`rows`](super::super::lossless_jpeg::rows)
//! gives with the samples predicted. What is Canon's own is where they go: into the
//! [`Slices`], whatever width and height the JPEG says it has.

use std::io::{Read, Seek};

use super::super::lossless_jpeg::rows::{Buffers, Rows};
use super::super::lossless_jpeg::{Header, HighestCategory};
use super::super::strips::Strips;
use super::super::{Damage, RawDirectory, contradiction, pattern, sample_buffer, unsupported};
use super::Slices;
use crate::error::{Error, Result};
use crate::formats::cr2::raw_layout::refusal;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// The mosaic of the raw data `raw` describes, read from `src`. Its depth is the
/// precision of the JPEG.
///
/// What is not sound inside the data is on the image as its damage:
///
/// - Where the samples end, or a code is none of its table, no later sample can be
///   found. The others stay zero, and are counted as missing. They are those at the
///   right of the image, since it is filled by slices.
/// - A sample above the precision is limited to it, and counted as out of range.
///
/// # Errors
///
/// - `Unsupported` when the JPEG has another form than that of every measured file
///   ([`is_measured`]), and as for [`pattern::read_cr2`] and [`Slices::read`];
/// - `Malformed` when the JPEG holds more or fewer samples than the image, when the
///   strip is too short to hold a bit for each, and as for [`refusal`], [`Slices::read`]
///   and [`Strips::read`];
/// - `LimitExceeded`, before their memory is allocated, when the samples would take more
///   than [`Limits::max_raw_image_bytes`];
/// - `Io` when the reader fails.
pub(in crate::formats) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    limits: &Limits,
) -> Result<Mosaic> {
    let pattern = pattern::read_cr2(raw)?;
    let slices = Slices::read(src, raw, raw.size.width)?;
    let strip = Strips::read(src, raw)?.first();
    let mut buffers = Buffers::default();
    // No measured stream has a code of the highest category, which 14 bits never need.
    let mut rows = Rows::read(src, strip, HighestCategory::NoBits, &mut buffers)?
        .map_err(|refused| refusal(refused, strip))?;
    let header = rows.header();
    if !is_measured(header) {
        return Err(unsupported(
            "a CR2's, in lossless JPEG of another form than the known one",
        ));
    }
    let count = raw.size.area();
    let coded = u64::from(header.width) * u64::from(header.height);
    if coded * header.components.len() as u64 != count {
        return Err(Error::malformed(
            "the JPEG of the raw data holds another number of samples than the image",
            strip.offset,
        ));
    }
    // No code is shorter than a bit. So the samples take at most 16 bytes of memory for
    // each byte of the file, whatever the file declares.
    if count.div_ceil(8) > strip.len {
        return Err(Error::malformed(
            "the raw data is too short for its width and height",
            raw.ifd.offset(),
        ));
    }
    let bit_depth = u32::from(header.precision);
    let largest = u16::MAX >> (u16::BITS - bit_depth);
    let mut samples = sample_buffer(count, limits, strip.offset)?;
    // The buffer has room for them all. What is not decoded stays zero.
    samples.resize(count as usize, 0);
    let width = raw.size.width as usize;
    let mut places = slices.places(raw.size.height);
    let mut damage = Damage::default();
    let mut decoded = 0;
    while let Some(row) = rows.next()? {
        // How many samples of the row are above the largest, and which is the first.
        let mut above: (u64, usize) = (0, 0);
        let mut at = 0;
        while at < row.len()
            && let Some(run) = places.next(row.len() - at)
        {
            let start = run.row * width + run.column;
            let run = at..at + run.len;
            let places = &mut samples[start..start + run.len()];
            for ((at, &sample), place) in run.clone().zip(&row[run.clone()]).zip(places) {
                if sample > largest {
                    if above.0 == 0 {
                        above.1 = at;
                    }
                    above.0 += 1;
                }
                *place = sample.min(largest);
            }
            at = run.end;
        }
        decoded += at as u64;
        let (count, first) = above;
        if count > 0 {
            damage.several_out_of_range(count, || rows.position_in_row(first));
        }
    }
    if decoded < count {
        damage.missing(count - decoded, rows.position());
    }
    let mut mosaic = Mosaic::new(raw.size, Samples::U16(samples), bit_depth, pattern)
        .map_err(contradiction(raw))?;
    if let Some(damage) = damage.report() {
        mosaic.set_damage(damage).map_err(contradiction(raw))?;
    }
    Ok(mosaic)
}

/// Whether `header` says what that of every measured file says, in all that decides the
/// samples but for the shape, which the layout tells: each is told from the one to its
/// left, whole, and the prediction never starts again.
///
/// Another form is refused, though the standard describes it. No specification says that
/// a CR2 follows the standard, and its small raws depart from it in the prediction.
fn is_measured(header: &Header) -> bool {
    header.predictor == 1 && header.point_transform == 0 && header.restart_interval == 0
}
