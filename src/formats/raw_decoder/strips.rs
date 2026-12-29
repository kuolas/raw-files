// SPDX-License-Identifier: GPL-3.0-or-later

//! Where raw data stored in strips or in tiles lies in the file.

use std::io::{Read, Seek};

use super::RawDirectory;
use crate::containers::tiff::tags::{
    STRIP_BYTE_COUNTS, STRIP_OFFSETS, TILE_BYTE_COUNTS, TILE_OFFSETS,
};
use crate::error::{Error, Result};
use crate::io::{Source, within};

/// What an error says of parts that take more bytes than the file has.
const OVERLAP: &str = "the parts of the raw data overlap: they take more bytes than the file has";

/// One strip or one tile: some of the raw data's bytes, in one piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Strip {
    /// Where its first byte is, from the start of the file.
    pub(crate) offset: u64,
    /// How many bytes it takes.
    pub(crate) len: u64,
}

/// The strips of raw data, in the order of their rows, or its tiles, in rows
/// from the top. There is at least one, and each lies inside the file.
///
/// Each strip has its own offset, and nothing says that they follow one
/// another in the file. Two may even overlap in a file made to attack the
/// reader, so their bytes together can be more than the file holds.
#[derive(Debug)]
pub(in crate::formats) struct Strips {
    strips: Vec<Strip>,
    len: u64,
}

impl Strips {
    /// The strips that the StripOffsets and StripByteCounts of `raw` give,
    /// each checked against the length of the file in `src`.
    ///
    /// RowsPerStrip is not read. It adds nothing to the byte counts, and
    /// files write one that is not their height: the Nikon 1 AW1's sample
    /// 1171 says 3,086 rows in one strip of 3,084.
    ///
    /// # Errors
    ///
    /// - `Malformed` when either list is missing, is not of whole numbers,
    ///   is empty or is not as long as the other, at the directory's
    ///   offset; and when a strip does not lie inside the file, at the
    ///   strip's; and when they take more bytes together than a `u64` counts;
    /// - `LimitExceeded` when a list is longer than the cap on one value;
    /// - `Io` when the reader fails.
    pub(in crate::formats) fn read<R: Read + Seek>(
        src: &mut Source<R>,
        raw: &RawDirectory,
    ) -> Result<Self> {
        Self::read_lists(src, raw, "strip", [STRIP_OFFSETS, STRIP_BYTE_COUNTS])
    }

    /// The tiles that the TileOffsets and TileByteCounts of `raw` give, each
    /// checked against the length of the file in `src`.
    ///
    /// # Errors
    ///
    /// As for [`read`](Self::read).
    pub(in crate::formats) fn read_tiles<R: Read + Seek>(
        src: &mut Source<R>,
        raw: &RawDirectory,
    ) -> Result<Self> {
        Self::read_lists(src, raw, "tile", [TILE_OFFSETS, TILE_BYTE_COUNTS])
    }

    /// [`read`](Self::read), by the tags that hold the two lists. `part` is
    /// what an error calls one of the parts.
    fn read_lists<R: Read + Seek>(
        src: &mut Source<R>,
        raw: &RawDirectory,
        part: &str,
        [offsets, lengths]: [u16; 2],
    ) -> Result<Self> {
        let ifd = &raw.ifd;
        let malformed = |message: String| Error::malformed(message, ifd.offset());
        let count = |tag| ifd.entry(tag).map(|entry| entry.count());
        // Compared before either is read, so that a list that cannot be
        // right costs no read.
        if count(offsets) != count(lengths) {
            return Err(malformed(format!(
                "the raw data's lists of {part} offsets and byte counts differ in length"
            )));
        }
        let missing = || malformed(format!("the raw data has no list of {part}s"));
        let offsets = ifd.u64s(src, offsets)?.ok_or_else(missing)?;
        let lengths = ifd.u64s(src, lengths)?.ok_or_else(missing)?;
        if offsets.is_empty() {
            return Err(missing());
        }
        let mut strips = Vec::with_capacity(offsets.len());
        let mut total: u64 = 0;
        for (offset, len) in offsets.into_iter().zip(lengths) {
            let strip = ifd
                .block()
                .at(offset)
                .filter(|&offset| within(offset, len, src.len()).is_some())
                .map(|offset| Strip { offset, len });
            strips.push(strip.ok_or_else(|| {
                Error::malformed(
                    format!("a {part} of the raw data runs past the end of the file"),
                    ifd.block().at(offset).unwrap_or(ifd.offset()),
                )
            })?);
            // Each lies inside the file, so only parts that overlap could pass
            // 2^64 bytes together.
            total = total
                .checked_add(len)
                .ok_or_else(|| malformed(OVERLAP.to_owned()))?;
        }
        Ok(Self { strips, len: total })
    }

    /// Checks that each strip holds whole rows of `row` bytes, which is not
    /// zero, and [`check_overlap`](Self::check_overlap).
    ///
    /// # Errors
    ///
    /// `Malformed` when a strip does not hold whole rows, at the strip's
    /// offset, and as for [`check_overlap`](Self::check_overlap).
    pub(in crate::formats) fn check_rows<R: Read + Seek>(
        &self,
        src: &Source<R>,
        raw: &RawDirectory,
        row: u64,
    ) -> Result<()> {
        if let Some(strip) = self.iter().find(|strip| strip.len % row != 0) {
            return Err(Error::malformed(
                "a strip of the raw data does not hold whole rows",
                strip.offset,
            ));
        }
        self.check_overlap(src, raw)
    }

    /// Checks that the strips or tiles of `raw` together take no more bytes
    /// than the file in `src` has, so that reading them all reads no more.
    ///
    /// # Errors
    ///
    /// `Malformed`, at the directory's offset, when they take more, which only
    /// those that overlap can.
    pub(in crate::formats) fn check_overlap<R: Read + Seek>(
        &self,
        src: &Source<R>,
        raw: &RawDirectory,
    ) -> Result<()> {
        if self.len > src.len() {
            return Err(Error::malformed(OVERLAP, raw.ifd.offset()));
        }
        Ok(())
    }

    /// The strips without what the last one holds past their first `len` bytes
    /// together. They are as they were when they hold no more than that, and when
    /// more than the last one lies past it.
    pub(in crate::formats) fn without_tail(mut self, len: u64) -> Self {
        let tail = self.len.saturating_sub(len);
        if let Some(last) = self.strips.last_mut()
            && tail < last.len
        {
            last.len -= tail;
            self.len -= tail;
        }
        self
    }

    /// The strips, in the order of their rows, or the tiles, in rows from the
    /// top.
    pub(in crate::formats) fn iter(&self) -> impl Iterator<Item = Strip> {
        self.strips.iter().copied()
    }

    /// Where the first strip is.
    pub(in crate::formats) fn first(&self) -> Strip {
        self.strips[0]
    }

    /// How many bytes the strips take together.
    pub(in crate::formats) fn byte_len(&self) -> u64 {
        self.len
    }
}
