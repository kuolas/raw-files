// SPDX-License-Identifier: GPL-3.0-or-later

//! What a Sony file records that develops its raw data: the black and the
//! white level, and the gains of the white balance as shot. Read for the
//! decoder of the raw data, when the raw data is read and never at open.
//!
//! - **The black level and the gains** are in Sony's encrypted directory
//!   ([`encrypted_ifd`](super::encrypted_ifd)), of every body from the
//!   DSLR-A200 on and of the DSC-R1. Files from version 2.3.3 of Sony's
//!   format on hold a plain copy of both, which equals it on every file
//!   measured. So only the directory is read.
//! - **The white level** is the DNG standard's WhiteLevel, which the same
//!   later files hold in the directory of the raw data. The samples clip at
//!   it: on every uncompressed or lossless file with clipped highlights, many
//!   samples have that value and none is above it. Those of lossy compressed
//!   files clip where their curve puts it.
//! - **Sony's own WhiteLevel**, 0x787F in the encrypted directory, is not
//!   read. It is 15360 on every file, and no file's samples clip there:
//!   those above it still measure light.
//!
//! Nothing here is an error but a failure of the reader. A value that is
//! missing, damaged or out of range costs only itself, and the image goes
//! without it.
//!
//! The ARW notes give each tag, with the files that showed it
//! (`docs/formats/arw/raw-data.md`, "Levels, CFA, crop, white balance and
//! color").

use std::io::{Read, Seek};

use super::encrypted_ifd::{DecryptedIfd, EncryptedIfd};
use crate::containers::tiff::Ifd;
use crate::error::{Error, Result};
use crate::formats::raw_decoder::gains;
use crate::formats::raw_decoder::sony_blocks::curve::Curve;
use crate::geometry::Size;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::black_levels::BlackLevels;
use crate::raw_image::mosaic::Mosaic;

/// The rules of the tags read here. The first is of the directory of the raw
/// data, the others of the encrypted one, two for the DSC-R1 and two for
/// every other body.
mod rules {
    use crate::containers::tiff::{FieldType, Held, Rule};

    /// The DNG standard's WhiteLevel.
    pub(super) const WHITE_LEVEL: Held<[u32; 1]> = Held::new(0xC61D, &[FieldType::Short]);

    /// The black level of each place, in 14-bit units.
    pub(super) const BLACK_LEVEL: Rule<[u32; 4]> = Rule::new(0x7310, &[FieldType::Short]);
    /// The same on the DSC-R1. No file shows its order. The notes say why it
    /// is likely that of the places too.
    pub(super) const R1_BLACK_LEVEL: Rule<[u32; 4]> = Rule::new(0x7300, &[FieldType::Short]);

    /// The white balance as shot: red, two greens and blue.
    pub(super) const WB_RGGB_LEVELS: Rule<[i16; 4]> = Rule::new(0x7313, &[FieldType::SShort]);
    /// The same on the DSC-R1: green, red, blue and green.
    pub(super) const R1_WB_GRBG_LEVELS: Rule<[u32; 4]> = Rule::new(0x7303, &[FieldType::Short]);
}

/// The tile the four black levels fill, in rows from the top.
const TILE: Size = Size {
    width: 2,
    height: 2,
};

/// `mosaic`, the raw data that `raw` describes, with the levels and the gains
/// its file records. `encrypted` is where the file's encrypted directory is,
/// if it has one, which is read from `src` within `limits`. `curve` is the one
/// that gave the samples of compressed data.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn with_levels<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &Ifd,
    encrypted: Option<EncryptedIfd>,
    curve: Option<&Curve>,
    limits: &Limits,
    mut mosaic: Mosaic,
) -> Result<Mosaic> {
    // The mosaic refuses a white level of zero, and is lost with it.
    if let Some([recorded]) = raw.held(rules::WHITE_LEVEL).filter(|&[level]| level > 0) {
        // It is a SHORT, which an f32 holds exactly.
        let recorded = recorded as f32;
        let refused = |refused| Error::malformed(format!("{refused}"), raw.offset());
        mosaic = mosaic
            .with_recorded_white_level(recorded)
            .map_err(refused)?;
        if let Some(level) = white_level(recorded, mosaic.bit_depth(), curve) {
            mosaic = mosaic.with_white_level(level).map_err(refused)?;
        }
    }
    let Some(encrypted) = encrypted else {
        return Ok(mosaic);
    };
    let Some(mut directory) = encrypted.read(src, limits)? else {
        return Ok(mosaic);
    };
    if let Some(recorded) = black_levels(&mut directory)? {
        let recorded = recorded.map(|level| level as f32);
        if let Ok(levels) = BlackLevels::new(TILE, &recorded) {
            mosaic = mosaic.with_recorded_black_levels(levels);
        }
        if let Some(levels) = on_the_samples_scale(recorded, mosaic.bit_depth(), curve) {
            mosaic = mosaic.with_black_levels(levels);
        }
    }
    match white_balance(&mut directory)? {
        Some(levels) => gains::with_gains_over_green(mosaic, levels, raw.offset()),
        None => Ok(mosaic),
    }
}

/// The white level to develop samples of `bit_depth` bits with, when the file
/// records `recorded`: that number, for samples of 14 bits. `None` when it is
/// above every such sample.
///
/// Samples that `curve` gave clip at its sample for that level: 16372 for
/// both levels that files record, 16383 and 16380. The coding spreads some
/// clipped samples around it, by up to half a step of their block. `None`
/// when the level is above the whole curve, and when the curve puts it at
/// zero.
///
/// `None` at any other depth too: every other file whose samples were seen to
/// clip at the recorded level has 14-bit ones.
fn white_level(recorded: f32, bit_depth: u32, curve: Option<&Curve>) -> Option<f32> {
    if let Some(curve) = curve {
        let level = curve.at_or_below(recorded).filter(|&level| level > 0);
        return level.map(f32::from);
    }
    (bit_depth == 14 && recorded <= 16383.0).then_some(recorded)
}

/// The black levels `recorded` in the units of 14-bit samples, on the scale
/// of samples of `bit_depth` bits: the one place that says how a layout's
/// samples scale them. `None` when one is above every such sample, and at a
/// depth that no layout measured decodes to.
///
/// Samples that `curve` gave are in 14-bit units too, whatever their depth.
/// A black level is not moved to one of the curve's values, as a white level
/// is: no sample stops at it, and noise spreads them around it.
///
/// The depth is that of the samples as decoded, which can differ from the
/// file's BitsPerSample: uncompressed samples of 12 bits are stored on the
/// scale of 14, and packed ones on their own.
fn on_the_samples_scale(
    recorded: [f32; 4],
    bit_depth: u32,
    curve: Option<&Curve>,
) -> Option<BlackLevels> {
    let (scale, highest) = match (curve, bit_depth) {
        (Some(curve), _) => (1.0, f32::from(curve.largest())),
        (None, 14) => (1.0, 16383.0),
        (None, 12) => (0.25, 4095.0),
        (None, _) => return None,
    };
    let levels = recorded.map(|level| level * scale);
    if levels.iter().any(|&level| level > highest) {
        return None;
    }
    BlackLevels::new(TILE, &levels).ok()
}

/// The four black levels `directory` records, as it records them.
fn black_levels(directory: &mut DecryptedIfd) -> Result<Option<[u32; 4]>> {
    match directory.get(rules::BLACK_LEVEL)? {
        Some(levels) => Ok(Some(levels)),
        None => directory.get(rules::R1_BLACK_LEVEL),
    }
}

/// The white balance `directory` records: red, the first green and blue.
/// The two greens are equal on every file.
fn white_balance(directory: &mut DecryptedIfd) -> Result<Option<[f64; 3]>> {
    if let Some([red, green, _, blue]) = directory.get(rules::WB_RGGB_LEVELS)? {
        return Ok(Some([red, green, blue].map(f64::from)));
    }
    let levels = directory.get(rules::R1_WB_GRBG_LEVELS)?;
    Ok(levels.map(|[green, red, blue, _]| [red, green, blue].map(f64::from)))
}

#[cfg(test)]
mod tests;
