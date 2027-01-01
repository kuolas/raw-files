// SPDX-License-Identifier: GPL-3.0-or-later

//! The TIFF reader: how the crate recognizes a TIFF picture, and how it
//! finds the file's previews and reads its metadata.
//!
//! A TIFF picture is a TIFF file whose first directory holds the picture
//! itself: what some cameras write in place of a JPEG, and editors export.
//! The Exif standard calls a camera's an uncompressed file (CIPA
//! DC-008-2026, 4.5.2 and 4.5.3). An editor may also export grayscale
//! or CMYK, 16-bit or 32-bit samples, extra samples such as an alpha
//! channel, compressed pixels or tiles. raw-files opens it as
//! a format of its own, as it opens a JPEG, through the same handle and
//! into the same types as a raw file (ADR014). It holds no raw data.
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a TIFF file is a picture, by the four points
//!   that tell one from a raw file ([`is_picture`]). The Make does not
//!   decide: a picture of any maker is claimed.
//! - [`parse`] reads the MakerNote with the reader of the maker that
//!   IFD0's Make names ([`makernote::lookup_by_make`]), as every picture format
//!   does, and the standard tags with the shared reader. Then
//!   [`picture::metadata`] sets the picture's own size, IFD0's, and keeps
//!   the focus points only when their frame has the picture's shape.
//! - `parse` then reads IFD0's XMP packet and IIM block, as in a raw file,
//!   checks the JPEGs the tree and the MakerNote declare, and offers the
//!   pixels of the picture and of the thumbnail as previews.
//!
//! A TIFF picture's own pixels, the picture in IFD0 and the thumbnail in
//! IFD1, are previews in [`PreviewFormat::Rgb8`](crate::PreviewFormat::Rgb8)
//! when each lies in the file as one run of 8-bit RGB pixels
//! ([`preview_finder::pixel_preview`]). A picture stored as one JPEG
//! stream is a JPEG preview. A picture whose pixels are not three 8-bit
//! RGB samples, compressed in another way, in tiles, in planes of one
//! sample each, or in strips that are not one run, is no preview, and
//! the file still opens.
//!
//! Damage costs only what it touches, as in a raw file. A MakerNote that
//! does not hold together costs what it would have given, and an XMP
//! packet or an IIM block that does not read costs only itself. Only a
//! failure of the reader is an error.
//!
//! What the file is, and how a picture is told from a raw file, is in the
//! TIFF notes (`docs/formats/tiff/container-and-metadata.md`, sections 1
//! to 3).

use std::io::{Read, Seek};

use super::makernote::{self, Cipher, MakerNoteBlock};
use super::picture;
use super::preview_finder::{self, ListBudget};
use super::standard_tags;
use super::{FormatSpec, Parsed, TIFF_UNCLAIMED, has_cr2_header, is_picture, tiff_iim, tiff_xmp};
use crate::containers::tiff::{Ifd, Tree};
use crate::entries::{Entries, Lookup};
use crate::error::{Error, Result};
use crate::format::Format;
use crate::io::Source;
use crate::limits::Limits;

/// The TIFF format's entry in the TIFF container's list of formats.
pub(crate) fn spec<R: Read + Seek>() -> FormatSpec<R, Tree> {
    FormatSpec {
        format: Format::Tiff,
        claims,
        parse,
    }
}

/// Whether the TIFF file whose IFDs are `tree` is a TIFF picture
/// ([`is_picture`]), whatever its Make. One with a CR2's header is a CR2, whatever its
/// first directory describes ([`has_cr2_header`]).
///
/// The NEF and ARW readers claim a file only when it is no picture, and the CR2
/// reader only one with that header, so no
/// file is claimed by two formats, and the order of the list does not
/// decide.
///
/// # Errors
///
/// As for [`is_picture`]: `Io` when the reader fails.
fn claims<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    Ok(!has_cr2_header(src, tree)? && is_picture(src, tree)?)
}

/// Reads the previews, the metadata and the entries of a TIFF picture that
/// [`claims`] accepted, whose IFDs are `tree`.
///
/// The MakerNote is read once, within `limits`, by the reader of the maker
/// that IFD0's Make names ([`makernote::lookup_by_make`]), and the standard tags by
/// the shared reader. Then:
///
/// - **The metadata** is the standard tags', with what the MakerNote adds
///   for a picture ([`picture::metadata`]). The image size is IFD0's
///   ImageWidth and ImageLength, as the claim read them
///   ([`preview_finder::picture_size`]). There is no raw size, and no JPEG
///   quality or JPEG compression: the file holds no JPEG the camera wrote,
///   though its MakerNote may record the camera's JPEG setting.
/// - **The XMP packet** is IFD0's tag 0x02BC, read as in a raw file
///   ([`tiff_xmp`]), and **the IIM block** IFD0's tag 0x83BB, else
///   resource 1028 of its tag 0x8649 ([`tiff_iim`]).
/// - **The previews** are the JPEGs the tree's IFDs declare and the
///   MakerNote's own ([`makernote::MakerNote::preview_candidate`]), checked
///   as in a raw file ([`preview_finder::declared_candidates`],
///   [`preview_finder::check`]). IFD0 is asked first, whatever its
///   NewSubfileType says, so a picture stored as one JPEG stream is a
///   preview. Then the pixels: first IFD0's picture,
///   whatever its NewSubfileType says ([`preview_finder::pixel_preview`]),
///   then those of the tree's other IFDs that are not raw data, the
///   thumbnail among them ([`preview_finder::pixel_previews`]). Each
///   is shown upright by IFD0's orientation, and a position gives one
///   preview, the first found: so the picture keeps its place against
///   another IFD that names the same bytes. A raw file's finder
///   ([`preview_finder::find`]) takes the same steps but the picture's.
/// - **The entries** are those of every directory of the tree, then the
///   MakerNote's, or the MakerNote IFD listed as skipped.
/// - **The cipher** of the records the MakerNote hides is its maker's,
///   with Nikon's key found from the file ([`makernote::MakerNote::cipher`]).
///
/// # Errors
///
/// `Io` when the reader fails. `UnknownFormat`, with the message detection
/// gives a TIFF file no format claims, for a tree whose IFD0 gives no
/// picture's size, which [`claims`] refuses and detection never passes
/// here.
fn parse<R: Read + Seek>(src: &mut Source<R>, tree: &Tree, limits: &Limits) -> Result<Parsed> {
    let Some(size) = preview_finder::picture_size(src, tree.ifd0())? else {
        return Err(Error::unknown_format(TIFF_UNCLAIMED));
    };
    let makernote =
        makernote::lookup_by_make(src, tree, limits, |_| Ok(MakerNoteBlock::find(tree)))?;
    let standard = standard_tags::read(src, tree)?;
    let cipher = match &makernote {
        Lookup::Found(makernote) => makernote.cipher(src, &standard.metadata)?,
        Lookup::Skipped(_) | Lookup::Absent => Cipher::None,
    };
    let found = makernote.as_ref().found().map(Box::as_ref);
    let mut metadata = picture::metadata(src, standard, found, cipher, size)?;
    metadata.camera_settings.jpeg_quality = None;
    metadata.camera_settings.jpeg_compression = None;
    metadata.xmp = tiff_xmp(src, tree.ifd0(), limits)?;
    metadata.iim = tiff_iim(src, tree.ifd0(), limits)?;
    let ifds = preview_finder::image_ifds(src, tree)?;
    // IFD0's own JPEG, as its pixels below, whatever its NewSubfileType
    // says; then the other IFDs'. A position gives one candidate.
    let mut candidates = preview_finder::declared_candidates(src, &[tree.ifd0()]);
    candidates.extend(preview_finder::declared_candidates(src, &ifds));
    candidates.extend(found.and_then(|makernote| makernote.preview_candidate()));
    let orientation = preview_finder::orientation(tree);
    let mut previews = preview_finder::check(src, &candidates, orientation, limits)?;
    let mut budget = ListBudget::default();
    let picture = preview_finder::pixel_preview(src, tree.ifd0(), orientation, &mut budget)?;
    preview_finder::add_new(&mut previews, picture);
    // IFD0 was asked: the others alone, so that its lists are read once.
    let others: Vec<&Ifd> = ifds
        .iter()
        .copied()
        .filter(|&ifd| !std::ptr::eq(ifd, tree.ifd0()))
        .collect();
    let pixels = preview_finder::pixel_previews(src, &others, orientation, &mut budget)?;
    preview_finder::add_new(&mut previews, pixels);
    let mut entries = Entries::of_tree(tree);
    match &makernote {
        Lookup::Found(makernote) => makernote.add_entries(&mut entries),
        Lookup::Skipped(skipped) => entries.skip(*skipped),
        Lookup::Absent => {}
    }
    Ok(Parsed {
        previews,
        metadata,
        entries,
        cipher,
        raw: None,
    })
}

#[cfg(test)]
mod tests;
