// SPDX-License-Identifier: GPL-3.0-or-later

//! The containers: file structures that several formats share.
//!
//! A container reads a structure and knows nothing of camera makers. The
//! TIFF container reads a TIFF file's directories, and the JPEG container
//! the marker segments of a JPEG stream, a JPEG file's or a preview's.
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

pub(crate) mod jpeg;
pub(crate) mod photoshop;
pub(crate) mod tiff;

use std::io::{Read, Seek};

use self::jpeg::Segments;
use self::tiff::{Block, Tree, walk};
use crate::error::{Error, Result};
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
}

impl Structure {
    /// Reads the structure of the file in `src`, by the container its first
    /// bytes name, under `limits`.
    ///
    /// - A file that starts with SOI and a marker, `FF D8 FF`, is a JPEG
    ///   file, and its segments are read. The JPEG container decides this:
    ///   [`jpeg::segments`] walks no file that starts otherwise.
    /// - A file that starts with a byte-order mark, `II` or `MM`, is walked
    ///   as a TIFF file from byte 0. What follows the mark is the TIFF
    ///   header's to judge, so a file that only looks like TIFF is refused
    ///   with the header's own reason.
    ///
    /// # Errors
    ///
    /// `UnknownFormat`, with no offset, when the file starts neither way, a
    /// file shorter than 2 bytes included. For a file that starts with a
    /// byte-order mark, whatever [`walk`] returns. `Io` if the reader fails.
    pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, limits: &Limits) -> Result<Self> {
        if let Some(segments) = jpeg::segments(src, limits)? {
            return Ok(Self::Jpeg(segments));
        }
        // Checked before reading, so that a file of 0 or 1 byte is of no
        // container rather than the `Malformed` of a read past the end.
        if src.len() >= 2 && matches!(src.bytes(0, 2)?.as_slice(), b"II" | b"MM") {
            let tree = walk(src, &Block::file(src.len()), limits)?;
            return Ok(Self::Tiff(tree));
        }
        Err(Error::unknown_format(
            "the file does not start as a TIFF or a JPEG file does",
        ))
    }
}

#[cfg(test)]
mod tests;
