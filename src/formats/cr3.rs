// SPDX-License-Identifier: GPL-3.0-or-later

//! The CR3 reader: how the crate recognizes a Canon CR3 file, which of Canon's
//! boxes hold boxes, and how it finds the file's previews and entries.
//!
//! A CR3 is built from boxes, as MP4 and HEIF files are, and not from the
//! directories of a TIFF file. The box container reads them
//! ([`boxes`](crate::containers::boxes)). It knows the boxes of the standard,
//! and [`BRAND`] gives it Canon's.
//!
//! - [`claims`] says whether a file is a CR3, by its brand and by the version
//!   text in Canon's box.
//! - [`parse`] gives the previews ([`pictures`]) and the entries of the
//!   [`DIRECTORIES`]. Of the metadata it gives the orientation alone. The handle
//!   gives the file's boxes, which it takes from the container.
//! - [`tracks`] says where the data of a track lies, such as the full-size
//!   picture.
//! - [`undecoded`] is what reading the raw data says.
//!
//! What the boxes hold is in the CR3 notes
//! (`docs/formats/cr3/container-and-previews.md` and
//! `docs/formats/cr3/makernote-and-metadata.md`).

mod pictures;
mod tracks;

use std::io::{Read, Seek};

use super::makernote::Cipher;
use super::{FormatSpec, Parsed, preview_finder, raw_decoder};
use crate::box_types::{canon, extended, iso};
use crate::containers::boxes::{Boxes, Brand, Holder};
use crate::containers::tiff::{Block, Ifd, ifd_in, parse_header};
use crate::entries::{Directory, Entries};
use crate::error::{Error, Result, skip_damage};
use crate::file_box::{BoxType, FileBox};
use crate::format::Format;
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::orientation::Orientation;

/// The brand of a CR3, with Canon's boxes that hold boxes.
///
/// Where the first box starts in each was measured on the 110 public files
/// (the CR3 notes on the container, section 2). `THMB` and `PRVW` hold boxes in
/// version 1 alone, where the picture is HEVC. In version 0 they hold a JPEG.
pub(super) const BRAND: Brand = Brand {
    code: *b"crx ",
    holders: &[
        Holder::of_extended(extended::CANON),
        Holder::of_extended(extended::CANON_PREVIEW).after(8),
        Holder::of(canon::CCTP).after(12),
        Holder::of(canon::CRAW).after(82),
        Holder::of(canon::CDI1).after(4).in_versions(&[0]),
        Holder::of(canon::HEVC).after(4).in_versions(&[0]),
        Holder::of(canon::THMB).after(16).in_versions(&[1]),
        Holder::of(canon::PRVW).after(16).in_versions(&[1]),
    ],
};

/// The boxes inside Canon's that each hold a TIFF structure, with the directory
/// of a TIFF file that each stands for (the CR3 notes on the metadata, section
/// 1). They are in the order that every file lists its directories in, though a
/// CR3 has `CMT3` before `CMT4` (ADR023).
const DIRECTORIES: [(BoxType, Directory); 4] = [
    (canon::CMT1, Directory::Ifd(0)),
    (canon::CMT2, Directory::Exif),
    (canon::CMT4, Directory::Gps),
    (canon::CMT3, Directory::MakerNote),
];

/// The length of the header of a TIFF structure. No directory starts inside it.
const TIFF_HEADER: u64 = 8;

/// What the version text of every CR3 starts with. By a published description,
/// Canon's raw movies have the same brand and another text.
const VERSION_TEXT: &[u8] = b"CanonCR3";

/// The CR3 format's entry in the box container's list of formats.
pub(super) fn spec<R: Read + Seek>() -> FormatSpec<R, Boxes> {
    FormatSpec {
        format: Format::Cr3,
        claims,
        parse,
    }
}

/// The `moov` box of the file whose boxes are `boxes`, which holds Canon's box
/// and the tracks: the first, where a damaged file has two.
fn movie(boxes: &[FileBox]) -> Option<&FileBox> {
    boxes
        .iter()
        .find(|file_box| file_box.box_type() == iso::MOOV)
}

/// Canon's box, which lies inside `moov`: the first, where a damaged file has
/// two.
fn canon_box(boxes: &[FileBox]) -> Option<&FileBox> {
    movie(boxes)?
        .children()
        .iter()
        .find(|file_box| file_box.extended_type() == Some(extended::CANON))
}

/// Whether the file whose boxes are `boxes` is a CR3: whether its brand is
/// [`BRAND`]'s and the version text in Canon's box starts with
/// [`VERSION_TEXT`].
///
/// A file of the brand whose text is not there is no CR3. That is so for one
/// whose `moov` is damaged, and for one read under a cap on boxes that ends the
/// walk before the text.
///
/// # Errors
///
/// `Io` when the reader fails.
fn claims<R: Read + Seek>(src: &mut Source<R>, boxes: &Boxes) -> Result<bool> {
    if boxes.brand != Some(BRAND.code) {
        return Ok(false);
    }
    let Some(version) = canon_box(&boxes.list).and_then(|canon| canon.child(canon::CNCV)) else {
        return Ok(false);
    };
    let text = version.payload_range();
    let len = (text.end - text.start).min(8);
    Ok(src.bytes(text.start, len)? == VERSION_TEXT)
}

/// What the reader gives of a CR3 beside its boxes: its previews, the entries of
/// its directories, and the orientation that shows the previews upright, which
/// is IFD0's.
///
/// A directory that cannot be read is not listed, and costs nothing else. No
/// directory leads to it, so it is not among the skipped ones either (ADR023).
/// At most [`Limits::max_ifds`] directories are read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse<R: Read + Seek>(src: &mut Source<R>, boxes: &Boxes, limits: &Limits) -> Result<Parsed> {
    let mut entries = Entries::new();
    let mut orientation = Orientation::NoTransforms;
    let max_ifds = usize::try_from(limits.max_ifds()).unwrap_or(usize::MAX);
    let blocks = canon_box(&boxes.list).into_iter().flat_map(|canon| {
        let block = |(kind, name)| Some((canon.child(kind)?, name));
        DIRECTORIES.into_iter().filter_map(block)
    });
    for (block, name) in blocks.take(max_ifds) {
        let Some(ifd) = directory(src, block, limits)? else {
            continue;
        };
        if name == Directory::Ifd(0) {
            orientation = preview_finder::orientation_of(&ifd);
        }
        entries.push(name, &ifd);
    }
    let candidates = pictures::candidates(src, &boxes.list)?;
    Ok(Parsed {
        previews: preview_finder::check(src, &candidates, orientation, limits)?,
        metadata: Metadata {
            orientation,
            ..Metadata::default()
        },
        entries,
        cipher: Cipher::None,
        raw: None,
    })
}

/// The directory of the TIFF structure that `block` holds, such as a `CMT1` box,
/// read within `limits`. Its offsets count from the start of the box's payload,
/// and every value it lists lies inside the box.
///
/// `None` when the box holds no such structure, or its directory cannot be read
/// or would start inside the header.
/// The next-directory offset is not followed: it is 0 on every measured file.
///
/// # Errors
///
/// `Io` when the reader fails.
fn directory<R: Read + Seek>(
    src: &mut Source<R>,
    block: &FileBox,
    limits: &Limits,
) -> Result<Option<Ifd>> {
    let payload = block.payload_range();
    let block = Block::new(payload.start, payload);
    let header = skip_damage(parse_header(src, &block))?;
    let Some(header) = header.filter(|header| header.ifd0 >= TIFF_HEADER) else {
        return Ok(None);
    };
    Ok(ifd_in(src, &block, header.ifd0, header.order, limits)?.ok())
}

/// The error of reading the raw data of a CR3, which is in a compression of
/// Canon's own (the CR3 notes on the raw data).
pub(crate) fn undecoded() -> Error {
    raw_decoder::unsupported("CRX, the compression of Canon's CR3 files")
}

#[cfg(test)]
mod tests;
