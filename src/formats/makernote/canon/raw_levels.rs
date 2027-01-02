// SPDX-License-Identifier: GPL-3.0-or-later

//! What the Canon MakerNote records that develops the raw data of a CR2: the black level
//! and a white level. Read for the decoder of the raw data, when the raw data is read and
//! never at open.
//!
//! - **The black level** is ColorData's ([`color_data`](super::color_data)), in up to two
//!   ways: one number for each color, and an average. The samples no longer have the
//!   differences between the colors. So one number is to be subtracted everywhere: the
//!   average, or where the record has none the mean of the four.
//! - **The white level** is the higher of the two that ColorData records. It is given as
//!   recorded alone. On most files the samples clip above it, on an EOS 50D below it, and on
//!   compacts of 12 bits it is no number of their scale.
//!
//! A Dual Pixel RAW file records them once. They fit its second raw image as they fit the
//! first.
//!
//! Nothing here is an error but a failure of the reader. A record that is missing,
//! damaged or of an unknown layout costs only its own values, and the image goes without
//! them.
//!
//! The CR2 notes say what the files showed (`docs/formats/cr2/raw-data.md`, sections 5
//! to 7).

use std::io::{Read, Seek};

use super::block::MakerNote;
use super::color_data::ColorData;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::geometry::Size;
use crate::io::Source;
use crate::raw_image::black_levels::BlackLevels;
use crate::raw_image::cfa_pattern::{CfaColor, CfaPattern};
use crate::raw_image::mosaic::Mosaic;

/// The tile of a black level for each color, which is that of the pattern.
const TILE: Size = Size {
    width: 2,
    height: 2,
};

/// The tile of a black level that is one number for the whole grid.
const ONE_LEVEL: Size = Size {
    width: 1,
    height: 1,
};

impl MakerNote {
    /// Sets the levels of `mosaic`, the raw data of this MakerNote's CR2, as
    /// [`set_levels`] reads them.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(in crate::formats) fn set_levels<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        mosaic: &mut Mosaic,
    ) -> Result<()> {
        set_levels(src, self.ifd(), mosaic)
    }
}

/// Sets the levels of `mosaic`, the raw data of the CR2 whose MakerNote is `ifd`, that the
/// MakerNote records, read from `src`.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn set_levels<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    mosaic: &mut Mosaic,
) -> Result<()> {
    if let Some(color_data) = ColorData::read(src, ifd)? {
        if let Some(levels) = recorded_black_levels(&color_data, mosaic.pattern()) {
            mosaic.set_recorded_black_levels(levels);
        }
        if let Some(levels) = black_level(&color_data, mosaic.bit_depth()) {
            mosaic.set_black_levels(levels);
        }
        if let Some(level) = color_data.specular_white {
            // The one refusal is of zero, which is no level.
            let _ = mosaic.set_recorded_white_level(f32::from(level));
        }
    }
    Ok(())
}

/// The black level as `color_data` records it, for samples behind `pattern`: that of each
/// color at its places, or the average where it is recorded alone.
fn recorded_black_levels(color_data: &ColorData, pattern: &CfaPattern) -> Option<BlackLevels> {
    let Some([red, green_by_red, green_by_blue, blue]) = color_data.black_by_color else {
        let average = f32::from(color_data.average_black?);
        return BlackLevels::new(ONE_LEVEL, &[average]).ok();
    };
    let levels = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(x, y)| {
        let level = match pattern.color_at(x, y) {
            CfaColor::Red => red,
            CfaColor::Blue => blue,
            _ if pattern.color_at(x + 1, y) == CfaColor::Red => green_by_red,
            _ => green_by_blue,
        };
        f32::from(level)
    });
    BlackLevels::new(TILE, &levels).ok()
}

/// The black level to develop samples of `bit_depth` bits with, one number for the whole
/// grid: the average that `color_data` records, or the mean of the four where it has none.
/// `None` when it is above every such sample.
fn black_level(color_data: &ColorData, bit_depth: u32) -> Option<BlackLevels> {
    let recorded = match (color_data.average_black, color_data.black_by_color) {
        (Some(average), _) => f32::from(average),
        (None, Some(levels)) => levels.map(f32::from).iter().sum::<f32>() / 4.0,
        (None, None) => return None,
    };
    let scale = match bit_depth {
        12 if color_data.in_units_of_14_bits => 0.25,
        _ => 1.0,
    };
    let level = recorded * scale;
    let highest = f32::from(u16::MAX >> u16::BITS.saturating_sub(bit_depth));
    if level > highest {
        return None;
    }
    BlackLevels::new(ONE_LEVEL, &[level]).ok()
}

#[cfg(test)]
mod tests;
