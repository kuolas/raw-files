// SPDX-License-Identifier: GPL-3.0-or-later

//! The curve of Sony's lossy compression, which gives the sample for each
//! code (`docs/formats/arw/raw-data.md`, "The 0x7010 tone curve").

use std::io::{Read, Seek};

use crate::containers::tiff::{FieldType, Rule};
use crate::error::{Error, Result};
use crate::formats::raw_decoder::{RawDirectory, unsupported};
use crate::io::Source;

/// SonyToneCurve: the curve's four knots. The place of each is a quarter of
/// its number, rounded down.
const TONE_CURVE: Rule<[u32; 4]> = Rule::new(0x7010, &[FieldType::Short]);

/// The largest code: codes have 11 bits.
pub(super) const LARGEST_CODE: u16 = (1 << 11) - 1;

/// The last place of the curve.
const END: u32 = 4095;

/// The sample for each code.
///
/// The curve has places from 0 to [`END`], two to a code, and starts at 0.
/// Its four knots cut it into five segments. The first rises by 1 a place,
/// and each later one twice as fast as the one before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::formats) struct Curve([u16; LARGEST_CODE as usize + 1]);

impl Curve {
    /// The curve of the raw data that `raw` describes, read from `src`.
    ///
    /// # Errors
    ///
    /// - `Unsupported` when the directory does not give the four knots;
    /// - `Malformed` when a knot lies before the one before it, or past the
    ///   curve's end;
    /// - `Io` when the reader fails.
    pub(in crate::formats) fn read<R: Read + Seek>(
        src: &mut Source<R>,
        raw: &RawDirectory,
    ) -> Result<Self> {
        let knots = raw.ifd.get(src, TONE_CURVE)?.ok_or_else(|| {
            unsupported("compressed in Sony's blocks by a curve the file does not give")
        })?;
        Self::through(knots.map(|knot| knot >> 2)).ok_or_else(|| {
            Error::malformed(
                "the knots of the raw data's curve do not follow one another",
                raw.ifd.offset(),
            )
        })
    }

    /// The curve with knots at the places `knots`. `None` when one lies
    /// before the one before it, or past [`END`]. Two can be at one place,
    /// or at the start, as the first is in the files of the NEX-3 and NEX-5.
    pub(in crate::formats) fn through(knots: [u32; 4]) -> Option<Self> {
        let [a, b, c, d] = knots;
        let ends = [a, b, c, d, END];
        if !ends.is_sorted() {
            return None;
        }
        let mut samples = [0; LARGEST_CODE as usize + 1];
        let (mut place, mut value, mut segment) = (0, 0_u32, 0);
        for sample in &mut samples {
            // At most 16 times `END`, which 16 bits hold.
            *sample = value as u16;
            for _ in 0..2 {
                // The last segment is never left: no sample is read past its
                // end.
                while segment < ends.len() - 1 && place >= ends[segment] {
                    segment += 1;
                }
                value += 1 << segment;
                place += 1;
            }
        }
        Some(Self(samples))
    }

    /// The sample for `code`, or for [`LARGEST_CODE`] when it is above it.
    #[inline]
    pub(super) fn sample(&self, code: u16) -> u16 {
        self.0[usize::from(code.min(LARGEST_CODE))]
    }

    /// The sample of the largest code, which no sample is above.
    pub(in crate::formats) fn largest(&self) -> u16 {
        self.sample(LARGEST_CODE)
    }

    /// How many bits hold any sample.
    pub(super) fn bit_depth(&self) -> u32 {
        u16::BITS - self.largest().leading_zeros()
    }

    /// What a camera that compresses `level`, a sample of its own, gets back
    /// from the curve: the largest sample not above it. `None` when it is
    /// above every sample.
    pub(in crate::formats) fn at_or_below(&self, level: f32) -> Option<u16> {
        if level > f32::from(self.largest()) {
            return None;
        }
        // The curve never falls.
        let above = self.0.partition_point(|&sample| f32::from(sample) <= level);
        self.0.get(above.checked_sub(1)?).copied()
    }
}

#[cfg(test)]
mod tests;
