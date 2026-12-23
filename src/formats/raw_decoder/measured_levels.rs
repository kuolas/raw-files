// SPDX-License-Identifier: GPL-3.0-or-later

//! The levels that raw-files measured on sample files, for the cameras whose
//! files record none.
//!
//! The notes on measured levels (`docs/formats/measured-levels.md`) give the
//! procedure, and each row's files. A row is of one body at one bit depth
//! and one compression, for the ISO settings its files have. A file that no
//! row covers gets no level: what its samples do was not measured.
//!
//! A row is chosen when the file is opened, by what its metadata says, and
//! used when its raw data is read. A level that the file records is never
//! replaced.

use std::ops::RangeInclusive;

use crate::geometry::Size;
use crate::metadata::Metadata;
use crate::metadata::camera_settings::image_quality::RawCompression;
use crate::raw_image::black_levels::BlackLevels;
use crate::raw_image::mosaic::Mosaic;
use crate::value_error::ValueError;

/// The levels of one body's files, on the scale of their samples.
#[derive(Debug, PartialEq)]
pub(super) struct MeasuredLevels {
    /// The camera's Model, as its files record it.
    recorded_model: &'static str,
    /// [`CameraSettings::raw_bit_depth`](crate::CameraSettings::raw_bit_depth).
    bit_depth: u32,
    /// [`CameraSettings::raw_compression`](crate::CameraSettings::raw_compression).
    compression: RawCompression,
    /// The lowest and the highest ISO of the files that clip.
    iso: RangeInclusive<u32>,
    /// The black level of every place. `None` for a body whose files record
    /// one.
    black_level: Option<f32>,
    /// The lowest value at which a color of a measured file clips.
    white_level: f32,
}

/// Every row, in the order of the notes' table.
const TABLE: [MeasuredLevels; 7] = [
    MeasuredLevels {
        recorded_model: "NIKON D300S",
        bit_depth: 14,
        compression: RawCompression::Lossless,
        iso: 200..=800,
        black_level: Some(0.0),
        white_level: 15226.0,
    },
    MeasuredLevels {
        recorded_model: "NIKON D3200",
        bit_depth: 12,
        compression: RawCompression::Lossy,
        iso: 100..=6400,
        black_level: Some(0.0),
        white_level: 3785.0,
    },
    MeasuredLevels {
        recorded_model: "NIKON D600",
        bit_depth: 14,
        compression: RawCompression::Lossless,
        iso: 100..=6400,
        black_level: Some(0.0),
        white_level: 15406.0,
    },
    MeasuredLevels {
        recorded_model: "NIKON D7100",
        bit_depth: 14,
        compression: RawCompression::Lossless,
        iso: 100..=3200,
        black_level: Some(0.0),
        white_level: 16383.0,
    },
    MeasuredLevels {
        recorded_model: "NIKON D7200",
        bit_depth: 14,
        compression: RawCompression::Lossless,
        iso: 100..=3200,
        black_level: None,
        white_level: 16383.0,
    },
    MeasuredLevels {
        recorded_model: "NIKON Z 9",
        bit_depth: 14,
        compression: RawCompression::Lossless,
        iso: 64..=25600,
        black_level: None,
        white_level: 16277.0,
    },
    MeasuredLevels {
        recorded_model: "ILCE-7M2",
        bit_depth: 14,
        compression: RawCompression::Uncompressed,
        iso: 64..=6400,
        black_level: None,
        white_level: 16383.0,
    },
];

impl MeasuredLevels {
    /// The row of a file whose metadata is `metadata`. `None` when no row
    /// covers it, or when the metadata lacks what tells the rows apart.
    pub(super) fn of(metadata: &Metadata) -> Option<&'static Self> {
        let model = metadata.camera.recorded_model()?;
        let settings = metadata.camera_settings();
        let (bit_depth, compression) = (settings.raw_bit_depth()?, settings.raw_compression()?);
        let iso = metadata.exposure.iso()?;
        TABLE.iter().find(|row| {
            row.recorded_model == model
                && row.bit_depth == bit_depth
                && row.compression == compression
                && row.iso.contains(&iso)
        })
    }

    /// `mosaic`, with each level of this row that its file does not record.
    /// A level the file records stays as it is, also where it gave none to
    /// develop with.
    ///
    /// # Errors
    ///
    /// None is known: each level of the table is one a mosaic takes.
    pub(super) fn complete(&self, mut mosaic: Mosaic) -> Result<Mosaic, ValueError> {
        if let Some(level) = self.black_level
            && mosaic.recorded_black_levels().is_none()
        {
            let everywhere = Size {
                width: 1,
                height: 1,
            };
            mosaic = mosaic.with_black_levels(BlackLevels::new(everywhere, &[level])?);
        }
        if mosaic.recorded_white_level().is_none() {
            mosaic = mosaic.with_white_level(self.white_level)?;
        }
        Ok(mosaic)
    }
}

#[cfg(test)]
mod tests;
