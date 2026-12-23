// SPDX-License-Identifier: GPL-3.0-or-later

//! What the Nikon MakerNote records that develops the raw data: the black
//! level and the gains of the white balance as shot. Read for the decoder
//! of the raw data, when the raw data is read and never at open.
//!
//! - **The black level** is BlackLevel, four numbers in the units of 14-bit
//!   samples whatever the samples' depth. 34 of the measured bodies write
//!   it, every Z body among them. Later compact cameras record one number
//!   instead, in units of 12 bits ([`compact_color`]).
//! - **The gains** are 0x000C's, WB_RBLevels, which nearly every body
//!   writes in the clear. A few of the first DSLRs write none, and their
//!   gains are in ColorBalance. Seven compact cameras write none either, and
//!   six of them record the gains in a tag of their own ([`compact_color`]).
//!   Where a file's two records disagree, its own picture was made with
//!   0x000C's.
//! - **No tag** that raw-files knows of records a white level.
//!
//! Nothing here is an error but a failure of the reader. A tag that is
//! missing, damaged or out of range costs only its own value, and the image
//! goes without it.
//!
//! The NEF notes give each tag, with the files that showed it
//! (`docs/formats/nef/raw-data.md`, "Black level", and
//! `docs/formats/nef/makernote-and-metadata.md`, section 6).

use std::io::{Read, Seek};

use super::block::MakerNote;
use super::cipher::{Key, version};
use super::{COLOR_BALANCE, compact_color, rules};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::Cipher;
use crate::formats::raw_decoder::gains;
use crate::geometry::Size;
use crate::io::{ByteOrder, Source};
use crate::raw_image::black_levels::BlackLevels;
use crate::raw_image::mosaic::Mosaic;

/// The Model of the one body whose 0x000C does not hold the gains of its
/// raw data. The picture in its file was made with gains near 1, where
/// 0x000C gives 2.0 and 1.3.
const D1: &str = "NIKON D1";

/// The tile the four black levels fill, in rows from the top. Every file
/// that records them holds four equal ones, so none shows their order.
const TILE: Size = Size {
    width: 2,
    height: 2,
};

/// The tile of a black level that is one number for the whole grid.
const ONE_LEVEL: Size = Size {
    width: 1,
    height: 1,
};

/// The highest sample of 12 bits.
const HIGHEST_OF_12_BITS: u16 = 4095;

/// How much of ColorBalance holds the levels, at the versions read here.
const COLOR_BALANCE_HEAD: u32 = 80;

impl MakerNote {
    /// `mosaic`, the raw data of this MakerNote's file, with the black level
    /// and the gains it records, read from `src`. `key` is the key of the
    /// file's encrypted records, and `model` the camera's Model.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(in crate::formats) fn with_levels<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        key: Option<Key>,
        model: Option<&str>,
        mut mosaic: Mosaic,
    ) -> Result<Mosaic> {
        let Some(ifd) = self.tagged() else {
            return Ok(mosaic);
        };
        if let Some(recorded) = ifd.get(src, rules::BLACK_LEVEL)? {
            // Each is a SHORT, which an f32 holds exactly.
            let recorded = recorded.map(|level| level as f32);
            if let Ok(levels) = BlackLevels::new(TILE, &recorded) {
                mosaic = mosaic.with_recorded_black_levels(levels);
            }
            if let Some(levels) = on_the_samples_scale(recorded, mosaic.bit_depth()) {
                mosaic = mosaic.with_black_levels(levels);
            }
        }
        if let Some(recorded) = compact_color::black_level(src, ifd)?
            && let Ok(levels) = BlackLevels::new(ONE_LEVEL, &[f32::from(recorded)])
        {
            mosaic = mosaic.with_recorded_black_levels(levels);
            // No file that records one has samples of another depth.
            if mosaic.bit_depth() == 12 && recorded <= HIGHEST_OF_12_BITS {
                mosaic = mosaic.with_black_levels(levels);
            }
        }
        if model == Some(D1) {
            return Ok(mosaic);
        }
        match white_balance(src, ifd, key)? {
            Some(levels) => gains::with_gains_over_green(mosaic, levels, ifd.offset()),
            None => Ok(mosaic),
        }
    }
}

/// The black levels `recorded` in the units of 14-bit samples, on the scale
/// of samples of `bit_depth` bits. `None` when one is above every such
/// sample, and at a depth other than 12 and 14, which no file that records
/// the levels has.
fn on_the_samples_scale(recorded: [f32; 4], bit_depth: u32) -> Option<BlackLevels> {
    let (scale, highest) = match bit_depth {
        14 => (1.0, 16383.0),
        12 => (0.25, 4095.0),
        _ => return None,
    };
    let levels = recorded.map(|level| level * scale);
    if levels.iter().any(|&level| level > highest) {
        return None;
    }
    BlackLevels::new(TILE, &levels).ok()
}

/// The levels of the white balance as shot, red, green and blue: those of
/// 0x000C, else those of the record that holds them. No measured file has both a
/// compact camera's and ColorBalance.
///
/// # Errors
///
/// `Io` when the reader fails.
fn white_balance<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    key: Option<Key>,
) -> Result<Option<[f64; 3]>> {
    if let Some(levels) = ifd.get(src, rules::WB_RB_LEVELS)? {
        // The second green is 1/256 above the first on two Coolpix bodies,
        // and equal to it on every other file. The first is always 1.
        let [red, blue, green, _] = levels.map(|level| level.to_f64());
        return Ok(Some([red, green, blue]));
    }
    if let Some(levels) = compact_color::white_balance(src, ifd)? {
        return Ok(Some(levels));
    }
    let Some(mut record) = ifd.head(src, COLOR_BALANCE, COLOR_BALANCE_HEAD)? else {
        return Ok(None);
    };
    let Some(places) = version(&record).and_then(color_balance_places) else {
        return Ok(None);
    };
    if Cipher::Nikon(key)
        .decipher(COLOR_BALANCE, &mut record)
        .is_err()
    {
        return Ok(None);
    }
    let [red, green, blue] = places.map(|at| {
        let bytes = record.get(at..)?.first_chunk()?;
        Some(f64::from(ByteOrder::Big.u16(*bytes)))
    });
    Ok(match (red, green, blue) {
        (Some(red), Some(green), Some(blue)) => Some([red, green, blue]),
        _ => None,
    })
}

/// The bytes where ColorBalance of `version` holds red, the first green and
/// blue, each a 16-bit big-endian number. Every file shows that order, and
/// each of their MakerNotes is big-endian too. ExifTool's documentation says
/// that an editor can turn a MakerNote's order around and leave this record
/// as it was. No file measured is such (NEF notes, section 1, "Layout
/// details").
///
/// `None` for every version but the four of the bodies that write no 0x000C.
/// Their pictures confirm the places: the D100's, the D2H's, the D70's and
/// D70s's, and the D50's.
fn color_balance_places(version: u16) -> Option<[usize; 3]> {
    match version {
        100 => Some([72, 76, 74]),
        102 => Some([10, 12, 16]),
        103 => Some([20, 22, 24]),
        205 => Some([18, 20, 24]),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
