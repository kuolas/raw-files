// SPDX-License-Identifier: GPL-3.0-or-later

//! The CR2 reader: how the crate recognizes a Canon CR2 file, and how it finds the
//! file's previews and reads its metadata.
//!
//! CR2 is the raw format of Canon's cameras before CR3. A CR2 is a TIFF file with
//! eight bytes of Canon's own after the TIFF header. Its directories form one chain,
//! each with one picture: the JPEG picture, its thumbnail, a small picture of the
//! sensor's values, and the raw data.
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a file is a CR2, by Canon's bytes
//!   ([`has_cr2_header`]).
//! - [`parse`] reads the file. The steps that NEF and ARW share
//!   ([`parse_tiff`](super::parse_tiff)) tell the directories apart by signs that a
//!   CR2 does not have: its raw data's directory does not say what it holds, and the
//!   small picture has wide samples, as raw data has elsewhere. So each directory is
//!   asked by its place in the chain.
//! - [`raw_directory`] finds the directory of the raw data, and [`raw_frame_header`]
//!   reads the header of the JPEG in it. The size is Canon's SensorInfo's
//!   ([`sensor_info`](canon::MakerNote::sensor_info)). [`second_raw_directory`] finds
//!   the one of the second raw image of a Dual Pixel RAW file.
//! - [`previews`] finds the JPEGs and the small picture of the sensor's values, and
//!   [`large_thumbnails`] the second JPEG that some files keep behind the JPEG picture.
//!
//! Nothing the file holds is an error of this reader's. Damage costs only what it
//! touches, and only a failure of the reader is an error.
//!
//! What the files hold is in the CR2 notes
//! (`docs/formats/cr2/container-and-previews.md` and
//! `docs/formats/cr2/makernote-and-metadata.md`).

pub(super) mod raw_layout;

use std::io::{Read, Seek};

use super::makernote::{self, Cipher, Picture, Reader as _, canon};
use super::preview_finder::{self, Candidate, ListBudget};
use super::raw_decoder::{Maker, RawDirectories, RawDirectory};
use super::raw_source::RawSource;
use super::standard_tags::{self, Directories};
use super::{FormatSpec, Parsed, has_cr2_header, is_dng, tiff_iim, tiff_xmp};
use crate::containers::jpeg::{self, Frame, mpf};
use crate::containers::tiff::{Ifd, Link, Tree};
use crate::entries::{Entries, Lookup};
use crate::error::Result;
use crate::format::Format;
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::metadata::camera_settings::image_quality::RawCompression;
use crate::preview::Preview;

/// Where the first directory of a CR2 lies, right after Canon's eight bytes.
pub(super) const FIRST_DIRECTORY: u64 = 16;

/// Where [`MARK`] lies, right after the TIFF header.
pub(super) const MARK_AT: u64 = 8;

/// What follows the TIFF header of a CR2: `CR`, then the major and the minor version,
/// 2 and 0.
pub(super) const MARK: [u8; 4] = *b"CR\x02\0";

/// Where the header gives the offset of the directory of the raw data, right after
/// [`MARK`].
const RAW_DIRECTORY_AT: u64 = 12;

/// The two tags of Canon's own that are on every directory of raw data, and on no other
/// of the public files. No specification names them.
const RAW_TAGS: [u16; 2] = [0xC5D8, 0xC5E0];

/// The CR2 format's entry in the TIFF container's list of formats.
pub(super) fn spec<R: Read + Seek>() -> FormatSpec<R, Tree> {
    FormatSpec {
        format: Format::Cr2,
        claims,
        parse,
    }
}

/// Whether the file whose TIFF structure is `tree` is a CR2: whether it has Canon's
/// header ([`has_cr2_header`]) and is not a DNG ([`is_dng`]). Its Make and its name do
/// not decide.
///
/// The readers of NEF, ARW and TIFF refuse a file with that header, so no file is
/// claimed by two formats, and the order of the list does not decide (ADR014).
///
/// # Errors
///
/// `Io` when the reader fails.
fn claims<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    Ok(!is_dng(tree) && has_cr2_header(src, tree)?)
}

/// Reads the previews, the metadata and the entries of a CR2 that [`claims`] accepted,
/// whose IFDs are `tree`.
///
/// - **The previews** are the JPEGs of the first two directories, and the sensor's values
///   of the third ([`previews`]).
/// - **The metadata** is what the shared reader reads from the standard tags
///   ([`standard_tags::read_directories`]), with what Canon's MakerNote adds
///   ([`canon::metadata`](fn@canon::metadata)), and the XMP packet and the IIM block of the
///   first directory, as in the other formats on TIFF ([`tiff_xmp`], [`tiff_iim`]).
/// - **The raw data** is one frame, when the header leads to its directory
///   ([`raw_directory`]) and Canon's SensorInfo gives its size. A Dual Pixel RAW file has
///   a second one ([`second_raw_directory`]), of which the metadata says nothing. The raw
///   size is the first one's. The image size is that of the rectangle that SensorInfo
///   gives, or the raw size when it gives none inside the image. Canon's focus points and
///   the crop of the aspect ratio are placed by it. The depth, and that the compression
///   loses nothing, come from the header of the JPEG ([`raw_frame_header`]). Without the
///   frame there is none of these, as in every raw file (ADR011).
/// - **The entries** are those of every directory of the tree, then those of Canon's
///   MakerNote, which is asked for whatever the Make says: the header has told that the
///   file is Canon's.
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse<R: Read + Seek>(src: &mut Source<R>, tree: &Tree, limits: &Limits) -> Result<Parsed> {
    let makernote: Lookup<canon::MakerNote> = makernote::lookup(src, tree, limits)?;
    let mut standard = standard_tags::read_directories(src, Directories::of_tree(tree))?;
    let metadata = &mut standard.metadata;
    metadata.xmp = tiff_xmp(src, tree.ifd0(), limits)?;
    metadata.iim = tiff_iim(src, tree.ifd0(), limits)?;
    let mut entries = Entries::of_tree(tree);
    makernote::add_entries_of(&makernote, &mut entries);
    let previews = previews(src, tree, limits)?;
    let found = makernote.as_ref().found();
    let info = match found {
        Some(makernote) => makernote.sensor_info(src)?,
        None => None,
    };
    let raw = info.zip(raw_directory(src, tree)?);
    let crop = raw.and_then(|(info, _)| info.picture);
    if let Some((info, _)) = raw {
        metadata.raw_size = Some(info.size);
        metadata.image_size = Some(crop.map_or(info.size, |crop| crop.size));
    }
    // The sizes are in place, for the MakerNote's reader to find.
    let mut metadata = match found {
        Some(makernote) => makernote.metadata(src, standard, Picture::Raw, Cipher::None)?,
        None => standard.metadata,
    };
    let mut directories = Vec::new();
    if let Some((info, (link, ifd))) = raw {
        // Last, since the raw data lies far from everything else that is read.
        if let Some(frame) = raw_frame_header(src, ifd, limits)? {
            let settings = &mut metadata.camera_settings;
            settings.raw_bit_depth = Some(frame.precision.into());
            settings.raw_compression = Some(RawCompression::Lossless);
        }
        directories.push(RawDirectory {
            link,
            ifd: ifd.clone(),
            stored: info.size,
            size: info.size,
        });
        directories.extend(second_raw_directory(src, tree, link)?);
    }
    let raw = RawDirectories::new(
        Maker::Canon { makernote },
        directories,
        crop,
        tree,
        &entries,
        &metadata,
    );
    Ok(Parsed {
        previews,
        metadata,
        entries,
        cipher: Cipher::None,
        raw: Some(RawSource::Directories(Box::new(raw))),
    })
}

/// The directory of the raw data of the CR2 whose IFDs are `tree`, with how the walk
/// reached it: the one of the chain that lies where the header says, when it has both of
/// [`RAW_TAGS`]. They count by their presence, whatever their type.
///
/// It is the fourth of the chain on all 138 public files. Nothing else in the directory
/// says that it holds raw data (`docs/formats/cr2/container-and-previews.md`, section
/// 2). One that the header leads to without the two tags may be a picture's.
///
/// # Errors
///
/// `Io` when the reader fails.
fn raw_directory<'t, R: Read + Seek>(
    src: &mut Source<R>,
    tree: &'t Tree,
) -> Result<Option<(Link, &'t Ifd)>> {
    let at = u64::from(src.u32_at(RAW_DIRECTORY_AT, ByteOrder::Little)?);
    Ok(tree.iter().find(|(link, ifd)| {
        matches!(link, Link::Chain(_)) && ifd.offset() == at && has_raw_tags(ifd)
    }))
}

/// The directory of the second raw image of the CR2 whose IFDs are `tree`, when `first`
/// is the link to that of the first: the next of the chain, when it has both of
/// [`RAW_TAGS`] and a width and a height of its own.
///
/// One public file has it, of Dual Pixel RAW
/// (`docs/formats/cr2/container-and-previews.md`, section 2). Its size does not have to
/// be the first one's, and its data is read by its own tags alone. The directory after
/// it is not asked.
///
/// # Errors
///
/// `Io` when the reader fails.
fn second_raw_directory<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    first: Link,
) -> Result<Option<RawDirectory>> {
    let next = match first {
        Link::Chain(place) => place.checked_add(1),
        _ => None,
    };
    let next = next.and_then(|place| Some((Link::Chain(place), in_chain(tree, place)?)));
    match next.filter(|(_, ifd)| has_raw_tags(ifd)) {
        Some((link, ifd)) => standard_tags::sized_raw_directory(src, link, ifd),
        None => Ok(None),
    }
}

/// Whether `ifd` has both of [`RAW_TAGS`].
fn has_raw_tags(ifd: &Ifd) -> bool {
    RAW_TAGS.iter().all(|&tag| ifd.entry(tag).is_some())
}

/// The directory `place` steps along the chain of `tree`, if that step leads to one that
/// the walk found by no other link.
fn in_chain(tree: &Tree, place: u32) -> Option<&Ifd> {
    tree.iter()
        .find(|&(link, _)| link == Link::Chain(place))
        .map(|(_, ifd)| ifd)
}

/// The header of the lossless JPEG that `ifd`, the directory of the raw data, has as its
/// one strip, found within `limits`.
///
/// `None` when no such strip lies in the file, when it holds no JPEG in lossless form,
/// and when the header gives a sample fewer than 2 bits or more than 16, which the
/// standard does not allow (ITU-T T.81, Table B.2).
///
/// # Errors
///
/// `Io` when the reader fails.
fn raw_frame_header<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    limits: &Limits,
) -> Result<Option<Frame>> {
    let strip = preview_finder::declared_candidates(src, &[ifd]);
    let Some(&Candidate { offset, length }) = strip.first() else {
        return Ok(None);
    };
    let frame = jpeg::probe(src, offset, length, limits)?;
    Ok(frame.filter(|frame| frame.is_lossless() && (2..=16).contains(&frame.precision)))
}

/// The previews of the CR2 whose IFDs are `tree`, each probed within `limits`: the JPEG
/// picture of its first directory, the [`large_thumbnails`] behind it, the thumbnail of
/// its second directory, and the small picture of the sensor's values of its third
/// ([`sensor_pixel_preview`](preview_finder::sensor_pixel_preview)). The orientation of
/// the first directory applies to them all.
///
/// Each JPEG keeps the range that the file records, as in every format. On 35 of the 138
/// public files the thumbnail's range runs on behind the JPEG.
///
/// The third directory is not asked for a JPEG, though it says on some files that its
/// pixels are one. Nor is the fourth, whose raw data is one in lossless form
/// (`docs/formats/cr2/container-and-previews.md`, sections 3 to 7).
///
/// # Errors
///
/// `Io` when the reader fails.
fn previews<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
) -> Result<Vec<Preview>> {
    let mut candidates = preview_finder::declared_candidates(src, &[tree.ifd0()]);
    if let Some(&picture) = candidates.first() {
        candidates.extend(large_thumbnails(src, picture, limits)?);
    }
    if let Some(second) = in_chain(tree, 1) {
        candidates.extend(preview_finder::declared_candidates(src, &[second]));
    }
    let orientation = preview_finder::orientation(tree);
    let mut previews = preview_finder::check(src, &candidates, orientation, limits)?;
    if let Some(third) = in_chain(tree, 2) {
        let mut budget = ListBudget::default();
        let values = preview_finder::sensor_pixel_preview(src, third, orientation, &mut budget)?;
        preview_finder::add_new(&mut previews, values);
    }
    Ok(previews)
}

/// The large thumbnails that the strip `picture` holds behind its JPEG: those that the
/// JPEG's own MPF index lists, as a camera's JPEG file lists them ([`mpf::index`]).
///
/// 19 of the 138 public files have one. It lies in the strip on each of them, so one
/// that does not lie there wholly is damage, and is left out.
///
/// The thumbnail of the second directory has such an index too, which leads to another
/// picture of 160 by 120. It is not read, as none inside a thumbnail is (ADR014).
///
/// # Errors
///
/// `Io` when the reader fails.
fn large_thumbnails<R: Read + Seek>(
    src: &mut Source<R>,
    picture: Candidate,
    limits: &Limits,
) -> Result<Vec<Candidate>> {
    let segments = jpeg::segments_in(src, picture.offset, picture.length, limits)?;
    let Some(index) = segments.and_then(|segments| segments.mpf) else {
        return Ok(Vec::new());
    };
    let Some(index) = mpf::index(src, &index, limits)? else {
        return Ok(Vec::new());
    };
    // A declared candidate lies inside the file, so its end is no overflow.
    let end = picture.offset.saturating_add(picture.length);
    let inside = index
        .images
        .into_iter()
        .filter(|image| picture.offset <= image.start && image.end <= end);
    Ok(inside
        .filter_map(|image| {
            Some(Candidate {
                offset: image.start,
                length: image.end.checked_sub(image.start)?,
            })
        })
        .collect())
}
