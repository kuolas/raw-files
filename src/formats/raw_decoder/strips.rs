// SPDX-License-Identifier: GPL-3.0-or-later

//! Where raw data stored in strips lies in the file.

use std::io::{Read, Seek};

use super::RawDirectory;
use crate::containers::tiff::tags::{STRIP_BYTE_COUNTS, STRIP_OFFSETS};
use crate::error::{Error, Result};
use crate::io::{Source, within};

/// One strip: some of the raw data's bytes, in one piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) struct Strip {
    /// Where its first byte is, from the start of the file.
    pub(in crate::formats) offset: u64,
    /// How many bytes it takes.
    pub(in crate::formats) len: u64,
}

/// The strips of raw data, in the order of their rows. There is at least
/// one, and each lies inside the file.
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
    /// - `Malformed` when either list is missing, is not of SHORTs or LONGs,
    ///   is empty or is not as long as the other, at the directory's
    ///   offset; and when a strip does not lie inside the file, at the
    ///   strip's;
    /// - `LimitExceeded` when a list is longer than the cap on one value;
    /// - `Io` when the reader fails.
    pub(in crate::formats) fn read<R: Read + Seek>(
        src: &mut Source<R>,
        raw: &RawDirectory,
    ) -> Result<Self> {
        let ifd = &raw.ifd;
        let malformed = |message| Error::malformed(message, ifd.offset());
        let count = |tag| ifd.entry(tag).map(|entry| entry.count());
        // Compared before either is read, so that a list that cannot be
        // right costs no read.
        if count(STRIP_OFFSETS) != count(STRIP_BYTE_COUNTS) {
            return Err(malformed(
                "the raw data's lists of strip offsets and byte counts differ in length",
            ));
        }
        let missing = "the raw data has no list of strips";
        let offsets = ifd.u32s(src, STRIP_OFFSETS)?;
        let offsets = offsets.ok_or_else(|| malformed(missing))?;
        let lengths = ifd.u32s(src, STRIP_BYTE_COUNTS)?;
        let lengths = lengths.ok_or_else(|| malformed(missing))?;
        if offsets.is_empty() {
            return Err(malformed(missing));
        }
        let mut strips = Vec::with_capacity(offsets.len());
        let mut total: u64 = 0;
        for (offset, len) in offsets.into_iter().zip(lengths) {
            let len = u64::from(len);
            let strip = ifd
                .block()
                .at(offset)
                .filter(|&offset| within(offset, len, src.len()).is_some())
                .map(|offset| Strip { offset, len });
            strips.push(strip.ok_or_else(|| {
                Error::malformed(
                    "a strip of the raw data runs past the end of the file",
                    ifd.block().at(offset).unwrap_or(ifd.offset()),
                )
            })?);
            // At most 2^32 strips of under 2^32 bytes: the sum fits.
            total += len;
        }
        Ok(Self { strips, len: total })
    }

    /// Checks that each strip holds whole rows of `row` bytes, which is not
    /// zero, and that the strips of `raw` together take no more bytes than
    /// the file in `src` has.
    ///
    /// # Errors
    ///
    /// `Malformed` when a strip does not hold whole rows, at the strip's
    /// offset, or when the strips take more bytes than the file has, which
    /// only strips that overlap can, at the directory's.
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
        if self.len > src.len() {
            return Err(Error::malformed(
                "the strips of the raw data take more bytes than the file has",
                raw.ifd.offset(),
            ));
        }
        Ok(())
    }

    /// The strips, in the order of their rows.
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
