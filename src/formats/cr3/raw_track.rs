// SPDX-License-Identifier: GPL-3.0-or-later

//! The full-size raw image of a CR3: its size, and how it is compressed.
//!
//! It is the third track of every measured file. The second holds a small copy
//! of it, and the fifth, where there is one, the second image of Dual Pixel RAW.
//! None of the others stands in for a damaged one (ADR011).
//!
//! The samples are in CRX, a compression of Canon's own, which is not decoded.
//! So [`RawTrack`] gives the raw frame, and refuses to read it by the name of
//! that compression (ADR026).
//!
//! What the boxes of the track say is in the CR3 notes
//! (`docs/formats/cr3/raw-data.md`, sections 1 and 2).

use std::io::{Read, Seek};

use super::tracks::{description, tracks, u8_in, u32_in};
use crate::box_types::canon;
use crate::error::{Error, Result};
use crate::file_box::FileBox;
use crate::formats::raw_decoder::{foreign_frame, unsupported};
use crate::geometry::Size;
use crate::io::Source;
use crate::metadata::camera_settings::image_quality::RawCompression;
use crate::raw_frame::RawFrame;

/// Which of the tracks holds the full-size raw image, counted from 0.
const FULL_SIZE: usize = 2;

/// Where the payload of `CMP1` gives the width of the raw image, in 32 bits.
const WIDTH_AT: u64 = 8;

/// Where it gives the height.
const HEIGHT_AT: u64 = 12;

/// Where a byte gives the number of wavelet levels: 0 or 3 on every measured
/// file.
const LEVELS_AT: u64 = 26;

/// What a CR3 says of its full-size raw image.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RawTrack {
    /// The one raw frame. `None` when the track gives no sound size.
    frame: Option<RawFrame>,
    /// Whether the compression loses anything, by its wavelet levels: a RAW file
    /// has none and loses nothing, and a C-RAW file has three. `None` for another
    /// number, and when there is no raw frame.
    compression: Option<RawCompression>,
}

impl RawTrack {
    /// What the file whose boxes are `boxes`, and whose picture is `picture`, says
    /// of its full-size raw image.
    ///
    /// The size is that of `CMP1`, and not the description's, which is the
    /// picture's on some files. It has to hold the whole picture. Where it does
    /// not, or the size of the picture is not known, there is no raw frame.
    ///
    /// What ExifTool calls the version of `CMP1` is not read. The two that files
    /// show have the fields read here in the same places.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(super) fn read<R: Read + Seek>(
        src: &mut Source<R>,
        boxes: &[FileBox],
        picture: Option<Size>,
    ) -> Result<Self> {
        let unknown = Self {
            frame: None,
            compression: None,
        };
        let coding = tracks(boxes)
            .nth(FULL_SIZE)
            .and_then(description)
            .filter(|coded| coded.box_type() == canon::CRAW)
            .and_then(|coded| coded.first_child(canon::CMP1));
        let (Some(coding), Some(picture)) = (coding, picture) else {
            return Ok(unknown);
        };
        let (Some(width), Some(height)) = (
            u32_in(src, coding, WIDTH_AT)?,
            u32_in(src, coding, HEIGHT_AT)?,
        ) else {
            return Ok(unknown);
        };
        if width < picture.width || height < picture.height {
            return Ok(unknown);
        }
        let levels = u8_in(src, coding, LEVELS_AT)?;
        Ok(Self {
            frame: Some(RawFrame::new(Size { width, height }, None)),
            compression: match levels {
                Some(0) => Some(RawCompression::Lossless),
                Some(3) => Some(RawCompression::Lossy),
                _ => None,
            },
        })
    }

    /// The file's raw frames: one, or none when the track gives no sound size.
    pub(crate) fn frames(&self) -> &[RawFrame] {
        self.frame.as_slice()
    }

    /// Whether the compression loses anything, where the track says so.
    pub(super) fn compression(&self) -> Option<RawCompression> {
        self.compression
    }

    /// The error of reading the raw data, which is not decoded, whether or not
    /// the file lists its frame.
    pub(crate) fn undecoded(&self) -> Error {
        unsupported(match self.compression {
            Some(RawCompression::Lossless) => "lossless CRX, the compression of Canon's CR3 files",
            Some(RawCompression::Lossy) => "lossy CRX, the compression of Canon's CR3 files",
            _ => "CRX, the compression of Canon's CR3 files",
        })
    }

    /// The error of reading `frame`: [`undecoded`](Self::undecoded)'s for the raw
    /// frame of this file, and else that it is another file's.
    pub(crate) fn undecoded_frame(&self, frame: &RawFrame) -> Error {
        if self.frames().contains(frame) {
            self.undecoded()
        } else {
            foreign_frame()
        }
    }
}

#[cfg(test)]
mod tests;
