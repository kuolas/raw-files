// SPDX-License-Identifier: GPL-3.0-or-later

//! The levels and the white balance as shot of the raw data, from Canon's ColorData.
//!
//! ColorData is a list of 16-bit numbers. Its first is a version, and a version says at
//! which place each of the others is. The public CR2 files have 22 such layouts, and two
//! older ones without a version, which the length tells ([`places`]).
//!
//! The CR2 notes give the places, with the files that show each
//! (`docs/formats/cr2/raw-data.md`, section 5).

use std::io::{Read, Seek};

use super::rules;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;

/// What a ColorData says of the raw data, each number as it is recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ColorData {
    /// The levels of the white balance as shot: red, the two greens and blue, in this order
    /// whatever the pattern.
    pub(super) as_shot: [u16; 4],
    /// The black level that the record calls an average: four equal numbers on every
    /// file that has it, of which this is the first.
    pub(super) average_black: Option<u16>,
    /// The black level of each color: red, the green of red's rows, the green of blue's
    /// rows, and blue.
    pub(super) black_by_color: Option<[u16; 4]>,
    /// The higher of the two white levels, which ExifTool calls SpecularWhiteLevel. The
    /// lower one is not read.
    pub(super) specular_white: Option<u16>,
    /// Whether the black level counts in units of 14 bits, whatever the bits of a sample. It
    /// is on the scale of the samples in every other version.
    pub(super) in_units_of_14_bits: bool,
}

/// Where a layout of ColorData has what is read of it, counted in 16-bit numbers from 0.
/// Each is the place of the first of its numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Places {
    as_shot: usize,
    average_black: Option<usize>,
    black_by_color: Option<usize>,
    specular_white: Option<usize>,
}

/// The one version whose black level counts in units of 14 bits on files of 12-bit samples: those
/// of the EOS 1000D, under its three names.
const VERSION_OF_14_BITS: i16 = 5;

/// The places of the ColorData of `len` numbers whose first is `version`, which is stored
/// as `bytes` and not as SHORTs. Two lengths are of older bodies, whose first number is no
/// version and can be any.
///
/// `None` for every other record than those of the public CR2 files. Versions 16 and up
/// are documented too, for bodies that write CR3, and no CR2 holds one.
fn places(version: i16, len: usize, bytes: bool) -> Option<Places> {
    let as_shot = match (bytes, len) {
        (false, 582) => 25,
        (false, 653) => 34,
        (false, _) => 63,
        (true, _) => 71,
    };
    let (average_black, black_by_color, specular_white) = match (bytes, version, len) {
        (false, _, 582 | 653) => (None, None, None),
        (false, 1, 796) => (None, Some(196), None),
        (false, 2, 674) | (false, 3, 692) => (Some(231), None, None),
        (false, 4, 702) | (false, 5, 1227) => (Some(231), Some(692), Some(697)),
        (false, 6, 1250) | (false, 7, 1251 | 1337 | 1338) => (Some(231), Some(715), Some(720)),
        (false, 9, 1346) => (Some(231), Some(719), Some(724)),
        (false, 10, 1273 | 1275) => (Some(251), Some(479), Some(484)),
        (false, 10, 1312 | 1313 | 1316) => (Some(276), Some(504), Some(509)),
        (false, 11, 1506) => (Some(276), Some(728), Some(733)),
        (false, 12, 1560) | (false, 13, 1592) | (false, 15, 1602) => {
            (Some(326), Some(778), Some(783))
        }
        (false, 14, 1353) => (Some(326), Some(556), Some(561)),
        (true, -3, 2560) => (None, Some(264), Some(662)),
        (true, -4, 2560) => (None, Some(333), Some(1386)),
        _ => return None,
    };
    Some(Places {
        as_shot,
        average_black,
        black_by_color,
        specular_white,
    })
}

impl ColorData {
    /// What the ColorData of the MakerNote `ifd` says, read from `src`. `None` when the
    /// tag is missing, and when it holds no known layout ([`places`]).
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(super) fn read<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<Self>> {
        if let Some(numbers) = ifd.get(src, rules::COLOR_DATA)? {
            // Each is a SHORT.
            let numbers: Vec<u16> = numbers.into_iter().map(|number| number as u16).collect();
            return Ok(Self::of(&numbers, false));
        }
        let Some(bytes) = ifd.get(src, rules::COLOR_DATA_BYTES)? else {
            return Ok(None);
        };
        let (numbers, _) = bytes.as_chunks();
        let numbers: Vec<u16> = numbers.iter().map(|&pair| ifd.order().u16(pair)).collect();
        Ok(Self::of(&numbers, true))
    }

    /// What the record of `numbers` says, which is stored as `bytes` and not as SHORTs.
    fn of(numbers: &[u16], bytes: bool) -> Option<Self> {
        let version = numbers.first()?.cast_signed();
        let places = places(version, numbers.len(), bytes)?;
        let number = |place: usize| numbers.get(place).copied();
        let four = |place: usize| numbers.get(place..)?.first_chunk().copied();
        Some(Self {
            as_shot: four(places.as_shot)?,
            average_black: places.average_black.and_then(number),
            black_by_color: places.black_by_color.and_then(four),
            specular_white: places.specular_white.and_then(number),
            in_units_of_14_bits: version == VERSION_OF_14_BITS,
        })
    }
}

#[cfg(test)]
mod tests;
