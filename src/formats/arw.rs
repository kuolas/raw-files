// SPDX-License-Identifier: GPL-3.0-or-later

//! The Sony ARW reader: how the crate recognizes a Sony RAW file, and how
//! it finds the file's previews and reads its metadata.
//!
//! Sony's RAW files are one family:
//!
//! - ARW, which every Sony body since 2006 writes;
//! - SRF and SR2, which the earliest bodies wrote;
//! - ARQ, which Sony's software makes from several pixel-shift frames.
//!
//! Each is one TIFF container with Sony's additions inside: a MakerNote, a
//! private directory, compressed or encrypted raw data. A few cameras that
//! Hasselblad sold under its own name write ARW files too.
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a file is a Sony RAW file, by IFD0's Make,
//!   for a Hasselblad Make by Sony's private pointer, and by whether the
//!   file is a picture.
//! - [`parse`] reads the file as every TIFF-based format does
//!   ([`parse_tiff`]), with [`sony`], the reader every format whose files
//!   carry Sony's MakerNote shares, and Sony's private directory
//!   ([`private_ifd`]).
//! - [`raw_layout`] tells how a file lays its raw samples out, when a
//!   caller asks for them, and at opening the size of the raw data where
//!   Sony records it apart from the raw directory.
//! - [`dslr_a100`] finds the raw data of the one body whose file has no
//!   directory for it. [`minolta_block`] reads the block that gives its size,
//!   which the bodies after it write too.
//! - [`raw_levels`] then reads what develops the samples, most of it from
//!   the encrypted directory that Sony's private one points at
//!   ([`encrypted_ifd`], [`keystream`]).
//!
//! A Sony camera writes its JPEG previews into the IFDs of IFD0's chain,
//! never into a SubIFD:
//!
//! - IFD0 holds a medium one;
//! - IFD1 holds a thumbnail;
//! - IFD2 holds a full-size one, on bodies that write version 4.0 or later
//!   of Sony's file format.
//!
//! The SRF files of the earliest bodies are the exception: their IFD0
//! describes the raw data, and their only JPEG is in IFD1. On every other
//! body but the DSLR-A100, the raw data is in IFD0's one SubIFD. The shared
//! TIFF preview finder does all the work, over the whole tree
//! ([`parse_tiff`]). Sony's MakerNote points at no preview that the IFDs
//! do not list, so no candidate is added.
//!
//! On the newest bodies the raw data can look like a preview. A lossless
//! raw is stored as tiles of lossless JPEG, and a medium or small raw is a
//! YCbCr image, as IFD2's JPEG is. The finder keeps them out by its test
//! for raw data ([`is_raw`](crate::formats::preview_finder::is_raw)), and
//! drops a lossless frame behind it.
//!
//! The sizes of each body's previews, and where the SRF files and the
//! DSLR-A100 keep their raw data, are in the ARW notes
//! (`docs/formats/arw/container-and-previews.md`, sections 1.3 and 4).
//!
//! The MakerNote's FileFormat tag gives a version, but this reader never
//! needs it. The version follows the firmware rather than the body, and
//! the previews are found the same way whatever it says.
//!
//! Nothing the file holds is an error of this reader's. Damage costs only
//! what it touches ([`skip_damage`](crate::error::skip_damage)), and only
//! a failure of the reader is an error.
//!
//! The ARW notes say what each kind of file holds
//! (`docs/formats/arw/container-and-previews.md`, section 1.3). A sample
//! cited here by number is the file of that number on raw.pixls.us.

mod dslr_a100;
pub(super) mod encrypted_ifd;
mod keystream;
mod minolta_block;
pub(super) mod raw_layout;
pub(super) mod raw_levels;

use std::io::{Read, Seek};

use super::{
    FormatSpec, Parsed, first_ifd_is_tiled, has_cr2_header, is_dng, is_picture, make_starts_with,
    parse_tiff,
};
use crate::containers::tiff::{Ifd, Tree, ifd_in};
use crate::entries::{Directory, Lookup, SkippedDirectory};
use crate::error::ErrorKind;
use crate::error::Result;
use crate::format::Format;
use crate::formats::makernote::{Reader, sony};
use crate::formats::raw_decoder::{Maker, sony_arw1};
use crate::formats::raw_source::RawSource;
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::camera_settings::image_quality::RawCompression;

/// The manufacturer's name that a Hasselblad camera's Make starts with,
/// compared without regard to case.
const HASSELBLAD: &[u8; 10] = b"HASSELBLAD";

/// The ARW format's entry in the TIFF container's list of formats.
pub(crate) fn spec<R: Read + Seek>() -> FormatSpec<R, Tree> {
    FormatSpec {
        format: Format::Arw,
        claims,
        parse,
    }
}

/// Whether the file whose TIFF structure is `tree` is a Sony RAW file. It
/// is when all four hold:
///
/// - it is not a DNG ([`is_dng`]), and has no CR2's header
///   ([`has_cr2_header`]);
/// - its IFD0 is not stored in tiles ([`first_ifd_is_tiled`]), as no
///   ARW's, SRF's, SR2's or ARQ's measured is;
/// - it is not a picture ([`is_picture`]);
/// - its IFD0's Make starts with `SONY`, the Sony reader's
///   [`MAKE`](Reader::MAKE) ([`make_starts_with`]), or starts with
///   `HASSELBLAD` in an IFD0 that holds Sony's private pointer
///   ([`private_pointer`]).
///
/// Every Sony body writes `SONY`, some padded with spaces, which
/// [`make_starts_with`] trims
/// (`docs/formats/arw/makernote-and-metadata.md`, section 9.3). The SRF
/// files of the earliest bodies carry no private pointer, so the pointer is
/// not asked of a Sony Make.
///
/// A Hasselblad Make needs the pointer. A few Sony cameras that Hasselblad
/// sold under its own name, such as the Lunar, a NEX-7 inside, write
/// ordinary ARW files (sample 4051). Their Make is `HASSELBLAD`, and their
/// IFD0 holds the pointer among Sony's structures. Hasselblad's own cameras
/// write 3FR, FFF and DNG files under the same Make. In exiv2's metadata
/// dumps of the 24 that raw.pixls.us lists, read in place of the files, no
/// 3FR or FFF file holds the pointer, and both DNG files hold DNGVersion
/// (`docs/formats/arw/test-data.md`, section 3.2). The first test, for
/// every Make, has ruled DNGVersion out, so this branch asks only for the
/// pointer.
///
/// The rule rests on those 24 dumps and the one Lunar sample. A 3FR or FFF
/// file with the pointer, a Hasselblad DNG without DNGVersion, or a
/// Sony-built Hasselblad without the pointer would call for checking it
/// again.
///
/// Under either Make, the file must not be tiled in IFD0, nor be a
/// picture. A TIFF picture
/// carries its camera's Make as a raw file does, and what IFD0 describes
/// tells the two apart. A Sony RAW file's IFD0 holds a small copy of the
/// picture and says so, or, in an SRF, raw data. A TIFF picture's holds
/// the picture itself (`docs/formats/tiff/container-and-metadata.md`,
/// section 2). The picture is asked before the Make, so that a picture is
/// read as TIFF whatever its Make, even one too long to read. That costs
/// a Sony RAW file no read: its IFD0 fails on tags held in their entries
/// before any value is read, on NewSubfileType, or in an SRF on the
/// StripOffsets it lacks. A tiled IFD0 is refused before the Make too,
/// so that an editor's tiled export that is no picture, such as
/// grayscale in tiles, is not taken for a Sony RAW file.
///
/// # Errors
///
/// As for [`make_starts_with`] and [`is_picture`].
fn claims<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    if is_dng(tree)
        || has_cr2_header(src, tree)?
        || first_ifd_is_tiled(tree)
        || is_picture(src, tree)?
    {
        return Ok(false);
    }
    // The pointer is tested before the Hasselblad Make because it costs no
    // read, and the Make was read once already.
    Ok(make_starts_with(src, tree, sony::MakerNote::MAKE)?
        || (private_pointer(tree).is_some() && make_starts_with(src, tree, HASSELBLAD)?))
}

/// The rule of the one tag this reader reads itself: IFD0's
/// DNGPrivateData, as Sony writes it (ADR011).
mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, Held};

    pub(super) const DNG_PRIVATE_DATA: Held<[u8; 4]> =
        Held::new(tags::DNG_PRIVATE_DATA, &[FieldType::Byte]);
}

/// IFD0's pointer to Sony's private directory, SR2Private, in the shape
/// Sony writes it: the four bytes of the DNGPrivateData entry, of type
/// BYTE, which hold the directory's offset. A DNG's DNGPrivateData is a
/// block of a maker's own data, of any length, and is not one. Asking for
/// this shape keeps such a block out, even in a file without DNGVersion.
fn private_pointer(tree: &Tree) -> Option<[u8; 4]> {
    tree.ifd0().held(rules::DNG_PRIVATE_DATA)
}

/// Sony's private directory, SR2Private, of the file in `src` whose IFDs
/// are `tree`, read within `limits`. It is an ordinary IFD, at the offset
/// IFD0's pointer holds in the file's byte order ([`private_pointer`]). Its
/// offsets count from the start of the file, as IFD0's do.
///
/// [`Lookup::Absent`] when the file has no such pointer.
/// [`Lookup::Skipped`], for the raw view to list, when the pointer leads:
///
/// - to no IFD that holds together inside the file;
/// - to an IFD with an entry that cannot be read, as the walk takes a
///   SubIFD. The DSLR-A100's leads to a Minolta block that is no IFD
///   (`docs/formats/arw/container-and-previews.md`, section 1.3). Its
///   first bytes count 19,712 entries, more than the default limits allow.
///   Under limits that allow them, they read as entries of types TIFF does
///   not define.
///
/// No SR2Private measured has an entry that cannot be read. Only its table
/// is read. Its entries locate the SR2SubIFD, which is encrypted, and hold
/// the key. That directory is read only with the raw data
/// ([`encrypted_ifd`]).
///
/// # Errors
///
/// `Io` when the reader fails.
fn private_ifd<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
) -> Result<Lookup<Ifd>> {
    let Some(pointer) = private_pointer(tree) else {
        return Ok(Lookup::Absent);
    };
    let ifd0 = tree.ifd0();
    let order = ifd0.order();
    let offset = u64::from(order.u32(pointer));
    let kind = match ifd_in(src, ifd0.block(), offset, order, limits)? {
        Ok(ifd) if ifd.invalid_entries() == 0 => return Ok(Lookup::Found(ifd)),
        Ok(_) => ErrorKind::Malformed,
        Err(kind) => kind,
    };
    Ok(Lookup::Skipped(SkippedDirectory::new(
        Directory::Ifd(0),
        Some(rules::DNG_PRIVATE_DATA.tag()),
        ifd0.block().at(offset),
        kind,
    )))
}

/// Reads the previews, the metadata and the entries of a file that
/// [`claims`] accepted, as every TIFF-based format reads them
/// ([`parse_tiff`]), with the Sony MakerNote reader and Sony's private
/// directory ([`private_ifd`]), and with the raw size Sony records apart from
/// the raw directory's ([`raw_layout::raw_size`]). Sony's MakerNote adds no
/// preview. What describes a DSLR-A100's raw data is no directory, and is read
/// apart ([`dslr_a100`]).
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse<R: Read + Seek>(src: &mut Source<R>, tree: &Tree, limits: &Limits) -> Result<Parsed> {
    let mut parsed = parse_tiff::<sony::MakerNote, R>(
        src,
        tree,
        limits,
        Some(private_ifd),
        Some(raw_layout::raw_size),
        Maker::sony,
    )?;
    if let Some(RawSource::Directories(raw)) = &mut parsed.raw
        && raw.is_dslr_a100_without_directory()
        && let Some(stream) = dslr_a100::raw_data(src, tree)?
    {
        // It records no place of the picture.
        parsed.metadata.raw_size = Some(stream.size);
        parsed.metadata.image_size = Some(stream.size);
        // Its block says this depth, or there would be no stream.
        let settings = &mut parsed.metadata.camera_settings;
        settings.raw_bit_depth = Some(sony_arw1::BIT_DEPTH);
        // No tag names the compression. The layout has one coding.
        settings.raw_compression = Some(RawCompression::Lossless);
        raw.set_stream(stream);
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests;
