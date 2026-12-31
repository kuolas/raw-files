// SPDX-License-Identifier: GPL-3.0-or-later

//! The tracks of a CR3: how the data of each is coded, and where it lies.
//!
//! Each `trak` box inside `moov` is a track. On every measured file it has one
//! description and one *sample*, the standard's word for one unit of data, such
//! as a picture. A track that says more is read as far as its first description
//! and its first sample, which are taken to belong together. The table that pairs
//! them, `stsc`, pairs them so on every measured file, and is not read.
//!
//! ISO/IEC 14496-12 defines the boxes read here. Both forms that it gives for a
//! table are read, though files show one of them alone (ADR028). The CR3 notes
//! describe them, with the standard's clauses
//! (`docs/formats/cr3/container-and-previews.md`, section 4).

use std::io::{Read, Seek};
use std::ops::Range;

use super::movie;
use crate::box_types::iso;
use crate::error::Result;
use crate::file_box::FileBox;
use crate::io::{ByteOrder, Source, within};

/// The flag of an entry of `dref` that says that the data lies in the same file.
const SAME_FILE: u32 = 1;

/// The tracks of the file whose boxes are `boxes`, in its order.
pub(super) fn tracks(boxes: &[FileBox]) -> impl Iterator<Item = &FileBox> {
    movie(boxes)
        .into_iter()
        .flat_map(FileBox::children)
        .filter(|file_box| file_box.box_type() == iso::TRAK)
}

/// The box that describes how the first sample of `track` is coded, such as
/// `CRAW`.
pub(super) fn description(track: &FileBox) -> Option<&FileBox> {
    tables(track)?.first_child(iso::STSD)?.children().first()
}

/// Where the first sample of `track` lies in the file.
///
/// `None` when:
///
/// - a table that says so is not there, holds no sample, or is cut short;
/// - it is of a version the standard does not define;
/// - the track places its data in another file;
/// - the sample does not lie wholly inside this one.
///
/// The standard places a sample by its offset in the file, whatever box is
/// there. So one outside `mdat` is taken too.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn first_sample<R: Read + Seek>(
    src: &mut Source<R>,
    track: &FileBox,
) -> Result<Option<Range<u64>>> {
    let Some(tables) = tables(track) else {
        return Ok(None);
    };
    if !is_in_this_file(src, track)? {
        return Ok(None);
    }
    // The first sample starts the first chunk.
    let (Some(start), Some(len)) = (first_offset(src, tables)?, first_size(src, tables)?) else {
        return Ok(None);
    };
    Ok(within(start, len, src.len()).map(|end| start..end))
}

/// The box that holds the tables of `track`.
fn tables(track: &FileBox) -> Option<&FileBox> {
    track
        .first_child(iso::MDIA)?
        .first_child(iso::MINF)?
        .first_child(iso::STBL)
}

/// Whether the first description of `track` leads to an entry of its `dref` that
/// says that the data lies in this file (8.5.2.3, 8.7.2.3).
///
/// # Errors
///
/// `Io` when the reader fails.
fn is_in_this_file<R: Read + Seek>(src: &mut Source<R>, track: &FileBox) -> Result<bool> {
    let entries = track.first_child(iso::MDIA).and_then(|media| {
        media
            .first_child(iso::MINF)?
            .first_child(iso::DINF)?
            .first_child(iso::DREF)
    });
    let (Some(description), Some(entries)) = (description(track), entries) else {
        return Ok(false);
    };
    // The number of the entry, from 1, follows six reserved bytes.
    let Some(number) = u16_in(src, description, 6)? else {
        return Ok(false);
    };
    let entry = usize::from(number)
        .checked_sub(1)
        .and_then(|index| entries.children().get(index));
    let Some(entry) = entry else {
        return Ok(false);
    };
    // Its first byte is the version, and the three after it are the flags.
    Ok(u32_in(src, entry, 0)?.is_some_and(|field| field >> 24 == 0 && field & SAME_FILE != 0))
}

/// Where the first chunk starts, by the table in `tables`: `stco`, with offsets
/// of 32 bits, or `co64`, with offsets of 64 (8.7.5). A track has one of the two.
///
/// # Errors
///
/// `Io` when the reader fails.
fn first_offset<R: Read + Seek>(src: &mut Source<R>, tables: &FileBox) -> Result<Option<u64>> {
    if let Some(table) = tables.first_child(iso::STCO) {
        if !holds_an_entry(src, table, 4)? {
            return Ok(None);
        }
        return Ok(u32_in(src, table, 8)?.map(u64::from));
    }
    let Some(table) = tables.first_child(iso::CO64) else {
        return Ok(None);
    };
    if !holds_an_entry(src, table, 4)? {
        return Ok(None);
    }
    match place(table, 8, 8) {
        Some(at) => src.u64_at(at, ByteOrder::Big).map(Some),
        None => Ok(None),
    }
}

/// The size of the first sample, by the table in `tables`: `stsz`, or `stz2` for
/// small sizes (8.7.3). A track has one of the two.
///
/// # Errors
///
/// `Io` when the reader fails.
fn first_size<R: Read + Seek>(src: &mut Source<R>, tables: &FileBox) -> Result<Option<u64>> {
    if let Some(table) = tables.first_child(iso::STSZ) {
        if !holds_an_entry(src, table, 8)? {
            return Ok(None);
        }
        let size = match u32_in(src, table, 4)? {
            // Each sample has a size of its own, in the list after the count.
            Some(0) => u32_in(src, table, 12)?,
            of_all => of_all,
        };
        return Ok(size.map(u64::from));
    }
    let Some(table) = tables.first_child(iso::STZ2) else {
        return Ok(None);
    };
    if !holds_an_entry(src, table, 8)? {
        return Ok(None);
    }
    // Three reserved bytes, then the bits that each size takes.
    Ok(match u32_in(src, table, 4)?.map(|field| field & 0xFF) {
        // The first of two sizes is in the high bits of the byte.
        Some(4) => u8_in(src, table, 12)?.map(|two| u64::from(two >> 4)),
        Some(8) => u8_in(src, table, 12)?.map(u64::from),
        Some(16) => u16_in(src, table, 12)?.map(u64::from),
        _ => None,
    })
}

/// Whether `table` is of version 0, the only one the standard defines of each
/// table read here, and its count, `count_at` bytes into it, is not 0.
///
/// The list after the count may still be shorter than the count says. Each read
/// of it is checked against the end of the box.
///
/// # Errors
///
/// `Io` when the reader fails.
fn holds_an_entry<R: Read + Seek>(
    src: &mut Source<R>,
    table: &FileBox,
    count_at: u64,
) -> Result<bool> {
    let version = u8_in(src, table, 0)?;
    let count = u32_in(src, table, count_at)?;
    Ok(version == Some(0) && count.is_some_and(|count| count > 0))
}

/// Where the `len` bytes that start `at` bytes into the payload of `file_box`
/// lie in the file. `None` when they do not lie wholly inside the box.
pub(super) fn place(file_box: &FileBox, at: u64, len: u64) -> Option<u64> {
    let payload = file_box.payload_range();
    let start = within(payload.start, at, payload.end)?;
    within(start, len, payload.end).map(|_| start)
}

/// The byte `at` bytes into the payload of `file_box`; `None` past its end.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn u8_in<R: Read + Seek>(
    src: &mut Source<R>,
    file_box: &FileBox,
    at: u64,
) -> Result<Option<u8>> {
    place(file_box, at, 1).map(|at| src.u8_at(at)).transpose()
}

/// The 16-bit number `at` bytes into the payload of `file_box`, big-endian as
/// every number of a box is; `None` when the end of the box cuts it off.
///
/// # Errors
///
/// `Io` when the reader fails.
fn u16_in<R: Read + Seek>(src: &mut Source<R>, file_box: &FileBox, at: u64) -> Result<Option<u16>> {
    place(file_box, at, 2)
        .map(|at| src.u16_at(at, ByteOrder::Big))
        .transpose()
}

/// The 32-bit number `at` bytes into the payload of `file_box`, as [`u16_in`]
/// reads one of 16.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn u32_in<R: Read + Seek>(
    src: &mut Source<R>,
    file_box: &FileBox,
    at: u64,
) -> Result<Option<u32>> {
    place(file_box, at, 4)
        .map(|at| src.u32_at(at, ByteOrder::Big))
        .transpose()
}

#[cfg(test)]
mod tests;
