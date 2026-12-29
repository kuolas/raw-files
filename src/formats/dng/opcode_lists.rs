// SPDX-License-Identifier: GPL-3.0-or-later

//! The three opcode lists of a DNG: the steps of processing that its raw
//! directory asks a reader to do. They are read when the raw data is read and
//! never at open, and none of the steps is done (ADR026).
//!
//! A list is a count of its opcodes and then each opcode: 16 bytes of head, which
//! end in the length of its parameters, and the parameters. Every number is
//! big-endian, whatever the byte order of the file.
//!
//! A step that the file does not let a reader leave out must not be lost in
//! silence. So a list that ends before its last opcode gives the whole ones, and
//! how many are missing. That holds too for a list longer than the cap on one
//! value, of which the bytes up to the cap are read. These give no list:
//!
//! - a value too short for the count, or cut there by the cap, which says nothing
//!   of how many there are;
//! - one of another type than UNDEFINED or BYTE;
//! - one that runs past the end of the file, which the directory leaves out as it
//!   does any other.
//!
//! The DNG notes give the lists that files hold
//! (`docs/formats/dng/raw-data.md`, section 10).

use std::io::{Read, Seek};

use crate::containers::tiff::{Ifd, tags};
use crate::error::Result;
use crate::io::Source;
use crate::raw_image::RawImage;
use crate::raw_image::opcode_list::{Opcode, OpcodeList, OpcodeStage};

/// The tag of each list, and when a reader does its steps.
const LISTS: [(u16, OpcodeStage); 3] = [
    (tags::OPCODE_LIST1, OpcodeStage::Stored),
    (tags::OPCODE_LIST2, OpcodeStage::Linearized),
    (tags::OPCODE_LIST3, OpcodeStage::Demosaiced),
];

/// Sets the opcode lists that `raw`, the directory of the raw data of `image`,
/// holds.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn set_opcode_lists<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &Ifd,
    image: &mut RawImage,
) -> Result<()> {
    for (tag, stage) in LISTS {
        // The whole value, cut at the cap on one.
        let value = raw.head(src, tag, u64::MAX)?;
        let Some(list) = value.as_deref().and_then(parse) else {
            continue;
        };
        match image {
            RawImage::Mosaic(mosaic) => mosaic.set_opcode_list(stage, list),
            RawImage::LinearRaw(image) => image.set_opcode_list(stage, list),
            RawImage::Monochrome(image) => image.set_opcode_list(stage, list),
            // No DNG gives one.
            RawImage::YCbCr(_) => {}
        }
    }
    Ok(())
}

/// The opcode list that `value` holds, up to the first opcode that is not whole
/// (1.7.1.0, p. 105). `None` when it is too short for the count. Bytes after the
/// last opcode are left out.
pub(crate) fn parse(value: &[u8]) -> Option<OpcodeList> {
    let (count, mut rest) = number(value)?;
    let mut opcodes = Vec::new();
    let mut missing = count;
    // Each opcode takes bytes of the value, so a count of billions ends with it.
    while missing > 0
        && let Some((opcode, after)) = opcode(rest)
    {
        opcodes.push(opcode);
        rest = after;
        missing -= 1;
    }
    Some(OpcodeList::new(opcodes).with_missing_opcodes(missing))
}

/// The opcode at the start of `bytes`, and the bytes after it. `None` when it is
/// not whole.
fn opcode(bytes: &[u8]) -> Option<(Opcode, &[u8])> {
    let (id, rest) = number(bytes)?;
    let (&version, rest) = rest.split_first_chunk()?;
    let (flags, rest) = number(rest)?;
    let (len, rest) = number(rest)?;
    let (parameters, rest) = rest.split_at_checked(usize::try_from(len).ok()?)?;
    Some((
        Opcode::new(id, version, parameters.to_vec()).with_flags(flags),
        rest,
    ))
}

/// The big-endian number at the start of `bytes`, and the bytes after it.
fn number(bytes: &[u8]) -> Option<(u32, &[u8])> {
    let (&number, rest) = bytes.split_first_chunk()?;
    Some((u32::from_be_bytes(number), rest))
}

#[cfg(test)]
mod tests;
