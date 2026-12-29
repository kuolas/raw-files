// SPDX-License-Identifier: GPL-3.0-or-later

//! The Nikon MakerNote's block: its layouts, the MakerNote IFD and the
//! PreviewIFD read from it, and the PreviewIFD's JPEG as a candidate
//! preview.
//!
//! Nikon has used three layouts for the block, told apart by their first
//! bytes:
//!
//! - **The embedded layout**, which every body since the D70 and the D100
//!   writes. It starts with the signature `Nikon` and a NUL, and holds a
//!   TIFF header of its own 10 bytes in. That inner header is the base of
//!   every offset inside the block, and its byte order is the order of
//!   every number there. So the offsets are the same wherever the block
//!   lies, in a NEF file or in a JPEG file's Exif segment.
//! - **The headerless layout**, which the D1 family writes. The block is a
//!   bare IFD at its first byte. Its offsets count from the header of the
//!   TIFF structure that holds the MakerNote, as Sony's do, and its numbers
//!   are in that structure's byte order ([`MakerNoteBlock::ifd_at`]).
//! - **The short-header layout**, which the Coolpix E700, E800, E900 and
//!   E950 write in their JPEGs. The block starts with the 8 bytes
//!   `Nikon\0\1\0`, and an IFD follows them, read as the headerless
//!   layout's is. It is read only when the structure that holds the
//!   MakerNote is little-endian ([`short_header_ifd`]).
//!
//! The short-header layout numbers its tags in a scheme of its own: its
//! tag 0x0002 holds a text, where the later layouts record the ISO. So the
//! MakerNote keeps the layout it was read in ([`Layout`]), and gives its
//! IFD to the readers of the tags' rules only for the later layouts
//! ([`MakerNote::tagged`]). A short-header MakerNote gives no PreviewIFD
//! and no metadata, only its entries in the raw view.
//!
//! A block that starts with the short header is of that layout. Any other
//! block that starts with the signature is of the embedded layout or of
//! none. Any other block is read as a bare IFD. The Make is not looked at
//! here: the format's reader has taken the file for a Nikon one by its
//! Make ([`MakerNote::MAKE`]). So a block of another maker's under a Nikon
//! Make is read as a bare IFD too, under the same checks. If it starts
//! with text, its first two bytes, taken for the number of entries, are
//! more than the limits or the block allow.
//!
//! Every offset found inside the block is checked against the block, not
//! only against the file. The MakerNote IFD and the PreviewIFD are read
//! inside the block ([`ifd_in`]), each with its whole entry table, and an
//! entry whose value lies outside the block is dropped. The PreviewIFD's
//! JPEG must lie inside the block too
//! ([`preview_candidate`](MakerNote::preview_candidate)).
//!
//! Nothing the block holds is an error. A block that does not hold
//! together costs what the MakerNote would have given, never the file, as
//! the NEF security notes ask (`docs/formats/nef/security.md`, item 4 of
//! the checklist).
//!
//! The NEF notes give each layout's bytes and the bodies that write it
//! (`docs/formats/nef/makernote-and-metadata.md`, section 1).

use std::io::{Read, Seek};

use super::metadata::crop_area;
use super::{PREVIEW_IFD, cipher, rules};
use crate::containers::tiff::{Block, Ifd, Tree, ifd_in, parse_header};
use crate::entries::{Directory, Entries, Lookup, SkippedDirectory};
use crate::error::{ErrorKind, Result, skip_damage};
use crate::formats::makernote::{Cipher, MakerNoteBlock, Picture, Reader};
use crate::formats::preview_finder::{self, Candidate};
use crate::formats::standard_tags::Standard;
use crate::geometry::Rectangle;
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::metadata::Metadata;

/// The signature a Nikon MakerNote of the embedded layout starts with, as
/// does one of the short-header layout: what tells both from the
/// headerless layout.
const SIGNATURE: &[u8; 6] = b"Nikon\0";

/// The 8 bytes a Nikon MakerNote of the short-header layout starts with:
/// the signature, then 1 and 0, where the embedded layout's version starts
/// with 2.
const SHORT_HEADER: &[u8; 8] = b"Nikon\0\x01\0";

/// Where the MakerNote IFD starts in a block of the short-header layout:
/// right after its header.
const SHORT_HEADER_LEN: u64 = SHORT_HEADER.len() as u64;

/// Where the inner TIFF header sits in a block of the embedded layout:
/// after the signature, two version bytes and two more.
pub(super) const HEADER_AT: u64 = 10;

/// The shortest block of the embedded layout: everything up to the end of
/// the inner TIFF header, which is 8 bytes long.
const MIN_LEN: u64 = HEADER_AT + 8;

/// A Nikon MakerNote of one of the layouts read here, its block found and
/// its MakerNote IFD read: what every use of the MakerNote starts from.
#[derive(Debug)]
pub(in crate::formats) struct MakerNote {
    /// The MakerNote IFD, which holds Nikon's tags: the IFD the inner
    /// header points at, the one at the block's first byte in the
    /// headerless layout, or the one 8 bytes in, in the short-header
    /// layout. It was read inside the block, so every value read from it
    /// lies inside the block.
    ///
    /// Its block, [`Ifd::block`], has the MakerNote's bytes as bounds. Its
    /// base is the inner TIFF header, or, in the other two layouts, the
    /// Exif IFD's. Its byte order, [`Ifd::order`], is the inner header's,
    /// which may differ from the file's, or in the other two layouts the
    /// Exif IFD's: the order of every number inside the block.
    ///
    /// Private, so that the readers of the tags' rules reach it only
    /// through [`tagged`](Self::tagged).
    ifd: Ifd,
    /// The layout the block was read in, which says whose rules read the
    /// MakerNote IFD's tags: none of the later layouts' read a
    /// short-header MakerNote's.
    layout: Layout,
    /// The PreviewIFD, which the MakerNote IFD's entry 0x0011 points to,
    /// read in the same block, with the same base and byte order
    /// ([`preview_ifd`]); or the directory the raw view lists as skipped
    /// when the entry is not one LONG or leads to none that can be read.
    /// Read with the MakerNote IFD, so that the preview and the raw view
    /// both take it from here. Always absent in the short-header layout,
    /// whose tag 0x0011, if it had one, would not be the PreviewIFD's.
    preview: Lookup<Ifd>,
}

impl MakerNote {
    /// The MakerNote IFD, for the readers of the tags' rules
    /// (`super::rules`): `None` for a MakerNote of the short-header
    /// layout, whose tags are numbered in a scheme of their own. So no
    /// rule of the later layouts reads a short-header MakerNote's tags,
    /// whichever reader asks.
    pub(super) fn tagged(&self) -> Option<&Ifd> {
        match self.layout {
            Layout::Embedded | Layout::Headerless => Some(&self.ifd),
            Layout::ShortHeader => None,
        }
    }
}

/// The layouts of a Nikon MakerNote's block that are read here, as its
/// first bytes tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layout {
    /// The embedded layout: the signature, a version and a TIFF header of
    /// the block's own, 10 bytes in.
    Embedded,
    /// The headerless layout: a bare IFD at the block's first byte.
    Headerless,
    /// The short-header layout: an IFD after the 8 bytes `Nikon\0\1\0`,
    /// whose tags are numbered in a scheme of their own.
    ShortHeader,
}

impl Reader for MakerNote {
    /// `NIKON`, the manufacturer's name that a Nikon camera's Make starts
    /// with. The NEF claim and the JPEG reader look for it in IFD0's Make
    /// before they take a file for a Nikon one.
    const MAKE: &'static [u8] = b"NIKON";

    /// The Nikon MakerNote of the file in `src`, whose IFDs are `tree`,
    /// read within `limits`, with its PreviewIFD when it has one.
    ///
    /// [`Lookup::Absent`] when the file has no Exif IFD or no MakerNote,
    /// when the MakerNote's inner header does not hold together
    /// ([`embedded_ifd`]), or when it is of the short-header layout in a
    /// big-endian structure ([`short_header_ifd`]). [`Lookup::Skipped`]
    /// when the MakerNote IFD does not hold together: the raw view lists it
    /// as skipped.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn lookup<R: Read + Seek>(
        src: &mut Source<R>,
        tree: &Tree,
        limits: &Limits,
    ) -> Result<Lookup<MakerNote>> {
        let Some(block) = MakerNoteBlock::find(tree) else {
            return Ok(Lookup::Absent);
        };
        let head = block.first_bytes(src, SHORT_HEADER_LEN)?;
        let (layout, ifd) = if head.as_slice() == SHORT_HEADER {
            (Layout::ShortHeader, short_header_ifd(src, &block, limits)?)
        } else if head.starts_with(SIGNATURE) {
            (Layout::Embedded, embedded_ifd(src, &block, limits)?)
        } else {
            // A bare IFD at the block's first byte.
            (Layout::Headerless, block.makernote_ifd_at(src, 0, limits)?)
        };
        let ifd = match ifd {
            Lookup::Found(ifd) => ifd,
            Lookup::Skipped(skipped) => return Ok(Lookup::Skipped(skipped)),
            Lookup::Absent => return Ok(Lookup::Absent),
        };
        let preview = match layout {
            Layout::Embedded | Layout::Headerless => preview_ifd(src, &ifd, limits)?,
            // Its tags are not the later layouts': no tag 0x0011 is followed.
            Layout::ShortHeader => Lookup::Absent,
        };
        Ok(Lookup::Found(MakerNote {
            ifd,
            layout,
            preview,
        }))
    }

    /// The default crop `standard` holds, or else the MakerNote's CropArea
    /// ([`raw_crop`](super::raw_crop)).
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn raw_crop<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        standard: &Standard,
    ) -> Result<Option<Rectangle>> {
        let crop_area = crop_area(src, self, standard.metadata.raw_size)?;
        Ok(super::raw_crop(standard.default_crop, crop_area))
    }

    /// What the MakerNote adds to the standard tags, as
    /// [`metadata`](fn@super::metadata) reads it.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn metadata<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        standard: Standard,
        picture: Picture,
        cipher: Cipher,
    ) -> Result<Metadata> {
        let key = match cipher {
            Cipher::Nikon(key) => key,
            Cipher::None | Cipher::Sony => None,
        };
        super::metadata(src, self, standard, picture, key)
    }

    /// Where the MakerNote's preview JPEG is, as a candidate for the shared
    /// finder: the JPEG its PreviewIFD declares, held to the block
    /// ([`preview_finder::candidate`]).
    ///
    /// `None` when the MakerNote has no PreviewIFD, when its
    /// JPEGInterchangeFormat or JPEGInterchangeFormatLength breaks its rule,
    /// one LONG each, as Nikon writes them, or when the JPEG they declare
    /// does not lie inside the block.
    fn preview_candidate(&self) -> Option<Candidate> {
        let preview = self.preview.as_ref().found()?;
        let [offset] = preview.held(rules::JPEG_INTERCHANGE_FORMAT)?;
        let [length] = preview.held(rules::JPEG_INTERCHANGE_FORMAT_LENGTH)?;
        // An empty JPEG is passed on: the finder drops it with the others.
        preview_finder::candidate(preview.block(), offset.into(), length.into())
    }

    /// Adds the MakerNote's directories to `entries`: the MakerNote IFD,
    /// then the PreviewIFD, under the tag of the entry that points to it,
    /// or the PreviewIFD as skipped when it could not be read. The
    /// PreviewIFD is added only when the MakerNote IFD was, so that no
    /// PreviewIFD is listed without its MakerNote.
    fn add_entries(&self, entries: &mut Entries) {
        if entries.push(Directory::MakerNote, &self.ifd) {
            match &self.preview {
                Lookup::Found(preview) => {
                    entries.push(Directory::MakerNoteSub(PREVIEW_IFD), preview);
                }
                Lookup::Skipped(skipped) => entries.skip(*skipped),
                Lookup::Absent => {}
            }
        }
    }

    /// Nikon's cipher, with the file's key, found as the file is opened
    /// ([`cipher::read_key`]). A MakerNote of the short-header layout
    /// numbers its tags in a scheme of its own, so none of its entries is
    /// an encrypted record.
    fn cipher<R: Read + Seek>(&self, src: &mut Source<R>, standard: &Metadata) -> Result<Cipher> {
        if self.tagged().is_none() {
            return Ok(Cipher::None);
        }
        Ok(Cipher::Nikon(cipher::read_key(src, self, standard)?))
    }
}

/// The Nikon MakerNote of the file in `src`, as
/// [`lookup`](Reader::lookup) finds it; `None` when it gives none.
///
/// # Errors
///
/// As for [`lookup`](Reader::lookup).
#[cfg(test)]
pub(in crate::formats) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
) -> Result<Option<MakerNote>> {
    Ok(MakerNote::lookup(src, tree, limits)?.found())
}

/// The PreviewIFD of the MakerNote whose IFD is `ifd`, read within
/// `limits`: the IFD at the offset its entry 0x0011 holds, inside the
/// MakerNote's block, with its base and byte order.
///
/// [`Lookup::Absent`] when the entry is missing. [`Lookup::Skipped`] when
/// the entry breaks its rule, one LONG as Nikon writes it, with no offset,
/// since its value is not read as one; or when the IFD does not hold
/// together inside the block, as when it lies past the MakerNote's
/// declared length. Neither counts toward [`Limits::max_ifds`]: the
/// MakerNote's IFDs are read apart from the walk, which counts its own.
///
/// # Errors
///
/// `Io` when the reader fails.
fn preview_ifd<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    limits: &Limits,
) -> Result<Lookup<Ifd>> {
    let Some([pointer]) = ifd.held(rules::PREVIEW_IFD) else {
        if ifd.entry(PREVIEW_IFD).is_none() {
            return Ok(Lookup::Absent);
        }
        return Ok(Lookup::Skipped(SkippedDirectory::new(
            Directory::MakerNote,
            Some(PREVIEW_IFD),
            None,
            ErrorKind::Malformed,
        )));
    };
    Ok(
        match ifd_in(src, ifd.block(), pointer.into(), ifd.order(), limits)? {
            Ok(preview) => Lookup::Found(preview),
            Err(kind) => Lookup::Skipped(SkippedDirectory::new(
                Directory::MakerNote,
                Some(PREVIEW_IFD),
                ifd.block().at(pointer.into()),
                kind,
            )),
        },
    )
}

/// The MakerNote IFD of `block`, a block that starts with the signature,
/// read within `limits`: the IFD the inner TIFF header points at, with that
/// header as the base.
///
/// [`Lookup::Absent`] when the block is too short for the header, or the
/// header does not hold together.
///
/// [`Lookup::Skipped`] when the header holds together and the IFD it
/// points at does not.
///
/// # Errors
///
/// `Io` when the reader fails.
fn embedded_ifd<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNoteBlock<'_>,
    limits: &Limits,
) -> Result<Lookup<Ifd>> {
    let range = makernote.range();
    if range.end.saturating_sub(range.start) < MIN_LEN {
        return Ok(Lookup::Absent);
    }
    let Some(base) = range.start.checked_add(HEADER_AT) else {
        return Ok(Lookup::Absent);
    };
    let block = Block::new(base, range.clone());
    let Some(header) = skip_damage(parse_header(src, &block))? else {
        return Ok(Lookup::Absent);
    };
    let found = ifd_in(src, &block, header.ifd0, header.order, limits)?;
    Ok(makernote.looked(found, block.at(header.ifd0)))
}

/// The MakerNote IFD of `makernote`, a block of the short-header layout,
/// read within `limits`: the IFD right after its 8 bytes, read as the
/// structure that holds the MakerNote reads its own IFDs, with that
/// structure's header as the base ([`MakerNoteBlock::makernote_ifd_at`]).
///
/// [`Lookup::Absent`] when that structure is big-endian. Every file known
/// to have the layout is little-endian, outside the MakerNote and inside.
/// The sources disagree on a big-endian one: one says its numbers are
/// always little-endian, another reads them in the structure's byte
/// order. So such a block is left unread rather than read by a guess
/// (`docs/formats/nef/makernote-and-metadata.md`, section 1).
///
/// [`Lookup::Skipped`] when the IFD does not hold together inside the
/// block.
///
/// # Errors
///
/// `Io` when the reader fails.
fn short_header_ifd<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNoteBlock<'_>,
    limits: &Limits,
) -> Result<Lookup<Ifd>> {
    if makernote.order() != ByteOrder::Little {
        return Ok(Lookup::Absent);
    }
    makernote.makernote_ifd_at(src, SHORT_HEADER_LEN, limits)
}

#[cfg(test)]
mod tests;
