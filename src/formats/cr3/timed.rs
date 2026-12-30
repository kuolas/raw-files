// SPDX-License-Identifier: GPL-3.0-or-later

//! The timed metadata of a CR3: the data of one track, which is a run of records.
//!
//! Each record has a type, and those of the [`TYPES`] hold directories, each in a
//! TIFF structure of its own. [`structures`] finds them. The other records hold no
//! directory, and are not read (ADR023).
//!
//! ```text
//! record             size (4)  type (2)  not read (6)  content
//! content, 7 to 9    block, and then another in type 7
//! block              size (4)  tag (4)  TIFF structure
//! ```
//!
//! The numbers are little-endian, and each size counts its own header. The CR3
//! notes describe the records (`docs/formats/cr3/makernote-and-metadata.md`,
//! section 4), and what a damaged one can claim (`docs/formats/cr3/security.md`).

use std::io::{Read, Seek};
use std::ops::Range;

use super::tracks::{description, first_sample, tracks};
use crate::box_types::canon;
use crate::containers::tiff::tags;
use crate::entries::Directory;
use crate::error::Result;
use crate::file_box::FileBox;
use crate::io::{ByteOrder, Source, within};
use crate::limits::Limits;

/// The types of the records that hold directories.
const TYPES: [u16; 3] = [7, 8, 9];

/// The length of the header of a record: its size, its type and six bytes more.
const RECORD_HEADER: u64 = 12;

/// Where the header of a record gives its type, in 16 bits.
const TYPE_AT: u64 = 4;

/// The length of the header of a block inside a record: its size and its tag.
const BLOCK_HEADER: u64 = 8;

/// Where the header of a block gives its tag, in 32 bits.
const TAG_AT: u64 = 4;

/// The TIFF structures in the timed metadata of the file whose boxes are `boxes`,
/// in its order: the name of the directory that each holds, and where its bytes
/// lie.
///
/// - The timed metadata is the first sample of the first track whose description is
///   `CTMD`.
/// - A record or a block of a wrong size ends the run it is in. What came before it
///   stays, and so do the records after a damaged block.
/// - Each name is given once. The first structure of a name keeps it, even where its
///   directory turns out to be damaged. So there are at most two for each of the
///   [`TYPES`].
/// - The sample is read up to [`Limits::max_value_bytes`]. A record that goes past
///   the cap ends the run.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn structures<R: Read + Seek>(
    src: &mut Source<R>,
    boxes: &[FileBox],
    limits: &Limits,
) -> Result<Vec<(Directory, Range<u64>)>> {
    let mut found: Vec<(Directory, Range<u64>)> = Vec::new();
    let is_timed =
        |track: &&FileBox| description(track).is_some_and(|coded| coded.box_type() == canon::CTMD);
    let Some(track) = tracks(boxes).find(is_timed) else {
        return Ok(found);
    };
    let Some(sample) = first_sample(src, track)? else {
        return Ok(found);
    };
    let cap = sample.start.saturating_add(limits.max_value_bytes());
    let end = sample.end.min(cap);
    let mut at = sample.start;
    while let Some(record) = sized(src, at..end, RECORD_HEADER)? {
        at = record.end;
        let record_type = src.u16_at(record.start + TYPE_AT, ByteOrder::Little)?;
        if !TYPES.contains(&record_type) {
            continue;
        }
        let mut at = record.start + RECORD_HEADER;
        while let Some(block) = sized(src, at..record.end, BLOCK_HEADER)? {
            at = block.end;
            let tag = src.u32_at(block.start + TAG_AT, ByteOrder::Little)?;
            let name = match u16::try_from(tag) {
                Ok(tags::EXIF_IFD) => Directory::TimedExif(record_type),
                Ok(tags::MAKER_NOTE) => Directory::TimedMakerNote(record_type),
                _ => continue,
            };
            if found.iter().all(|(taken, _)| *taken != name) {
                found.push((name, block.start + BLOCK_HEADER..block.end));
            }
        }
    }
    Ok(found)
}

/// Where the record or the block that `rest` starts with lies. Its first four bytes
/// give its size, which counts them and the rest of its header of `header` bytes.
///
/// `None` when it does not lie wholly inside `rest`, or its size is smaller than its
/// header. So each one found moves forward.
///
/// # Errors
///
/// `Io` when the reader fails.
fn sized<R: Read + Seek>(
    src: &mut Source<R>,
    rest: Range<u64>,
    header: u64,
) -> Result<Option<Range<u64>>> {
    if within(rest.start, header, rest.end).is_none() {
        return Ok(None);
    }
    let size = u64::from(src.u32_at(rest.start, ByteOrder::Little)?);
    if size < header {
        return Ok(None);
    }
    Ok(within(rest.start, size, rest.end).map(|end| rest.start..end))
}

#[cfg(test)]
mod tests;
