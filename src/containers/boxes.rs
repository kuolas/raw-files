// SPDX-License-Identifier: GPL-3.0-or-later

//! The box container: the boxes of a file built from boxes, as far as
//! raw-files reads them.
//!
//! ISO/IEC 14496-12 defines the boxes. MP4 and HEIF files are built from them,
//! and so is Canon's CR3. A box has a size, a type of four characters and a
//! payload, and the payload of some boxes is more boxes.
//!
//! - [`walk`] reads the boxes of a file whose first box is `ftyp`. That box
//!   names the kind of file by a *brand*, four characters too.
//! - A [`Brand`] is a kind of file that a format reads. The formats give the
//!   list, since this container knows no camera maker. The boxes of a file of
//!   any other brand are not read. A long movie may have more boxes than
//!   the cap, and it is of no known format all the same.
//! - A [`Holder`] is a type of box that holds boxes, and says where they start.
//!   This file has the standard's, and a brand brings those of its maker.
//!
//! The walk ends on any input. Each box moves it forward by eight bytes or
//! more, and [`Limits::max_boxes`] and [`Limits::max_box_depth`] bound it. It
//! keeps the boxes it is inside of in a list, not on the stack, so a file read
//! without a cap cannot overflow the stack here.
//!
//! The CR3 notes describe the boxes, with the standard's clauses
//! (`docs/formats/cr3/container-and-previews.md`, section 2). What a size can
//! claim is in `docs/formats/cr3/security.md`.

use std::io::{Read, Seek};
use std::mem;

use crate::box_types::iso;
use crate::error::Result;
use crate::file_box::{BoxType, FileBox};
use crate::io::{ByteOrder, Source, within};
use crate::limits::Limits;

/// The bytes of a box's size, in its 32-bit form, and of its type.
const SHORT_HEADER: u64 = 8;

/// The bytes of a box's size in its 64-bit form, which follows the type.
const LONG_SIZE: u64 = 8;

/// The bytes that say which box a `uuid` box is.
const EXTENDED_TYPE: u64 = 16;

/// A kind of file built from boxes that a format reads.
pub(crate) struct Brand {
    /// The brand that the file's `ftyp` box names first, its major brand.
    pub code: [u8; 4],
    /// The maker's own boxes that hold boxes, beside [`STANDARD_HOLDERS`].
    pub holders: &'static [Holder],
}

/// A type of box that holds boxes.
pub(crate) struct Holder {
    /// The type of the box.
    pub kind: Kind,
    /// The versions of the box that hold boxes. `None` for a box with no
    /// version. A box of any other version has no children: the standard says
    /// to skip one that a reader does not know.
    pub versions: Option<&'static [u8]>,
    /// How many bytes of the payload come before the first box inside.
    pub before: u64,
}

/// How a [`Holder`] names a type of box.
#[derive(PartialEq, Eq)]
pub(crate) enum Kind {
    /// By its four characters.
    Compact(BoxType),
    /// A `uuid` box, by its 16 bytes.
    Extended([u8; 16]),
}

impl Holder {
    /// A box whose payload is boxes from its first byte.
    pub(crate) const fn of(box_type: BoxType) -> Self {
        Self {
            kind: Kind::Compact(box_type),
            versions: None,
            before: 0,
        }
    }

    /// A `uuid` box whose payload is boxes from its first byte.
    pub(crate) const fn of_extended(extended_type: [u8; 16]) -> Self {
        Self {
            kind: Kind::Extended(extended_type),
            versions: None,
            before: 0,
        }
    }

    /// The same box, with its first box after `before` bytes of the payload.
    pub(crate) const fn after(mut self, before: u64) -> Self {
        self.before = before;
        self
    }

    /// The same box, where it is of one of `versions`.
    pub(crate) const fn in_versions(mut self, versions: &'static [u8]) -> Self {
        self.versions = Some(versions);
        self
    }

    /// Whether `file_box` is of this type.
    fn is_type_of(&self, file_box: &FileBox) -> bool {
        match self.kind {
            Kind::Compact(box_type) => file_box.box_type() == box_type,
            Kind::Extended(extended_type) => file_box.extended_type() == Some(extended_type),
        }
    }
}

/// The boxes of the standard that hold boxes, as far as a format needs them:
/// those on the way from the file to how the data of a track is coded.
///
/// `stsd` and `dref` start with a version, flags and a count. The standard has
/// a reader take version 1 of `stsd` for version 0 (8.5.2.3).
const STANDARD_HOLDERS: &[Holder] = &[
    Holder::of(iso::MOOV),
    Holder::of(iso::TRAK),
    Holder::of(iso::MDIA),
    Holder::of(iso::MINF),
    Holder::of(iso::DINF),
    Holder::of(iso::STBL),
    Holder::of(iso::STSD).after(8).in_versions(&[0, 1]),
    Holder::of(iso::DREF).after(8).in_versions(&[0]),
];

/// What [`walk`] read of a file built from boxes.
#[derive(Debug, Default)]
pub(crate) struct Boxes {
    /// The major brand its `ftyp` box names; `None` when the box is damaged.
    pub brand: Option<[u8; 4]>,
    /// The boxes of the file itself, each with those inside it. Empty when no
    /// format reads files of its brand.
    pub list: Vec<FileBox>,
}

/// Reads the boxes of the file in `src`, under `limits`, when its brand is one
/// of `brands`.
///
/// `None` when the file is not built from boxes: its first box is not `ftyp`.
/// The standard lets small boxes come before it (5.2.1), and no measured CR3
/// has one.
///
/// The brand is read before any other box. A file of another brand gives that
/// brand and no boxes.
///
/// A box whose size cannot be right ends the walk of the box it is in. What was
/// read before it stays, and the walk goes on after that parent. Neither damage
/// nor a cap is an error.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn walk<R: Read + Seek>(
    src: &mut Source<R>,
    brands: &[Brand],
    limits: &Limits,
) -> Result<Option<Boxes>> {
    if src.len() < SHORT_HEADER || type_at(src, 4)? != iso::FTYP {
        return Ok(None);
    }
    let brand = major_brand(src)?;
    let known = brands.iter().find(|known| Some(known.code) == brand);
    let list = match known {
        Some(known) => list(src, known.holders, limits)?,
        None => Vec::new(),
    };
    Ok(Some(Boxes { brand, list }))
}

/// The major brand of the file in `src`, the first four bytes of the payload of
/// its first box. `None` when that box is damaged or shorter.
///
/// # Errors
///
/// `Io` when the reader fails.
fn major_brand<R: Read + Seek>(src: &mut Source<R>) -> Result<Option<[u8; 4]>> {
    let end = src.len();
    let Some(first) = next_box(src, 0, end, true)? else {
        return Ok(None);
    };
    let payload = first.payload_range();
    if within(payload.start, 4, payload.end).is_none() {
        return Ok(None);
    }
    Ok(Some(type_at(src, payload.start)?.to_bytes()))
}

/// A place whose boxes are being read: the file, or a box that holds boxes.
struct Level {
    /// The box the boxes are inside of; `None` for the file.
    parent: Option<FileBox>,
    /// Where the next box starts.
    next: u64,
    /// Where the file or the parent ends.
    end: u64,
    /// The boxes read so far.
    found: Vec<FileBox>,
}

/// The boxes of the file in `src`, each with those inside it, where
/// [`STANDARD_HOLDERS`] or `holders` say that it holds boxes.
///
/// `limits` caps how many boxes are listed, at every level together, and how
/// deep they nest, the file's own at depth 1.
///
/// # Errors
///
/// `Io` when the reader fails.
fn list<R: Read + Seek>(
    src: &mut Source<R>,
    holders: &[Holder],
    limits: &Limits,
) -> Result<Vec<FileBox>> {
    let max_depth = usize::try_from(limits.max_box_depth()).unwrap_or(usize::MAX);
    let mut left = limits.max_boxes();
    if max_depth == 0 {
        return Ok(Vec::new());
    }
    let mut level = Level {
        parent: None,
        next: 0,
        end: src.len(),
        found: Vec::new(),
    };
    // The levels around `level`, the file first.
    let mut outer: Vec<Level> = Vec::new();
    loop {
        let found = match left {
            0 => None,
            _ => next_box(src, level.next, level.end, outer.is_empty())?,
        };
        if let Some(found) = found {
            left -= 1;
            let end = found.byte_range().end;
            level.next = end;
            // The boxes of `level` are one deeper than there are levels around
            // it, and those inside `found` one deeper again.
            let inside_fits = outer.len().saturating_add(1) < max_depth;
            match first_child(src, &found, holders)? {
                Some(next) if inside_fits => {
                    let inside = Level {
                        parent: Some(found),
                        next,
                        end,
                        found: Vec::new(),
                    };
                    outer.push(mem::replace(&mut level, inside));
                }
                _ => level.found.push(found),
            }
            continue;
        }
        // The level is read, or the walk stopped in it.
        let Some(around) = outer.pop() else {
            return Ok(level.found);
        };
        let done = mem::replace(&mut level, around);
        if let Some(mut parent) = done.parent {
            parent.set_children(done.found);
            level.found.push(parent);
        }
    }
}

/// Where the first box inside `file_box` starts, when it is of a type and a
/// version that hold boxes. `None` too when its payload ends before that place.
///
/// # Errors
///
/// `Io` when the reader fails.
fn first_child<R: Read + Seek>(
    src: &mut Source<R>,
    file_box: &FileBox,
    holders: &[Holder],
) -> Result<Option<u64>> {
    let mut known = STANDARD_HOLDERS.iter().chain(holders);
    let Some(holder) = known.find(|holder| holder.is_type_of(file_box)) else {
        return Ok(None);
    };
    let payload = file_box.payload_range();
    if let Some(versions) = holder.versions
        && (payload.is_empty() || !versions.contains(&src.u8_at(payload.start)?))
    {
        return Ok(None);
    }
    Ok(within(payload.start, holder.before, payload.end))
}

/// The box that starts at `start` in `src`, with no children, in a parent that
/// ends at `end`; `of_file` when that parent is the file.
///
/// `None` when no box starts there, or one whose size cannot be right:
///
/// - `end` cuts off its size, its type or the 16 bytes of a `uuid` box;
/// - its size is less than those take, or goes past `end`;
/// - its size is 0 inside another box. Only a box of the file itself may say so
///   that it runs to the end (4.2.2).
///
/// # Errors
///
/// `Io` when the reader fails.
fn next_box<R: Read + Seek>(
    src: &mut Source<R>,
    start: u64,
    end: u64,
    of_file: bool,
) -> Result<Option<FileBox>> {
    let Some(mut payload) = within(start, SHORT_HEADER, end) else {
        return Ok(None);
    };
    let box_type = type_at(src, start + 4)?;
    let size = match src.u32_at(start, ByteOrder::Big)? {
        0 if of_file => end - start,
        1 => {
            let long_size = payload;
            match within(long_size, LONG_SIZE, end) {
                Some(after) => payload = after,
                None => return Ok(None),
            }
            src.u64_at(long_size, ByteOrder::Big)?
        }
        size => u64::from(size),
    };
    let mut extended_type = None;
    if box_type == iso::UUID {
        let at = payload;
        match within(at, EXTENDED_TYPE, end) {
            Some(after) => payload = after,
            None => return Ok(None),
        }
        let mut bytes = [0; 16];
        bytes.copy_from_slice(&src.bytes(at, EXTENDED_TYPE)?);
        extended_type = Some(bytes);
    }
    Ok(within(start, size, end)
        .filter(|&box_end| payload <= box_end)
        .map(|box_end| FileBox::new(box_type, extended_type, start..box_end, payload)))
}

/// The four characters at `offset` in `src`.
///
/// # Errors
///
/// As for [`Source::u32_at`].
fn type_at<R: Read + Seek>(src: &mut Source<R>, offset: u64) -> Result<BoxType> {
    let characters = src.u32_at(offset, ByteOrder::Big)?;
    Ok(BoxType::new(characters.to_be_bytes()))
}

#[cfg(test)]
mod tests;
