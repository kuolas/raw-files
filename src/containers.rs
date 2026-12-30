// SPDX-License-Identifier: GPL-3.0-or-later

//! The containers: file structures that several formats share.
//!
//! A container reads a structure and knows nothing of camera makers. The
//! TIFF container reads a TIFF file's directories, and the JPEG container
//! the marker segments of a JPEG stream, a JPEG file's or a preview's. The box
//! container reads the boxes of a file such as a Canon CR3.
//! [`photoshop`] reads Photoshop's image resources, the list in which
//! Photoshop and the editors after it keep the IIM block. A JPEG file holds
//! the list in its APP13 segments, and a TIFF-based file as the value of
//! IFD0's tag 0x8649. A format module, such as the NEF reader, decides what
//! the structure means.
//!
//! [`Structure::read`] tells a file's container by its first bytes. The
//! formats that container can hold are then asked whether the structure is
//! theirs.
//!
//! Each container is a file named for it, with its parts in the folder of
//! the same name beside it. A container that grows gains files there, and
//! never moves.

pub(crate) mod boxes;
pub(crate) mod jpeg;
pub(crate) mod photoshop;
pub(crate) mod tiff;

use std::io::{Read, Seek};

use self::boxes::{Boxes, Brand};
use self::jpeg::Segments;
use self::tiff::{Tree, walk_file};
use crate::error::{Error, Result};
use crate::file_box::FileBox;
use crate::io::Source;
use crate::limits::Limits;

/// The structure of a file, as the container its first bytes name reads
/// it: what the formats that container can hold are asked about.
#[derive(Debug)]
pub(crate) enum Structure {
    /// A TIFF structure: the file's IFDs, walked from its header at byte 0.
    Tiff(Tree),
    /// A JPEG file's marker segments, as `jpeg::segments` read them.
    Jpeg(Segments),
    /// The boxes of a file built from boxes, as `boxes::walk` read them.
    Boxes(Boxes),
}

impl Structure {
    /// Reads the structure of the file in `src`, by the container its first
    /// bytes name, under `limits`. `brands` are the kinds of file built from
    /// boxes that the formats read.
    ///
    /// - A file that starts with SOI and a marker, `FF D8 FF`, is a JPEG
    ///   file, and its segments are read. The JPEG container decides this:
    ///   [`jpeg::segments`] walks no file that starts otherwise.
    /// - A file that starts with a byte-order mark, `II` or `MM`, is walked
    ///   as a TIFF file from byte 0. What follows the mark is the TIFF
    ///   header's to judge, so a file that only looks like TIFF is refused
    ///   with the header's own reason.
    /// - A file whose first box is `ftyp` is built from boxes, and they are read
    ///   when its brand is one of `brands`. The box container decides this:
    ///   [`boxes::walk`] walks no file that starts otherwise.
    ///
    /// # Errors
    ///
    /// `UnknownFormat`, with no offset, when the file starts in none of these ways, a
    /// file shorter than 2 bytes included. For a file that starts with a
    /// byte-order mark, whatever [`walk_file`] returns. `Io` if the reader fails.
    pub(crate) fn read<R: Read + Seek>(
        src: &mut Source<R>,
        brands: &[Brand],
        limits: &Limits,
    ) -> Result<Self> {
        if let Some(segments) = jpeg::segments(src, limits)? {
            return Ok(Self::Jpeg(segments));
        }
        // Checked before reading, so that a file of 0 or 1 byte is of no
        // container rather than the `Malformed` of a read past the end.
        if src.len() >= 2 && matches!(src.bytes(0, 2)?.as_slice(), b"II" | b"MM") {
            return Ok(Self::Tiff(walk_file(src, limits)?));
        }
        if let Some(boxes) = boxes::walk(src, brands, limits)? {
            return Ok(Self::Boxes(boxes));
        }
        Err(Error::unknown_format(
            "the file does not start as a TIFF, a JPEG or a CR3 file does",
        ))
    }

    /// The boxes of the file itself, each with those inside it. Empty for a
    /// file that is not built from boxes.
    pub(crate) fn into_boxes(self) -> Vec<FileBox> {
        match self {
            Self::Boxes(boxes) => boxes.list,
            Self::Tiff(_) | Self::Jpeg(_) => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
