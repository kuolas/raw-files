// SPDX-License-Identifier: GPL-3.0-or-later

//! What Adobe's converters keep of the original raw file in a DNG's
//! DNGPrivateData: the camera's MakerNote.
//!
//! A DNG that was converted has no MakerNote under Exif's tag. The converter
//! puts it into the first directory's DNGPrivateData, where a writer keeps data
//! of its own. The value starts with `Adobe` and a zero byte. Then come blocks, each
//! a name of four characters, a length of four bytes and that many bytes of
//! data. The block `MakN` holds the MakerNote: the byte order of the original
//! file, the offset at which the MakerNote began there, and its bytes as the camera
//! wrote them. The two numbers are big-endian, whatever the byte order of
//! either file.
//!
//! [`makernote`] gives the MakerNote's place, for the reader of its maker. The
//! block is the first in every file that has one, and no other is read.
//!
//! No document gives the layout: it is measured on files, as the DNG notes say
//! (`docs/formats/dng/container-and-metadata.md`, section 6).

use std::io::{Read, Seek};

use crate::containers::tiff::{Entry, Ifd, tags};
use crate::error::Result;
use crate::formats::makernote::MakerNoteBlock;
use crate::io::{ByteOrder, Source};

/// What the private data of Adobe's converters starts with.
const ADOBE: &[u8; 6] = b"Adobe\0";

/// The name of the block that holds the MakerNote.
const MAKERNOTE: &[u8; 4] = b"MakN";

/// The length of what comes before the MakerNote in its block's data, and counts
/// in the block's length: the byte order and the offset.
const MAKERNOTE_HEAD: u64 = 6;

/// The length of what comes before the MakerNote in the private data: the writer's
/// name, the block's name and length, and the head of its data.
const HEAD: u64 = 6 + 4 + 4 + MAKERNOTE_HEAD;

/// Where the MakerNote that Adobe's converter moved into the DNG lies, whose first
/// directory is `ifd0`. `None` when the private data is another writer's, does not
/// start with the MakerNote's block, or does not hold that block whole. No byte of
/// the MakerNote is read here.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn makernote<R: Read + Seek>(
    src: &mut Source<R>,
    ifd0: &Ifd,
) -> Result<Option<MakerNoteBlock>> {
    let private = ifd0
        .entry(tags::DNG_PRIVATE_DATA)
        .and_then(Entry::byte_range);
    let Some(private) = private else {
        return Ok(None);
    };
    if private.end.saturating_sub(private.start) < HEAD {
        return Ok(None);
    }
    let head = src.bytes(private.start, HEAD)?;
    let Some((len, order, first)) = parse_head(&head) else {
        return Ok(None);
    };
    // Inside the value, whose length was checked above.
    let start = private.start + HEAD;
    let end = start.checked_add(len).filter(|&end| end <= private.end);
    Ok(end.map(|end| MakerNoteBlock::converted(start..end, first, order)))
}

/// What `head`, the first [`HEAD`] bytes of the private data, says of the
/// MakerNote: its length, the byte order of the original file, and the offset at
/// which it began there. `None` for another writer's data, for a first block of
/// another name, and for bytes that name no order.
fn parse_head(head: &[u8]) -> Option<(u64, ByteOrder, u32)> {
    let block = head.strip_prefix(ADOBE)?.strip_prefix(MAKERNOTE)?;
    let (len, block) = block.split_first_chunk::<4>()?;
    let &[mark0, mark1, first @ ..] = block.first_chunk::<6>()?;
    let len = u64::from(u32::from_be_bytes(*len)).checked_sub(MAKERNOTE_HEAD)?;
    let order = match [mark0, mark1] {
        [b'I', b'I'] => ByteOrder::Little,
        [b'M', b'M'] => ByteOrder::Big,
        _ => return None,
    };
    Some((len, order, u32::from_be_bytes(first)))
}

#[cfg(test)]
mod tests;
