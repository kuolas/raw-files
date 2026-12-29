// SPDX-License-Identifier: GPL-3.0-or-later

//! The TIFF header: the byte order of a TIFF structure and the offset of
//! its first directory, IFD0. It lies at the base of the [`Block`] the
//! structure is read in.

use std::io::{Read, Seek};

use super::Block;
use crate::error::{Error, Result};
use crate::io::{ByteOrder, Source};

/// The number that follows the byte-order mark in a TIFF header.
const MAGIC: u16 = 42;

/// The number in its place in the header of the 64-bit form, BigTIFF.
const BIGTIFF_MAGIC: u16 = 43;

/// The two numbers that follow it there: the bytes of an offset, and zero.
const BIGTIFF_OFFSETS: [u16; 2] = [8, 0];

/// The form of a TIFF structure: how wide its offsets and counts are.
///
/// TIFF 6.0 has the 32-bit form alone. The 64-bit form, BigTIFF, is for files
/// over 4 GiB, and the DNG specification allows it (1.7.1.0, pp. 18 and 19). Only
/// the structure of a whole file can have it ([`parse_file_header`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// Offsets and counts of 32 bits, and up to 65,535 entries in an IFD.
    Bits32,
    /// Offsets, counts and an IFD's number of entries of 64 bits, and three
    /// field types more ([`FieldType::is_64_bit`](super::FieldType::is_64_bit)).
    Bits64,
}

impl Form {
    /// The length of the header in bytes.
    pub(super) fn header_len(self) -> u64 {
        match self {
            Self::Bits32 => 8,
            Self::Bits64 => 16,
        }
    }

    /// The bytes of an IFD's number of entries.
    pub(super) fn entry_count_len(self) -> u64 {
        match self {
            Self::Bits32 => 2,
            Self::Bits64 => 8,
        }
    }

    /// The bytes of an entry: its tag and its type, of two each, then its count
    /// and its value field, each as long as an offset.
    pub(super) fn entry_len(self) -> u64 {
        4 + 2 * self.offset_len()
    }

    /// The bytes of an offset. A value of up to as many lies in its entry.
    pub(super) fn offset_len(self) -> u64 {
        match self {
            Self::Bits32 => 4,
            Self::Bits64 => 8,
        }
    }
}

/// The header at the start of every TIFF file, and of a TIFF structure
/// embedded in one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Header {
    /// The order of the bytes in every multi-byte value of the file, or of
    /// the embedded structure.
    pub order: ByteOrder,
    /// How wide the offsets and counts are.
    pub form: Form,
    /// The offset of IFD0 from the header, the block's base, as the header
    /// gives it: not yet checked against anything.
    pub ifd0: u64,
}

/// Reads the header of a TIFF structure inside a file, such as a JPEG file's
/// Exif segment or a MakerNote: the 8 bytes at the base of `block`.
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
/// the 43 of the 64-bit form included. `Io` if the reader fails.
pub(crate) fn parse_header<R: Read + Seek>(src: &mut Source<R>, block: &Block) -> Result<Header> {
    let (order, magic) = parse_start(src, block)?;
    match magic {
        MAGIC => parse_32_bit(src, block, order),
        BIGTIFF_MAGIC => Err(Error::unknown_format(
            "the header is a BigTIFF header, not a TIFF one",
        )),
        _ => Err(not_tiff()),
    }
}

/// Reads the header of a file's own TIFF structure, whose block is `block`, in
/// either form.
///
/// The header of the 64-bit form has 43 in place of 42, then the numbers 8, the
/// bytes of an offset, and 0, and last the offset of IFD0 in 64 bits, 16 bytes in
/// all.
///
/// # Errors
///
/// As for [`parse_header`], but for the 64-bit form: `UnknownFormat` when its 16
/// bytes do not lie inside the file, or when the numbers after the 43 are not 8
/// and 0.
pub(super) fn parse_file_header<R: Read + Seek>(
    src: &mut Source<R>,
    block: &Block,
) -> Result<Header> {
    let (order, magic) = parse_start(src, block)?;
    match magic {
        MAGIC => parse_32_bit(src, block, order),
        BIGTIFF_MAGIC => {
            let form = Form::Bits64;
            check_len(src, block, form)?;
            let at = block.base();
            if [src.u16_at(at + 4, order)?, src.u16_at(at + 6, order)?] != BIGTIFF_OFFSETS {
                return Err(Error::unknown_format(
                    "the BigTIFF header does not say that offsets take 8 bytes",
                ));
            }
            let ifd0 = src.u64_at(at + 8, order)?;
            Ok(Header { order, form, ifd0 })
        }
        _ => Err(not_tiff()),
    }
}

/// The byte order that the mark at the base of `block` names, and the number
/// after it, which tells the form.
///
/// # Errors
///
/// `UnknownFormat` when the block or the file is too short for the shorter
/// header, or it starts with neither mark; `Io` if the reader fails.
fn parse_start<R: Read + Seek>(src: &mut Source<R>, block: &Block) -> Result<(ByteOrder, u16)> {
    check_len(src, block, Form::Bits32)?;
    let at = block.base();
    let order = match src.bytes(at, 2)?.as_slice() {
        b"II" => ByteOrder::Little,
        b"MM" => ByteOrder::Big,
        _ => {
            return Err(Error::unknown_format(
                "the TIFF header does not start with a byte-order mark, `II` or `MM`",
            ));
        }
    };
    Ok((order, src.u16_at(at + 2, order)?))
}

/// The header of the 32-bit form at the base of `block`, in byte order `order`,
/// once [`parse_start`] has read its first half.
///
/// # Errors
///
/// `Io` if the reader fails.
fn parse_32_bit<R: Read + Seek>(
    src: &mut Source<R>,
    block: &Block,
    order: ByteOrder,
) -> Result<Header> {
    Ok(Header {
        order,
        form: Form::Bits32,
        ifd0: src.u32_at(block.base() + 4, order)?.into(),
    })
}

/// Checks that the header of a structure of the form `form` lies inside `block`
/// and the file.
///
/// It is asked before reading, so that a short file or block is "not a TIFF
/// file" rather than the `Malformed` of a read past the end. Once the header's end
/// is inside the file, so is every byte before it, and no offset inside the header
/// can overflow.
///
/// # Errors
///
/// `UnknownFormat` when it does not.
fn check_len<R: Read + Seek>(src: &Source<R>, block: &Block, form: Form) -> Result<()> {
    if block
        .within_file(src.len())
        .fits(block.base(), form.header_len())
    {
        return Ok(());
    }
    Err(Error::unknown_format("too short to hold a TIFF header"))
}

/// The error of a header whose number after the mark is that of no form.
fn not_tiff() -> Error {
    Error::unknown_format("the TIFF byte-order mark is not followed by the number 42")
}

#[cfg(test)]
mod tests;
