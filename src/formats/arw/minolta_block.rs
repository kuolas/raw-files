// SPDX-License-Identifier: GPL-3.0-or-later

//! The block of numbers in Minolta's form that Sony's first DSLRs write: what
//! it says of the raw data.
//!
//! Minolta's own raw files, MRW, start with such a block. Sony's first bodies
//! kept it inside their ARW files. On the DSLR-A100, IFD0's tag 0xC634 points
//! at it. On the DSLR-A200 to A900, it is the value of tag 0x7250 of Sony's
//! private directory ([`of_private`]). Later bodies have that tag too, with
//! zeros or other data in it.
//!
//! It is a head of 8 bytes and then records, each a name, a length and so many
//! bytes. Its numbers are little-endian. ExifTool's documentation names the
//! records and their fields, and the ARW notes say which files confirm them
//! (`docs/formats/arw/raw-data.md`, "ARW1").

use std::io::{Read, Seek};

use crate::containers::tiff::{Entry, Ifd};
use crate::error::{Result, skip_damage};
use crate::geometry::Size;
use crate::io::Source;

/// The tag of Sony's private directory whose value is the block.
const MRW_INFO: u16 = 0x7250;

/// What the block starts with, before its length. The last letter says that
/// its numbers are little-endian.
const MARK: [u8; 4] = *b"\0MRI";

/// The most bytes the records may take together. The measured blocks have 144
/// and 176.
const MOST_BYTES: u32 = 1024;

/// What a block says of the raw data, as far as raw-files reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MinoltaBlock {
    /// The size of the sensor's grid: all the samples the file stores.
    pub(super) sensor: Size,
    /// The bits of a sample.
    pub(super) bit_depth: u8,
    /// The number of the color filter array's pattern.
    pub(super) pattern: u8,
    /// The gains of the white balance as shot: red, two greens and blue.
    pub(super) white_balance: Option<[u16; 4]>,
    /// How many bytes the raw data takes. Only the DSLR-A100's block says so.
    pub(super) data_len: Option<u32>,
}

/// The block that `private`, a file's private directory, holds, read from
/// `src`. `None` when it holds none, and when the block is damaged.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn of_private<R: Read + Seek>(
    src: &mut Source<R>,
    private: &Ifd,
) -> Result<Option<MinoltaBlock>> {
    // Its type is not asked for: the block says itself what it is.
    let offset = private.entry(MRW_INFO).and_then(Entry::value_offset);
    match offset {
        Some(offset) => MinoltaBlock::read(src, offset),
        None => Ok(None),
    }
}

impl MinoltaBlock {
    /// The block at byte `offset` of the file in `src`. `None` when there is
    /// none, or one that does not hold together or does not give the size of the
    /// sensor.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(super) fn read<R: Read + Seek>(src: &mut Source<R>, offset: u64) -> Result<Option<Self>> {
        let head = MARK.len() as u64 + 4;
        let Some(bytes) = skip_damage(src.bytes(offset, head))? else {
            return Ok(None);
        };
        let Some(len) = bytes.strip_prefix(&MARK).and_then(|len| u32_at(len, 0)) else {
            return Ok(None);
        };
        if len > MOST_BYTES {
            return Ok(None);
        }
        let records = skip_damage(src.bytes(offset + head, u64::from(len)))?;
        Ok(records.and_then(|records| Self::parse(&records)))
    }

    /// The block whose records are `bytes`.
    fn parse(mut bytes: &[u8]) -> Option<Self> {
        let mut described = None;
        let (mut white_balance, mut data_len) = (None, None);
        while !bytes.is_empty() {
            let name = bytes.get(..4)?;
            let len = usize::try_from(u32_at(bytes, 4)?).ok()?;
            let (record, rest) = bytes[8..].split_at_checked(len)?;
            match name {
                b"\0PRD" => {
                    let sensor = Size {
                        width: u32::from(u16_at(record, 10)?),
                        height: u32::from(u16_at(record, 8)?),
                    };
                    described = Some((sensor, *record.get(17)?, *record.get(23)?));
                }
                b"\0WBG" => {
                    let level = |at| u16_at(record, at);
                    white_balance = Some([level(4)?, level(6)?, level(8)?, level(10)?]);
                }
                // The later bodies' is longer, and has another number there.
                b"\0RIF" if len == 84 => data_len = u32_at(record, 80),
                _ => {}
            }
            bytes = rest;
        }
        let (sensor, bit_depth, pattern) = described?;
        Some(Self {
            sensor,
            bit_depth,
            pattern,
            white_balance,
            data_len,
        })
    }
}

/// The number in the two bytes at `at` of `bytes`, if it has them.
fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let bytes = bytes.get(at..)?.first_chunk()?;
    Some(u16::from_le_bytes(*bytes))
}

/// The number in the four bytes at `at` of `bytes`, if it has them.
fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let bytes = bytes.get(at..)?.first_chunk()?;
    Some(u32::from_le_bytes(*bytes))
}

#[cfg(test)]
mod tests;
