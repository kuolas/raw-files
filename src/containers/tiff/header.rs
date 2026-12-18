// SPDX-License-Identifier: GPL-3.0-or-later

//! The TIFF header: the byte order of a TIFF structure and the offset of
//! its first directory, IFD0. It lies at the base of the [`Block`] the
//! structure is read in.

use std::io::{Read, Seek};

use super::Block;
use crate::error::{Error, Result};
use crate::io::{ByteOrder, Source};

/// The length of the TIFF header in bytes.
pub(super) const HEADER_LEN: u64 = 8;

/// The number that follows the byte-order mark in a TIFF header.
const MAGIC: u16 = 42;

/// The number in its place in a BigTIFF header, a different container with
/// 64-bit offsets.
const BIGTIFF_MAGIC: u16 = 43;

/// The 8-byte header at the start of every TIFF file, and of a TIFF
/// structure embedded in one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Header {
    /// The order of the bytes in every multi-byte value of the file, or of
    /// the embedded structure.
    pub order: ByteOrder,
    /// The offset of IFD0 from the header, the block's base, as the header
    /// gives it: not yet checked against anything.
    pub ifd0: u32,
}

/// Reads the TIFF header of the structure in `block`: the 8 bytes at the
/// block's base.
///
/// The header is a byte-order mark, `II` for little-endian or `MM` for
/// big-endian; the number 42 in that order; and the offset of IFD0 in that
/// order. The offset is returned as it is: it may be zero, odd, inside the
/// header or past the end of the block, and whoever reads IFD0 decides
/// whether it can be read.
///
/// # Errors
///
/// `UnknownFormat` when the 8 bytes at the base do not lie inside the
/// block and the file, or when the header starts with neither byte-order
/// mark. `UnknownFormat` too when a number other than 42 follows the mark,
/// such as BigTIFF's 43. `Io` if the reader fails.
pub(crate) fn parse_header<R: Read + Seek>(src: &mut Source<R>, block: &Block) -> Result<Header> {
    // Checked here, before reading, so that a short file or block is "not a
    // TIFF file" rather than the `Malformed` of a read past the end. Once
    // the header's end is inside the file, so is every byte before it, and
    // the offsets below cannot overflow.
    let at = block.base();
    if !block.within_file(src.len()).fits(at, HEADER_LEN) {
        return Err(Error::unknown_format("too short to hold a TIFF header"));
    }
    let order = match src.bytes(at, 2)?.as_slice() {
        b"II" => ByteOrder::Little,
        b"MM" => ByteOrder::Big,
        _ => {
            return Err(Error::unknown_format(
                "the TIFF header does not start with a byte-order mark, `II` or `MM`",
            ));
        }
    };
    match src.u16_at(at + 2, order)? {
        MAGIC => {}
        BIGTIFF_MAGIC => {
            return Err(Error::unknown_format(
                "the header is a BigTIFF header, not a TIFF one",
            ));
        }
        _ => {
            return Err(Error::unknown_format(
                "the TIFF byte-order mark is not followed by the number 42",
            ));
        }
    }
    let ifd0 = src.u32_at(at + 4, order)?;
    Ok(Header { order, ifd0 })
}

#[cfg(test)]
mod tests;
