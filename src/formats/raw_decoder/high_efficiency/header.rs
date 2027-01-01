// SPDX-License-Identifier: GPL-3.0-or-later

//! The header of a High Efficiency stream
//! (`docs/formats/nef/high-efficiency.md`, section 3).

use std::io::{Read, Seek};
use std::ops::Range;

use super::layout::BANDS;
use crate::error::{Error, Result};
use crate::formats::raw_decoder::strips::Strip;
use crate::formats::raw_decoder::unsupported;
use crate::geometry::Size;
use crate::io::Source;

/// How many bytes the header takes. The first slice header follows it.
pub(super) const LEN: usize = 149;

/// Where the header holds the length of the stream, in four bytes.
const LENGTH: Range<usize> = 42..46;

/// Where it holds the width and then the height, in two bytes each.
const SIZE: Range<usize> = 50..54;

/// The header as every measured file has it, with zeros for the length, the
/// width and the height. Its segments are the start of the stream, the
/// capabilities, the picture header, the component table and the weights table.
#[rustfmt::skip]
const MEASURED: [u8; LEN] = [
    0xFF, 0x10, 0xFF, 0x50, 0x00, 0x22, 0x43, 0x4F, 0x4E, 0x54, 0x41, 0x43, 0x54, 0x5F, 0x49, 0x4E,
    0x54, 0x4F, 0x50, 0x49, 0x58, 0x5F, 0xEF, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x12, 0x00, 0x27, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x04, 0x04, 0x08, 0x12, 0x44, 0x10,
    0x51, 0x14, 0x50, 0x88, 0x70, 0x83, 0xF0, 0x15, 0x23, 0xD1, 0x49, 0xCD, 0x3F, 0x7F, 0x07, 0xFF,
    0x13, 0x00, 0x0E, 0x0E, 0x11, 0x51, 0x0E, 0x11, 0x51, 0x0E, 0x11, 0x00, 0x0E, 0x11, 0x51, 0xFF,
    0x14, 0x00, 0x34, 0x03, 0x02, 0x03, 0x13, 0x02, 0x09, 0x02, 0x16, 0x01, 0x0A, 0x01, 0x15, 0x02,
    0x05, 0x01, 0x03, 0x01, 0x11, 0x00, 0x01, 0x00, 0x07, 0x00, 0x0D, 0x00, 0x0B, 0x02, 0x06, 0x01,
    0x04, 0x01, 0x10, 0x00, 0x00, 0x00, 0x08, 0x00, 0x0E, 0x01, 0x14, 0x00, 0x12, 0x00, 0x0F, 0x00,
    0x17, 0x00, 0x0C, 0x00, 0x18,
];

/// Where the pairs of the weights table start.
const WEIGHTS_START: usize = 99;

/// What the weights table says of a band. Both decide its truncation position.
#[derive(Clone, Copy, Debug)]
pub(super) struct Weight {
    pub(super) gain: u8,
    /// The bands of the lowest priorities are refined first.
    pub(super) priority: u8,
}

/// The weight of each band, as [`MEASURED`] has it.
pub(super) const WEIGHTS: [Weight; BANDS] = {
    let mut weights = [Weight {
        gain: 0,
        priority: 0,
    }; BANDS];
    let mut band = 0;
    while band < BANDS {
        let at = WEIGHTS_START + 2 * band;
        weights[band] = Weight {
            gain: MEASURED[at],
            priority: MEASURED[at + 1],
        };
        band += 1;
    }
    weights
};

// The pairs end with the header.
const _: () = assert!(WEIGHTS_START + 2 * BANDS == LEN);

/// Checks the header of the stream in `strip`, which lies inside the file, read
/// from `src`. The raw directory says that the image is of `size`.
///
/// # Errors
///
/// - `Unsupported` when a byte differs from the measured header, but for the
///   length and the size. No file says what another value would mean;
/// - `Malformed` when the strip ends inside the header, at its end; when the
///   stated length is not the strip's, or the stated size not the directory's,
///   at the number;
/// - `Io` when the reader fails.
pub(super) fn check<R: Read + Seek>(src: &mut Source<R>, strip: Strip, size: Size) -> Result<()> {
    let bytes = src.bytes(strip.offset, strip.len.min(LEN as u64))?;
    let is_measured = (0..)
        .zip(bytes.iter().zip(&MEASURED))
        .all(|(at, (is, was))| is == was || LENGTH.contains(&at) || SIZE.contains(&at));
    if !is_measured {
        return Err(unsupported(
            "compressed as High Efficiency with a header that raw-files does not know",
        ));
    }
    let Some(header) = bytes.first_chunk::<LEN>() else {
        return Err(Error::malformed(
            "the raw data ends inside its header",
            strip.offset + strip.len,
        ));
    };
    let number = |at: usize| u32::from(header[at]) << 8 | u32::from(header[at + 1]);
    let [length, width] = [LENGTH.start, SIZE.start];
    if u64::from(number(length) << 16 | number(length + 2)) != strip.len {
        return Err(Error::malformed(
            "the raw data states another length than its strip has",
            strip.offset + length as u64,
        ));
    }
    let stated = Size {
        width: number(width),
        height: number(width + 2),
    };
    if stated != size {
        return Err(Error::malformed(
            "the raw data states another size than its directory does",
            strip.offset + width as u64,
        ));
    }
    Ok(())
}
