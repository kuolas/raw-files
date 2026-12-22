// SPDX-License-Identifier: GPL-3.0-or-later

//! The block of the Nikon MakerNote that says how the raw data is
//! compressed, found and read for the decoder of the raw data
//! (`docs/formats/nef/raw-data.md`, "The 0x0096 block").

use std::io::{Read, Seek};

use super::block::MakerNote;
use super::rules;
use crate::containers::tiff::{Ifd, Rule};
use crate::error::{Error, Result};
use crate::io::{ByteOrder, Source};

/// The version bytes of the one kind of block that lies under tag 0x008C:
/// the compressed D1X's.
const UNDER_CONTRAST_CURVE: [u8; 2] = [0x44, 0x58];

/// The block that says how the raw data is compressed, as the file stores
/// it. The decoder of the raw data reads its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::formats) struct CompressionBlock {
    pub(in crate::formats) bytes: Vec<u8>,
    /// The byte order of its numbers, the MakerNote's.
    pub(in crate::formats) order: ByteOrder,
    /// Where it is in the file.
    pub(in crate::formats) offset: u64,
}

impl MakerNote {
    /// The block that says how the raw data is compressed: the value of tag
    /// 0x0096, or else of 0x008C where it starts as the D1X's does. Every
    /// other 0x008C lies beside a 0x0096 or in a file whose raw data is not
    /// compressed so, and holds something else.
    ///
    /// `None` when the MakerNote has neither, or not of type UNDEFINED.
    ///
    /// # Errors
    ///
    /// - `LimitExceeded` when the block is longer than the cap on one value;
    /// - `Malformed` when no such block is found and the MakerNote IFD has
    ///   an entry that could not be read, which may be the block's;
    /// - `Io` when the reader fails.
    pub(in crate::formats) fn compression_block<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
    ) -> Result<Option<CompressionBlock>> {
        let Some(ifd) = self.tagged() else {
            return Ok(None);
        };
        if let Some(block) = block(src, ifd, rules::LINEARIZATION_TABLE)? {
            return Ok(Some(block));
        }
        let block = block(src, ifd, rules::CONTRAST_CURVE)?
            .filter(|block| block.bytes.starts_with(&UNDER_CONTRAST_CURVE));
        if block.is_none() && ifd.invalid_entries() > 0 {
            return Err(Error::malformed(
                "nothing found says how the raw data is compressed, and an entry of the \
                 MakerNote is damaged",
                ifd.offset(),
            ));
        }
        Ok(block)
    }
}

/// The value of the tag `rule` names, with where it is.
///
/// # Errors
///
/// As for [`Ifd::bytes`].
fn block<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    rule: Rule<Vec<u8>>,
) -> Result<Option<CompressionBlock>> {
    let bytes = ifd.bytes(src, rule)?;
    Ok(bytes.map(|bytes| CompressionBlock {
        bytes,
        order: ifd.order(),
        offset: ifd
            .entry(rule.tag())
            .and_then(|entry| entry.value_offset())
            .unwrap_or(ifd.offset()),
    }))
}
