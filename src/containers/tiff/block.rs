// SPDX-License-Identifier: GPL-3.0-or-later

//! The block a TIFF structure is read in: where its offsets count from,
//! and which bytes of the file it may use.
//!
//! [`Block`] is the pair. [`Block::at`] is the one place where an offset
//! written in the file becomes a position in the file, and [`Block::fits`]
//! says whether a range of the file lies inside the bounds.

use std::ops::Range;

use crate::io::within;

/// Where the offsets of a TIFF structure count from, its base, and the
/// range of the file it may use, its bounds.
///
/// Every offset written inside the structure counts from the base, and
/// everything it points at, its IFDs and their values, must lie inside the
/// bounds. A TIFF file's own structure has base 0 and the whole file as
/// bounds ([`file`](Self::file)). A structure inside a file, such as a
/// JPEG file's Exif segment or a MakerNote, has a base of its own, most
/// often its TIFF header, and the segment or the MakerNote as bounds.
///
/// The base may lie outside the bounds: the offsets of a Sony MakerNote
/// count from the header of the TIFF structure that holds it
/// (`docs/formats/arw/container-and-previews.md`, section 1.5). An empty
/// or inverted range is a block that no byte fits in. The bounds may also
/// run past the end of the file: whoever reads inside them checks the file
/// as well.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Block {
    base: u64,
    bounds: Range<u64>,
}

impl Block {
    /// The block of a file's own TIFF structure, for a file of `len`
    /// bytes: base 0, and the whole file as bounds.
    pub(crate) fn file(len: u64) -> Self {
        Self::new(0, 0..len)
    }

    /// The block whose offsets count from `base` and whose bytes are
    /// `bounds`.
    pub(crate) fn new(base: u64, bounds: Range<u64>) -> Self {
        Self { base, bounds }
    }

    /// The position in the file that the offsets inside the block count
    /// from.
    pub(crate) fn base(&self) -> u64 {
        self.base
    }

    /// The range of the file the block may use.
    #[cfg(test)]
    pub(crate) fn bounds(&self) -> &Range<u64> {
        &self.bounds
    }

    /// The same block with its bounds cut at `len`, the end of a file of
    /// `len` bytes: what fits it lies inside both the bounds and the file.
    pub(crate) fn within_file(&self, len: u64) -> Self {
        Self::new(self.base, self.bounds.start..self.bounds.end.min(len))
    }

    /// Whether the `len` bytes at position `at` lie inside the bounds.
    ///
    /// A range whose end would pass the largest offset lies inside no
    /// bounds.
    pub(crate) fn fits(&self, at: u64, len: u64) -> bool {
        at >= self.bounds.start && within(at, len, self.bounds.end).is_some()
    }

    /// The position in the file of `offset`, an offset written inside the
    /// block: the base plus the offset; `None` if that would pass the
    /// largest offset. The position need not lie inside the bounds.
    pub(crate) fn at(&self, offset: u32) -> Option<u64> {
        self.base.checked_add(u64::from(offset))
    }
}

#[cfg(test)]
mod tests;
