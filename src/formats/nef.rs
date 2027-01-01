// SPDX-License-Identifier: GPL-3.0-or-later

//! The Nikon NEF reader: how the crate recognizes a NEF file, and how it
//! finds the file's previews and reads its metadata.
//!
//! A NEF file is a TIFF file written by a Nikon camera, with Nikon's own
//! additions inside: a MakerNote, compressed raw data. The NRW files of
//! Coolpix cameras are of the same TIFF family, and are read the same way.
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a file is a NEF, by IFD0's Make, and by
//!   whether the file is a picture.
//! - [`parse`] reads the file as every TIFF-based format does
//!   ([`parse_tiff`]), with [`nikon`], the reader every format whose files
//!   carry Nikon's MakerNote shares.
//! - [`raw_layout`] tells how a file lays its raw samples out, when a
//!   caller asks for them, and [`raw_pattern`] which color each measured,
//!   where the file says it wrong.
//!
//! A Nikon camera writes several JPEG previews beside the raw data: in the
//! SubIFDs, in IFD0 on some recent bodies, and in the MakerNote's
//! PreviewIFD. Most bodies keep, beside the JPEGs, a small thumbnail of
//! plain pixels in IFD0, a preview of pixels. The shared TIFF preview
//! finder finds them all over the whole tree. The PreviewIFD's JPEG is the
//! one candidate from outside the tree, out of the MakerNote that the NEF
//! reader reads once for the whole file ([`parse_tiff`]).
//!
//! Which body puts which preview where, and at what size, is in the NEF
//! notes (`docs/formats/nef/container-and-previews.md`, sections 3 and 4).
//!
//! Nothing the file holds is an error of this reader's. Damage costs only
//! what it touches ([`skip_damage`](crate::error::skip_damage)), and only
//! a failure of the reader is an error.
//!
//! The NEF notes say where a NEF keeps each of these
//! (`docs/formats/nef/container-and-previews.md` and
//! `docs/formats/nef/makernote-and-metadata.md`).

pub(super) mod raw_layout;
pub(super) mod raw_pattern;

use std::io::{Read, Seek};

use super::{
    FormatSpec, Parsed, first_ifd_is_tiled, has_cr2_header, is_dng, is_picture, make_starts_with,
    parse_tiff,
};
use crate::containers::tiff::Tree;
use crate::error::Result;
use crate::format::Format;
use crate::formats::makernote::{Reader, nikon};
use crate::formats::raw_decoder::Maker;
use crate::io::Source;
use crate::limits::Limits;

/// The NEF format's entry in the TIFF container's list of formats.
pub(crate) fn spec<R: Read + Seek>() -> FormatSpec<R, Tree> {
    FormatSpec {
        format: Format::Nef,
        claims,
        parse,
    }
}

/// Whether the file whose TIFF structure is `tree` is a NEF. It is when
/// all four hold:
///
/// - it is not a DNG ([`is_dng`]), and has no CR2's header
///   ([`has_cr2_header`]);
/// - its IFD0 is not stored in tiles ([`first_ifd_is_tiled`]), as no
///   NEF's or NRW's measured is;
/// - it is not a picture ([`is_picture`]);
/// - its IFD0's Make starts with `NIKON`, the Nikon reader's
///   [`MAKE`](Reader::MAKE) ([`make_starts_with`]).
///
/// Nikon writes `NIKON` on twelve Coolpix bodies, such as the E5700 and the
/// P7800, and `NIKON CORPORATION` on every other body checked: the prefix
/// covers both
/// (`docs/formats/nef/makernote-and-metadata.md`, section 8.3). The
/// MakerNote's `Nikon` signature does not decide, as no MakerNote's look
/// does ([`Reader::MAKE`]). Neither does the file's name.
///
/// The Make alone does not tell a NEF from the TIFF picture that some
/// Nikon bodies write in place of a JPEG: both carry it. What IFD0
/// describes does. A NEF's holds a small copy of the picture and says so,
/// and a TIFF picture's holds the picture itself
/// (`docs/formats/tiff/container-and-metadata.md`, section 2). The
/// picture is asked before the Make, so that a picture is read as TIFF
/// whatever its Make, even one too long to read. That costs a NEF no
/// read: its IFD0 fails on tags held in their entries, NewSubfileType
/// among them, before any value is read. A tiled IFD0 is refused before
/// the Make too, so that an editor's tiled export that is no picture,
/// such as grayscale in tiles, is not taken for a NEF.
///
/// # Errors
///
/// As for [`make_starts_with`] and [`is_picture`].
fn claims<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    Ok(!is_dng(tree)
        && !has_cr2_header(src, tree)?
        && !first_ifd_is_tiled(tree)
        && !is_picture(src, tree)?
        && make_starts_with(src, tree, nikon::MakerNote::MAKE)?)
}

/// Reads the previews, the metadata and the entries of a NEF file that
/// [`claims`] accepted, as every TIFF-based format reads them
/// ([`parse_tiff`]), with the Nikon MakerNote reader. The MakerNote adds
/// the JPEG of its PreviewIFD to the previews, and its PreviewIFD to the
/// entries. A NEF has no private directory. The raw size is never that of the
/// E5700's small copy ([`raw_layout::raw_size`]).
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse<R: Read + Seek>(src: &mut Source<R>, tree: &Tree, limits: &Limits) -> Result<Parsed> {
    parse_tiff::<nikon::MakerNote, R>(
        src,
        tree,
        limits,
        None,
        Some(raw_layout::raw_size),
        Maker::nikon,
    )
}

#[cfg(test)]
mod tests;
