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
//! - [`private_data`] finds the MakerNote that a converter kept of the original
//!   raw file, for the reader of its maker. A program may keep it under Exif's own
//!   tag instead ([`makernote_block`]).
//! - [`raw_bit_depth`] and [`raw_compression`] say how that directory's data
//!   is stored.
//! - [`newer_version`] says whether the raw data takes a reader of a newer
//!   version of the specification. Reading the raw data gives
//!   [`too_new`]'s error then.
//! - [`highest_category`] says which of two kinds its lossless JPEG is of, and
//!   [`raw_layout`] how its samples are laid out, for `raw_decoder`, which
//!   decodes them. [`raw_levels`] reads what develops them.
//!
//! Each such directory is a raw frame, in the order of the walk. The
//! metadata describes the first, never the largest: a converter may keep an
//! enhanced image, already demosaiced, beside the raw data. A pixel shift shot
//! has several raw frames.
//!
//! Nothing the file holds is an error of this reader's. Damage costs only
//! what it touches, and only a failure of the reader is an error. A pointer
//! to bytes that are no directory costs nothing: the walk leaves it out.
//!
//! What the files hold is in the DNG notes
//! (`docs/formats/dng/container-and-metadata.md`, sections 1 to 3).

pub(crate) mod opcode_lists;
mod private_data;
pub(super) mod raw_layout;
pub(super) mod raw_levels;

use std::io::{Read, Seek};

use super::makernote::{self, Cipher, MakerNoteBlock, Picture};
use super::picture;
use super::preview_finder::{self, BLACK_IS_ZERO, CFA, LINEAR_RAW, ListBudget, RGB, YCBCR};
use super::raw_decoder::lossless_jpeg::HighestCategory;
use super::raw_decoder::{Maker, RawDirectories, UNCOMPRESSED};
use super::raw_source::RawSource;
use super::standard_tags;
use super::{FormatSpec, Parsed, is_dng, tiff_iim, tiff_xmp};
use crate::containers::jpeg::{self, Frame};
use crate::containers::tiff::{Ifd, Link, Tree};
use crate::entries::{Entries, Lookup};
use crate::error::{Error, Result, skip_damage};
use crate::format::Format;
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::camera_settings::image_quality::RawCompression;

/// The version of the DNG specification raw-files follows (ADR028).
const FOLLOWED: [u8; 4] = [1, 7, 1, 0];

/// The NewSubfileType of the raw data at its full size.
const FULL_SIZE: u32 = 0;

/// The NewSubfileType of a preview, or of a smaller copy of the raw data.
const PREVIEW: u32 = 1;

/// The Compression of raw data in JPEG streams, a strip or a tile each.
const JPEG: u32 = 7;

/// The Compression of raw data in Deflate, as ZIP files use it.
const DEFLATE: u32 = 8;

/// The Compression of raw data in JPEG with loss.
const LOSSY_JPEG: u32 = 34892;

/// The rules of the tags this reader reads itself, all held in their
/// entries.
mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, First, Held, Rule};

    /// One unsigned number, a SHORT or a LONG.
    const NUMBER: &[FieldType] = &[FieldType::Short, FieldType::Long];
    /// An offset or a length, which the 64-bit form of TIFF may write as a LONG8.
    const OFFSET: &[FieldType] = &[FieldType::Short, FieldType::Long, FieldType::Long8];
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

    // How the raw data is stored.
    pub(super) const BITS_PER_SAMPLE: Rule<Vec<u32>> =
        Rule::new(tags::BITS_PER_SAMPLE, &[FieldType::Short]);
    pub(super) const COMPRESSION: Held<[u32; 1]> = Held::new(tags::COMPRESSION, NUMBER);
    // Where its first piece lies: the first number of each list.
    pub(super) const STRIP_OFFSET: Rule<First<u64>> = Rule::new(tags::STRIP_OFFSETS, OFFSET);
    pub(super) const STRIP_BYTE_COUNT: Rule<First<u64>> =
        Rule::new(tags::STRIP_BYTE_COUNTS, OFFSET);
    pub(super) const TILE_OFFSET: Rule<First<u64>> = Rule::new(tags::TILE_OFFSETS, OFFSET);
    pub(super) const TILE_BYTE_COUNT: Rule<First<u64>> = Rule::new(tags::TILE_BYTE_COUNTS, OFFSET);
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
///   ([`preview_finder::dng_pixel_preview`]). The JPEG of a MakerNote that a
///   converter kept is one of them
///   ([`preview_candidate`](makernote::MakerNote::preview_candidate)).
/// - **The metadata** is what the shared reader reads from the standard tags,
///   with the sizes of the first directory that holds raw data and gives its
///   width and height. Exif's tags are read from the first directory too
///   ([`standard_tags::read_dng`]). The raw data's depth and compression are
///   read here, by the specification's rules ([`raw_bit_depth`],
///   [`raw_compression`]). The MakerNote that a converter kept
///   ([`makernote_block`]) adds what it adds in the raw file it came from
///   ([`Picture::Converted`]), but for what is found by the firmware in IFD0's
///   Software, which a converter overwrites. Its focus points are kept when they fit the picture
///   ([`picture::keep_points_that_fit`]).
/// - **The XMP packet** and **the IIM block** are IFD0's, as in the other
///   formats on TIFF ([`tiff_xmp`], [`tiff_iim`]). A packet in another
///   directory is an entry alone: the one measured describes a mask (4264).
/// - **The entries** are those of every directory of the tree, then the
///   MakerNote's.
/// - **The cipher** of the records the MakerNote hides is its maker's
///   ([`cipher`](makernote::MakerNote::cipher)).
/// - **What reading the raw data needs** is every directory that holds raw
///   data and gives its width and height, a raw frame each, and the version
///   of the specification it takes when that is too new ([`newer_version`]).
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse<R: Read + Seek>(src: &mut Source<R>, tree: &Tree, limits: &Limits) -> Result<Parsed> {
    let orientation = preview_finder::orientation(tree);
    let ifds: Vec<&Ifd> = with_role(tree, Role::Preview).map(|(_, ifd)| ifd).collect();
    let makernote = makernote::lookup_by_make(src, tree, limits, |src| makernote_block(src, tree))?;
    let mut candidates = preview_finder::declared_candidates(src, &ifds);
    let own = makernote.as_ref().found();
    candidates.extend(own.and_then(|makernote| makernote.preview_candidate()));
    let mut previews = preview_finder::check(src, &candidates, orientation, limits)?;
    let mut budget = ListBudget::default();
    for ifd in ifds {
        let pixels = preview_finder::dng_pixel_preview(src, ifd, orientation, &mut budget)?;
        preview_finder::add_new(&mut previews, pixels);
    }
    let mut standard = standard_tags::read_dng(src, tree, with_role(tree, Role::Raw))?;
    if let Some(raw) = standard.raw_directories.first() {
        let settings = &mut standard.metadata.camera_settings;
        settings.raw_bit_depth = raw_bit_depth(src, &raw.ifd)?;
        settings.raw_compression = raw_compression(src, &raw.ifd, limits)?;
    }
    let raw_directories = std::mem::take(&mut standard.raw_directories);
    let raw_crop = standard.default_crop;
    let mut entries = Entries::of_tree(tree);
    let (mut metadata, cipher) = match &makernote {
        Lookup::Found(makernote) => {
            makernote.add_entries(&mut entries);
            let cipher = makernote.cipher(src, &standard.metadata)?;
            let mut metadata = makernote.metadata(src, standard, Picture::Converted, cipher)?;
            let size = metadata.image_size;
            picture::keep_points_that_fit(&mut metadata, size);
            (metadata, cipher)
        }
        Lookup::Skipped(skipped) => {
            entries.skip(*skipped);
            (standard.metadata, Cipher::None)
        }
        Lookup::Absent => (standard.metadata, Cipher::None),
    };
    metadata.xmp = tiff_xmp(src, tree.ifd0(), limits)?;
    metadata.iim = tiff_iim(src, tree.ifd0(), limits)?;
    let raw = RawDirectories::new(
        Maker::Dng {
            newer: newer_version(tree.ifd0()),
            highest: highest_category(tree.ifd0()),
            first: tree.ifd0().clone(),
        },
        raw_directories,
        raw_crop,
        tree,
        &entries,
        &metadata,
    );
    Ok(Parsed {
        previews,
        metadata,
        entries,
        cipher,
        raw: Some(RawSource::Directories(Box::new(raw))),
    })
}

/// Where the MakerNote of the raw file that the DNG was made from lies, whose
/// directories are `tree`: in the private data, where Adobe's converters keep it
/// ([`private_data::makernote`]), or else under Exif's own tag
/// ([`MakerNoteBlock::find`]).
///
/// Six public files have it under Exif's tag. All are of a Canon camera, merged by
/// one program, and their offsets count from the start of the DNG
/// (`docs/formats/cr3/makernote-and-metadata.md`, section 7). No public file has it
/// in both places.
///
/// # Errors
///
/// `Io` when the reader fails.
fn makernote_block<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
) -> Result<Option<MakerNoteBlock>> {
    let kept = private_data::makernote(src, tree.ifd0())?;
    Ok(kept.or_else(|| MakerNoteBlock::find(tree)))
}

/// The bits of each sample of the raw data `ifd` describes: its
/// BitsPerSample, which holds one SHORT for each sample of a pixel, when they
/// are all the same and above zero.
///
/// The shared reader takes a depth from one number alone, since the three of
/// Sony's YCbCr files do not say how their samples are stored (ADR011).
///
/// # Errors
///
/// `Io` when the reader fails.
fn raw_bit_depth<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<u32>> {
    let bits = ifd.get(src, rules::BITS_PER_SAMPLE)?.unwrap_or_default();
    let first = bits.first().copied().filter(|&first| first > 0);
    Ok(first.filter(|first| bits.iter().all(|bits| bits == first)))
}

/// How the raw data `ifd` describes is compressed, by its Compression, whose
/// codes the specification gives (1.7.1.0, p. 21):
///
/// - 1 is uncompressed;
/// - 7 is JPEG. The specification means the lossless process by it for raw
///   data, but three public files hold JPEG with loss (4439, 4440 and 7317).
///   The frame header of the first strip or tile tells the two apart
///   ([`first_frame`]). It is `None` when that cannot be read;
/// - 8, Deflate, is lossless. So is the predictor that a floating-point file
///   uses with it, which only puts a row's bytes in another order and takes
///   differences;
/// - 34892 is JPEG with loss.
///
/// Every other code gives `None`. JPEG XL, 52546, codes with loss or without,
/// and the one public file that has it does not say which (7783). Nor do the tags
/// of the GPR files, whose code is 9, VC-5.
///
/// # Errors
///
/// `Io` when the reader fails.
fn raw_compression<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    limits: &Limits,
) -> Result<Option<RawCompression>> {
    let Some([code]) = ifd.held(rules::COMPRESSION) else {
        return Ok(None);
    };
    Ok(match code {
        UNCOMPRESSED => Some(RawCompression::Uncompressed),
        JPEG => first_frame(src, ifd, limits)?.map(|frame| {
            if frame.is_lossless() {
                RawCompression::Lossless
            } else {
                RawCompression::Lossy
            }
        }),
        DEFLATE => Some(RawCompression::Lossless),
        LOSSY_JPEG => Some(RawCompression::Lossy),
        _ => None,
    })
}

/// The frame header of the JPEG stream in the first tile of `ifd`, or in its
/// first strip when it has no tiles, found within `limits`. `None` when the
/// directory does not say where the piece lies, when it does not lie inside
/// the file, and when it holds no such header.
///
/// All pieces of a file have the same header, on every file measured. Only the
/// first number of each list is read, and no sample.
///
/// # Errors
///
/// `Io` when the reader fails.
fn first_frame<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    limits: &Limits,
) -> Result<Option<Frame>> {
    let [offset, len] = if ifd.entry(rules::TILE_OFFSET.tag()).is_some() {
        [rules::TILE_OFFSET, rules::TILE_BYTE_COUNT]
    } else {
        [rules::STRIP_OFFSET, rules::STRIP_BYTE_COUNT]
    };
    let offset = ifd.get(src, offset)?.and_then(|at| ifd.block().at(at));
    let Some((offset, len)) = offset.zip(ifd.get(src, len)?) else {
        return Ok(None);
    };
    // A range that runs past the end of the file is damage.
    Ok(skip_damage(jpeg::probe(src, offset, len, limits))?.flatten())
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

/// What follows the code of the highest category in the lossless JPEG of the DNG
/// whose first directory is `ifd0`: sixteen bits when its DNGVersion is below
/// 1.1.0.0, and else nothing, as T.81 has it.
///
/// Adobe's first software wrote those bits, against the standard, and the
/// specification asks readers of such files to do as it did (1.7.1.0, p. 123).
///
/// The tag is held in its entry, so nothing is read from the file.
pub(super) fn highest_category(ifd0: &Ifd) -> HighestCategory {
    match ifd0.held(rules::DNG_VERSION) {
        Some(version) if version < [1, 1, 0, 0] => HighestCategory::SixteenBits,
        _ => HighestCategory::NoBits,
    }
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
