// SPDX-License-Identifier: GPL-3.0-or-later

//! The preview finder that the TIFF-based formats share, raw and picture, and
//! the JPEG format, whose Exif segment holds a TIFF structure. It finds the
//! JPEG previews a camera embedded in a file, and measures each from its own
//! frame header; and the previews a file stores as pixels, such as a NEF's
//! thumbnail.
//!
//! A TIFF-based RAW file describes each of its images with an IFD: the raw
//! sensor data, a full-size JPEG preview, a thumbnail. The formats differ
//! in where they put which, but a preview is told from the rest the same
//! way in all of them. So [`find`] does it once, over the whole tree, and a
//! format adds only the candidates it knows of outside the tree, such as a
//! preview its MakerNote points at. [`find`] takes four steps, which a
//! format may also take apart:
//!
//! - [`image_ifds`] picks, once, the IFDs of the tree that may hold a
//!   preview: every IFD but those that hold no image, describe raw data
//!   ([`is_raw`]) or cannot be read.
//! - [`declared_candidates`] gathers the candidates those IFDs declare.
//! - [`check`] keeps the candidates that hold a JPEG stream a viewer can
//!   show, and measures each. A format may check candidates without a
//!   tree: a JPEG file with no usable Exif segment still has the images of
//!   its MPF list.
//! - [`pixel_previews`] gives the previews those IFDs store as pixels.
//!
//! The finder also says when an IFD describes a picture, as a camera or
//! an editor stores one in IFD0 ([`picture`]). Detection asks it of
//! IFD0, to tell a TIFF picture from a raw file, and the TIFF reader takes
//! the picture's size from it.
//!
//! Pixels are a preview too, in [`PreviewFormat::Rgb8`], when they lie in
//! the file exactly as a caller reads them: uncompressed 8-bit RGB, one
//! run of bytes ([`pixel_preview`]). Most NEF files keep such a thumbnail
//! in IFD0, and a JPEG's Exif segment may. [`pixel_previews`] asks every
//! IFD of a tree that is not raw data; the TIFF reader also asks IFD0, its
//! picture, whatever [`is_raw`] says of it. A preview of pixels
//! has no frame header: its size is its IFD's, which its length must bear
//! out.
//!
//! Every preview is shown upright by IFD0's Orientation ([`orientation`]).
//! Nothing here trusts a size from a tag alone: a JPEG preview's size is
//! its frame header's, and a size a tag gives a preview of pixels is kept
//! only when the pixels' length matches it. Nothing the file holds is an
//! error of the finder's. Damage
//! costs only the IFD or the candidate it touches ([`skip_damage`]), and
//! only a failure of the reader is an error. Every offset and length is
//! checked before it is used, so no input makes the finder panic
//! ([`Source`], ADR008).
//!
//! Where each format keeps its previews is in its notes: section 3 of
//! `docs/formats/nef/container-and-previews.md` and of
//! `docs/formats/arw/container-and-previews.md`, sections 6, 7 and 10
//! of `docs/formats/jpeg/container-and-metadata.md`, and section 4 of
//! `docs/formats/tiff/container-and-metadata.md`.

use std::collections::BTreeSet;
use std::io::{Read, Seek};

use crate::containers::jpeg;
use crate::containers::tiff::tags::{
    BITS_PER_SAMPLE, JPEG_TABLES, STRIP_BYTE_COUNTS, STRIP_OFFSETS, TILE_BYTE_COUNTS, TILE_LENGTH,
    TILE_OFFSETS, TILE_WIDTH,
};
use crate::containers::tiff::{Block, Entry, Held, Ifd, Tree};
use crate::error::{Error, Result, skip_damage};
use crate::geometry::Size;
use crate::io::{Source, within};
use crate::limits::Limits;
use crate::orientation::Orientation;
use crate::preview::{Preview, PreviewFormat};

/// The Compression value of JPEG as TIFF 6.0 first defined it, "old-style"
/// JPEG, which cameras still write for their previews.
const OLD_STYLE_JPEG: u32 = 6;

/// The Compression value of JPEG as TIFF Technical Note 2 defines it.
const JPEG: u32 = 7;

/// The PhotometricInterpretation value of a color filter array: raw
/// sensor data, one color per pixel (CFA, from TIFF/EP).
const CFA: u32 = 32803;

/// The PhotometricInterpretation value of a sequential color filter: raw
/// data with every color at every pixel, as Sony's pixel-shift ARQ files
/// hold it, four samples to a pixel. The ARW notes name it
/// (`docs/formats/arw/container-and-previews.md`, section 1).
const SEQUENTIAL_CFA: u32 = 32892;

/// The PhotometricInterpretation value of linear raw data (LinearRaw,
/// from the DNG specification): every color at every pixel, after the
/// color filter array is undone, or a monochrome sensor's one sample, as
/// the Pentax K-3 Mark III Monochrome's PEF holds its raw data.
const LINEAR_RAW: u32 = 34892;

/// The widest sample a preview has: a JPEG preview holds 8-bit samples,
/// and raw data more.
const PREVIEW_BITS: u32 = 8;

/// The most values a BitsPerSample of raw data is read with: one value for
/// each sample of a pixel. The raw data of the public files measured has
/// one to three, and an RGB image with an alpha channel four.
const MAX_RAW_SAMPLES: u32 = 4;

/// The NewSubfileType value of the full-resolution image, which in a RAW
/// file is the raw data.
const FULL_RESOLUTION: u32 = 0;

/// The tags of an image stored in tiles. Of a camera file's IFDs, only
/// raw data is so; an editor may store a picture so too ([`picture`]).
pub(super) const TILE_TAGS: [u16; 4] = [TILE_WIDTH, TILE_LENGTH, TILE_OFFSETS, TILE_BYTE_COUNTS];

/// The Compression value of an image stored as its samples, with no
/// compression. TIFF 6.0 gives it to an IFD without the tag too.
const UNCOMPRESSED: u32 = 1;

/// The PhotometricInterpretation value of RGB samples.
const RGB: u32 = 2;

/// The PhotometricInterpretation value of YCbCr samples.
const YCBCR: u32 = 6;

/// The bit of NewSubfileType that says the image is a reduced-resolution
/// copy of another image of the file: bit 0.
const REDUCED_RESOLUTION: u32 = 1;

/// The samples of a pixel in RGB or in YCbCr.
const COLOR_SAMPLES: u32 = 3;

/// The PhotometricInterpretation values of grayscale, with white as zero
/// or black as zero, and of CMYK (TIFF 6.0, "Separated"): pictures an
/// editor exports, with RGB and YCbCr.
const WHITE_IS_ZERO: u32 = 0;
const BLACK_IS_ZERO: u32 = 1;
const CMYK: u32 = 5;

/// The most samples a picture's pixel may have beyond its colors, such as
/// an alpha channel or spot colors.
const MAX_EXTRA_SAMPLES: u32 = 4;

/// The widths of the samples of a picture: 8 bits, as the Exif standard
/// has a camera write them; 16, as an editor exports a raw file; or 32,
/// as an editor exports a picture of high dynamic range.
const PICTURE_BITS: [u32; 3] = [8, 16, 32];

/// The PlanarConfiguration value of samples that lie together, each
/// pixel's after the one before: TIFF 6.0's "chunky" format, and the
/// default when the tag is missing (TIFF 6.0, page 38).
const CHUNKY: u32 = 1;

/// The rules of the tags the finder reads by a rule: their numbers, from
/// [`tags`](crate::containers::tiff::tags), and the shape their value must
/// have to be read.
///
/// Eight tags are read to find the previews, as one number each, one SHORT
/// or LONG, by [`Ifd::held`]: NewSubfileType, Compression,
/// PhotometricInterpretation, Orientation, the two JPEG tags, and the
/// StripOffsets and StripByteCounts of a JPEG stored as one strip. TIFF 6.0
/// asks a reader to accept BYTE, SHORT or LONG for an unsigned integer,
/// and says nothing of another count. BYTE is left out: no measured file
/// writes one of these tags so. A tag of another type or count is not
/// read. Orientation, Compression and the two JPEG tags then say nothing,
/// as missing ones do. PhotometricInterpretation or NewSubfileType then
/// leaves the IFD's role unknown, unless another tag says it holds raw
/// data ([`is_raw`]). The notes record the shapes measured
/// (`docs/formats/tag-names.md`, section 2). BitsPerSample holds one value
/// per sample, and is read whole when it holds no more than raw data has
/// ([`is_raw`]). The lists of strips of a preview of pixels are read whole
/// ([`pixel_preview`]).
///
/// The test for a picture ([`picture`]) reads four more:
/// ImageWidth, ImageLength and SamplesPerPixel as one SHORT or LONG each,
/// and BitsPerSample by [`Ifd::get`] only when its count is the one
/// SamplesPerPixel says, at most eight. To that test, a tag of another
/// type or count is one that cannot be read, and its IFD describes no
/// picture; only a missing SamplesPerPixel is read as 1.
///
/// The test for a preview of pixels ([`pixel_preview`]) reads the same,
/// with BitsPerSample as exactly three, and PlanarConfiguration as one
/// SHORT or LONG. To it too, a tag of another type or count is one that
/// cannot be read, and its IFD gives no preview of pixels.
mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, Held, Rule};

    /// One unsigned number, a SHORT or a LONG.
    const NUMBER: &[FieldType] = &[FieldType::Short, FieldType::Long];

    pub(super) const NEW_SUBFILE_TYPE: Held<[u32; 1]> = Held::new(tags::NEW_SUBFILE_TYPE, NUMBER);
    pub(super) const COMPRESSION: Held<[u32; 1]> = Held::new(tags::COMPRESSION, NUMBER);
    pub(super) const PHOTOMETRIC_INTERPRETATION: Held<[u32; 1]> =
        Held::new(tags::PHOTOMETRIC_INTERPRETATION, NUMBER);
    pub(super) const ORIENTATION: Held<[u32; 1]> = Held::new(tags::ORIENTATION, NUMBER);
    pub(super) const JPEG_INTERCHANGE_FORMAT: Held<[u32; 1]> =
        Held::new(tags::JPEG_INTERCHANGE_FORMAT, NUMBER);
    pub(super) const JPEG_INTERCHANGE_FORMAT_LENGTH: Held<[u32; 1]> =
        Held::new(tags::JPEG_INTERCHANGE_FORMAT_LENGTH, NUMBER);
    /// The StripOffsets and StripByteCounts of an image stored as one
    /// strip, such as a JPEG stream.
    pub(super) const ONE_STRIP_OFFSET: Held<[u32; 1]> = Held::new(tags::STRIP_OFFSETS, NUMBER);
    pub(super) const ONE_STRIP_BYTE_COUNT: Held<[u32; 1]> =
        Held::new(tags::STRIP_BYTE_COUNTS, NUMBER);

    // The test for a picture.
    pub(super) const IMAGE_WIDTH: Held<[u32; 1]> = Held::new(tags::IMAGE_WIDTH, NUMBER);
    pub(super) const IMAGE_LENGTH: Held<[u32; 1]> = Held::new(tags::IMAGE_LENGTH, NUMBER);
    pub(super) const SAMPLES_PER_PIXEL: Held<[u32; 1]> = Held::new(tags::SAMPLES_PER_PIXEL, NUMBER);
    pub(super) const PLANAR_CONFIGURATION: Held<[u32; 1]> =
        Held::new(tags::PLANAR_CONFIGURATION, NUMBER);
    /// The BitsPerSample of an image of three samples to a pixel: one
    /// number for each sample.
    pub(super) const BITS_PER_SAMPLE_OF_THREE: Rule<[u32; 3]> =
        Rule::new(tags::BITS_PER_SAMPLE, NUMBER);
    /// The BitsPerSample of a picture, one number for each sample, read
    /// once its count is known to be its SamplesPerPixel.
    pub(super) const BITS_PER_SAMPLE_OF_ANY: Rule<Vec<u32>> =
        Rule::new(tags::BITS_PER_SAMPLE, NUMBER);
}

/// Where a preview may be, as declared, to be checked like every other. It
/// is an IFD's, or one a format found outside the tree, such as a
/// MakerNote's preview or an image of a JPEG file's MPF list.
///
/// A format's own candidates are positions in the file already: the format
/// turned each offset it read into a position. It bounds each by the block
/// it read it in ([`Block`]), as a MakerNote's preview must lie inside the
/// MakerNote. An MPF image, stored after the main image, is bounded by the
/// file alone. [`check`] then drops every candidate that does not lie
/// inside the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Candidate {
    /// Where the preview starts: a position in the file, not an offset as
    /// a tag writes it.
    pub offset: u64,
    /// The preview's length in bytes, as declared.
    pub length: u64,
}

/// Finds the previews of the TIFF-based raw file in `src`, whose IFDs are
/// `tree`: the JPEGs the tree declares and the candidates `extra` that its
/// format found outside the tree hold, each probed within `limits`
/// ([`check`]), then the previews the tree stores as pixels
/// ([`pixel_previews`]), such as a NEF's thumbnail in IFD0. Both ask the
/// IFDs that may hold a preview ([`image_ifds`]). Each preview is shown
/// upright by IFD0's orientation ([`orientation`]).
///
/// The previews are in the order they were found: the tree's JPEGs, in its
/// order, then `extra`'s, then the pixels, in the tree's order. A preview
/// of pixels at the position of one found before it is dropped
/// ([`add_new`]). The file handle sorts them.
///
/// A TIFF picture's previews are not found here: its reader asks IFD0 for
/// the picture before the tree's other pixels, whatever [`is_raw`] says of
/// IFD0, and takes the steps itself.
///
/// # Errors
///
/// `Io` when the reader fails, whether reading a tag value or probing a
/// candidate. A tag value that cannot be read for any other reason costs
/// its IFD's preview. Probing
/// returns no other error here: it can fail with `Malformed` only on a
/// range that runs past the end of the file, and no candidate that does is
/// probed.
pub(crate) fn find<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    extra: &[Candidate],
    limits: &Limits,
) -> Result<Vec<Preview>> {
    let orientation = orientation(tree);
    let ifds = image_ifds(src, tree)?;
    let mut candidates = declared_candidates(src, &ifds);
    candidates.extend_from_slice(extra);
    let mut previews = check(src, &candidates, orientation, limits)?;
    let pixels = pixel_previews(src, &ifds, orientation, &mut ListBudget::default())?;
    add_new(&mut previews, pixels);
    Ok(previews)
}

/// The IFDs of `tree` that may hold a preview, in the tree's order: the
/// IFDs both steps over the tree ask, [`declared_candidates`] for JPEGs
/// and [`pixel_previews`] for pixels. A reader picks them once and passes
/// them to both.
///
/// Every IFD is asked but the Exif, GPS and Interoperability IFDs, which
/// never hold an image
/// ([`Link::holds_no_image`](crate::containers::tiff::Link::holds_no_image)).
/// An IFD that describes raw data ([`is_raw`]) is passed over with whatever
/// it points at. So is an IFD whose role cannot be read, such as a role tag
/// of another shape, or a BitsPerSample of more than four values: what it
/// says of itself is unknown, so it is passed over as raw data is, rather
/// than read as if the tag were missing.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn image_ifds<'t, R: Read + Seek>(
    src: &mut Source<R>,
    tree: &'t Tree,
) -> Result<Vec<&'t Ifd>> {
    let mut ifds = Vec::new();
    for (link, ifd) in tree.iter() {
        if !link.holds_no_image() && skip_damage(is_raw(src, ifd))? == Some(false) {
            ifds.push(ifd);
        }
    }
    Ok(ifds)
}

/// The candidates that `ifds` declare, in their order: a step of [`find`].
///
/// The IFDs are those of a tree that may hold a preview ([`image_ifds`]).
/// Each gives the stream it declares ([`declared`]). Nothing is read from
/// the file.
pub(crate) fn declared_candidates<R: Read + Seek>(
    src: &Source<R>,
    ifds: &[&Ifd],
) -> Vec<Candidate> {
    ifds.iter().filter_map(|ifd| declared(src, ifd)).collect()
}

/// The previews among `candidates`, in their order, each shown upright by
/// `orientation`: a step of [`find`], which a format may also take
/// without a tree.
///
/// A candidate is dropped when:
///
/// - it is empty, or does not lie wholly inside the file as declared,
///   since a preview cut to fit would not decode;
/// - its bytes hold no JPEG stream with a frame header that gives a size
///   ([`jpeg::probe`]), found within `limits`;
/// - that frame is lossless, which is raw data
///   ([`Frame::is_lossless`](jpeg::Frame::is_lossless));
/// - a candidate before it at the same position became a preview. Two
///   candidates at one position, from IFDs or from the format, are the
///   same preview.
///
/// Each preview's size is its frame header's.
///
/// # Errors
///
/// `Io` when the reader fails probing a candidate. Probing returns no
/// other error here: it can fail with `Malformed` only on a range that
/// runs past the end of the file, and no candidate that does is probed.
pub(crate) fn check<R: Read + Seek>(
    src: &mut Source<R>,
    candidates: &[Candidate],
    orientation: Orientation,
    limits: &Limits,
) -> Result<Vec<Preview>> {
    let mut seen = BTreeSet::new();
    let mut previews = Vec::new();
    for &candidate in candidates {
        if seen.contains(&candidate.offset) || !inside(candidate, src.len()) {
            continue;
        }
        let Some(frame) = jpeg::probe(src, candidate.offset, candidate.length, limits)? else {
            continue;
        };
        if frame.is_lossless() {
            continue;
        }
        // Only a candidate that became a preview claims its position, so a
        // wrong declaration never hides a right one of the same bytes.
        seen.insert(candidate.offset);
        previews.push(Preview::new(
            candidate.offset,
            candidate.length,
            Size {
                width: u32::from(frame.width),
                height: u32::from(frame.height),
            },
            PreviewFormat::Jpeg,
            orientation,
        ));
    }
    Ok(previews)
}

/// The orientation of every preview: IFD0's Orientation, which describes
/// the capture, or none when it is missing, is not one SHORT or LONG
/// ([`rules`]) or is not one of the eight Exif values. The Orientation of
/// any other IFD is ignored.
///
/// The metadata reader (`standard_tags`) gives the file's metadata this
/// orientation too, so that the metadata and the previews never disagree.
pub(crate) fn orientation(tree: &Tree) -> Orientation {
    tree.ifd0()
        .held(rules::ORIENTATION)
        .and_then(|[value]| u16::try_from(value).ok())
        .and_then(Orientation::from_exif)
        .unwrap_or(Orientation::NoTransforms)
}

/// Whether `ifd` describes raw data, by the role its tags give it, so that
/// nothing it points at is a preview. It does when:
///
/// - its samples are a color filter array (CFA), a sequential color
///   filter, as in Sony's pixel-shift ARQ files, or linear raw;
/// - its samples are wider than 8 bits;
/// - it is stored in tiles;
/// - it says it is the full-resolution image.
///
/// No camera writes a preview so. The metadata reader (`standard_tags`)
/// takes the raw size from the largest IFD this says is raw data, so that
/// the finder and the metadata agree on which IFDs hold it.
///
/// A tag whose value the test reads says nothing either way when it is
/// missing, or, for BitsPerSample, of a type other than SHORT, LONG or IFD.
/// A tile tag counts by its presence alone, whatever its type.
///
/// A BitsPerSample of more than four values ([`MAX_RAW_SAMPLES`]) is not
/// read, and what the IFD holds is then unknown, as when its value cannot
/// be read: a tile tag or NewSubfileType 0 beside it does not change
/// that. Several steps ask every IFD each time a file opens, so a long
/// value would be read again for each.
///
/// # Errors
///
/// `Malformed` when the PhotometricInterpretation or the NewSubfileType is
/// not one SHORT or LONG ([`role`]) and no other tag says the IFD holds
/// raw data, or, when the PhotometricInterpretation does not say raw
/// data, when the BitsPerSample is a SHORT, LONG or IFD of more than four
/// values; `LimitExceeded` when the BitsPerSample is longer than the cap
/// the IFD was read under; `Io` when the reader fails.
pub(crate) fn is_raw<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<bool> {
    is_raw_beside(src, ifd, PREVIEW_BITS)
}

/// Whether `ifd` describes raw data, as [`is_raw`] says, but with samples
/// wider than `widest` bits, not than 8, as the sign of raw data. The test
/// for a picture asks the other IFDs so, with the width of the first
/// IFD's samples ([`is_picture`](super::is_picture)): a 16-bit picture's
/// 16-bit thumbnail is then no raw data.
///
/// # Errors
///
/// As for [`is_raw`].
pub(super) fn is_raw_beside<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    widest: u32,
) -> Result<bool> {
    let photometric = role(ifd, rules::PHOTOMETRIC_INTERPRETATION);
    if matches!(photometric, Ok(Some(CFA | SEQUENTIAL_CFA | LINEAR_RAW))) {
        return Ok(true);
    }
    if ifd.entry(BITS_PER_SAMPLE).is_some_and(|entry| {
        entry.count() > MAX_RAW_SAMPLES && Ifd::U32S_TYPES.contains(&entry.field_type())
    }) {
        return Err(Error::malformed(
            "a BitsPerSample holds more values than raw data has samples",
            ifd.offset(),
        ));
    }
    // Samples wider than a JPEG preview's are raw data, whatever the
    // PhotometricInterpretation says. So raw data that calls itself YCbCr
    // (6) is caught, while an 8-bit YCbCr image is a preview.
    if ifd
        .u32s(src, BITS_PER_SAMPLE)?
        .is_some_and(|bits| bits.iter().any(|&b| b > widest))
    {
        return Ok(true);
    }
    // A tile tag of any type: its presence is what says the image is tiled.
    if TILE_TAGS.iter().any(|&tag| ifd.entry(tag).is_some()) {
        return Ok(true);
    }
    let subfile = role(ifd, rules::NEW_SUBFILE_TYPE);
    if matches!(subfile, Ok(Some(FULL_RESOLUTION))) {
        return Ok(true);
    }
    // No tag says raw data, so a tag of the IFD's role that cannot be read
    // leaves what the IFD holds unknown.
    photometric?;
    subfile?;
    Ok(false)
}

/// The value of the tag of `ifd` that `rule` names, a tag that says what
/// the IFD's image is for; `None` when the IFD has no such tag.
///
/// # Errors
///
/// `Malformed`, at the IFD, when the tag is not one SHORT or LONG: what
/// the IFD says of itself is then unknown, as when a tag cannot be read.
fn role(ifd: &Ifd, rule: Held<[u32; 1]>) -> Result<Option<u32>> {
    match ifd.held(rule) {
        Some([value]) => Ok(Some(value)),
        None if ifd.entry(rule.tag()).is_some() => Err(Error::malformed(
            "a tag of an IFD's role is not one SHORT or LONG",
            ifd.offset(),
        )),
        None => Ok(None),
    }
}

/// A picture a first IFD describes: its size, and the width of each of
/// its samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Picture {
    pub(super) size: Size,
    pub(super) bits: u32,
}

/// The size of the picture `ifd` describes, when it describes one
/// ([`picture`]); `None` when it describes none.
///
/// # Errors
///
/// As for [`picture`].
pub(super) fn picture_size<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<Size>> {
    Ok(picture(src, ifd)?.map(|picture| picture.size))
}

/// The picture `ifd` describes, when it describes one as the Exif standard
/// has a camera store the picture of an uncompressed file in its first IFD
/// (CIPA DC-008-2026, 4.5.2 and 4.5.3), or as an editor exports one.
/// `None` when it describes no such picture. It does when:
///
/// - its samples are grayscale (PhotometricInterpretation 0 or 1), RGB or
///   YCbCr (2 or 6), or CMYK (5), with as many samples to a pixel as the
///   colors, one, three or four, or up to four more, such as an alpha
///   channel (SamplesPerPixel);
/// - its samples are all of 8 bits, all of 16 or all of 32, one value for
///   each (BitsPerSample);
/// - it is stored in strips, or in tiles unless it is grayscale;
/// - it is not marked as a reduced copy of another image: NewSubfileType
///   is missing, or its bit 0 is clear;
/// - it gives a width and a height, neither zero (ImageWidth and
///   ImageLength).
///
/// Its Compression is not asked: the Exif standard stores the picture
/// uncompressed, and an editor may compress it, with LZW or Deflate. Nor
/// is its SampleFormat: samples of floating point pass. The Exif standard
/// keeps three 8-bit samples (4.4.3); the rest is what editors export.
/// Grayscale in tiles is left out: four Leaf MOS raw files hold their raw
/// data so in their first IFD. Widened so, the test passes no more of the
/// public raw files measured than the camera's alone did, and points 3
/// and 4 of [`is_picture`](super::is_picture) refuse those
/// (`docs/formats/tiff/container-and-metadata.md`, section 2.4).
///
/// This test does not ask [`is_raw`], which takes an IFD that says it is
/// the full-resolution image, holds samples wider than 8 bits or is stored
/// in tiles, for raw data. A picture is the full-resolution image of its
/// own file, and an editor writes NewSubfileType 0 there.
///
/// Each tag whose value is read is read by its rule ([`rules`]). One of
/// another type or count cannot be read, and then the IFD describes no
/// picture. Only a missing NewSubfileType or SamplesPerPixel says
/// something, what TIFF 6.0 has it say: no reduced copy, one sample.
/// StripOffsets and the tile tags count by their presence,
/// whatever their type, as a tile tag does in [`is_raw`]. Whether the
/// strips or tiles hold the pixels they should is not checked.
///
/// # Errors
///
/// `Io` when the reader fails. Only the values of BitsPerSample may lie
/// outside their entry, at most eight. They are read last, when every
/// other tag fits, so an IFD the other tags rule out costs no read: IFD0
/// of a raw file is one.
pub(super) fn picture<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<Picture>> {
    let whole = missing_or(ifd, rules::NEW_SUBFILE_TYPE, |bits| {
        bits & REDUCED_RESOLUTION == 0
    });
    let photometric = ifd.held(rules::PHOTOMETRIC_INTERPRETATION);
    let gray = matches!(photometric, Some([WHITE_IS_ZERO | BLACK_IS_ZERO]));
    let colors = match photometric {
        Some([WHITE_IS_ZERO | BLACK_IS_ZERO]) => 1,
        Some([RGB | YCBCR]) => COLOR_SAMPLES,
        Some([CMYK]) => 4,
        _ => return Ok(None),
    };
    let tiled = TILE_TAGS.iter().any(|&tag| ifd.entry(tag).is_some());
    let stored = if tiled {
        !gray
    } else {
        ifd.entry(STRIP_OFFSETS).is_some()
    };
    // A missing SamplesPerPixel is 1, as TIFF 6.0 has it.
    let samples = match ifd.held(rules::SAMPLES_PER_PIXEL) {
        Some([samples]) => samples,
        None if ifd.entry(rules::SAMPLES_PER_PIXEL.tag()).is_none() => 1,
        None => return Ok(None),
    };
    if !(whole && stored && (colors..=colors + MAX_EXTRA_SAMPLES).contains(&samples)) {
        return Ok(None);
    }
    let (Some([width]), Some([height])) =
        (ifd.held(rules::IMAGE_WIDTH), ifd.held(rules::IMAGE_LENGTH))
    else {
        return Ok(None);
    };
    if width == 0 || height == 0 {
        return Ok(None);
    }
    // As many values as samples, which the count is asked for first.
    if ifd.entry(BITS_PER_SAMPLE).map(Entry::count) != Some(samples) {
        return Ok(None);
    }
    let Some(bits) = ifd.get(src, rules::BITS_PER_SAMPLE_OF_ANY)? else {
        return Ok(None);
    };
    let Some(&first) = bits.first() else {
        return Ok(None);
    };
    let same = PICTURE_BITS.contains(&first) && bits.iter().all(|&b| b == first);
    Ok(same.then_some(Picture {
        size: Size { width, height },
        bits: first,
    }))
}

/// Whether the tag of `ifd` that `rule` names is missing, or holds one
/// number that `fits`: the test of a tag whose absence has a meaning. A
/// tag of another type or count is neither.
///
/// An entry the IFD's reader left out as damaged is missing here, as
/// everywhere ([`Ifd::entry`]).
fn missing_or(ifd: &Ifd, rule: Held<[u32; 1]>, fits: impl FnOnce(u32) -> bool) -> bool {
    match ifd.held(rule) {
        Some([value]) => fits(value),
        None => ifd.entry(rule.tag()).is_none(),
    }
}

/// The preview of pixels that `ifd` describes, shown upright by
/// `orientation`, whatever [`is_raw`] says of the IFD; `None` when it
/// describes none. The TIFF reader asks IFD0 so, for the picture of a TIFF
/// picture, which an editor marks as the full-resolution image.
///
/// The IFD describes one when its image lies in the file exactly as
/// [`PreviewFormat::Rgb8`] has a caller read it (TIFF 6.0, section 6,
/// page 24):
///
/// - it is not compressed: Compression is 1, or missing, which TIFF 6.0
///   reads as 1 (page 17);
/// - its samples are RGB, PhotometricInterpretation 2, three to a pixel
///   (SamplesPerPixel 3), of 8 bits each (BitsPerSample 8, 8, 8);
/// - a pixel's samples lie together: PlanarConfiguration is 1, or missing,
///   which TIFF 6.0 reads as 1 (page 38);
/// - it is stored in strips, with no tile tag;
/// - its width and height (ImageWidth and ImageLength) are above zero;
/// - its strips are one run: each strip starts where the one before ends,
///   in the order StripOffsets lists them, and together they are exactly
///   width × height × 3 bytes (page 40). Rows of 8-bit samples need no
///   padding to end on a byte (page 17), so that is every pixel;
/// - the run lies wholly inside the IFD's block and the file.
///
/// The preview is that run, and its size is the IFD's width and height,
/// which the run's length bears out. A RowsPerStrip that does not match
/// the strips is not asked: the strips are what a caller reads.
///
/// Left out, as no measured file stores a preview so: YCbCr samples, which
/// a caller would convert; strips that are not one run, which a caller
/// would join; and planes of one sample each.
///
/// Each tag of one number is read by its rule ([`rules`]), so one of
/// another type or count makes no preview. Nothing is read from the file
/// but BitsPerSample's three values and the two lists of strips, and only
/// once every tag held in its entry fits. A list longer than the cap on
/// one value the IFD was read under ([`Ifd::u32s`]) costs the preview,
/// and every sum is checked, so no list or size makes the finder panic or
/// overflow. A list past what `budget` lets one open read costs the
/// preview too ([`ListBudget`]).
///
/// # Errors
///
/// `Io` when the reader fails. A value that cannot be read for any other
/// reason costs the preview.
pub(crate) fn pixel_preview<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    orientation: Orientation,
    budget: &mut ListBudget,
) -> Result<Option<Preview>> {
    let uncompressed = missing_or(ifd, rules::COMPRESSION, |code| code == UNCOMPRESSED);
    let chunky = missing_or(ifd, rules::PLANAR_CONFIGURATION, |code| code == CHUNKY);
    let rgb = ifd.held(rules::PHOTOMETRIC_INTERPRETATION) == Some([RGB]);
    let three_samples = ifd.held(rules::SAMPLES_PER_PIXEL) == Some([COLOR_SAMPLES]);
    let untiled = !TILE_TAGS.iter().any(|&tag| ifd.entry(tag).is_some());
    if !(uncompressed && chunky && rgb && three_samples && untiled) {
        return Ok(None);
    }
    let (Some([width]), Some([height])) =
        (ifd.held(rules::IMAGE_WIDTH), ifd.held(rules::IMAGE_LENGTH))
    else {
        return Ok(None);
    };
    // Each factor is under 2^32, so the area fits in a u64; three times it
    // may not.
    let Some(length) = (u64::from(width) * u64::from(height)).checked_mul(u64::from(COLOR_SAMPLES))
    else {
        return Ok(None);
    };
    if length == 0 {
        return Ok(None);
    }
    if ifd.get(src, rules::BITS_PER_SAMPLE_OF_THREE)? != Some([PREVIEW_BITS; 3]) {
        return Ok(None);
    }
    let Some(offset) = run(src, ifd, length, budget)? else {
        return Ok(None);
    };
    let size = Size { width, height };
    Ok(Some(Preview::new(
        offset,
        length,
        size,
        PreviewFormat::Rgb8,
        orientation,
    )))
}

/// Where the strips of `ifd` start, as a position in the file, when they
/// are one run of exactly `length` bytes inside the IFD's block and the
/// file; `None` when they are not, or when either list of strips is
/// missing, of another type, longer than the cap on one value, past what
/// `budget` lets one open read ([`ListBudget`]), empty, or of another
/// count than the other.
///
/// The offsets count from the base of the block the IFD was read in
/// ([`Ifd::block`]), as every offset inside its TIFF structure does; two
/// strips are in a row when one's offset plus its length is the next one's
/// offset. The sums are `u64`, checked. Each list is read through `budget`.
///
/// # Errors
///
/// `Io` when the reader fails.
fn run<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    length: u64,
    budget: &mut ListBudget,
) -> Result<Option<u64>> {
    let Some(offsets) = budget.read(src, ifd, STRIP_OFFSETS)? else {
        return Ok(None);
    };
    let Some(lengths) = budget.read(src, ifd, STRIP_BYTE_COUNTS)? else {
        return Ok(None);
    };
    let Some(&first) = offsets.first() else {
        return Ok(None);
    };
    if offsets.len() != lengths.len() {
        return Ok(None);
    }
    // Where the run would go on: the end of the strips so far.
    let mut end = u64::from(first);
    for (&offset, &strip) in offsets.iter().zip(&lengths) {
        if u64::from(offset) != end {
            return Ok(None);
        }
        let Some(next) = end.checked_add(u64::from(strip)) else {
            return Ok(None);
        };
        end = next;
    }
    if end - u64::from(first) != length {
        return Ok(None);
    }
    let block = ifd.block().within_file(src.len());
    Ok(block.at(first).filter(|&start| block.fits(start, length)))
}

/// The previews of pixels of `ifds`, in their order, each shown upright by
/// `orientation` ([`pixel_preview`]): the last step of [`find`].
///
/// The IFDs are those of a tree that may hold a preview ([`image_ifds`]),
/// which [`declared_candidates`] asks too: none that describes raw data.
/// The TIFF reader asks IFD0 alone ([`pixel_preview`]), whatever its
/// NewSubfileType says, and passes the other IFDs only.
///
/// In a JPEG file the IFDs are those of its Exif segment, read in the
/// segment's block, so a thumbnail's pixels must lie inside the segment, as
/// a JPEG thumbnail must.
///
/// The lists of strips are read through `budget`, which one open shares
/// ([`ListBudget`]).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn pixel_previews<R: Read + Seek>(
    src: &mut Source<R>,
    ifds: &[&Ifd],
    orientation: Orientation,
    budget: &mut ListBudget,
) -> Result<Vec<Preview>> {
    let mut previews = Vec::new();
    for ifd in ifds {
        previews.extend(pixel_preview(src, ifd, orientation, budget)?);
    }
    Ok(previews)
}

/// What the lists of strips the finder reads while one file opens may add
/// up to: at most the file's length, in bytes. A list longer than 4,096
/// bytes, the longest read the reader caches, is read from the file each
/// time an IFD names it. So many IFDs that name one long list would read
/// it again and again, and so would lists that overlap.
///
/// A list that would take the bytes asked for past the file's length is
/// not read. Its IFD then gives no preview of pixels, as when a list is
/// longer than the cap on one value. A list held in its entry costs
/// nothing. A sound file's lists are distinct bytes of it, so they never
/// reach the bound. IFDs that share lists may reach it: each IFD counts
/// the shared lists again, and once they add up past the file's length,
/// the later IFDs give no preview of pixels. One IFD's two lists are held
/// at a time, so memory stays what they take.
#[derive(Debug, Default)]
pub(crate) struct ListBudget {
    /// The bytes of the lists asked for so far, read or not.
    spent: u64,
}

impl ListBudget {
    /// The values of tag `tag` of `ifd`, as [`Ifd::u32s`] reads them, when
    /// the budget holds them. `None` when the tag is missing, of another
    /// type, or cannot be read, such as one longer than the cap on one
    /// value, or one that would take the bytes asked for past the file's
    /// length.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn read<R: Read + Seek>(
        &mut self,
        src: &mut Source<R>,
        ifd: &Ifd,
        tag: u16,
    ) -> Result<Option<Vec<u32>>> {
        let Some(entry) = ifd
            .entry(tag)
            .filter(|entry| Ifd::U32S_TYPES.contains(&entry.field_type()))
        else {
            return Ok(None);
        };
        if entry.value_offset().is_some() {
            let spent = self.spent.saturating_add(u64::from(entry.value_len()));
            if spent > src.len() {
                return Ok(None);
            }
            self.spent = spent;
        }
        Ok(skip_damage(ifd.u32s(src, tag))?.flatten())
    }
}

/// Adds to `previews` each of `more` whose position none of them has yet,
/// in order: two previews at one position are the same preview, as two
/// candidates at one position are in [`check`].
pub(crate) fn add_new(previews: &mut Vec<Preview>, more: impl IntoIterator<Item = Preview>) {
    for preview in more {
        let start = preview.byte_range().start;
        if !previews.iter().any(|seen| seen.byte_range().start == start) {
            previews.push(preview);
        }
    }
}

/// Where `ifd` says its JPEG stream is, if it says so:
///
/// - the stream that JPEGInterchangeFormat and JPEGInterchangeFormatLength
///   declare, when it has both;
/// - or else a JPEG-compressed image's one strip, when it is stored as
///   exactly one, and the IFD has no JPEGTables: beside them, the strip
///   is a stream without its tables, which no decoder reads alone (TIFF
///   Technical Note 2). An editor may store a TIFF picture so. A
///   JPEGTables entry the IFD's reader left out as damaged is missing
///   here, as every such entry is ([`Ifd::entry`]).
///
/// `None` when the stream it declares does not lie inside the IFD's block
/// and the file.
///
/// The offset counts from the base of the block the IFD was read in
/// ([`Ifd::block`]), as every offset inside its TIFF structure does
/// ([`Block`]). In a JPEG file, the thumbnail must then lie inside the
/// Exif segment as well as the file.
///
/// Every tag it reads is one number, held in its entry ([`Ifd::held`]).
/// A list of strips of another count is not read: it stores no stream as
/// one strip.
fn declared(src: &Source<impl Read + Seek>, ifd: &Ifd) -> Option<Candidate> {
    let block = ifd.block().within_file(src.len());
    let offset = ifd.held(rules::JPEG_INTERCHANGE_FORMAT);
    let length = ifd.held(rules::JPEG_INTERCHANGE_FORMAT_LENGTH);
    if let (Some([offset]), Some([length])) = (offset, length) {
        return candidate(&block, offset, length);
    }
    if !matches!(ifd.held(rules::COMPRESSION), Some([OLD_STYLE_JPEG | JPEG]))
        || ifd.entry(JPEG_TABLES).is_some()
    {
        return None;
    }
    match (
        ifd.held(rules::ONE_STRIP_OFFSET),
        ifd.held(rules::ONE_STRIP_BYTE_COUNT),
    ) {
        (Some([offset]), Some([length])) => candidate(&block, offset, length),
        _ => None,
    }
}

/// The candidate of `length` bytes at `offset`, as a tag of an IFD read in
/// `block` writes them. Its position is the one `offset` gives inside the
/// block ([`Block::at`]). `None` when that position would pass the largest
/// offset, or when the candidate does not lie wholly inside the block's
/// bounds. An empty candidate inside them is kept.
///
/// The bounds are used as given. A caller whose bounds may run past the
/// end of the file cuts them at it first ([`Block::within_file`]), as
/// [`declared`] does. One whose bounds lie inside the file, such as a
/// MakerNote's, passes its block as it is.
pub(crate) fn candidate(block: &Block, offset: u32, length: u32) -> Option<Candidate> {
    let offset = block.at(offset)?;
    let length = u64::from(length);
    block
        .fits(offset, length)
        .then_some(Candidate { offset, length })
}

/// Whether `candidate` is not empty and lies wholly inside a file of
/// `file_len` bytes. A non-empty candidate that ends inside the file also
/// starts inside it.
fn inside(candidate: Candidate, file_len: u64) -> bool {
    candidate.length != 0 && within(candidate.offset, candidate.length, file_len).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::containers::tiff::tags::{
        COMPRESSION, JPEG_INTERCHANGE_FORMAT, JPEG_INTERCHANGE_FORMAT_LENGTH, NEW_SUBFILE_TYPE,
        ORIENTATION, PHOTOMETRIC_INTERPRETATION, PLANAR_CONFIGURATION, SAMPLES_PER_PIXEL,
    };
    use crate::containers::tiff::{parse_ifd, walk};
    use crate::error::ErrorKind;
    use crate::formats::testing::{byte_order, read};
    use crate::jpeg_stub::{jpeg_stub, stub_len};
    use crate::limits::Limits;
    use crate::testing::{FAR, FailsFar, FarReads, size};
    use crate::tiff_builder::{
        BYTE, BlobId, Built, IFD, IfdId, LONG, ORDERS, Order, RawValue, SHORT, SLONG, TiffBuilder,
    };
    use crate::tiff_picture;
    use std::io::Cursor;
    use std::ops::Range;

    /// A tag no rule of the search for previews reads, for an IFD that
    /// needs an entry and nothing else: ImageWidth.
    const IMAGE_WIDTH: u16 = 0x0100;

    /// ImageLength, the height the tags declare, which the search for
    /// previews ignores.
    const IMAGE_LENGTH: u16 = 0x0101;

    /// The result of finding the previews of `bytes`, with `extra`.
    fn try_find(bytes: &[u8], extra: &[Candidate]) -> Result<Vec<Preview>> {
        let mut src = Source::new(Cursor::new(bytes.to_vec()))?;
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default())?;
        find(&mut src, &tree, extra, &Limits::default())
    }

    /// The previews of `bytes`, with `extra`; the finder must succeed.
    fn found_with(bytes: &[u8], extra: &[Candidate]) -> Vec<Preview> {
        try_find(bytes, extra).unwrap()
    }

    /// The previews of `bytes`; the finder must succeed.
    fn found(bytes: &[u8]) -> Vec<Preview> {
        found_with(bytes, &[])
    }

    /// The stored size of each preview, in order: each test gives its JPEGs
    /// distinct sizes, so these name them.
    fn sizes(previews: &[Preview]) -> Vec<Size> {
        previews.iter().map(Preview::size).collect()
    }

    /// An IFD holding only an ImageWidth, so that it can be read.
    fn plain_ifd(builder: &mut TiffBuilder) -> IfdId {
        let ifd = builder.ifd();
        builder.short(ifd, IMAGE_WIDTH, &[1]);
        ifd
    }

    /// Adds a stub JPEG of `width` by `height` with marker `marker` to the
    /// file, and points `ifd`'s JPEGInterchangeFormat and
    /// JPEGInterchangeFormatLength at it.
    fn jpeg_with_marker(
        builder: &mut TiffBuilder,
        ifd: IfdId,
        width: u16,
        height: u16,
        marker: u8,
    ) -> BlobId {
        let blob = builder.blob(&jpeg_stub(width, height, marker));
        builder.long_blob(ifd, JPEG_INTERCHANGE_FORMAT, blob);
        builder.long_blob_len(ifd, JPEG_INTERCHANGE_FORMAT_LENGTH, blob);
        blob
    }

    /// As [`jpeg_with_marker`], with a baseline frame header.
    fn jpeg(builder: &mut TiffBuilder, ifd: IfdId, width: u16, height: u16) -> BlobId {
        jpeg_with_marker(builder, ifd, width, height, 0xC0)
    }

    /// The previews of a little-endian file whose one IFD points at a
    /// 640 by 480 JPEG through JPEGInterchangeFormat and also holds what
    /// `tags` adds.
    fn one_ifd(tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<Preview> {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        jpeg(&mut builder, ifd0, 640, 480);
        tags(&mut builder, ifd0);
        found(&builder.build().bytes)
    }

    /// The previews of a little-endian file whose one IFD has compression
    /// `compression` and holds what `tags` adds.
    fn strips(compression: u16, tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<Preview> {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        builder.short(ifd0, COMPRESSION, &[compression]);
        tags(&mut builder, ifd0);
        found(&builder.build().bytes)
    }

    /// Adds a stub JPEG of `width` by `height` and makes it `ifd`'s one
    /// strip.
    fn one_strip(builder: &mut TiffBuilder, ifd: IfdId, width: u16, height: u16) -> BlobId {
        let blob = builder.blob(&jpeg_stub(width, height, 0xC0));
        builder.long_blob(ifd, STRIP_OFFSETS, blob);
        builder.long_blob_len(ifd, STRIP_BYTE_COUNTS, blob);
        blob
    }

    #[test]
    fn a_jpeg_in_ifd0_is_found_with_its_measured_size() {
        for order in ORDERS {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            // Tags that declare another size, which the finder ignores.
            builder.short(ifd0, IMAGE_WIDTH, &[160]);
            builder.short(ifd0, IMAGE_LENGTH, &[120]);
            let blob = jpeg(&mut builder, ifd0, 640, 480);
            let built = builder.build();
            let previews = found(&built.bytes);

            assert_eq!(previews.len(), 1, "{order:?}");
            let preview = previews[0];
            assert_eq!(preview.size(), size(640, 480));
            assert_eq!(preview.byte_range().start, built.blob_offset(blob));
            assert_eq!(preview.byte_len(), stub_len());
            assert_eq!(preview.format(), PreviewFormat::Jpeg);
            assert_eq!(preview.orientation(), Orientation::NoTransforms);
        }
    }

    #[test]
    fn the_exif_ifd_is_never_a_candidate() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = plain_ifd(&mut builder);
        let exif = builder.ifd();
        jpeg(&mut builder, exif, 640, 480);
        builder.exif(ifd0, exif);
        assert_eq!(found(&builder.build().bytes), []);
    }

    #[test]
    fn the_interoperability_ifd_is_never_a_candidate() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = plain_ifd(&mut builder);
        let (exif, interop) = (plain_ifd(&mut builder), builder.ifd());
        jpeg(&mut builder, interop, 640, 480);
        builder.exif(ifd0, exif).interop(exif, interop);
        assert_eq!(found(&builder.build().bytes), []);
    }

    #[test]
    fn chain_ifds_and_subifds_are_candidates() {
        for order in ORDERS {
            // IFD0 → IFD1, and a SubIFD of IFD0; the tree's order is IFD0,
            // its SubIFD, IFD1.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let (sub, ifd1) = (builder.ifd(), builder.ifd());
            jpeg(&mut builder, ifd0, 160, 120);
            jpeg(&mut builder, sub, 1620, 1080);
            jpeg(&mut builder, ifd1, 640, 480);
            builder.subifds(ifd0, &[sub]).next(ifd0, Some(ifd1));
            let previews = found(&builder.build().bytes);
            assert_eq!(
                sizes(&previews),
                [size(160, 120), size(1620, 1080), size(640, 480)],
                "{order:?}"
            );
        }
    }

    #[test]
    fn a_cfa_ifd_is_raw_data() {
        let previews = one_ifd(|builder, ifd| {
            builder.short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA as u16]);
        });
        assert_eq!(previews, []);
    }

    #[test]
    fn a_sequential_cfa_ifd_is_raw_data() {
        let previews = one_ifd(|builder, ifd| {
            builder.short(ifd, PHOTOMETRIC_INTERPRETATION, &[32892]);
        });
        assert_eq!(previews, []);
    }

    #[test]
    fn samples_wider_than_8_bits_are_raw_data() {
        for bits in [&[14, 14, 14][..], &[8, 8, 9], &[12]] {
            let previews = one_ifd(|builder, ifd| {
                builder.short(ifd, BITS_PER_SAMPLE, bits);
            });
            assert_eq!(previews, [], "{bits:?}");
        }
    }

    #[test]
    fn an_8_bit_ycbcr_ifd_is_a_preview() {
        // The ARW layout: an IFD of YCbCr samples, 8 bits each, whose JPEG
        // is the full-size preview.
        let previews = one_ifd(|builder, ifd| {
            builder.short(ifd, PHOTOMETRIC_INTERPRETATION, &[6]);
            builder.short(ifd, BITS_PER_SAMPLE, &[8, 8, 8]);
        });
        assert_eq!(sizes(&previews), [size(640, 480)]);
    }

    #[test]
    fn a_tiled_ifd_is_raw_data() {
        for tag in TILE_TAGS {
            let previews = one_ifd(|builder, ifd| {
                builder.long(ifd, tag, &[256]);
            });
            assert_eq!(previews, [], "tag {tag:#06X}");
        }
    }

    #[test]
    fn the_full_resolution_ifd_is_raw_data() {
        let previews = one_ifd(|builder, ifd| {
            builder.long(ifd, NEW_SUBFILE_TYPE, &[0]);
        });
        assert_eq!(previews, []);
    }

    #[test]
    fn a_reduced_resolution_ifd_is_a_preview() {
        let previews = one_ifd(|builder, ifd| {
            builder.long(ifd, NEW_SUBFILE_TYPE, &[1]);
        });
        assert_eq!(sizes(&previews), [size(640, 480)]);
    }

    #[test]
    fn a_single_jpeg_strip_is_found() {
        for compression in [6, 7] {
            let mut builder = TiffBuilder::new(Order::Big);
            let ifd0 = builder.ifd();
            builder.short(ifd0, COMPRESSION, &[compression]);
            let blob = one_strip(&mut builder, ifd0, 640, 480);
            let built = builder.build();
            let previews = found(&built.bytes);
            assert_eq!(
                sizes(&previews),
                [size(640, 480)],
                "compression {compression}"
            );
            assert_eq!(previews[0].byte_range().start, built.blob_offset(blob));
            assert_eq!(previews[0].byte_len(), stub_len());
        }
    }

    #[test]
    fn an_uncompressed_strip_is_not_a_preview() {
        let previews = strips(1, |builder, ifd| {
            one_strip(builder, ifd, 640, 480);
        });
        assert_eq!(previews, []);
    }

    #[test]
    fn a_jpeg_strip_beside_jpeg_tables_is_not_a_preview() {
        // The strip leaves its tables to JPEGTables; without them it is a
        // preview.
        for (tables, expected) in [(true, vec![]), (false, vec![size(640, 480)])] {
            let previews = strips(7, |builder, ifd| {
                one_strip(builder, ifd, 640, 480);
                if tables {
                    builder.undefined(ifd, JPEG_TABLES, &[0xFF, 0xD8, 0xFF, 0xD9]);
                }
            });
            assert_eq!(sizes(&previews), expected, "JPEGTables: {tables}");
        }
    }

    #[test]
    fn two_jpeg_strips_are_not_a_preview() {
        let stub = jpeg_stub(640, 480, 0xC0);
        let len = u32::try_from(stub.len()).unwrap();
        let previews = strips(6, |builder, ifd| {
            builder.blob_at(4096, &stub);
            builder.blob_at(8192, &stub);
            builder.long(ifd, STRIP_OFFSETS, &[4096, 8192]);
            builder.long(ifd, STRIP_BYTE_COUNTS, &[len, len]);
        });
        assert_eq!(previews, []);
    }

    #[test]
    fn a_jpeg_of_several_strips_is_passed_over_unread() {
        // A SubIFD's JPEG declared in two strips, whose lists lie past the
        // first cached block, where the reader fails: they are refused by
        // their count, unread, and IFD0's JPEG of one strip is found.
        for order in ORDERS {
            let stub = jpeg_stub(160, 120, 0xC0);
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let sub = builder.ifd();
            builder.subifds(ifd0, &[sub]);
            let blob = builder.blob(&stub);
            builder.short(ifd0, COMPRESSION, &[6]);
            builder.long_blob(ifd0, STRIP_OFFSETS, blob);
            builder.long_blob_len(ifd0, STRIP_BYTE_COUNTS, blob);
            let far = u32::try_from(2 * FAR).unwrap();
            let pair: Vec<u8> = [far, far].iter().flat_map(|&v| order.u32(v)).collect();
            builder.blob_at(2 * FAR, &pair);
            builder.short(sub, COMPRESSION, &[6]);
            builder.raw(sub, STRIP_OFFSETS, LONG, 2, RawValue::Offset(far));
            builder.raw(sub, STRIP_BYTE_COUNTS, LONG, 2, RawValue::Offset(far));
            let bytes = builder.build().bytes;

            let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
            let file_block = Block::file(src.len());
            let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
            let previews = find(&mut src, &tree, &[], &Limits::default());
            assert_eq!(
                sizes(&previews.expect("nothing far is read")),
                [size(160, 120)],
                "{order:?}"
            );
        }
    }

    #[test]
    fn strip_offsets_without_strip_byte_counts_are_not_a_preview() {
        let previews = strips(6, |builder, ifd| {
            let blob = builder.blob(&jpeg_stub(640, 480, 0xC0));
            builder.long_blob(ifd, STRIP_OFFSETS, blob);
        });
        assert_eq!(previews, []);
    }

    #[test]
    fn jpeg_interchange_format_comes_before_the_strip() {
        let previews = strips(6, |builder, ifd| {
            one_strip(builder, ifd, 320, 240);
            jpeg(builder, ifd, 640, 480);
        });
        assert_eq!(sizes(&previews), [size(640, 480)]);
    }

    #[test]
    fn two_ifds_naming_one_jpeg_give_one_preview() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        let blob = jpeg(&mut builder, ifd0, 640, 480);
        builder.long_blob(sub, JPEG_INTERCHANGE_FORMAT, blob);
        builder.long_blob_len(sub, JPEG_INTERCHANGE_FORMAT_LENGTH, blob);
        builder.subifds(ifd0, &[sub]);
        assert_eq!(sizes(&found(&builder.build().bytes)), [size(640, 480)]);
    }

    #[test]
    fn an_extra_candidate_is_found_after_the_tree() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        jpeg(&mut builder, ifd0, 160, 120);
        let blob = builder.blob(&jpeg_stub(640, 480, 0xC0));
        let built = builder.build();
        let extra = Candidate {
            offset: built.blob_offset(blob),
            length: stub_len(),
        };
        let previews = found_with(&built.bytes, &[extra]);
        assert_eq!(sizes(&previews), [size(160, 120), size(640, 480)]);
        assert_eq!(previews[1].byte_range().start, extra.offset);
        assert_eq!(previews[1].byte_len(), extra.length);
    }

    #[test]
    fn an_extra_candidate_at_an_offset_the_tree_gave_is_the_same_preview() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let blob = jpeg(&mut builder, ifd0, 640, 480);
        // Room for the extra's longer declared length.
        builder.pad_to(64 * 1024);
        let built = builder.build();
        let extra = Candidate {
            offset: built.blob_offset(blob),
            length: stub_len() + 100,
        };
        let previews = found_with(&built.bytes, &[extra]);
        // The tree's came first, and wins.
        assert_eq!(sizes(&previews), [size(640, 480)]);
        assert_eq!(previews[0].byte_len(), stub_len());
    }

    #[test]
    fn a_dropped_candidate_does_not_hide_a_later_one_at_its_offset() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let blob = builder.blob(&jpeg_stub(640, 480, 0xC0));
        // IFD0 names the JPEG's offset with a length of 0: an empty candidate.
        builder.long_blob(ifd0, JPEG_INTERCHANGE_FORMAT, blob);
        builder.long(ifd0, JPEG_INTERCHANGE_FORMAT_LENGTH, &[0]);
        let built = builder.build();
        let extra = Candidate {
            offset: built.blob_offset(blob),
            length: stub_len(),
        };
        let previews = found_with(&built.bytes, &[extra]);
        assert_eq!(sizes(&previews), [size(640, 480)]);
        assert_eq!(previews[0].byte_len(), stub_len());
    }

    #[test]
    fn candidates_are_checked_without_a_tree() {
        // Bytes that hold no TIFF structure, as a JPEG file without an Exif
        // segment does: zeros, a baseline JPEG, a lossless one, and a
        // baseline one that ends the file.
        let mut bytes = vec![0; 16];
        let mut place = |stub: Vec<u8>| {
            let at = u64::try_from(bytes.len()).unwrap();
            bytes.extend(stub);
            at
        };
        let baseline = place(jpeg_stub(640, 480, 0xC0));
        let lossless = place(jpeg_stub(512, 256, 0xC3));
        let last = place(jpeg_stub(160, 120, 0xC0));
        let candidates = [
            Candidate {
                offset: baseline,
                length: stub_len(),
            },
            Candidate {
                offset: lossless,
                length: stub_len(),
            },
            // One byte longer than the file holds.
            Candidate {
                offset: last,
                length: stub_len() + 1,
            },
            // At the position of a candidate that became a preview.
            Candidate {
                offset: baseline,
                length: stub_len(),
            },
        ];
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let previews = check(
            &mut src,
            &candidates,
            Orientation::Rotate90,
            &Limits::default(),
        )
        .unwrap();
        assert_eq!(
            previews,
            [Preview::new(
                baseline,
                stub_len(),
                size(640, 480),
                PreviewFormat::Jpeg,
                Orientation::Rotate90,
            )]
        );
    }

    #[test]
    fn an_empty_candidate_is_dropped() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let blob = builder.blob(&jpeg_stub(640, 480, 0xC0));
        builder.long_blob(ifd0, JPEG_INTERCHANGE_FORMAT, blob);
        builder.long(ifd0, JPEG_INTERCHANGE_FORMAT_LENGTH, &[0]);
        assert_eq!(found(&builder.build().bytes), []);
    }

    #[test]
    fn a_candidate_starting_past_the_end_of_the_file_is_dropped() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        builder.long(ifd0, JPEG_INTERCHANGE_FORMAT, &[0x0010_0000]);
        builder.long(ifd0, JPEG_INTERCHANGE_FORMAT_LENGTH, &[100]);
        let built = builder.build();
        let len = u64::try_from(built.bytes.len()).unwrap();
        // At the end of the file, past it, and so far past it that the end
        // overflows.
        let extra = [
            Candidate {
                offset: len,
                length: 10,
            },
            Candidate {
                offset: u64::MAX,
                length: 10,
            },
        ];
        assert_eq!(found_with(&built.bytes, &extra), []);
    }

    #[test]
    fn a_candidate_running_past_the_end_of_the_file_is_dropped_not_cut() {
        for order in ORDERS {
            // The JPEG is the last thing in the file; cutting the file short
            // keeps its frame header, so a candidate cut to fit would still
            // probe as a preview.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            jpeg(&mut builder, ifd0, 640, 480);
            let built = builder.build();
            assert_eq!(sizes(&found(&built.bytes)), [size(640, 480)], "{order:?}");
            let short = built.truncated(built.bytes.len() - 2);
            assert_eq!(found(&short), [], "{order:?}");
        }
    }

    #[test]
    fn bytes_that_are_not_a_jpeg_are_not_a_preview() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let blob = builder.blob(b"not a JPEG stream, only text");
        builder.long_blob(ifd0, JPEG_INTERCHANGE_FORMAT, blob);
        builder.long_blob_len(ifd0, JPEG_INTERCHANGE_FORMAT_LENGTH, blob);
        assert_eq!(found(&builder.build().bytes), []);
    }

    #[test]
    fn a_lossless_jpeg_is_raw_data_and_a_baseline_one_beside_it_a_preview() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        jpeg_with_marker(&mut builder, ifd0, 512, 256, 0xC3);
        jpeg(&mut builder, sub, 640, 480);
        builder.subifds(ifd0, &[sub]);
        assert_eq!(sizes(&found(&builder.build().bytes)), [size(640, 480)]);
    }

    #[test]
    fn every_preview_takes_ifd0s_orientation() {
        for order in ORDERS {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let sub = builder.ifd();
            builder.short(ifd0, ORIENTATION, &[8]);
            // The SubIFD's own Orientation does not count.
            builder.short(sub, ORIENTATION, &[1]);
            jpeg(&mut builder, ifd0, 160, 120);
            jpeg(&mut builder, sub, 640, 480);
            builder.subifds(ifd0, &[sub]);
            let previews = found(&builder.build().bytes);
            assert_eq!(previews.len(), 2, "{order:?}");
            for preview in previews {
                assert_eq!(preview.orientation(), Orientation::Rotate270, "{order:?}");
            }
        }
    }

    #[test]
    fn a_missing_orientation_means_none() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        // Only the SubIFD has one, which does not count.
        builder.short(sub, ORIENTATION, &[6]);
        jpeg(&mut builder, sub, 640, 480);
        builder.subifds(ifd0, &[sub]);
        let previews = found(&builder.build().bytes);
        assert_eq!(sizes(&previews), [size(640, 480)]);
        assert_eq!(previews[0].orientation(), Orientation::NoTransforms);
    }

    #[test]
    fn an_invalid_orientation_means_none() {
        // 0 and 9 are no Exif orientation; 0x1_0006 is none either, though
        // its low 16 bits are 6.
        for value in [0, 9, 0x1_0006] {
            let previews = one_ifd(|builder, ifd| {
                builder.long(ifd, ORIENTATION, &[value]);
            });
            assert_eq!(sizes(&previews), [size(640, 480)], "{value}");
            assert_eq!(
                previews[0].orientation(),
                Orientation::NoTransforms,
                "{value}"
            );
        }
    }

    #[test]
    fn the_previews_are_in_the_order_they_were_found() {
        // The large one first, in IFD0: sorting, which is the file
        // handle's job, would put the small one first.
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        jpeg(&mut builder, ifd0, 1620, 1080);
        jpeg(&mut builder, sub, 160, 120);
        builder.subifds(ifd0, &[sub]);
        let previews = found(&builder.build().bytes);
        assert_eq!(sizes(&previews), [size(1620, 1080), size(160, 120)]);
    }

    /// More SHORTs than the 1 MiB one value may take under the default
    /// limits: a value that lies inside the file and cannot be read. A
    /// BitsPerSample of so many is refused by its count first, as more
    /// values than raw data has.
    const TOO_MANY_SHORTS: u32 = 512 * 1024 + 1;

    /// Gives `ifd` tag `tag` with [`TOO_MANY_SHORTS`] SHORTs at offset
    /// 4096, and makes the file long enough to hold them.
    fn unreadable(builder: &mut TiffBuilder, ifd: IfdId, tag: u16) {
        builder.raw(ifd, tag, SHORT, TOO_MANY_SHORTS, RawValue::Offset(4096));
        builder.pad_to(4096 + 2 * u64::from(TOO_MANY_SHORTS));
    }

    #[test]
    fn an_ifd_whose_tag_cannot_be_read_is_skipped() {
        for order in ORDERS {
            // IFD0's BitsPerSample cannot be read, so whether it describes
            // raw data is unknown: its JPEG is not taken, and the SubIFD's
            // still is.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let sub = builder.ifd();
            jpeg(&mut builder, ifd0, 640, 480);
            unreadable(&mut builder, ifd0, BITS_PER_SAMPLE);
            jpeg(&mut builder, sub, 160, 120);
            builder.subifds(ifd0, &[sub]);
            assert_eq!(
                sizes(&found(&builder.build().bytes)),
                [size(160, 120)],
                "{order:?}"
            );
        }
    }

    #[test]
    fn a_bits_per_sample_longer_than_raw_data_has_is_not_read() {
        // 16-bit samples, stored past the first cached block, where the
        // reader fails. Five are refused by their count, unread: the IFD's
        // role is unknown. Four are read, so the reader's failure is the
        // error, and a reader that does not fail finds raw data.
        for order in ORDERS {
            for (count, read, typ) in [
                (5, false, SHORT),
                (4, true, SHORT),
                (5, false, LONG),
                (4, true, LONG),
            ] {
                let mut builder = TiffBuilder::new(order);
                let ifd0 = builder.ifd();
                let bits: Vec<u8> = (0..count)
                    .flat_map(|_| match typ {
                        SHORT => order.u16(16).to_vec(),
                        _ => order.u32(16).to_vec(),
                    })
                    .collect();
                builder.blob_at(2 * FAR, &bits);
                let far = u32::try_from(2 * FAR).unwrap();
                builder.raw(ifd0, BITS_PER_SAMPLE, typ, count, RawValue::Offset(far));
                let bytes = builder.build().bytes;
                let what = format!("{order:?} {count} values of type {typ}");

                let mut src = Source::new(FailsFar(Cursor::new(bytes.clone()))).unwrap();
                let file_block = Block::file(src.len());
                let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
                let err = is_raw(&mut src, tree.ifd0()).expect_err(&what);
                let kind = if read {
                    ErrorKind::Io
                } else {
                    ErrorKind::Malformed
                };
                assert_eq!(err.kind(), kind, "{what}");

                let mut src = Source::new(Cursor::new(bytes)).unwrap();
                let file_block = Block::file(src.len());
                let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
                let raw = is_raw(&mut src, tree.ifd0()).ok();
                assert_eq!(raw, read.then_some(true), "{what}");
            }
        }
    }

    #[test]
    fn a_bits_per_sample_over_the_cap_on_one_value_leaves_the_role_unknown() {
        // Three LONGs, 12 bytes, past a cap of 8: the count is fine, so the
        // value is read, and refused by the cap. The IFD is passed over.
        let limits = Limits::default().with_max_value_bytes(8);
        for order in ORDERS {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            jpeg(&mut builder, ifd0, 640, 480);
            builder.long(ifd0, BITS_PER_SAMPLE, &[8, 8, 8]);
            let bytes = builder.build().bytes;
            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let file_block = Block::file(src.len());
            let tree = walk(&mut src, &file_block, &limits).unwrap();
            let err = is_raw(&mut src, tree.ifd0()).expect_err("over the cap");
            assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{order:?}");
            assert!(image_ifds(&mut src, &tree).unwrap().is_empty(), "{order:?}");
        }
    }

    #[test]
    fn a_bits_per_sample_longer_than_raw_data_has_hides_the_other_signs() {
        // Five values leave the role unknown, as a value that cannot be read
        // does, though a tile tag or NewSubfileType 0 says raw data. Only a
        // PhotometricInterpretation of raw data is asked before it.
        type Sign = fn(&mut TiffBuilder, IfdId);
        let signs: [(&str, Sign, Option<bool>); 3] = [
            (
                "a tile tag",
                |b, ifd| {
                    b.long(ifd, TILE_WIDTH, &[256]);
                },
                None,
            ),
            (
                "NewSubfileType 0",
                |b, ifd| {
                    b.long(ifd, NEW_SUBFILE_TYPE, &[0]);
                },
                None,
            ),
            (
                "a CFA",
                |b, ifd| {
                    b.short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA as u16]);
                },
                Some(true),
            ),
        ];
        for order in ORDERS {
            for (what, sign, expected) in signs {
                let mut builder = TiffBuilder::new(order);
                let ifd0 = builder.ifd();
                builder.short(ifd0, BITS_PER_SAMPLE, &[16; 5]);
                sign(&mut builder, ifd0);
                let bytes = builder.build().bytes;
                let mut src = Source::new(Cursor::new(bytes)).unwrap();
                let file_block = Block::file(src.len());
                let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
                let raw = is_raw(&mut src, tree.ifd0());
                assert_eq!(
                    raw.as_ref().ok().copied(),
                    expected,
                    "{order:?} {what}: {raw:?}"
                );
                if let Err(err) = raw {
                    assert_eq!(err.kind(), ErrorKind::Malformed, "{order:?} {what}");
                }
            }
        }
    }

    #[test]
    fn an_ifd_whose_jpeg_tags_cannot_be_read_is_skipped() {
        for order in ORDERS {
            // The SubIFD's StripOffsets holds 262,145 values, one megabyte
            // and four bytes: over the default cap on one value. Where the
            // JPEG is stored is unknown, so the SubIFD costs only its own
            // preview, and IFD0's is still found.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let sub = builder.ifd();
            jpeg(&mut builder, ifd0, 640, 480);
            builder.short(sub, COMPRESSION, &[6]);
            builder.long(sub, STRIP_OFFSETS, &vec![0u32; 262_145]);
            builder.long(sub, STRIP_BYTE_COUNTS, &[1]);
            builder.subifds(ifd0, &[sub]);
            assert_eq!(
                sizes(&found(&builder.build().bytes)),
                [size(640, 480)],
                "{order:?}"
            );
        }
    }

    /// Where the tests of a tag's shape place their JPEG.
    const AT: u32 = 4096;

    /// Each shape the tests write a tag of one number in: its type, its
    /// count, and whether the finder reads it. Only one SHORT or one LONG
    /// is read.
    const SHAPES: [(u16, u32, bool); 9] = [
        (SHORT, 1, true),
        (LONG, 1, true),
        (SHORT, 2, false),
        (LONG, 2, false),
        (SHORT, 0, false),
        (LONG, 0, false),
        (IFD, 1, false),
        (SLONG, 1, false),
        (BYTE, 4, false),
    ];

    /// Gives `ifd` tag `tag` as `count` values of type `typ`, each `value`
    /// (the first four bytes of a value of another type). A value of four
    /// bytes or less is held in the entry; two LONGs are stored apart.
    fn shaped(
        builder: &mut TiffBuilder,
        order: Order,
        ifd: IfdId,
        (tag, value): (u16, u32),
        (typ, count): (u16, u32),
    ) {
        let shape = (typ, count);
        let [a, b] = order.u16(u16::try_from(value).unwrap());
        match shape {
            (LONG, 2) => builder.long(ifd, tag, &[value, value]),
            (SHORT, 2) => builder.raw(ifd, tag, SHORT, 2, RawValue::Inline([a, b, a, b])),
            (SHORT, _) => builder.raw(ifd, tag, SHORT, count, RawValue::Inline([a, b, 0, 0])),
            _ => builder.raw(ifd, tag, typ, count, RawValue::Inline(order.u32(value))),
        };
    }

    #[test]
    fn each_tag_of_one_number_is_read_only_as_one_short_or_long() {
        let stub = jpeg_stub(640, 480, 0xC0);
        let len = u32::try_from(stub.len()).unwrap();
        // Each tag, with a value that changes what the finder gives; the
        // other tags its IFD holds to describe the JPEG at `AT`; and whether
        // the previews show that the tag was read.
        type Others = fn(&mut TiffBuilder, IfdId, u32);
        type Read = fn(&[Preview]) -> bool;
        let pointed: Others = |builder, ifd, len| {
            builder.long(ifd, JPEG_INTERCHANGE_FORMAT, &[AT]);
            builder.long(ifd, JPEG_INTERCHANGE_FORMAT_LENGTH, &[len]);
        };
        let rotated: Read = |previews| {
            previews
                .iter()
                .map(Preview::orientation)
                .eq([Orientation::Rotate90])
        };
        let found_one: Read = |previews| previews.len() == 1;
        // The two tags of an IFD's role have a test of their own, below.
        let cases: [((u16, u32), Others, Read); 4] = [
            ((ORIENTATION, 6), pointed, rotated),
            (
                (JPEG_INTERCHANGE_FORMAT, AT),
                |builder, ifd, len| {
                    builder.long(ifd, JPEG_INTERCHANGE_FORMAT_LENGTH, &[len]);
                },
                found_one,
            ),
            (
                (JPEG_INTERCHANGE_FORMAT_LENGTH, len),
                |builder, ifd, _| {
                    builder.long(ifd, JPEG_INTERCHANGE_FORMAT, &[AT]);
                },
                found_one,
            ),
            (
                (COMPRESSION, OLD_STYLE_JPEG),
                |builder, ifd, len| {
                    builder.long(ifd, STRIP_OFFSETS, &[AT]);
                    builder.long(ifd, STRIP_BYTE_COUNTS, &[len]);
                },
                found_one,
            ),
        ];
        for order in ORDERS {
            for (tag, others, read) in cases {
                for (typ, count, expected) in SHAPES {
                    let mut builder = TiffBuilder::new(order);
                    let ifd0 = builder.ifd();
                    builder.blob_at(u64::from(AT), &stub);
                    others(&mut builder, ifd0, len);
                    shaped(&mut builder, order, ifd0, tag, (typ, count));
                    let previews = found(&builder.build().bytes);
                    let what = format!("{order:?} {:#06X} type {typ} count {count}", tag.0);
                    assert_eq!(read(&previews), expected, "{what}: {previews:?}");
                }
            }
        }
    }

    #[test]
    fn a_role_tag_of_another_shape_leaves_the_role_unknown() {
        for order in ORDERS {
            for tag in [
                (PHOTOMETRIC_INTERPRETATION, CFA),
                (NEW_SUBFILE_TYPE, FULL_RESOLUTION),
            ] {
                for (typ, count, read) in SHAPES {
                    let mut builder = TiffBuilder::new(order);
                    let ifd0 = builder.ifd();
                    jpeg(&mut builder, ifd0, 640, 480);
                    shaped(&mut builder, order, ifd0, tag, (typ, count));
                    let bytes = builder.build().bytes;
                    let what = format!("{order:?} {:#06X} type {typ} count {count}", tag.0);
                    let mut src = Source::new(Cursor::new(bytes.clone())).unwrap();
                    let file_block = Block::file(src.len());
                    let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
                    // Read, the tag says the IFD holds raw data; not read, what
                    // the IFD is for is unknown.
                    match is_raw(&mut src, tree.ifd0()) {
                        Ok(raw) => assert!(read && raw, "{what}"),
                        Err(err) => {
                            assert!(!read, "{what}: {err:?}");
                            assert_eq!(err.kind(), ErrorKind::Malformed, "{what}");
                        }
                    }
                    // Either way, the IFD's JPEG is not taken.
                    assert_eq!(found(&bytes), [], "{what}");
                }
            }
        }
    }

    #[test]
    fn another_tag_that_says_raw_data_wins_over_a_role_tag_of_another_shape() {
        for order in ORDERS {
            // Each role tag as two values, beside a tag that says the IFD
            // holds raw data: the other role tag, or a tile tag.
            type Raw = fn(&mut TiffBuilder, IfdId);
            let cases: [(u16, Raw); 3] = [
                (NEW_SUBFILE_TYPE, |builder, ifd| {
                    builder.short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA as u16]);
                }),
                (PHOTOMETRIC_INTERPRETATION, |builder, ifd| {
                    builder.long(ifd, NEW_SUBFILE_TYPE, &[0]);
                }),
                (PHOTOMETRIC_INTERPRETATION, |builder, ifd| {
                    builder.long(ifd, TILE_WIDTH, &[256]);
                }),
            ];
            for (tag, raw) in cases {
                let mut builder = TiffBuilder::new(order);
                let ifd0 = builder.ifd();
                builder.long(ifd0, tag, &[0, 0]);
                raw(&mut builder, ifd0);
                let bytes = builder.build().bytes;
                let mut src = Source::new(Cursor::new(bytes)).unwrap();
                let file_block = Block::file(src.len());
                let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
                let raw = is_raw(&mut src, tree.ifd0());
                assert!(matches!(raw, Ok(true)), "{order:?} {tag:#06X}: {raw:?}");
            }
        }
    }

    #[test]
    fn a_thumbnail_offset_of_two_values_gives_no_preview() {
        for order in ORDERS {
            // IFD1 points at its thumbnail with two LONGs, the first of
            // them the JPEG's offset, as a Nikon PreviewIFD that does is
            // not read either. The tag takes one value.
            let stub = jpeg_stub(160, 120, 0xC0);
            let len = u32::try_from(stub.len()).unwrap();
            let mut builder = TiffBuilder::new(order);
            let (ifd0, ifd1) = (plain_ifd(&mut builder), builder.ifd());
            builder.next(ifd0, Some(ifd1));
            builder.blob_at(u64::from(AT), &stub);
            builder.short(ifd1, COMPRESSION, &[6]);
            builder.long(ifd1, JPEG_INTERCHANGE_FORMAT, &[AT, AT]);
            builder.long(ifd1, JPEG_INTERCHANGE_FORMAT_LENGTH, &[len]);
            assert_eq!(found(&builder.build().bytes), [], "{order:?}");
        }
    }

    #[test]
    fn a_reader_failure_is_the_finders_error() {
        // A tag value the rules read, stored far away: reading it fails.
        let mut tag = TiffBuilder::new(Order::Little);
        let ifd0 = tag.ifd();
        jpeg(&mut tag, ifd0, 640, 480);
        // Three 8-bit samples, in the little-endian order of the file.
        tag.blob_at(2 * FAR, &[8, 0, 8, 0, 8, 0]);
        let far = u32::try_from(2 * FAR).unwrap();
        tag.raw(ifd0, BITS_PER_SAMPLE, SHORT, 3, RawValue::Offset(far));

        // The JPEG stored far away: probing it fails.
        let mut probe = TiffBuilder::new(Order::Little);
        let ifd0 = probe.ifd();
        let blob = probe.blob_at(2 * FAR, &jpeg_stub(640, 480, 0xC0));
        probe.long_blob(ifd0, JPEG_INTERCHANGE_FORMAT, blob);
        probe.long_blob_len(ifd0, JPEG_INTERCHANGE_FORMAT_LENGTH, blob);

        for (case, builder) in [("tag", tag), ("probe", probe)] {
            let bytes = builder.build().bytes;
            // The file is sound, for a reader that does not fail.
            assert_eq!(sizes(&found(&bytes)), [size(640, 480)], "{case}");

            let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
            let file_block = Block::file(src.len());
            let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
            let err = find(&mut src, &tree, &[], &Limits::default()).expect_err("the read fails");
            assert_eq!(err.kind(), ErrorKind::Io, "{case}: {err:?}");
        }
    }

    /// The size [`picture_size`] reads from IFD0 of the Exif standard's
    /// sample uncompressed file, once `change` has changed that IFD.
    fn picture_size_after(change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<Size> {
        let mut sample = tiff_picture::sample("DSCompany", "Example");
        change(&mut sample.builder, sample.ifd0);
        let (mut src, tree) = read(sample.bytes());
        picture_size(&mut src, tree.ifd0()).unwrap()
    }

    /// Puts `values` in place of the SHORTs `ifd` holds under `tag`.
    fn shorts(builder: &mut TiffBuilder, ifd: IfdId, tag: u16, values: &[u16]) {
        builder.remove(ifd, tag).short(ifd, tag, values);
    }

    /// The sample's picture, 640 by 480.
    const PICTURE: Option<Size> = Some(Size {
        width: 640,
        height: 480,
    });

    #[test]
    fn the_standards_sample_describes_a_picture_and_a_thumbnail() {
        assert_eq!(picture_size_after(|_, _| {}), PICTURE);
        // IFD1 describes its thumbnail in the same form.
        let sample = tiff_picture::sample("DSCompany", "Example");
        let (mut src, tree) = read(sample.bytes());
        let (_, ifd1) = tree.get(2).expect("IFD0, the Exif IFD, IFD1");
        assert_eq!(picture_size(&mut src, ifd1).unwrap(), Some(size(80, 60)));
    }

    #[test]
    fn a_ycbcr_image_is_a_picture_too() {
        let picture = picture_size_after(|builder, ifd| {
            shorts(builder, ifd, PHOTOMETRIC_INTERPRETATION, &[6]);
        });
        assert_eq!(picture, PICTURE);
    }

    #[test]
    fn only_the_reduced_copy_bit_of_new_subfile_type_makes_no_picture() {
        // The full-resolution image, 0, as an editor writes it, and a page
        // of several, bit 1, are pictures; a reduced copy, bit 0, alone or
        // with bit 1, is none.
        for (value, expected) in [(0, PICTURE), (2, PICTURE), (1, None), (3, None)] {
            let picture = picture_size_after(|builder, ifd| {
                builder.long(ifd, NEW_SUBFILE_TYPE, &[value]);
            });
            assert_eq!(picture, expected, "NewSubfileType {value}");
        }
    }

    #[test]
    fn the_compression_is_not_asked() {
        // LZW, the two JPEGs, Deflate, PackBits and Nikon's own, as an
        // editor may compress a picture; and a Compression of another
        // type, or none.
        for code in [5, 6, 7, 8, 32773, 34713] {
            let picture = picture_size_after(|builder, ifd| {
                shorts(builder, ifd, COMPRESSION, &[code]);
            });
            assert_eq!(picture, PICTURE, "Compression {code}");
        }
        let picture = picture_size_after(|builder, ifd| {
            builder
                .remove(ifd, COMPRESSION)
                .byte(ifd, COMPRESSION, &[5]);
        });
        assert_eq!(picture, PICTURE, "a Compression of type BYTE");
        let picture = picture_size_after(|builder, ifd| {
            builder.remove(ifd, COMPRESSION);
        });
        assert_eq!(picture, PICTURE, "no Compression");
    }

    #[test]
    fn samples_of_no_kind_a_picture_takes_are_no_picture() {
        // A palette, a transparency mask, CIE L*a*b*, a color filter array,
        // Sony's four-sample raw and DNG's linear raw; and CMYK of three
        // samples, one fewer than its colors.
        for code in [3, 4, 5, 8, 32803, 32892, 34892] {
            let picture = picture_size_after(|builder, ifd| {
                shorts(builder, ifd, PHOTOMETRIC_INTERPRETATION, &[code]);
            });
            assert_eq!(picture, None, "PhotometricInterpretation {code}");
        }
        let picture = picture_size_after(|builder, ifd| {
            builder.remove(ifd, PHOTOMETRIC_INTERPRETATION);
        });
        assert_eq!(picture, None, "no PhotometricInterpretation");
    }

    #[test]
    fn each_kind_of_picture_at_each_width() {
        // Grayscale with white or black as zero, RGB, YCbCr and CMYK, with
        // their colors' samples and up to four more, of 8, 16 or 32 bits.
        for (photometric, samples, bits) in [
            (1, 1, &[8][..]),
            (1, 1, &[16]),
            (0, 2, &[8, 8]),
            (1, 5, &[16; 5]),
            (2, 3, &[8, 8, 8]),
            (2, 3, &[16, 16, 16]),
            (2, 3, &[32, 32, 32]),
            (2, 4, &[8; 4]),
            (2, 7, &[16; 7]),
            (6, 3, &[8, 8, 8]),
            (5, 4, &[8; 4]),
            (5, 8, &[16; 8]),
        ] {
            let picture = picture_size_after(|builder, ifd| {
                shorts(builder, ifd, PHOTOMETRIC_INTERPRETATION, &[photometric]);
                shorts(builder, ifd, SAMPLES_PER_PIXEL, &[samples]);
                shorts(builder, ifd, BITS_PER_SAMPLE, bits);
            });
            let what = format!("{photometric}: {samples} samples of {bits:?}");
            assert_eq!(picture, PICTURE, "{what}");
        }
        // Grayscale with no SamplesPerPixel, which TIFF 6.0 reads as 1.
        let picture = picture_size_after(|builder, ifd| {
            shorts(builder, ifd, PHOTOMETRIC_INTERPRETATION, &[1]);
            builder.remove(ifd, SAMPLES_PER_PIXEL);
            shorts(builder, ifd, BITS_PER_SAMPLE, &[8]);
        });
        assert_eq!(picture, PICTURE, "grayscale, no SamplesPerPixel");
        // Five more samples than colors, or four of two widths, are none.
        for (photometric, samples, bits) in [(2, 8, &[8; 8][..]), (2, 4, &[8, 8, 8, 16])] {
            let picture = picture_size_after(|builder, ifd| {
                shorts(builder, ifd, PHOTOMETRIC_INTERPRETATION, &[photometric]);
                shorts(builder, ifd, SAMPLES_PER_PIXEL, &[samples]);
                shorts(builder, ifd, BITS_PER_SAMPLE, bits);
            });
            assert_eq!(
                picture, None,
                "{photometric}: {samples} samples of {bits:?}"
            );
        }
    }

    #[test]
    fn samples_of_another_count_or_width_are_no_picture() {
        for bits in [
            &[8, 8, 16][..],
            &[14, 14, 14],
            &[12, 12, 12],
            &[64, 64, 64],
            &[8, 8, 7],
            &[8, 8],
            &[8, 8, 8, 8],
            &[8],
        ] {
            let picture = picture_size_after(|builder, ifd| {
                shorts(builder, ifd, BITS_PER_SAMPLE, bits);
            });
            assert_eq!(picture, None, "BitsPerSample {bits:?}");
        }
        // Of three 8-bit values, against the samples' count.
        for samples in [1, 2, 4, 5] {
            let picture = picture_size_after(|builder, ifd| {
                shorts(builder, ifd, SAMPLES_PER_PIXEL, &[samples]);
            });
            assert_eq!(picture, None, "SamplesPerPixel {samples}");
        }
        // A missing SamplesPerPixel is 1 by TIFF 6.0, and a missing
        // BitsPerSample one bit.
        for tag in [SAMPLES_PER_PIXEL, BITS_PER_SAMPLE] {
            let picture = picture_size_after(|builder, ifd| {
                builder.remove(ifd, tag);
            });
            assert_eq!(picture, None, "no {tag:#06X}");
        }
    }

    #[test]
    fn tiles_make_a_picture_but_in_grayscale() {
        // RGB in tiles is a picture; grayscale in tiles, as four Leaf MOS
        // raw files hold their raw data, is none; and an image in neither
        // strips nor tiles is none.
        for tag in TILE_TAGS {
            let picture = picture_size_after(|builder, ifd| {
                builder.long(ifd, tag, &[256]);
            });
            assert_eq!(picture, PICTURE, "tile tag {tag:#06X}");
            let picture = picture_size_after(|builder, ifd| {
                builder.long(ifd, tag, &[256]);
                shorts(builder, ifd, PHOTOMETRIC_INTERPRETATION, &[1]);
                shorts(builder, ifd, SAMPLES_PER_PIXEL, &[1]);
                shorts(builder, ifd, BITS_PER_SAMPLE, &[16]);
            });
            assert_eq!(picture, None, "grayscale, tile tag {tag:#06X}");
        }
        let picture = picture_size_after(|builder, ifd| {
            builder.remove(ifd, STRIP_OFFSETS);
        });
        assert_eq!(picture, None, "no StripOffsets");
        // A picture in tiles alone, with no strips at all.
        let picture = picture_size_after(|builder, ifd| {
            builder
                .remove(ifd, STRIP_OFFSETS)
                .remove(ifd, STRIP_BYTE_COUNTS)
                .long(ifd, TILE_WIDTH, &[256])
                .long(ifd, TILE_LENGTH, &[256])
                .long(ifd, TILE_OFFSETS, &[1024, 2048, 3072, 4096, 5120, 6144])
                .long(ifd, TILE_BYTE_COUNTS, &[196_608; 6]);
        });
        assert_eq!(picture, PICTURE, "tiles, no strips");
    }

    #[test]
    fn an_image_without_a_width_and_a_height_above_zero_is_no_picture() {
        for tag in [IMAGE_WIDTH, IMAGE_LENGTH] {
            let picture = picture_size_after(|builder, ifd| {
                builder.remove(ifd, tag);
            });
            assert_eq!(picture, None, "no {tag:#06X}");
            let picture = picture_size_after(|builder, ifd| {
                builder.remove(ifd, tag).long(ifd, tag, &[0]);
            });
            assert_eq!(picture, None, "{tag:#06X} of zero");
        }
    }

    #[test]
    fn a_picture_tag_as_the_other_number_type_is_read() {
        // The sizes as SHORTs, and every other number as a LONG: TIFF 6.0
        // asks a reader to take either.
        let picture = picture_size_after(|builder, ifd| {
            shorts(builder, ifd, IMAGE_WIDTH, &[640]);
            shorts(builder, ifd, IMAGE_LENGTH, &[480]);
            for (tag, values) in [
                (BITS_PER_SAMPLE, &[8, 8, 8][..]),
                (COMPRESSION, &[1]),
                (PHOTOMETRIC_INTERPRETATION, &[2]),
                (SAMPLES_PER_PIXEL, &[3]),
            ] {
                builder.remove(ifd, tag).long(ifd, tag, values);
            }
        });
        assert_eq!(picture, PICTURE);
    }

    #[test]
    fn a_picture_tag_of_another_type_or_count_makes_no_picture() {
        // Each tag the test reads, with the value a picture has, but as a
        // BYTE, as a signed LONG, and with one value too many.
        let tags: [(u16, u8); 6] = [
            (NEW_SUBFILE_TYPE, 0),
            (IMAGE_WIDTH, 240),
            (IMAGE_LENGTH, 240),
            (BITS_PER_SAMPLE, 8),
            (PHOTOMETRIC_INTERPRETATION, 2),
            (SAMPLES_PER_PIXEL, 3),
        ];
        for (tag, value) in tags {
            // The count the tag has in a picture.
            let count = if tag == BITS_PER_SAMPLE { 3 } else { 1 };
            type Shape = fn(&mut TiffBuilder, IfdId, u16, u8, usize);
            let shapes: [(&str, Shape); 3] = [
                ("a BYTE", |builder, ifd, tag, value, count| {
                    builder.byte(ifd, tag, &vec![value; count]);
                }),
                ("a signed LONG", |builder, ifd, tag, value, count| {
                    builder.slong(ifd, tag, &vec![i32::from(value); count]);
                }),
                ("one value too many", |builder, ifd, tag, value, count| {
                    builder.short(ifd, tag, &vec![u16::from(value); count + 1]);
                }),
            ];
            // The value itself makes a picture, of this size.
            let sound = picture_size_after(|builder, ifd| {
                shorts(builder, ifd, tag, &vec![u16::from(value); count]);
            });
            assert!(sound.is_some(), "{tag:#06X}");
            for (what, shape) in shapes {
                let picture = picture_size_after(|builder, ifd| {
                    builder.remove(ifd, tag);
                    shape(builder, ifd, tag, value, count);
                });
                assert_eq!(picture, None, "{tag:#06X} as {what}");
            }
        }
    }

    /// A little-endian file whose IFD0 describes a picture of 640 by 480
    /// with its BitsPerSample stored far away, past the first block the
    /// source caches, and what `more` adds to that IFD.
    fn picture_with_far_bits(more: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        builder
            .long(ifd0, IMAGE_WIDTH, &[640])
            .long(ifd0, IMAGE_LENGTH, &[480])
            .short(ifd0, COMPRESSION, &[1])
            .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[2])
            .long(ifd0, STRIP_OFFSETS, &[8])
            .short(ifd0, SAMPLES_PER_PIXEL, &[3]);
        builder.blob_at(2 * FAR, &[8, 0, 8, 0, 8, 0]);
        let far = u32::try_from(2 * FAR).unwrap();
        builder.raw(ifd0, BITS_PER_SAMPLE, SHORT, 3, RawValue::Offset(far));
        more(&mut builder, ifd0);
        builder.build().bytes
    }

    #[test]
    fn a_reader_failure_reading_the_bits_of_a_picture_is_an_error() {
        let bytes = picture_with_far_bits(|_, _| {});
        // The file is sound, for a reader that does not fail.
        let (mut src, tree) = read(bytes.clone());
        assert_eq!(picture_size(&mut src, tree.ifd0()).unwrap(), PICTURE);

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = picture_size(&mut src, tree.ifd0()).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    }

    #[test]
    fn an_ifd_that_a_held_tag_rules_out_costs_no_read() {
        // The same file marked as a reduced copy, as IFD0 of a raw file
        // is: the bits are not read, so the reader that would fail on them
        // is never asked.
        let bytes = picture_with_far_bits(|builder, ifd0| {
            builder.long(ifd0, NEW_SUBFILE_TYPE, &[1]);
        });
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        assert_eq!(picture_size(&mut src, tree.ifd0()).unwrap(), None);
    }

    /// Where the tests of a TIFF structure inside a larger file place its
    /// header, as a JPEG file holds the structure of its Exif segment: far
    /// enough in that an offset counted from the start of the file lands
    /// somewhere else.
    const POS: u64 = 1000;

    /// The bytes of a file that holds `built` at [`POS`], after as many
    /// bytes of filler, and goes on `tail` bytes past it.
    fn placed(built: &Built, tail: usize) -> Vec<u8> {
        let mut bytes = vec![0; usize::try_from(POS).unwrap()];
        bytes.extend_from_slice(&built.bytes);
        bytes.resize(bytes.len() + tail, 0);
        bytes
    }

    /// The length of the structure `built`.
    fn len_of(built: &Built) -> u64 {
        u64::try_from(built.bytes.len()).unwrap()
    }

    /// The previews of `bytes`, whose TIFF structure has its header at
    /// [`POS`] and may use the bytes `bounds`; the finder must succeed.
    fn found_in(bytes: &[u8], bounds: Range<u64>) -> Vec<Preview> {
        let mut src = Source::new(Cursor::new(bytes.to_vec())).unwrap();
        let tree = walk(&mut src, &Block::new(POS, bounds), &Limits::default()).unwrap();
        find(&mut src, &tree, &[], &Limits::default()).unwrap()
    }

    /// Writes into `bytes`, at `at`, a stub JPEG of 99 by 77: what a finder
    /// that counted an offset from the wrong place would find.
    fn decoy(bytes: &mut [u8], at: u64) {
        let stub = jpeg_stub(99, 77, 0xC0);
        bytes[usize::try_from(at).unwrap()..][..stub.len()].copy_from_slice(&stub);
    }

    #[test]
    fn a_thumbnail_inside_a_file_counts_from_its_structures_header() {
        for order in ORDERS {
            // IFD0, then IFD1 with a JPEG thumbnail, as a JPEG file's Exif
            // segment holds them. Counted from the start of the file, the
            // thumbnail's offset lands on a decoy, which the bounds, the
            // whole file, do not leave out: only the base is at stake.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = plain_ifd(&mut builder);
            let ifd1 = builder.ifd();
            let blob = jpeg(&mut builder, ifd1, 160, 120);
            builder.next(ifd0, Some(ifd1));
            let built = builder.build();
            let at = built.blob_offset(blob);
            assert!(at + stub_len() <= POS, "the decoy lies before the header");
            let mut bytes = placed(&built, 0);
            decoy(&mut bytes, at);

            let previews = found_in(&bytes, 0..POS + len_of(&built));
            assert_eq!(sizes(&previews), [size(160, 120)], "{order:?}");
            assert_eq!(previews[0].byte_range().start, POS + at, "{order:?}");
            assert_eq!(previews[0].byte_len(), stub_len(), "{order:?}");
        }
    }

    #[test]
    fn a_jpeg_strip_inside_a_file_counts_from_its_structures_header() {
        for order in ORDERS {
            // As the thumbnail: counted from the start of the file, the
            // strip's offset lands on a decoy.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            builder.short(ifd0, COMPRESSION, &[7]);
            let blob = one_strip(&mut builder, ifd0, 640, 480);
            let built = builder.build();
            let at = built.blob_offset(blob);
            assert!(at + stub_len() <= POS, "the decoy lies before the header");
            let mut bytes = placed(&built, 0);
            decoy(&mut bytes, at);

            let previews = found_in(&bytes, 0..POS + len_of(&built));
            assert_eq!(sizes(&previews), [size(640, 480)], "{order:?}");
            assert_eq!(previews[0].byte_range().start, POS + at, "{order:?}");
            assert_eq!(previews[0].byte_len(), stub_len(), "{order:?}");
        }
    }

    #[test]
    fn a_jpeg_past_the_end_of_its_ifds_block_is_dropped() {
        for order in ORDERS {
            // IFD0's JPEG is the last thing in the structure, and the file
            // goes on past the bounds, so that the bounds, not the file, are
            // what leave it out.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let blob = jpeg(&mut builder, ifd0, 640, 480);
            let built = builder.build();
            let (at, len) = (built.blob_offset(blob), len_of(&built));
            assert_eq!(at + stub_len(), len, "the JPEG ends the structure");
            let bytes = placed(&built, 100);

            for (end, expected, what) in [
                (
                    len,
                    &[size(640, 480)][..],
                    "ending exactly at the bounds' end",
                ),
                (len - 1, &[], "ending one byte past it"),
                (at, &[], "wholly past it"),
            ] {
                let previews = found_in(&bytes, POS..POS + end);
                assert_eq!(sizes(&previews), expected, "{what} ({order:?})");
            }
        }
    }

    #[test]
    fn an_offset_whose_position_would_overflow_gives_no_candidate() {
        for order in ORDERS {
            for strip in [false, true] {
                // The IFD declares its JPEG at the largest offset, in a
                // block whose base that offset carries past the largest
                // position: wrapped around, it would land on the JPEG. No
                // walk reads a header so far in, so the IFD is read alone.
                let mut builder = TiffBuilder::new(order);
                let ifd0 = builder.ifd();
                let blob = builder.blob(&jpeg_stub(640, 480, 0xC0));
                let length = u32::try_from(stub_len()).unwrap();
                if strip {
                    builder.short(ifd0, COMPRESSION, &[7]);
                    builder.long(ifd0, STRIP_OFFSETS, &[u32::MAX]);
                    builder.long(ifd0, STRIP_BYTE_COUNTS, &[length]);
                } else {
                    builder.long(ifd0, JPEG_INTERCHANGE_FORMAT, &[u32::MAX]);
                    builder.long(ifd0, JPEG_INTERCHANGE_FORMAT_LENGTH, &[length]);
                }
                let built = builder.build();
                let base = built.blob_offset(blob).wrapping_sub(u64::from(u32::MAX));
                assert_eq!(base.checked_add(u64::from(u32::MAX)), None);

                let mut src = Source::new(Cursor::new(built.bytes.clone())).unwrap();
                let block = Block::new(base, 0..src.len());
                let (ifd, _) = parse_ifd(
                    &mut src,
                    &block,
                    built.ifd_offset(ifd0),
                    byte_order(order),
                    &Limits::default(),
                )
                .unwrap();
                assert_eq!(declared(&src, &ifd), None, "strip {strip} ({order:?})");
            }
        }
    }

    /// Where the sample's picture starts.
    const PICTURE_AT: u32 = tiff_picture::PICTURE_AT;

    /// The length of the sample's picture: 640 × 480 × 3 bytes.
    const PICTURE_LEN: u32 = 640 * 480 * 3;

    /// Half of it, for a picture in two strips.
    const HALF: u32 = PICTURE_LEN / 2;

    /// The bytes a file of the sample goes on past its picture, so that a
    /// run a little longer than the picture, or a strip moved a little
    /// later, still lies inside the file: less than three rows of it.
    const SLACK: u64 = 4_096;

    /// The Exif standard's sample uncompressed file, once `change` has
    /// changed IFD0, followed by [`SLACK`] bytes.
    fn sample_after(change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
        let mut sample = tiff_picture::sample("DSCompany", "Example");
        change(&mut sample.builder, sample.ifd0);
        let mut bytes = sample.bytes();
        let len = u64::try_from(bytes.len()).unwrap();
        // The picture ends the file: the slack is all there is after it.
        assert_eq!(len, u64::from(PICTURE_AT) + u64::from(PICTURE_LEN));
        bytes.resize(usize::try_from(len + SLACK).unwrap(), 0);
        bytes
    }

    /// The preview of pixels IFD0 of the sample gives, once `change` has
    /// changed it.
    fn pixels_after(change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<Preview> {
        let (mut src, tree) = read(sample_after(change));
        pixel_preview(
            &mut src,
            tree.ifd0(),
            Orientation::NoTransforms,
            &mut ListBudget::default(),
        )
        .unwrap()
    }

    /// Puts strips at `offsets`, of `lengths`, in place of `ifd`'s.
    fn strips_at(builder: &mut TiffBuilder, ifd: IfdId, offsets: &[u32], lengths: &[u32]) {
        builder
            .remove(ifd, STRIP_OFFSETS)
            .remove(ifd, STRIP_BYTE_COUNTS)
            .long(ifd, STRIP_OFFSETS, offsets)
            .long(ifd, STRIP_BYTE_COUNTS, lengths);
    }

    /// The rows of each image of [`strip_lists`], one strip a row.
    const ROWS: u32 = 2_048;

    /// Where [`strip_lists`] puts the first list: past the first cached
    /// block.
    const LISTS_AT: u32 = 2 * FAR as u32;

    /// A file of one chain of IFDs of 8-bit RGB, 1 by [`ROWS`] pixels, the
    /// `i`-th of `counts.len()` with lists of `counts[i]` strips, 4 bytes
    /// each: its StripOffsets at [`LISTS_AT`] plus `shift` times `i`, its
    /// StripByteCounts as far after them. The strips of [`ROWS`] values
    /// from [`LISTS_AT`] are one run of 3-byte rows, the position of that
    /// run returned too. Each list is longer than 4,096 bytes, the longest
    /// read the reader caches.
    fn strip_lists(order: Order, counts: &[u32], shift: u32) -> (Vec<u8>, u64) {
        let values = ROWS + shift * u32::try_from(counts.len()).unwrap();
        let lists_len = 4 * values;
        let pixels_at = LISTS_AT + 2 * lists_len;
        let mut builder = TiffBuilder::new(order);
        let offsets: Vec<u8> = (0..values)
            .flat_map(|row| order.u32(pixels_at + 3 * row))
            .collect();
        let lengths: Vec<u8> = (0..values).flat_map(|_| order.u32(3)).collect();
        builder.blob_at(u64::from(LISTS_AT), &offsets);
        builder.blob_at(u64::from(LISTS_AT + lists_len), &lengths);
        builder.blob_at(u64::from(pixels_at), &vec![0x80; 3 * ROWS as usize]);
        let mut previous = None;
        for (i, &count) in (0u32..).zip(counts) {
            let ifd = builder.ifd();
            if let Some(previous) = previous {
                builder.next(previous, Some(ifd));
            }
            previous = Some(ifd);
            let at = LISTS_AT + shift * i;
            builder
                .long(ifd, IMAGE_WIDTH, &[1])
                .long(ifd, IMAGE_LENGTH, &[ROWS])
                .short(ifd, BITS_PER_SAMPLE, &[8, 8, 8])
                .short(ifd, PHOTOMETRIC_INTERPRETATION, &[2])
                .short(ifd, SAMPLES_PER_PIXEL, &[3])
                .raw(ifd, STRIP_OFFSETS, LONG, count, RawValue::Offset(at))
                .raw(
                    ifd,
                    STRIP_BYTE_COUNTS,
                    LONG,
                    count,
                    RawValue::Offset(at + lists_len),
                );
        }
        (builder.build().bytes, u64::from(pixels_at))
    }

    /// The source over `bytes` that serves `far` reads past the first
    /// cached block, and the tree it holds.
    fn far_reads(bytes: Vec<u8>, far: usize) -> (Source<FarReads>, Tree) {
        let reader = FarReads {
            inner: Cursor::new(bytes),
            far,
        };
        let mut src = Source::new(reader).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        (src, tree)
    }

    #[test]
    fn two_ifds_that_share_their_lists_both_give_their_preview() {
        // The lists add up to far less than the file's length, so each IFD
        // reads them, four reads in all, and finds the run.
        for order in ORDERS {
            let (bytes, at) = strip_lists(order, &[ROWS, ROWS], 0);
            let (mut src, tree) = far_reads(bytes, 4);
            let ifds: Vec<&Ifd> = tree.iter().map(|(_, ifd)| ifd).collect();
            let mut budget = ListBudget::default();
            let previews = pixel_previews(&mut src, &ifds, Orientation::NoTransforms, &mut budget)
                .expect("four reads");
            let ranges: Vec<_> = previews.iter().map(Preview::byte_range).collect();
            let run = at..at + 3 * u64::from(ROWS);
            assert_eq!(ranges, [run.clone(), run], "{order:?}");
        }
    }

    #[test]
    fn lists_that_overlap_are_read_up_to_the_files_length() {
        // Forty IFDs whose lists each start one value further on: each is
        // another list, and the eighty ask for far more bytes than the file
        // holds. The lists read stop at the file's length, so a reader that
        // serves only as many reads as fit, and a few more, is enough; the
        // IFDs past it give no preview.
        const IFDS: usize = 40;
        for order in ORDERS {
            let (bytes, _) = strip_lists(order, &[ROWS; IFDS], 4);
            let len = u64::try_from(bytes.len()).unwrap();
            let list = 4 * u64::from(ROWS);
            let asked = 2 * u64::try_from(IFDS).unwrap() * list;
            assert!(asked > 2 * len, "{asked} against {len}");
            let fit = usize::try_from(len / list).unwrap();
            let (mut src, tree) = far_reads(bytes, fit + 4);
            let ifds: Vec<&Ifd> = tree.iter().map(|(_, ifd)| ifd).collect();
            assert_eq!(ifds.len(), IFDS);
            let mut budget = ListBudget::default();
            pixel_previews(&mut src, &ifds, Orientation::NoTransforms, &mut budget)
                .expect("no list is read past the file's length");
            assert!(budget.spent <= len, "{order:?}: {} of {len}", budget.spent);
        }
    }

    /// The range of the sample's picture.
    fn picture_range() -> Range<u64> {
        u64::from(PICTURE_AT)..u64::from(PICTURE_AT) + u64::from(PICTURE_LEN)
    }

    #[test]
    fn the_samples_picture_in_96_strips_in_a_row_is_a_preview_of_pixels() {
        // Annex A.1's 640 × 480 in strips of 5 rows, one after the other.
        let preview = pixels_after(|_, _| {}).expect("the picture");
        assert_eq!(preview.byte_range(), picture_range());
        assert_eq!(preview.size(), size(640, 480));
        assert_eq!(preview.format(), PreviewFormat::Rgb8);
        assert_eq!(preview.orientation(), Orientation::NoTransforms);
    }

    #[test]
    fn a_picture_in_one_strip_of_the_exact_length_is_a_preview_of_pixels() {
        let preview = pixels_after(|builder, ifd| {
            strips_at(builder, ifd, &[PICTURE_AT], &[PICTURE_LEN]);
        });
        assert_eq!(preview.map(|p| p.byte_range()), Some(picture_range()));
    }

    #[test]
    fn strips_with_a_gap_between_them_are_no_preview() {
        // The same two halves in a row are one.
        let in_a_row = pixels_after(|builder, ifd| {
            strips_at(
                builder,
                ifd,
                &[PICTURE_AT, PICTURE_AT + HALF],
                &[HALF, HALF],
            );
        });
        assert_eq!(in_a_row.map(|p| p.byte_range()), Some(picture_range()));
        // One byte between them: the length is right and inside the file.
        let gap = pixels_after(|builder, ifd| {
            strips_at(
                builder,
                ifd,
                &[PICTURE_AT, PICTURE_AT + HALF + 1],
                &[HALF, HALF],
            );
        });
        assert_eq!(gap, None);
    }

    #[test]
    fn strips_out_of_order_are_no_preview() {
        // Three thirds, the first in its place and the last two swapped:
        // the bytes from the first strip on are the right length, inside
        // the file, but the rows are not the picture's from the top.
        let third = PICTURE_LEN / 3;
        let preview = pixels_after(|builder, ifd| {
            let offsets = [PICTURE_AT, PICTURE_AT + 2 * third, PICTURE_AT + third];
            strips_at(builder, ifd, &offsets, &[third; 3]);
        });
        assert_eq!(preview, None);
    }

    #[test]
    fn strips_one_byte_short_or_long_are_no_preview() {
        for length in [PICTURE_LEN - 1, PICTURE_LEN + 1] {
            let preview = pixels_after(|builder, ifd| {
                strips_at(builder, ifd, &[PICTURE_AT], &[length]);
            });
            assert_eq!(preview, None, "{length} bytes");
        }
    }

    #[test]
    fn strips_whose_lists_are_missing_empty_or_of_two_counts_are_no_preview() {
        // Both lists empty, then of two counts.
        for (offsets, lengths) in [
            (&[][..], &[][..]),
            (&[PICTURE_AT][..], &[HALF, HALF][..]),
            (&[PICTURE_AT, PICTURE_AT + HALF], &[PICTURE_LEN]),
        ] {
            let preview = pixels_after(|builder, ifd| {
                strips_at(builder, ifd, offsets, lengths);
            });
            assert_eq!(preview, None, "{offsets:?} {lengths:?}");
        }
        for tag in [STRIP_OFFSETS, STRIP_BYTE_COUNTS] {
            let preview = pixels_after(|builder, ifd| {
                builder.remove(ifd, tag);
            });
            assert_eq!(preview, None, "no {tag:#06X}");
        }
    }

    #[test]
    fn samples_that_are_not_three_of_8_bits_in_rgb_are_no_preview() {
        let preview = pixels_after(|builder, ifd| {
            shorts(builder, ifd, BITS_PER_SAMPLE, &[16, 16, 16]);
        });
        assert_eq!(preview, None, "16-bit samples");
        // YCbCr, which a caller would convert, and the others.
        for code in [0, 1, 3, 5, 6, 8, 32803] {
            let preview = pixels_after(|builder, ifd| {
                shorts(builder, ifd, PHOTOMETRIC_INTERPRETATION, &[code]);
            });
            assert_eq!(preview, None, "PhotometricInterpretation {code}");
        }
        let preview = pixels_after(|builder, ifd| {
            builder.remove(ifd, PHOTOMETRIC_INTERPRETATION);
        });
        assert_eq!(preview, None, "no PhotometricInterpretation");
        for samples in [1, 4] {
            let preview = pixels_after(|builder, ifd| {
                shorts(builder, ifd, SAMPLES_PER_PIXEL, &[samples]);
            });
            assert_eq!(preview, None, "SamplesPerPixel {samples}");
        }
    }

    #[test]
    fn only_samples_that_lie_together_are_a_preview() {
        // Planes of one sample each, which a caller would join, are none.
        let planes = pixels_after(|builder, ifd| {
            shorts(builder, ifd, PLANAR_CONFIGURATION, &[2]);
        });
        assert_eq!(planes, None);
        // A missing PlanarConfiguration is 1, by TIFF 6.0.
        let missing = pixels_after(|builder, ifd| {
            builder.remove(ifd, PLANAR_CONFIGURATION);
        });
        assert_eq!(missing.map(|p| p.byte_range()), Some(picture_range()));
    }

    #[test]
    fn a_compressed_image_is_no_preview_of_pixels() {
        for code in [5, 6, 7, 8, 32773] {
            let preview = pixels_after(|builder, ifd| {
                shorts(builder, ifd, COMPRESSION, &[code]);
            });
            assert_eq!(preview, None, "Compression {code}");
        }
        // A missing Compression is 1, by TIFF 6.0.
        let missing = pixels_after(|builder, ifd| {
            builder.remove(ifd, COMPRESSION);
        });
        assert_eq!(missing.map(|p| p.byte_range()), Some(picture_range()));
    }

    #[test]
    fn an_image_with_a_tile_tag_is_no_preview_of_pixels() {
        for tag in TILE_TAGS {
            let preview = pixels_after(|builder, ifd| {
                builder.long(ifd, tag, &[256]);
            });
            assert_eq!(preview, None, "tile tag {tag:#06X}");
        }
    }

    #[test]
    fn an_image_of_a_width_or_a_height_of_zero_is_no_preview() {
        for tag in [IMAGE_WIDTH, IMAGE_LENGTH] {
            let preview = pixels_after(|builder, ifd| {
                builder.remove(ifd, tag).long(ifd, tag, &[0]);
            });
            assert_eq!(preview, None, "{tag:#06X} 0");
        }
    }

    #[test]
    fn a_width_and_a_height_whose_product_overflows_are_no_preview() {
        // 65536 × 65536 is past u32; u32::MAX × u32::MAX × 3 past u64.
        for side in [65_536, u32::MAX] {
            let preview = pixels_after(|builder, ifd| {
                builder
                    .remove(ifd, IMAGE_WIDTH)
                    .remove(ifd, IMAGE_LENGTH)
                    .long(ifd, IMAGE_WIDTH, &[side])
                    .long(ifd, IMAGE_LENGTH, &[side]);
                strips_at(builder, ifd, &[PICTURE_AT], &[u32::MAX]);
            });
            assert_eq!(preview, None, "{side} × {side}");
        }
    }

    #[test]
    fn a_run_past_the_end_of_the_file_is_no_preview() {
        // Three rows more than the picture, in one strip: one run of the
        // right length, which ends past the slack.
        let rows = 483;
        let preview = pixels_after(|builder, ifd| {
            builder
                .remove(ifd, IMAGE_LENGTH)
                .long(ifd, IMAGE_LENGTH, &[rows]);
            strips_at(builder, ifd, &[PICTURE_AT], &[640 * rows * 3]);
        });
        assert_eq!(preview, None);
    }

    #[test]
    fn a_run_past_its_block_is_no_preview() {
        // The bounds end with the picture, then one byte before its end:
        // the file goes on past both.
        let bytes = sample_after(|_, _| {});
        for (end, expected) in [
            (picture_range().end, Some(picture_range())),
            (picture_range().end - 1, None),
        ] {
            let mut src = Source::new(Cursor::new(bytes.clone())).unwrap();
            let tree = walk(&mut src, &Block::new(0, 0..end), &Limits::default()).unwrap();
            let preview = pixel_preview(
                &mut src,
                tree.ifd0(),
                Orientation::NoTransforms,
                &mut ListBudget::default(),
            )
            .unwrap();
            assert_eq!(
                preview.map(|p| p.byte_range()),
                expected,
                "bounds end {end}"
            );
        }
    }

    #[test]
    fn a_strip_list_over_the_cap_on_one_value_costs_the_preview() {
        // 8 bytes hold BitsPerSample's three SHORTs, and one strip's
        // LONG, but not 96 strips' offsets.
        let limits = Limits::default().with_max_value_bytes(8);
        for (one_strip, expected) in [(true, Some(picture_range())), (false, None)] {
            let bytes = sample_after(|builder, ifd| {
                if one_strip {
                    strips_at(builder, ifd, &[PICTURE_AT], &[PICTURE_LEN]);
                }
            });
            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let file_block = Block::file(src.len());
            let tree = walk(&mut src, &file_block, &limits).unwrap();
            let preview = pixel_preview(
                &mut src,
                tree.ifd0(),
                Orientation::NoTransforms,
                &mut ListBudget::default(),
            )
            .unwrap();
            assert_eq!(
                preview.map(|p| p.byte_range()),
                expected,
                "one strip: {one_strip}"
            );
        }
    }

    #[test]
    fn a_reader_failure_reading_the_strips_is_an_error() {
        // The 96 offsets lie after the picture, past the first cached
        // block, where the reader fails; everything before them reads.
        let mut sample = tiff_picture::sample("DSCompany", "Example");
        let list_at = u64::from(PICTURE_AT) + u64::from(PICTURE_LEN);
        let offsets: Vec<u8> = (0..96u32)
            .flat_map(|strip| (PICTURE_AT + strip * 9_600).to_be_bytes())
            .collect();
        sample.builder.blob_at(list_at, &offsets);
        let list_at = u32::try_from(list_at).unwrap();
        sample.builder.remove(sample.ifd0, STRIP_OFFSETS).raw(
            sample.ifd0,
            STRIP_OFFSETS,
            LONG,
            96,
            RawValue::Offset(list_at),
        );
        let bytes = sample.bytes();
        // The file is sound, for a reader that does not fail.
        let (mut src, tree) = read(bytes.clone());
        let picture = pixel_preview(
            &mut src,
            tree.ifd0(),
            Orientation::NoTransforms,
            &mut ListBudget::default(),
        )
        .unwrap();
        assert_eq!(picture.map(|p| p.byte_range()), Some(picture_range()));

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = pixel_preview(
            &mut src,
            tree.ifd0(),
            Orientation::NoTransforms,
            &mut ListBudget::default(),
        )
        .expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    }

    #[test]
    fn the_tree_gives_the_pixels_of_every_ifd_that_is_not_raw_data() {
        // The picture and the thumbnail, in the tree's order.
        let (mut src, tree) = read(sample_after(|_, _| {}));
        let ifds = image_ifds(&mut src, &tree).unwrap();
        let previews = pixel_previews(
            &mut src,
            &ifds,
            Orientation::Rotate90,
            &mut ListBudget::default(),
        )
        .unwrap();
        assert_eq!(sizes(&previews), [size(640, 480), size(80, 60)]);
        assert!(
            previews
                .iter()
                .all(|p| p.orientation() == Orientation::Rotate90)
        );
        // IFD0 marked as the full-resolution image is raw data to the
        // tree, as it is to the search for JPEGs: only the thumbnail.
        let (mut src, tree) = read(sample_after(|builder, ifd| {
            builder.long(ifd, NEW_SUBFILE_TYPE, &[0]);
        }));
        let ifds = image_ifds(&mut src, &tree).unwrap();
        let previews = pixel_previews(
            &mut src,
            &ifds,
            Orientation::NoTransforms,
            &mut ListBudget::default(),
        )
        .unwrap();
        assert_eq!(sizes(&previews), [size(80, 60)]);
        // IFD0 alone still gives it.
        let picture = pixel_preview(
            &mut src,
            tree.ifd0(),
            Orientation::NoTransforms,
            &mut ListBudget::default(),
        )
        .unwrap();
        assert_eq!(picture.map(|p| p.byte_range()), Some(picture_range()));
    }

    #[test]
    fn add_new_keeps_one_preview_of_a_position() {
        let preview = |offset, width| {
            Preview::new(
                offset,
                10,
                size(width, 1),
                PreviewFormat::Rgb8,
                Orientation::NoTransforms,
            )
        };
        let mut previews = vec![preview(100, 1)];
        add_new(
            &mut previews,
            [preview(100, 2), preview(200, 3), preview(200, 4)],
        );
        assert_eq!(sizes(&previews), [size(1, 1), size(3, 1)]);
    }

    /// Makes `ifd` an uncompressed 8-bit RGB image of `width` by `height`
    /// in one strip of `len` bytes, marked as `subfile`'s NewSubfileType,
    /// as a NEF's IFD0 thumbnail is with 1; returns the strip.
    fn rgb_image(
        builder: &mut TiffBuilder,
        ifd: IfdId,
        (width, height): (u32, u32),
        len: usize,
        subfile: u32,
    ) -> BlobId {
        let strip = builder.blob(&vec![0x5A; len]);
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[subfile])
            .long(ifd, IMAGE_WIDTH, &[width])
            .long(ifd, IMAGE_LENGTH, &[height])
            .short(ifd, BITS_PER_SAMPLE, &[8, 8, 8])
            .short(ifd, COMPRESSION, &[1])
            .short(ifd, PHOTOMETRIC_INTERPRETATION, &[2])
            .short(ifd, SAMPLES_PER_PIXEL, &[3])
            .long_blob(ifd, STRIP_OFFSETS, strip)
            .long_blob_len(ifd, STRIP_BYTE_COUNTS, strip);
        strip
    }

    #[test]
    fn find_gives_a_raw_files_thumbnail_of_pixels_after_its_jpegs() {
        // A NEF's layout: IFD0 a 16 × 12 thumbnail, SubIFD0 a JPEG,
        // SubIFD1 the raw data, CFA.
        for order in ORDERS {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let subs = [builder.ifd(), builder.ifd()];
            builder.short(ifd0, ORIENTATION, &[6]);
            let thumbnail = rgb_image(&mut builder, ifd0, (16, 12), 16 * 12 * 3, 1);
            jpeg(&mut builder, subs[0], 640, 424);
            builder.long(subs[1], NEW_SUBFILE_TYPE, &[0]).short(
                subs[1],
                PHOTOMETRIC_INTERPRETATION,
                &[CFA as u16],
            );
            builder.subifds(ifd0, &subs);
            let built = builder.build();
            let previews = found(&built.bytes);
            assert_eq!(
                sizes(&previews),
                [size(640, 424), size(16, 12)],
                "{order:?}"
            );
            let pixels = previews[1];
            assert_eq!(pixels.format(), PreviewFormat::Rgb8, "{order:?}");
            let start = built.blob_offset(thumbnail);
            assert_eq!(pixels.byte_range(), start..start + 16 * 12 * 3, "{order:?}");
            assert!(
                previews
                    .iter()
                    .all(|p| p.orientation() == Orientation::Rotate90),
                "{order:?}"
            );
        }
    }

    #[test]
    fn find_gives_the_thumbnail_alone_when_the_file_holds_no_jpeg() {
        // A D1's layout: IFD0's thumbnail and the raw data, no JPEG.
        let mut builder = TiffBuilder::new(Order::Big);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        rgb_image(&mut builder, ifd0, (160, 120), 160 * 120 * 3, 1);
        builder.long(sub, NEW_SUBFILE_TYPE, &[0]);
        builder.subifds(ifd0, &[sub]);
        let previews = found(&builder.build().bytes);
        assert_eq!(sizes(&previews), [size(160, 120)]);
        assert_eq!(previews[0].format(), PreviewFormat::Rgb8);
    }

    #[test]
    fn a_thumbnail_strip_shorter_than_its_image_gives_no_preview() {
        // 64 bytes for a 160 × 120 thumbnail, as a stripped copy of a NEF
        // holds: no pixels, and the JPEG beside it is still found.
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        rgb_image(&mut builder, ifd0, (160, 120), 64, 1);
        jpeg(&mut builder, sub, 640, 424);
        builder.subifds(ifd0, &[sub]);
        assert_eq!(sizes(&found(&builder.build().bytes)), [size(640, 424)]);
    }

    #[test]
    fn an_8_bit_rgb_image_marked_full_resolution_in_a_raw_file_is_no_preview() {
        // A COOLSCAN NEF's layout: IFD0 a 320 × 218 thumbnail, and a
        // SubIFD of 8-bit RGB pixels that says it is the full-resolution
        // image, so raw data to the finder, though its strip is whole.
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        rgb_image(&mut builder, ifd0, (320, 218), 320 * 218 * 3, 1);
        rgb_image(&mut builder, sub, (87, 59), 87 * 59 * 3, 0);
        builder.subifds(ifd0, &[sub]);
        assert_eq!(sizes(&found(&builder.build().bytes)), [size(320, 218)]);
    }

    #[test]
    fn pixels_at_the_position_of_a_jpeg_found_before_them_are_dropped() {
        // IFD0 declares a JPEG, and the SubIFD names its first bytes as
        // one row of pixels: one preview, the JPEG.
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        let blob = jpeg(&mut builder, ifd0, 640, 424);
        let width = u32::try_from(stub_len() / 3).unwrap();
        builder
            .long(sub, NEW_SUBFILE_TYPE, &[1])
            .long(sub, IMAGE_WIDTH, &[width])
            .long(sub, IMAGE_LENGTH, &[1])
            .short(sub, BITS_PER_SAMPLE, &[8, 8, 8])
            .short(sub, PHOTOMETRIC_INTERPRETATION, &[2])
            .short(sub, SAMPLES_PER_PIXEL, &[3])
            .long_blob(sub, STRIP_OFFSETS, blob)
            .long(sub, STRIP_BYTE_COUNTS, &[width * 3]);
        builder.subifds(ifd0, &[sub]);
        let previews = found(&builder.build().bytes);
        assert_eq!(sizes(&previews), [size(640, 424)]);
        assert_eq!(previews[0].format(), PreviewFormat::Jpeg);
    }
}
