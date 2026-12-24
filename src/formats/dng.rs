// SPDX-License-Identifier: GPL-3.0-or-later

//! The DNG reader: how the crate recognizes a DNG file, and how it finds the
//! file's previews and reads its metadata.
//!
//! DNG is the raw format Adobe publishes. A DNG file is a TIFF file with
//! more tags, which cameras, phones, drones and scanners write, and
//! converters write from other makers' raw files. Its specification says
//! what each directory holds and how its raw data is stored, so this reader
//! goes by the tags alone, whatever the camera (ADR028).
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a file is a DNG, by its DNGVersion.
//! - [`role`] says what a directory holds: the raw data at its full size, a
//!   preview, or neither. The raw formats without a specification are read
//!   by other signs ([`preview_finder::is_raw`]).
//! - [`parse`] finds the previews among the directories that hold one, and
//!   reads the metadata from the standard tags, with the sizes of the first
//!   directory that holds raw data and gives its width and height.
//! - [`newer_version`] says whether the raw data takes a reader of a newer
//!   version of the specification. Reading the raw data gives
//!   [`too_new`]'s error then, and one that names DNG otherwise: the crate
//!   decodes no DNG raw data yet.
//!
//! The first such directory is taken, never the largest: a converter may
//! keep an enhanced image, already demosaiced, beside the raw data. A file
//! with several, such as a pixel shift shot, gives the sizes of the first.
//!
//! Nothing the file holds is an error of this reader's. Damage costs only
//! what it touches, and only a failure of the reader is an error. A pointer
//! to bytes that are no directory costs nothing: the walk leaves it out.
//!
//! What the files hold is in the DNG notes
//! (`docs/formats/dng/container-and-metadata.md`, sections 1 to 3).

use std::io::{Read, Seek};

use super::makernote::Cipher;
use super::preview_finder::{self, BLACK_IS_ZERO, CFA, LINEAR_RAW, ListBudget, RGB, YCBCR};
use super::raw_decoder::{Maker, RawDirectories};
use super::standard_tags;
use super::{FormatSpec, Parsed, is_dng};
use crate::containers::tiff::{Ifd, Link, Tree};
use crate::entries::Entries;
use crate::error::{Error, Result};
use crate::format::Format;
use crate::io::Source;
use crate::limits::Limits;

/// The version of the DNG specification raw-files follows (ADR028).
const FOLLOWED: [u8; 4] = [1, 7, 1, 0];

/// The NewSubfileType of the raw data at its full size.
const FULL_SIZE: u32 = 0;

/// The NewSubfileType of a preview, or of a smaller copy of the raw data.
const PREVIEW: u32 = 1;

/// The rules of the tags this reader reads itself, all held in their
/// entries.
mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, Held};

    /// One unsigned number, a SHORT or a LONG.
    const NUMBER: &[FieldType] = &[FieldType::Short, FieldType::Long];
    /// Four numbers, a version of the specification.
    const VERSION: &[FieldType] = &[FieldType::Byte];

    pub(super) const NEW_SUBFILE_TYPE: Held<[u32; 1]> = Held::new(tags::NEW_SUBFILE_TYPE, NUMBER);
    /// NewSubfileType as one SLONG, which three files of one program write
    /// (883, 884 and 885).
    pub(super) const SIGNED_NEW_SUBFILE_TYPE: Held<[i32; 1]> =
        Held::new(tags::NEW_SUBFILE_TYPE, &[FieldType::SLong]);
    pub(super) const PHOTOMETRIC_INTERPRETATION: Held<[u32; 1]> =
        Held::new(tags::PHOTOMETRIC_INTERPRETATION, NUMBER);
    pub(super) const DNG_VERSION: Held<[u8; 4]> = Held::new(tags::DNG_VERSION, VERSION);
    pub(super) const DNG_BACKWARD_VERSION: Held<[u8; 4]> =
        Held::new(tags::DNG_BACKWARD_VERSION, VERSION);
}

/// The DNG format's entry in the TIFF container's list of formats.
pub(crate) fn spec<R: Read + Seek>() -> FormatSpec<R, Tree> {
    FormatSpec {
        format: Format::Dng,
        claims,
        parse,
    }
}

/// Whether the file whose TIFF structure is `tree` is a DNG ([`is_dng`]),
/// whatever its Make. The readers of the other formats on TIFF refuse such a
/// file, so no file is claimed by two formats, and the order of the list does
/// not decide.
///
/// # Errors
///
/// None: the tag counts by its presence, which costs no read.
fn claims<R: Read + Seek>(_src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    Ok(is_dng(tree))
}

/// What a directory of a DNG holds, of what this reader looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    /// The raw data at its full size: a mosaic or linear raw.
    Raw,
    /// A preview: a rendered picture, in grayscale, RGB or YCbCr.
    Preview,
}

/// What `ifd` holds, by the two tags the specification tells it by
/// (1.7.1.0, pp. 20 and 22); `None` when it holds neither of the two.
///
/// - Raw data at its full size has NewSubfileType 0, and
///   PhotometricInterpretation 32803, a mosaic, or 34892, linear raw.
/// - A preview has NewSubfileType 1, and PhotometricInterpretation 1, 2 or
///   6. A smaller copy of the raw data has the same NewSubfileType, and holds
///   the camera's own colors.
///
/// Every other NewSubfileType is neither: a mask, a depth map, an enhanced
/// image, and another rendering of the picture (65537), which a reader shows
/// only when asked for it. Two public files have one, 7273 and 6949, a
/// smaller copy between black bars.
///
/// A missing NewSubfileType is 0, as TIFF 6.0 has it (p. 36). No measured
/// file leaves it out of its raw data's directory. One of another shape gives
/// the directory no role, but for one SLONG, which three files write.
///
/// Both tags are held in their entries, so nothing is read from the file.
fn role(ifd: &Ifd) -> Option<Role> {
    let subfile = match ifd.held(rules::NEW_SUBFILE_TYPE) {
        Some([number]) => number,
        None if ifd.entry(rules::NEW_SUBFILE_TYPE.tag()).is_none() => FULL_SIZE,
        None => {
            let [number] = ifd.held(rules::SIGNED_NEW_SUBFILE_TYPE)?;
            u32::try_from(number).ok()?
        }
    };
    let [photometric] = ifd.held(rules::PHOTOMETRIC_INTERPRETATION)?;
    match (subfile, photometric) {
        (FULL_SIZE, CFA | LINEAR_RAW) => Some(Role::Raw),
        (PREVIEW, BLACK_IS_ZERO | RGB | YCBCR) => Some(Role::Preview),
        _ => None,
    }
}

/// The directories of `tree` whose [`role`] is `wanted`, in the tree's
/// order, each with how the walk reached it. The Exif, GPS and
/// Interoperability IFDs hold no image and are not asked.
fn with_role(tree: &Tree, wanted: Role) -> impl Iterator<Item = (Link, &Ifd)> {
    tree.iter()
        .filter(move |&(link, ifd)| !link.holds_no_image() && role(ifd) == Some(wanted))
}

/// Reads the previews, the metadata and the entries of a DNG that
/// [`claims`] accepted, whose IFDs are `tree`.
///
/// - **The previews** are those of the directories that hold one ([`role`]):
///   the JPEGs, each probed within `limits`
///   ([`preview_finder::declared_candidates`], [`preview_finder::check`]),
///   then the uncompressed 8-bit RGB pixels
///   ([`preview_finder::dng_pixel_preview`]).
/// - **The metadata** is what the shared reader reads from the standard tags,
///   with the sizes of the first directory that holds raw data and gives its
///   width and height. Exif's tags are read from the first directory too
///   ([`standard_tags::read_dng`]). Neither the MakerNote nor the private data
///   is read.
/// - **The entries** are those of every directory of the tree.
/// - **What reading the raw data needs** is that directory, and the version
///   of the specification it takes when that is too new ([`newer_version`]).
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse<R: Read + Seek>(src: &mut Source<R>, tree: &Tree, limits: &Limits) -> Result<Parsed> {
    let orientation = preview_finder::orientation(tree);
    let ifds: Vec<&Ifd> = with_role(tree, Role::Preview).map(|(_, ifd)| ifd).collect();
    let candidates = preview_finder::declared_candidates(src, &ifds);
    let mut previews = preview_finder::check(src, &candidates, orientation, limits)?;
    let mut budget = ListBudget::default();
    for ifd in ifds {
        let pixels = preview_finder::dng_pixel_preview(src, ifd, orientation, &mut budget)?;
        preview_finder::add_new(&mut previews, pixels);
    }
    let standard = standard_tags::read_dng(src, tree, with_role(tree, Role::Raw))?;
    let raw = RawDirectories::new(
        Maker::Dng {
            newer: newer_version(tree.ifd0()),
        },
        standard.raw_directory,
        standard.default_crop,
        tree,
        &standard.metadata,
    );
    Ok(Parsed {
        previews,
        metadata: standard.metadata,
        entries: Entries::of_tree(tree),
        cipher: Cipher::None,
        raw: Some(raw),
    })
}

/// The oldest version of the specification that a reader of the DNG whose
/// first directory is `ifd0` may follow, when it is newer than the one
/// raw-files follows; `None` when raw-files may read the raw data.
///
/// It is DNGBackwardVersion. Without that tag, it is DNGVersion with its last
/// two numbers zero (1.7.1.0, p. 24). A version tag that is not four BYTEs
/// says nothing, as a missing one does: file 3214 has five in each. No
/// measured file asks for more than 1.4.
///
/// Both are held in their entries, so nothing is read from the file.
pub(super) fn newer_version(ifd0: &Ifd) -> Option<[u8; 4]> {
    ifd0.held(rules::DNG_BACKWARD_VERSION)
        .or_else(|| {
            let [major, minor, ..] = ifd0.held(rules::DNG_VERSION)?;
            Some([major, minor, 0, 0])
        })
        .filter(|version| *version > FOLLOWED)
}

/// The error of raw data that takes a reader of `version` of the
/// specification, a newer one than raw-files follows.
pub(super) fn too_new(version: [u8; 4]) -> Error {
    let text = |[major, minor, patch, last]: [u8; 4]| format!("{major}.{minor}.{patch}.{last}");
    Error::unsupported(format!(
        "the raw data takes a reader of DNG {}, and this version reads up to DNG {}",
        text(version),
        text(FOLLOWED),
    ))
}

#[cfg(test)]
mod tests;
