// SPDX-License-Identifier: GPL-3.0-or-later

//! What the handle of a raw file keeps to read its raw data later, whatever
//! holds the data: the directories of a TIFF file, or a track of a CR3.
//!
//! The handle asks [`RawSource`] for the raw frames and for the raw data, and
//! need not know which of the two the file has.

use std::io::{Read, Seek};

use super::cr3::RawTrack;
use super::raw_decoder::RawDirectories;
use crate::error::Result;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_frame::RawFrame;
use crate::raw_image::RawImage;

/// Where a raw file holds its raw data, found when the file was opened.
#[derive(Debug)]
pub(crate) enum RawSource {
    /// In a file on TIFF, whose directories describe it.
    Directories(Box<RawDirectories>),
    /// In a track of a CR3.
    Track(RawTrack),
}

impl RawSource {
    /// The file's raw frames, the first of which is the one that
    /// [`Metadata::raw_size`](crate::Metadata::raw_size) gives the size of.
    pub(crate) fn frames(&self) -> &[RawFrame] {
        match self {
            Self::Directories(raw) => raw.frames(),
            Self::Track(raw) => raw.frames(),
        }
    }

    /// Decodes the first raw frame from `src`, the file this came from, within
    /// `limits`.
    ///
    /// # Errors
    ///
    /// - As for [`RawDirectories::read`];
    /// - `Unsupported` for a CR3, whose compression is not decoded.
    pub(crate) fn read<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        limits: &Limits,
    ) -> Result<RawImage> {
        match self {
            Self::Directories(raw) => raw.read(src, limits),
            Self::Track(raw) => Err(raw.undecoded()),
        }
    }

    /// Decodes `frame` from `src`, as [`read`](Self::read) does the first.
    ///
    /// # Errors
    ///
    /// - `Malformed` when no frame of this file is equal to `frame`;
    /// - as for [`read`](Self::read).
    pub(crate) fn read_frame<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        frame: &RawFrame,
        limits: &Limits,
    ) -> Result<RawImage> {
        match self {
            Self::Directories(raw) => raw.read_frame(src, frame, limits),
            Self::Track(raw) => Err(raw.undecoded_frame(frame)),
        }
    }
}
