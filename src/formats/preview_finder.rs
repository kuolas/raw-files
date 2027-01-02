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
//! out. A CR2 stores the sensor's own values so too, and its reader alone
//! asks for them ([`sensor_pixel_preview`]).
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
use crate::io::{ByteOrder, Source, within};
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
pub(super) const CFA: u32 = 32803;

/// The PhotometricInterpretation value of a sequential color filter: raw
/// data with every color at every pixel, as Sony's pixel-shift ARQ files
/// hold it, four samples to a pixel. The ARW notes name it
/// (`docs/formats/arw/container-and-previews.md`, section 1).
const SEQUENTIAL_CFA: u32 = 32892;

/// The PhotometricInterpretation value of linear raw data (LinearRaw,
/// from the DNG specification): every color at every pixel, after the
/// color filter array is undone, or a monochrome sensor's one sample, as
/// the Pentax K-3 Mark III Monochrome's PEF holds its raw data.
pub(super) const LINEAR_RAW: u32 = 34892;

/// The widest sample a preview has: a JPEG preview holds 8-bit samples,
/// and raw data more.
const PREVIEW_BITS: u32 = 8;

/// The most values a BitsPerSample of raw data is read with: one value for
/// each sample of a pixel. The raw data of the public files measured has
/// one to three, and an RGB image with an alpha channel four.
const MAX_RAW_SAMPLES: u64 = 4;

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
pub(super) const RGB: u32 = 2;

/// The PhotometricInterpretation value of YCbCr samples.
pub(super) const YCBCR: u32 = 6;

/// The bit of NewSubfileType that says the image is a reduced-resolution
/// copy of another image of the file: bit 0.
const REDUCED_RESOLUTION: u32 = 1;

/// The samples of a pixel in RGB or in YCbCr.
const COLOR_SAMPLES: u32 = 3;

/// The PhotometricInterpretation values of grayscale, with white as zero
/// or black as zero, and of CMYK (TIFF 6.0, "Separated"): pictures an
/// editor exports, with RGB and YCbCr.
const WHITE_IS_ZERO: u32 = 0;
pub(super) const BLACK_IS_ZERO: u32 = 1;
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

/// The width of a CR2's sensor values, on the files that do not store them in
/// 8 bits.
const SENSOR_BITS: u32 = 16;

/// What an IFD that describes RGB pixels holds, which its reader knows by the
/// IFD's role, and so how far its Compression and its BitsPerSample count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pixels {
    /// A picture to show. It must not say that it is compressed, and must say 8
    /// bits for each sample.
    Picture,
    /// A DNG's picture to show. Its BitsPerSample may be wrong, as on five
    /// public files. The length of the pixels, exactly 3 bytes each, then says
    /// the 8 bits.
    DngPicture,
    /// A CR2's sensor values. Its Compression may be wrong, as on 21 public
    /// files. The length of the pixels then says that they are not compressed.
    SensorValues,
}

impl Pixels {
    /// The kind of preview that pixels are whose BitsPerSample is `stated`, three
    /// values; `None` when they are none.
    ///
    /// A DNG's tag, which may be wrong, still rules the image out when it
    /// states another depth: one from 9 to 32, the same for all three. The
    /// DNG specification has no other form of a depth.
    fn format(self, stated: Option<[u32; 3]>) -> Option<PreviewFormat> {
        let stated = stated?;
        let same = |bits| stated == [bits; 3];
        match self {
            Self::Picture => same(PREVIEW_BITS).then_some(PreviewFormat::Rgb8),
            Self::DngPicture => (!(9..=32).any(same)).then_some(PreviewFormat::Rgb8),
            Self::SensorValues if same(PREVIEW_BITS) => Some(PreviewFormat::SensorRgb8),
            Self::SensorValues if same(SENSOR_BITS) => Some(PreviewFormat::SensorRgb16),
            Self::SensorValues => None,
        }
    }
}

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
    /// An offset or a length, which the 64-bit form of TIFF may write as a LONG8.
    const OFFSET: &[FieldType] = &[FieldType::Short, FieldType::Long, FieldType::Long8];

    pub(super) const NEW_SUBFILE_TYPE: Held<[u32; 1]> = Held::new(tags::NEW_SUBFILE_TYPE, NUMBER);
    pub(super) const COMPRESSION: Held<[u32; 1]> = Held::new(tags::COMPRESSION, NUMBER);
    pub(super) const PHOTOMETRIC_INTERPRETATION: Held<[u32; 1]> =
        Held::new(tags::PHOTOMETRIC_INTERPRETATION, NUMBER);
    pub(super) const ORIENTATION: Held<[u32; 1]> = Held::new(tags::ORIENTATION, NUMBER);
    pub(super) const JPEG_INTERCHANGE_FORMAT: Held<[u64; 1]> =
        Held::new(tags::JPEG_INTERCHANGE_FORMAT, OFFSET);
    pub(super) const JPEG_INTERCHANGE_FORMAT_LENGTH: Held<[u64; 1]> =
        Held::new(tags::JPEG_INTERCHANGE_FORMAT_LENGTH, OFFSET);
    /// The StripOffsets and StripByteCounts of an image stored as one
    /// strip, such as a JPEG stream.
    pub(super) const ONE_STRIP_OFFSET: Held<[u64; 1]> = Held::new(tags::STRIP_OFFSETS, OFFSET);
    pub(super) const ONE_STRIP_BYTE_COUNT: Held<[u64; 1]> =
        Held::new(tags::STRIP_BYTE_COUNTS, OFFSET);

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
    orientation_of(tree.ifd0())
}

/// The orientation of every preview of a file whose IFD0 is `ifd0`, as
/// [`orientation`] gives it for a tree. A CR3 has an IFD0 in a box of its own,
/// and no tree.
pub(crate) fn orientation_of(ifd0: &Ifd) -> Orientation {
    ifd0.held(rules::ORIENTATION)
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

/// Whether `ifd` says that its image is a reduced copy of another one of the
/// file: bit 0 of its NewSubfileType is set (TIFF 6.0, p. 36). One that is
/// missing, or that cannot be read, does not say so.
pub(super) fn is_reduced_copy(ifd: &Ifd) -> bool {
    ifd.held(rules::NEW_SUBFILE_TYPE)
        .is_some_and(|[bits]| bits & REDUCED_RESOLUTION != 0)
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
    if ifd.entry(BITS_PER_SAMPLE).map(Entry::count) != Some(samples.into()) {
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
/// one value the IFD was read under ([`Ifd::u64s`]) costs the preview,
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
    pixels_of(src, ifd, orientation, budget, Pixels::Picture)
}

/// [`pixel_preview`] of an IFD of a DNG that holds a preview by its role,
/// whose BitsPerSample may be wrong.
///
/// Five public files store sound 8-bit pixels under a wrong BitsPerSample:
/// 8, 0, 8 on four, and numbers above 17,000 on one
/// (`docs/formats/dng/container-and-metadata.md`, section 3). A DNG's
/// samples all have one depth, of 8 bits or more (DNG 1.7.1.0, p. 20). So
/// three to a pixel in exactly 3 bytes are of 8 bits each, whatever the tag
/// says. It must hold three values, and must not state another depth.
///
/// # Errors
///
/// As for [`pixel_preview`].
pub(crate) fn dng_pixel_preview<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    orientation: Orientation,
    budget: &mut ListBudget,
) -> Result<Option<Preview>> {
    pixels_of(src, ifd, orientation, budget, Pixels::DngPicture)
}

/// The sensor's own values that `ifd`, the third directory of a CR2, describes
/// as RGB pixels, shown upright by `orientation`; `None` when it describes
/// none.
///
/// They lie in the file as [`pixel_preview`] asks, but for two things:
///
/// - A sample has 8 bits, [`PreviewFormat::SensorRgb8`], or 16,
///   [`PreviewFormat::SensorRgb16`]. The strips are then exactly 3 or 6 bytes
///   for each pixel.
/// - Compression is not asked. It says JPEG on 21 public files, whose pixels
///   are not compressed either: the length says so
///   (`docs/formats/cr2/container-and-previews.md`, section 7).
///
/// The 16-bit samples have the low byte first, the order of every CR2
/// ([`has_cr2_header`](super::has_cr2_header)). In another order they are no
/// preview, since the kind promises this one.
///
/// # Errors
///
/// As for [`pixel_preview`].
pub(crate) fn sensor_pixel_preview<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    orientation: Orientation,
    budget: &mut ListBudget,
) -> Result<Option<Preview>> {
    if ifd.order() != ByteOrder::Little {
        return Ok(None);
    }
    pixels_of(src, ifd, orientation, budget, Pixels::SensorValues)
}

/// The preview of pixels that `ifd` describes, as [`pixel_preview`] says,
/// with its Compression and its BitsPerSample taken as `pixels` says.
///
/// # Errors
///
/// As for [`pixel_preview`].
fn pixels_of<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    orientation: Orientation,
    budget: &mut ListBudget,
    pixels: Pixels,
) -> Result<Option<Preview>> {
    let uncompressed = pixels == Pixels::SensorValues
        || missing_or(ifd, rules::COMPRESSION, |code| code == UNCOMPRESSED);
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
    if width == 0 || height == 0 {
        return Ok(None);
    }
    let Some(format) = pixels.format(ifd.get(src, rules::BITS_PER_SAMPLE_OF_THREE)?) else {
        return Ok(None);
    };
    // The area fits in a u64; three or six times it may not.
    let size = Size { width, height };
    let Some(length) = format
        .bytes_per_pixel()
        .and_then(|bytes| size.area().checked_mul(bytes))
    else {
        return Ok(None);
    };
    let Some(offset) = run(src, ifd, length, budget)? else {
        return Ok(None);
    };
    Ok(Some(Preview::new(
        offset,
        length,
        size,
        format,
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
    let mut end = first;
    for (&offset, &strip) in offsets.iter().zip(&lengths) {
        if offset != end {
            return Ok(None);
        }
        let Some(next) = end.checked_add(strip) else {
            return Ok(None);
        };
        end = next;
    }
    if end - first != length {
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
    /// The values of tag `tag` of `ifd`, as [`Ifd::u64s`] reads them, when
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
    ) -> Result<Option<Vec<u64>>> {
        let Some(entry) = ifd
            .entry(tag)
            .filter(|entry| Ifd::U64S_TYPES.contains(&entry.field_type()))
        else {
            return Ok(None);
        };
        if entry.value_offset().is_some() {
            let spent = self.spent.saturating_add(entry.value_len());
            if spent > src.len() {
                return Ok(None);
            }
            self.spent = spent;
        }
        Ok(skip_damage(ifd.u64s(src, tag))?.flatten())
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
pub(crate) fn candidate(block: &Block, offset: u64, length: u64) -> Option<Candidate> {
    let offset = block.at(offset)?;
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
mod tests;
