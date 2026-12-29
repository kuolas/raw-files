// SPDX-License-Identifier: GPL-3.0-or-later

//! The Sony MakerNote's block: its layout, told by its first bytes, and
//! the MakerNote IFD, read once, into a [`MakerNote`]. It holds the Sony
//! reader's side of the MakerNote readers' trait ([`Reader`]).
//!
//! The ARW notes give the layouts
//! (`docs/formats/arw/makernote-and-metadata.md`, section 1).

use std::io::{Read, Seek};

use crate::containers::tiff::Ifd;
#[cfg(test)]
use crate::containers::tiff::Tree;
use crate::entries::{Directory, Entries, Lookup};
use crate::error::Result;
#[cfg(test)]
use crate::formats::makernote;
use crate::formats::makernote::{Cipher, MakerNoteBlock, Picture, Reader};
use crate::formats::standard_tags::Standard;
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::Metadata;

/// The header of the DSLR-A100's MakerNote (`SONY DSC `, then three NULs),
/// which ExifTool's documentation also lists for the DSC compacts' JPEG
/// files.
const SONY_DSC: &[u8; 12] = b"SONY DSC \0\0\0";

/// A header ExifTool's documentation lists for Sony files (`SONY CAM `,
/// then three NULs), seen in no sample.
const SONY_CAM: &[u8; 12] = b"SONY CAM \0\0\0";

/// A header ExifTool's documentation lists for Sony files (`SONY MOBILE`),
/// seen in no sample; the twelfth byte is not looked at.
const SONY_MOBILE: &[u8; 11] = b"SONY MOBILE";

/// A header ExifTool's documentation lists for Sony files (two NULs, then
/// `SONY PIC` and a NUL), seen in no sample; the twelfth byte is not looked
/// at.
const SONY_PIC_HEADER: &[u8; 11] = b"\0\0SONY PIC\0";

/// A header ExifTool's documentation lists for Sony files (`VHAB`, five
/// spaces and a NUL), seen in no sample; the last two of the twelve bytes
/// are not looked at.
const VHAB: &[u8; 10] = b"VHAB     \0";

/// The headers that put the MakerNote IFD [`HEADER_LEN`] bytes into the
/// block.
const HEADERS: [&[u8]; 5] = [SONY_DSC, SONY_CAM, SONY_MOBILE, SONY_PIC_HEADER, VHAB];

/// How far into the block the MakerNote IFD starts after a header.
const HEADER_LEN: u64 = 12;

/// The start of an Olympus-format MakerNote from a Sony compact's JPEG
/// file (`SONY PI` and a NUL), with Olympus's tags.
const SONY_PI: &[u8; 8] = b"SONY PI\0";

/// The start of another Olympus-format MakerNote from a Sony compact's
/// JPEG file (`PREMI` and a NUL), with Olympus's tags.
const PREMI: &[u8; 6] = b"PREMI\0";

/// The start of a MakerNote of text from a Sony compact's JPEG file
/// (`SONY PIC` and a NUL).
const SONY_PIC: &[u8; 9] = b"SONY PIC\0";

/// The starts of the blocks that hold no Sony directory.
const NOT_SONY: [&[u8]; 3] = [SONY_PI, PREMI, SONY_PIC];

/// A Sony MakerNote, its block found and its IFD read: what every use of
/// the MakerNote starts from.
#[derive(Debug)]
pub(in crate::formats) struct MakerNote {
    /// The MakerNote IFD, which holds Sony's tags: at the block's start, or
    /// 12 bytes in after a header. It was read inside the block, so every
    /// value read from it lies inside the block.
    ///
    /// Its block, [`Ifd::block`], is the MakerNote's: its bytes as bounds,
    /// and offsets that count from the header of the TIFF structure the camera
    /// wrote it in.
    pub(super) ifd: Ifd,
}

/// The Sony reader's MakerNote. It keeps the default
/// [`preview_candidate`](Reader::preview_candidate), none: Sony's MakerNote
/// points at no preview that the file's IFDs do not list.
impl Reader for MakerNote {
    /// `SONY`, the manufacturer's name that a Sony camera's Make starts
    /// with. The ARW claim and the JPEG reader look for it in IFD0's Make
    /// before they take a file for a Sony one.
    const MAKE: &'static [u8] = b"SONY";

    /// The Sony MakerNote of the file in `src` whose bytes are `block`, read
    /// within `limits`.
    ///
    /// [`Lookup::Absent`] when the block holds no Sony directory.
    /// [`Lookup::Skipped`] when its IFD does not hold together inside the
    /// block: the raw view lists it as skipped.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn lookup<R: Read + Seek>(
        src: &mut Source<R>,
        block: &MakerNoteBlock,
        limits: &Limits,
    ) -> Result<Lookup<MakerNote>> {
        let head = block.first_bytes(src, HEADER_LEN)?;
        let Some(skip) = ifd_start(&head) else {
            return Ok(Lookup::Absent);
        };
        // The base and the byte order of the structure that held the block.
        let ifd = block.makernote_ifd_at(src, skip, limits)?;
        Ok(ifd.map(|ifd| MakerNote { ifd }))
    }

    /// The metadata of the file: what the standard tags gave, with what
    /// the MakerNote records, as [`metadata`](fn@super::metadata) reads it.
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
        super::metadata(src, self, standard, picture, cipher)
    }

    /// Adds the MakerNote IFD to `entries`, as the directory `MakerNote`.
    /// Its next-IFD pointer is never followed: on most files the slot holds
    /// the first value instead, and an SRF file's chain is enciphered.
    ///
    /// The records Sony enciphers, such as 0x2010 and 0x9050, are plain
    /// UNDEFINED entries, listed as recorded, neither marked nor deciphered
    /// (ADR023).
    fn add_entries(&self, entries: &mut Entries) {
        entries.push(Directory::MakerNote, &self.ifd);
    }

    /// Sony's cipher, which needs nothing from the file: it has no key.
    fn cipher<R: Read + Seek>(&self, _: &mut Source<R>, _: &Metadata) -> Result<Cipher> {
        Ok(Cipher::Sony)
    }
}

/// The Sony MakerNote of the file in `src`, as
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
    Ok(makernote::lookup::<MakerNote, R>(src, tree, limits)?.found())
}

/// How far into the block the MakerNote IFD starts, from `head`, the
/// block's first [`HEADER_LEN`] bytes at most. It is [`HEADER_LEN`] after
/// one of [`HEADERS`], and 0 without one. `None` when the block starts as
/// one of [`NOT_SONY`], and holds no Sony directory.
fn ifd_start(head: &[u8]) -> Option<u64> {
    if HEADERS.iter().any(|header| head.starts_with(header)) {
        Some(HEADER_LEN)
    } else if NOT_SONY.iter().any(|start| head.starts_with(start)) {
        None
    } else {
        Some(0)
    }
}

#[cfg(test)]
mod tests;
