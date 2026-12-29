// SPDX-License-Identifier: GPL-3.0-or-later

//! The JPEG reader: how the crate recognizes a JPEG file, and how it finds
//! the file's previews and reads its metadata.
//!
//! A JPEG file is a picture as a camera writes it, beside its raw file or
//! instead of it, or as an editor exports it. It is one JPEG stream, with
//! the camera's metadata in an Exif segment before the picture's frame
//! header. Smaller copies of the picture often follow its end, listed in an
//! MPF segment. raw-files opens it as a format of its own, through the
//! same handle and into the same types as a raw file (ADR014). It holds no
//! raw data.
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a file is a JPEG, by the frame header the JPEG
//!   container kept ([`picture_frame`]).
//! - [`parse`] walks the Exif segment's TIFF structure, and reads its
//!   standard metadata with the shared reader. Then it reads the MakerNote
//!   with the reader of the maker that IFD0's Make names
//!   ([`makernote::lookup_by_make`]), as every picture format does.
//! - [`picture::metadata`] sets the picture's own size, the frame header's,
//!   and keeps the focus points only when their frame has the picture's
//!   shape. `parse` then reads the first XMP segment's packet.
//! - `parse` then reads the MPF list, and [`previews`] checks the
//!   candidates with the shared finder and adds the file itself.
//!
//! Damage costs only what it touches, as in a raw file. A TIFF header or an
//! IFD0 that cannot be read, or a limit of the caller's [`Limits`] crossed
//! while walking the Exif segment, gives no tree. That costs the segment's
//! values and its thumbnail, never the file, which opens with its own
//! preview, its image size and its MPF list's large thumbnails. A
//! MakerNote that does not hold together costs what it would have given,
//! an XMP packet that does not parse costs only itself, and an MPF list
//! that does not hold together costs only its large thumbnails. Only a
//! failure of the reader is an error.
//!
//! What cameras write in a JPEG, segment by segment, is in the JPEG notes
//! (`docs/formats/jpeg/container-and-metadata.md`, sections 4, 6, 7 and
//! 10).

use std::io::{Read, Seek};

use super::makernote::{self, Cipher, MakerNoteBlock};
use super::picture;
use super::preview_finder::{self, Candidate};
use super::standard_tags::{self, Standard};
use super::{FormatSpec, JPEG_UNCLAIMED, Parsed, embedded_xmp, resource_iim};
use crate::containers::jpeg::{Frame, Segments, mpf};
use crate::containers::tiff::walk;
use crate::entries::{Directory, Entries, Lookup};
use crate::error::{Error, Result, skip_damage};
use crate::format::Format;
use crate::geometry::Size;
use crate::io::Source;
use crate::limits::Limits;
use crate::orientation::Orientation;
use crate::preview::{Preview, PreviewFormat};

/// The JPEG format's entry in the JPEG container's list of formats.
pub(crate) fn spec<R: Read + Seek>() -> FormatSpec<R, Segments> {
    FormatSpec {
        format: Format::Jpeg,
        claims,
        parse,
    }
}

/// The frame header of the picture the file holds: the first frame header
/// of the file, when it gives a size and is not lossless; `None` otherwise.
/// A lossless frame keeps every sample value exactly, which is how some raw
/// files store their raw data, not a picture to show
/// ([`Frame::is_lossless`]).
///
/// [`segments`](crate::containers::jpeg::segments) keeps a frame header
/// only when neither side is zero, so a frame header that gives no size
/// never reaches here.
fn picture_frame(segments: &Segments) -> Option<Frame> {
    segments.frame.filter(|frame| !frame.is_lossless())
}

/// Whether the file whose segments are `segments` is a JPEG file: whether
/// its first frame header gives a size and is not lossless ([`picture_frame`]).
///
/// Nothing else decides. A file without an Exif segment, or whose Exif
/// segment is damaged, is a JPEG all the same, and the file's name is never
/// looked at. It reads nothing: the container read the frame header
/// already.
///
/// # Errors
///
/// None. It returns a `Result` because every format's claim does.
fn claims<R: Read + Seek>(_: &mut Source<R>, segments: &Segments) -> Result<bool> {
    Ok(picture_frame(segments).is_some())
}

/// Reads the previews, the metadata and the entries of a JPEG file that
/// [`claims`] accepted.
///
/// The Exif segment's TIFF structure, when there is one, is walked within
/// `limits`, and the shared reader reads its standard metadata. Then:
///
/// - **The MakerNote** is read once, within `limits`, by the reader of the
///   maker that IFD0's Make names ([`makernote::lookup_by_make`]). It gives the values
///   the standard tags lack, as in a raw file.
/// - **The previews' candidates** are three kinds:
///   - the JPEG thumbnail in IFD1 of the Exif segment's structure, which
///     the shared finder gathers as in a raw file (CIPA DC-008 4.5.8, pp.
///     25 to 26);
///   - the JPEG of the Nikon MakerNote's PreviewIFD, as a Nikon D70's JPEG
///     holds one ([`makernote::MakerNote::preview_candidate`]);
///   - the large thumbnails of the MPF list, the first of each class, read
///     within `limits` ([`mpf::index`]).
/// - **The previews of pixels** are those the Exif segment's IFDs store,
///   such as an uncompressed thumbnail in IFD1, which the standard allows
///   (CIPA DC-008 4.5.8, pp. 25 to 26), found by the shared finder as in a
///   raw file ([`preview_finder::pixel_previews`]). The tree is read
///   in the segment's block, so the pixels must lie inside the segment.
/// - **The entries** are those of the Exif segment's tree, then those of the
///   MakerNote's directories ([`makernote::MakerNote::add_entries`]), then the
///   MP Index IFD's.
/// - **The cipher** of the records the MakerNote hides is its maker's, with
///   Nikon's key found from the file ([`makernote::MakerNote::cipher`]), read
///   from the standard tags' values as in a raw file.
///
/// [`picture::metadata`] sets the picture's size, the frame header's, and
/// keeps the focus points that fit it, after the MakerNote is read and before
/// the MPF list. The XMP packet is the first XMP segment's, read and parsed
/// within `limits` ([`embedded_xmp`]); an XMP packet in the Exif segment's
/// IFD0 is not read. The IIM block is resource 1028 of Photoshop's image
/// resources, the first, in the APP13 segments of Photoshop's joined in file
/// order ([`resource_iim`]); IFD0's tags 0x83BB and 0x8649 in the Exif
/// segment are not read, as XMP Part 3 says it holds neither (p. 75).
/// [`previews`] checks the candidates.
///
/// # Errors
///
/// `Io` when the reader fails. `UnknownFormat`, with the message detection
/// gives a JPEG file no format claims, for segments that [`claims`]
/// refuses, which detection never passes here.
fn parse<R: Read + Seek>(
    src: &mut Source<R>,
    segments: &Segments,
    limits: &Limits,
) -> Result<Parsed> {
    let Some(frame) = picture_frame(segments) else {
        return Err(Error::unknown_format(JPEG_UNCLAIMED));
    };
    let size = Size {
        width: u32::from(frame.width),
        height: u32::from(frame.height),
    };
    // A TIFF header or an IFD0 that cannot be read, or a limit crossed
    // while walking, costs the tree, not the file.
    let tree = match &segments.exif {
        Some(exif) => skip_damage(walk(src, exif, limits))?,
        None => None,
    };
    let (standard, mut candidates, pixels, makernote) = match &tree {
        Some(tree) => {
            let ifds = preview_finder::image_ifds(src, tree)?;
            let orientation = preview_finder::orientation(tree);
            (
                standard_tags::read(src, tree)?,
                preview_finder::declared_candidates(src, &ifds),
                preview_finder::pixel_previews(
                    src,
                    &ifds,
                    orientation,
                    &mut preview_finder::ListBudget::default(),
                )?,
                makernote::lookup_by_make(src, tree, limits, |_| Ok(MakerNoteBlock::find(tree)))?,
            )
        }
        None => (Standard::default(), Vec::new(), Vec::new(), Lookup::Absent),
    };
    let cipher = match &makernote {
        Lookup::Found(makernote) => makernote.cipher(src, &standard.metadata)?,
        Lookup::Skipped(_) | Lookup::Absent => Cipher::None,
    };
    let mut metadata = picture::metadata(
        src,
        standard,
        makernote.as_ref().found().map(Box::as_ref),
        cipher,
        size,
    )?;
    metadata.xmp = match &segments.xmp {
        Some(packet) => embedded_xmp(src, packet.clone(), limits)?,
        None => None,
    };
    metadata.iim = resource_iim(src, &segments.photoshop, limits)?;
    candidates.extend(
        makernote
            .as_ref()
            .found()
            .and_then(|makernote| makernote.preview_candidate()),
    );
    // The entries of the Exif segment's tree, walked once, or none when it
    // does not walk, as it then gives no metadata. Then the MakerNote's,
    // then the MP Index IFD's, which the MPF segment holds apart from it.
    let mut entries = tree.as_ref().map_or_else(Entries::new, Entries::of_tree);
    match &makernote {
        Lookup::Found(makernote) => makernote.add_entries(&mut entries),
        Lookup::Skipped(skipped) => entries.skip(*skipped),
        Lookup::Absent => {}
    }
    let index = match &segments.mpf {
        Some(block) => mpf::index(src, block, limits)?,
        None => None,
    };
    if let Some(index) = index {
        entries.push(Directory::MpIndex, &index.ifd);
        candidates.extend(index.images.into_iter().filter_map(|image| {
            Some(Candidate {
                offset: image.start,
                length: image.end.checked_sub(image.start)?,
            })
        }));
    }
    let previews = previews(src, &candidates, pixels, size, metadata.orientation, limits)?;
    Ok(Parsed {
        previews,
        metadata,
        entries,
        cipher,
        raw: None,
    })
}

/// The previews of a JPEG file whose picture is `size`: those of
/// `candidates` that the shared finder accepts ([`preview_finder::check`]),
/// then those of `pixels` at a position none of them has
/// ([`preview_finder::add_new`]), then the file itself. Every preview takes
/// `orientation`, the metadata's, from IFD0 of the Exif segment, or none
/// without one, which the previews of `pixels` already have. The
/// candidates are probed within `limits`.
///
/// The file itself is its whole byte range, exactly as stored, with `size`,
/// built from the frame header the claim checked, not probed again. A
/// viewer opens the whole file, and a decoder stops at the main image's end
/// marker. So the MPF images and any padding after it do no harm (CIPA
/// DC-008 4.7, p. 99). No other preview starts at the file's first byte:
/// the thumbnail, a JPEG or pixels, lies inside the Exif segment, and an
/// MPF image after the main image.
///
/// # Errors
///
/// `Io` when the reader fails.
fn previews<R: Read + Seek>(
    src: &mut Source<R>,
    candidates: &[Candidate],
    pixels: Vec<Preview>,
    size: Size,
    orientation: Orientation,
    limits: &Limits,
) -> Result<Vec<Preview>> {
    let mut previews = preview_finder::check(src, candidates, orientation, limits)?;
    preview_finder::add_new(&mut previews, pixels);
    previews.push(Preview::new(
        0,
        src.len(),
        size,
        PreviewFormat::Jpeg,
        orientation,
    ));
    Ok(previews)
}

#[cfg(test)]
mod tests;
