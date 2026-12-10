// SPDX-License-Identifier: GPL-3.0-or-later

//! The formats of the camera files the crate reads, RAW files and the JPEG
//! and TIFF pictures cameras write, and the detection of a file's format.
//!
//! The parts, in the order a file is read:
//!
//! - [`detect`] takes the [`Structure`] the file's container read, and asks
//!   only the formats of that container's list, in order. The first that
//!   claims the file reads it.
//! - Each format is a file named for it (`nef`, `arw`, `jpeg`, `tiff`),
//!   with its parts, if any, in the folder of the same name. It joins its
//!   container's list with a [`FormatSpec`].
//!   [`tiff_specs`] holds NEF, ARW and TIFF, and [`jpeg_specs`] holds JPEG.
//! - [`parse_tiff`] reads a raw file of a format on TIFF in the steps every
//!   such format takes, with the reader of its maker's MakerNote. NEF and
//!   ARW differ only in that reader and in ARW's private directory.
//! - `picture` holds what the picture formats, JPEG and TIFF, share: the
//!   MakerNote read by the maker IFD0's Make names, and the metadata of a
//!   file whose pixels are the picture.
//! - `preview_finder` finds the previews and `standard_tags` reads the
//!   standard tags, for the formats on TIFF and for the TIFF structure in a
//!   JPEG file's Exif segment.
//! - `makernote` reads the Nikon and Sony MakerNotes, apart from the
//!   formats, so that every format whose files carry one reads it with the
//!   same reader. Its readers read their IFDs inside the MakerNote with the
//!   TIFF container's [`ifd_in`](crate::containers::tiff::ifd_in).
//! - Last, [`detect`] gives the file the layout of its body's autofocus
//!   points.
//!
//! Detection goes by content, never by the file's name, so a renamed file
//! opens as what it is. [`Format::from_extension`] is for file pickers,
//! which must choose what to offer before opening anything. A file that no
//! format of its container claims is of no format the crate recognizes,
//! and the error names the container. A DNG is such a file, whatever its
//! Make says ([`is_dng`]). A TIFF picture, a TIFF file whose first
//! directory holds the picture itself and not a small copy of it
//! ([`is_picture`]), is TIFF's alone: the NEF and ARW readers refuse it,
//! whatever its Make.
//!
//! How each format's files are recognized is in its notes, which
//! `docs/formats/README.md` lists.

mod arw;
mod jpeg;
mod makernote;
mod nef;
mod picture;
mod preview_finder;
mod standard_tags;
mod tiff;

use std::io::{Read, Seek};
use std::ops::Range;

pub(crate) use makernote::Cipher;
use makernote::{Picture, Reader, points};
#[cfg(any(test, fuzzing))]
pub(crate) use makernote::{fuzz_ciphers, fuzz_menu_block, fuzz_menu_settings};

use crate::containers::Structure;
use crate::containers::jpeg::Segments;
use crate::containers::photoshop;
use crate::containers::tiff::tags::{DNG_VERSION, IPTC, MAKE, PHOTOSHOP, XMP};
use crate::containers::tiff::{Entry as TiffEntry, FieldType, Ifd, Link, Tree};
use crate::entries::{Directory, Entries, Lookup};
use crate::error::{Error, Result, skip_damage};
use crate::format::Format;
use crate::iim::Iim;
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::preview::Preview;
use crate::xmp::Xmp;

/// What a format's reader found in a file: its previews, in the order it
/// found them, its metadata and the entries of its directories. The file
/// handle sorts the previews and keeps all three.
pub(crate) struct Parsed {
    /// The file's embedded previews, unsorted.
    pub previews: Vec<Preview>,
    /// What the camera recorded about the picture, which a format reads
    /// from the same tree it reads the previews from.
    pub metadata: Metadata,
    /// Every entry of every directory the reader walked, listed from the
    /// same tree, which is walked once.
    pub entries: Entries,
    /// How the records the file's MakerNote hides are read back, with
    /// what the file gives to decipher them.
    pub cipher: Cipher,
}

/// One format the crate can detect, as two functions over `S`. `S` is the
/// structure its container read from a file: a [`Tree`] on TIFF, the
/// [`Segments`] on JPEG.
///
/// A spec is a pair of plain functions rather than a trait object, so that
/// each container's list is data. Detection walks it in order, and a format
/// joins it by giving it its spec. The structure is a type of the spec, so
/// a format can sit only in the list of the container whose structure it
/// reads.
pub(crate) struct FormatSpec<R, S> {
    /// The format this spec detects and reads.
    pub format: Format,
    /// Whether this format owns the file. It looks at the structure, and
    /// may read values through the source, but never at the file's name.
    pub claims: fn(&mut Source<R>, &S) -> Result<bool>,
    /// Reads the previews, the metadata and the entries of a file that this
    /// format claimed.
    pub parse: fn(&mut Source<R>, &S, &Limits) -> Result<Parsed>,
}

/// The specs of the formats whose files are TIFF files, in the order
/// detection tries them: the first whose `claims` says yes reads the file.
///
/// The order is [`Format::all`]'s, which a test checks, as it checks that
/// every format is in the list of exactly one container. A function, not a
/// `static`, because the specs' functions are generic over the reader, and
/// a `static` cannot be.
fn tiff_specs<R: Read + Seek>() -> Vec<FormatSpec<R, Tree>> {
    vec![nef::spec(), arw::spec(), tiff::spec()]
}

/// The specs of the formats whose files are JPEG files, in the order
/// detection tries them, as for [`tiff_specs`].
fn jpeg_specs<R: Read + Seek>() -> Vec<FormatSpec<R, Segments>> {
    vec![jpeg::spec()]
}

/// What detection says of a TIFF file that no format claims, which the
/// TIFF reader's `parse` says too of a file its claim refuses.
const TIFF_UNCLAIMED: &str = "the file is a TIFF file, but not of a format this version recognizes";

/// What detection says of a JPEG file that no format claims, which the
/// JPEG reader's `parse` says too of a file its claim refuses.
const JPEG_UNCLAIMED: &str = "the file is a JPEG file, but holds no frame header that gives \
                              the picture's size and is not lossless";

/// Whether the file whose TIFF structure is `tree` is a DNG: whether its
/// IFD0 holds DNGVersion, which every DNG carries there.
///
/// A maker's reader refuses a DNG whatever its Make says. DNG is Adobe's
/// format, which no reader of the crate reads, yet a DNG keeps the camera
/// maker's name. Adobe's converter leaves `SONY` or `NIKON CORPORATION` in
/// IFD0's Make and adds DNGVersion. Sony's Xperia phones write DNG with
/// `Sony` as the Make. Without this test, such a file would open as its
/// maker's own format. A reader of DNG would claim a file by DNGVersion
/// itself.
///
/// A DNGVersion entry that the IFD parser skipped as damaged is absent from
/// the tree ([`Ifd::entry`](crate::containers::tiff::Ifd::entry)). The file
/// is then taken for one without it: damage costs only what it touches
/// ([`skip_damage`]).
pub(super) fn is_dng(tree: &Tree) -> bool {
    tree.ifd0().entry(DNG_VERSION).is_some()
}

/// Whether the file whose TIFF structure is `tree` is a picture, and not a
/// raw file: a TIFF file whose first directory holds the picture itself.
/// The Exif standard calls a camera's an uncompressed file (CIPA
/// DC-008-2026, 4.5.2 and 4.5.3). Some cameras write one in place of a
/// JPEG. Editors export files of the same form, and of others: grayscale
/// or CMYK, 16-bit or 32-bit samples, extra samples, compressed, or in
/// tiles.
///
/// A picture carries its camera's Make, as a raw file does, so the Make
/// cannot tell the two apart. The file is a picture when all four hold:
///
/// 1. **It is not a DNG** ([`is_dng`]).
/// 2. **IFD0 describes a picture** ([`preview_finder::picture`]):
///    grayscale, RGB, YCbCr or CMYK, with up to four samples beyond the
///    colors', all of 8, 16 or 32 bits, compressed or not, in strips or,
///    unless grayscale, in tiles, with a width and a height, and not
///    marked as a reduced copy. The standard puts the picture in the
///    first IFD in RGB or YCbCr (4.5.1), uncompressed, at 8 bits a sample
///    (4.4.3). The other shapes are an editor's. In a raw file, IFD0
///    holds a small copy and says so, or holds the raw data.
/// 3. **No other IFD describes raw data**
///    ([`preview_finder::is_raw_beside`]): it is raw data as
///    [`preview_finder::is_raw`] says, but with samples wider than IFD0's,
///    not than 8 bits, as the sign. So a 16-bit picture keeps a 16-bit
///    thumbnail. Some raw files keep a small picture in IFD0 that is not
///    marked as a copy, and the raw data in a SubIFD or in IFD1. The
///    Exif, GPS and Interoperability IFDs hold no image and are not
///    asked.
/// 4. **The Exif IFD's PixelXDimension and PixelYDimension, where it
///    holds both, equal IFD0's size**
///    ([`standard_tags::exif_pixel_dimensions`]). The standard gives the
///    two tags to a compressed file, and says an uncompressed file has
///    neither (4.6.6.3.1, 4.6.6.3.2). Some raw files keep their raw data
///    inside the MakerNote, a small picture in IFD0, and the real
///    picture's size in the two tags. A picture that holds them all the
///    same passes when they give its own size.
///
/// Point 4 is asked before point 3. Its two tags are held in their
/// entries, so it costs no read. It refuses most of the raw files that
/// pass point 2.
///
/// The TIFF reader claims a file when it is a picture, and the NEF and
/// ARW readers only when it is none, asked before the Make: no file is
/// claimed by two formats. The NEF and ARW readers also refuse a file
/// whose IFD0 is in tiles ([`first_ifd_is_tiled`]). The TIFF notes give
/// the files each point was measured on
/// (`docs/formats/tiff/container-and-metadata.md`, section 2).
///
/// Only a file whose TIFF header holds the number 42 reaches this test.
/// Most Olympus ORF files hold one 16-bit grayscale sample to a pixel,
/// in strips, in IFD0, and would pass all four points; their header's
/// other number keeps them out. A container that accepts that number
/// would have this test ask for 42.
///
/// Damage costs only what it touches ([`skip_damage`]). A tag of point 2 that
/// cannot be read makes the file no picture, so a maker's reader may still
/// claim it, and the TIFF reader does not. An IFD of point 3 whose role
/// cannot be read says nothing. A size tag of point 4 of another type or
/// count is not held.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn is_picture<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    if is_dng(tree) {
        return Ok(false);
    }
    let Some(picture) = preview_finder::picture(src, tree.ifd0())? else {
        return Ok(false);
    };
    if standard_tags::exif_pixel_dimensions(tree).is_some_and(|exif| exif != picture.size) {
        return Ok(false);
    }
    // Samples no wider than the picture's own are no sign of raw data: a
    // 16-bit picture keeps a 16-bit thumbnail.
    let widest = picture.bits;
    for (link, ifd) in tree.iter() {
        if link == Link::Ifd0 || link.holds_no_image() {
            continue;
        }
        if skip_damage(preview_finder::is_raw_beside(src, ifd, widest))? == Some(true) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether IFD0 of the file whose TIFF structure is `tree` is stored in
/// tiles: it has a tile tag, of any type. No NEF or ARW measured has one,
/// so their readers do not claim such a file, which may be an editor's
/// export of a shape no test takes for a picture, such as grayscale in
/// tiles (`docs/formats/tiff/container-and-metadata.md`, sections 2.2
/// and 2.4).
pub(super) fn first_ifd_is_tiled(tree: &Tree) -> bool {
    preview_finder::TILE_TAGS
        .iter()
        .any(|&tag| tree.ifd0().entry(tag).is_some())
}

/// Whether the Make of the IFD0 of the file whose TIFF structure is `tree`
/// starts with `name`. The Make, which names the camera's manufacturer, is
/// trimmed of spaces at either end, and compared without regard to case.
///
/// The raw formats' claims decide by it, and the picture formats choose a
/// MakerNote's reader by it. The Make is read as the metadata reads it, of
/// type ASCII or UTF-8, the two types Exif 3.1 allows for it. A missing
/// Make, a Make of another type, and a Make that starts with anything else
/// are all "no".
///
/// # Errors
///
/// `LimitExceeded` for a Make longer than the cap on one value that IFD0
/// was read under, at the value's offset; `Io` when the reader fails. A
/// claim passes the error on and stops detection, so a TIFF file whose Make
/// is over the cap fails to open, unless it is a DNG or a TIFF picture,
/// which the claims rule out before they read the Make.
pub(super) fn make_starts_with<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    name: &[u8],
) -> Result<bool> {
    let Some(make) = tree.ifd0().text_bytes(src, MAKE)? else {
        return Ok(false);
    };
    let start = make.iter().position(|&b| b != b' ').unwrap_or(make.len());
    Ok(make
        .get(start..)
        .and_then(|make| make.get(..name.len()))
        .is_some_and(|start| start.eq_ignore_ascii_case(name)))
}

/// How a TIFF-based format reads its private directory, if it has one: a
/// directory that IFD0 points to by a tag the walk does not follow, such
/// as Sony's SR2Private. [`Lookup::Skipped`] when it cannot be read.
type PrivateIfd<R> = fn(&mut Source<R>, &Tree, &Limits) -> Result<Lookup<Ifd>>;

/// Reads the previews, the metadata and the entries of a TIFF-based file
/// that a format claimed, whose IFDs are `tree`: a file of the maker whose
/// MakerNote reader is `M`, with the format's private directory when
/// `private` reads one.
///
/// The MakerNote is read first, once for the whole file, then the private
/// directory, both within `limits`. Then:
///
/// - **The previews** are those the shared TIFF preview finder finds over
///   the whole tree ([`preview_finder::find`]): the JPEGs that the tree's
///   IFDs declare and the MakerNote's own ([`Reader::preview_candidate`]),
///   each probed within `limits`; then the previews of pixels the tree's
///   IFDs store, such as the thumbnail most NEF files keep in IFD0.
/// - **The metadata** is what the shared TIFF metadata reader reads from
///   the standard tags. When there is a MakerNote, its reader adds what it
///   records and the standard tags lack, for a raw file's picture
///   ([`Reader::metadata`], [`Picture::Raw`]).
/// - **The XMP packet** is IFD0's tag 0x02BC, when its type is BYTE or
///   UNDEFINED, as XMP Part 3 gives it (Table 13, p. 19), read and parsed
///   within `limits` ([`embedded_xmp`]). An entry of another type is
///   damage, and so is a value of four bytes or fewer, held in the entry
///   itself, too short for a packet: neither gives a packet.
/// - **The IIM block** is IFD0's tag 0x83BB, else resource 1028 of
///   Photoshop's image resources in IFD0's tag 0x8649, each of type
///   UNDEFINED, BYTE or LONG ([`tiff_iim`]).
/// - **The entries** are those of every directory of the tree, then the
///   MakerNote's ([`makernote::add_entries_of`]), then those of the
///   private directory. A MakerNote IFD or a private directory that cannot
///   be read is listed as skipped, in the same order.
/// - **The cipher** of the records the MakerNote hides is its maker's,
///   with Nikon's key found from the file ([`Reader::cipher`]). It is read
///   before the MakerNote's metadata, from the standard tags' values.
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse_tiff<M: Reader, R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
    private: Option<PrivateIfd<R>>,
) -> Result<Parsed> {
    let makernote = M::lookup(src, tree, limits)?;
    let private = match private {
        Some(read) => read(src, tree, limits)?,
        None => Lookup::Absent,
    };
    let candidate = makernote.as_ref().found().and_then(M::preview_candidate);
    let previews = preview_finder::find(src, tree, candidate.as_slice(), limits)?;
    let standard = standard_tags::read(src, tree)?;
    let mut entries = Entries::of_tree(tree);
    makernote::add_entries_of(&makernote, &mut entries);
    let (mut metadata, cipher) = match &makernote {
        Lookup::Found(makernote) => {
            let cipher = makernote.cipher(src, &standard.metadata)?;
            (
                makernote.metadata(src, standard, Picture::Raw, cipher)?,
                cipher,
            )
        }
        Lookup::Skipped(_) | Lookup::Absent => (standard.metadata, Cipher::None),
    };
    metadata.xmp = match tree.ifd0().entry(XMP).and_then(TiffEntry::byte_range) {
        Some(packet) => embedded_xmp(src, packet, limits)?,
        None => None,
    };
    metadata.iim = tiff_iim(src, tree.ifd0(), limits)?;
    match &private {
        Lookup::Found(private) => {
            entries.push(Directory::Private, private);
        }
        Lookup::Skipped(skipped) => entries.skip(*skipped),
        Lookup::Absent => {}
    }
    Ok(Parsed {
        previews,
        metadata,
        entries,
        cipher,
    })
}

/// The XMP packet a file embeds in the bytes at `packet`: IFD0's tag
/// 0x02BC in a NEF or ARW file, the APP1 XMP segment's packet in a JPEG
/// file. `None` when the bytes are damage:
///
/// - when they are longer than `limits`' cap on one value
///   ([`Limits::max_value_bytes`]), before anything is read;
/// - when they do not parse as an XMP packet within `limits`
///   ([`Xmp::read`]), whose error says why.
///
/// The packet is read whenever the file is opened, wherever it lies
/// (ADR024). The bytes are read once ([`Source::bytes_once`]). A packet
/// whose blocks the cache still holds from the walk over the directories
/// or the segments costs no read, as every measured packet but one does.
/// One anywhere else costs one read. So does a JPEG's whose block the
/// cache dropped since, as long segments after the packet can make it.
///
/// # Errors
///
/// `Io` when the reader fails.
fn embedded_xmp<R: Read + Seek>(
    src: &mut Source<R>,
    packet: Range<u64>,
    limits: &Limits,
) -> Result<Option<Xmp>> {
    let len = packet.end.saturating_sub(packet.start);
    if len > limits.max_value_bytes() {
        return Ok(None);
    }
    let Some(bytes) = skip_damage(src.bytes_once(packet.start, len))? else {
        return Ok(None);
    };
    skip_damage(Xmp::read(&bytes, limits))
}

/// The IIM block of a TIFF-based file whose IFD0 is `ifd0`: the value of
/// its tag 0x83BB, else resource 1028 of Photoshop's image resources in
/// its tag 0x8649 ([`resource_iim`]). XMP Part 3 names the two tags but not
/// their types (Table 12, p. 19); the one measured file with 0x83BB writes
/// it as LONG. So each is read as its bytes when it is of type UNDEFINED,
/// BYTE or LONG, and is otherwise taken to be absent, as a value of four
/// bytes or fewer, held in the entry itself, is: too short for a dataset.
/// A 0x83BB of one of the three types is read even when it is damaged,
/// without looking at 0x8649. `None` when neither gives a block, and when
/// the bytes are damage:
///
/// - when they are longer than `limits`' cap on one value
///   ([`Limits::max_value_bytes`]), before anything is read;
/// - when they do not read as an IIM block within `limits`
///   ([`Iim::read`]), or the resources before resource 1028 are damaged.
///
/// The bytes are read once ([`Source::bytes_once`]), as an XMP packet's
/// are: a block among what the walk read costs no read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn tiff_iim<R: Read + Seek>(
    src: &mut Source<R>,
    ifd0: &Ifd,
    limits: &Limits,
) -> Result<Option<Iim>> {
    if let Some(block) = ifd0.entry(IPTC).and_then(block_range) {
        let Some(bytes) = joined(src, &[block], limits)? else {
            return Ok(None);
        };
        return skip_damage(Iim::read(&bytes, limits));
    }
    match ifd0.entry(PHOTOSHOP).and_then(block_range) {
        Some(resources) => resource_iim(src, &[resources], limits),
        None => Ok(None),
    }
}

/// Where the bytes of `entry`'s value lie, when it is of type UNDEFINED,
/// BYTE or LONG and is stored out of line, as one longer than four bytes
/// always is. A LONG value's bytes are taken as the file stores them, in
/// either byte order: they are a block of bytes that the writer called
/// numbers.
fn block_range(entry: &TiffEntry) -> Option<Range<u64>> {
    if !matches!(
        entry.field_type(),
        FieldType::Undefined | FieldType::Byte | FieldType::Long
    ) {
        return None;
    }
    let start = entry.value_offset()?;
    Some(start..start.checked_add(u64::from(entry.value_len()))?)
}

/// The IIM block of the resource list that `parts` hold, joined in their
/// order: resource 1028, the first where the list holds two, found by
/// [`photoshop::iptc_block`] and read within `limits`. `parts` are the one
/// value of a TIFF file's tag 0x8649, or a JPEG file's APP13 segments of
/// Photoshop's, which XMP Part 3 splits a long list over (p. 14).
///
/// Where the joined list gives no block, each part's own list is walked
/// alone, in order, and the first block found stands. A program that
/// appends a segment of its own writes a whole list there, as 11 measured
/// files show, and a first list that ends in NUL padding, or without its
/// last pad, would put the walk of the joined list out of step with the
/// second.
///
/// `None` when there is no part or no resource 1028, when the joined parts
/// are longer than the cap on one value ([`Limits::max_value_bytes`]),
/// when the resources before resource 1028 are damaged, both joined and in
/// each part, and when the block does not read ([`Iim::read`]).
///
/// # Errors
///
/// `Io` when the reader fails.
fn resource_iim<R: Read + Seek>(
    src: &mut Source<R>,
    parts: &[Range<u64>],
    limits: &Limits,
) -> Result<Option<Iim>> {
    let Some(resources) = joined(src, parts, limits)? else {
        return Ok(None);
    };
    if let Some(Some(block)) = skip_damage(photoshop::iptc_block(&resources))? {
        return skip_damage(Iim::read(&resources[block], limits));
    }
    // Each part on its own, in order, the first block standing.
    let mut start: usize = 0;
    for part in parts {
        let len = usize::try_from(part.end.saturating_sub(part.start)).unwrap_or(usize::MAX);
        let end = start.saturating_add(len).min(resources.len());
        let own = &resources[start..end];
        if let Some(Some(block)) = skip_damage(photoshop::iptc_block(own))? {
            return skip_damage(Iim::read(&own[block], limits));
        }
        start = end;
    }
    Ok(None)
}

/// The bytes at `parts`, joined in their order: `None` when together they
/// are longer than `limits`' cap on one value ([`Limits::max_value_bytes`]),
/// before anything is read, or when a part does not lie inside the file.
/// Each part is read once ([`Source::bytes_once`]).
///
/// # Errors
///
/// `Io` when the reader fails.
fn joined<R: Read + Seek>(
    src: &mut Source<R>,
    parts: &[Range<u64>],
    limits: &Limits,
) -> Result<Option<Vec<u8>>> {
    let total = parts.iter().try_fold(0_u64, |total, part| {
        total.checked_add(part.end.saturating_sub(part.start))
    });
    if total.is_none_or(|total| total > limits.max_value_bytes()) {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    for part in parts {
        let len = part.end.saturating_sub(part.start);
        let Some(read) = skip_damage(src.bytes_once(part.start, len))? else {
            return Ok(None);
        };
        bytes.extend(read);
    }
    Ok(Some(bytes))
}

/// Detects the format of the file in `src`, whose container read the
/// structure `structure`, and reads the file with the first format of that
/// container's list that claims it.
///
/// Returns the format and what its reader found, with the layout of the
/// autofocus points of the body the Model names ([`points::layout`]). Every
/// body with a table has one layout, so the layout depends on the Model
/// alone, whatever the format and whatever the file's MakerNote holds. A
/// body of several layouts would give the one its files name
/// ([`Metadata::focus_layout`](crate::Metadata::focus_layout)). So it is set here, once, after the format's
/// reader. A file whose MakerNote is missing or cannot be read, such as an
/// editor's re-save that keeps the Model, has its layout too.
///
/// # Errors
///
/// `UnknownFormat` when no format of the container's list claims the file,
/// with a message that names the container; otherwise as for
/// [`first_claim`].
pub(crate) fn detect<R: Read + Seek>(
    src: &mut Source<R>,
    structure: &Structure,
    limits: &Limits,
) -> Result<(Format, Parsed)> {
    // The claim of the container's list, and what to say when there is
    // none.
    let (found, unclaimed) = match structure {
        Structure::Tiff(tree) => (
            first_claim(&tiff_specs(), src, tree, limits)?,
            TIFF_UNCLAIMED,
        ),
        Structure::Jpeg(segments) => (
            first_claim(&jpeg_specs(), src, segments, limits)?,
            JPEG_UNCLAIMED,
        ),
    };
    let (format, mut parsed) = found.ok_or_else(|| Error::unknown_format(unclaimed))?;
    parsed.metadata.focus_layout = parsed
        .metadata
        .camera
        .recorded_model
        .as_deref()
        .and_then(points::layout);
    Ok((format, parsed))
}

/// Finds the format of the file in `src`, whose structure is `structure`,
/// among `specs` in order, and reads it with the first spec that claims it.
///
/// Returns the format and what its reader found, or `None` when no spec
/// claims the file. Specs after the one that claims the file are not
/// consulted.
///
/// # Errors
///
/// Whatever the `claims` of a spec tried before the one that claims the
/// file returns, which stops detection; whatever the claiming spec's
/// `parse` returns.
fn first_claim<R: Read + Seek, S>(
    specs: &[FormatSpec<R, S>],
    src: &mut Source<R>,
    structure: &S,
    limits: &Limits,
) -> Result<Option<(Format, Parsed)>> {
    for spec in specs {
        if (spec.claims)(src, structure)? {
            return Ok(Some((spec.format, (spec.parse)(src, structure, limits)?)));
        }
    }
    Ok(None)
}

/// What the unit tests of detection and of the readers share: a file
/// described in code, read into a source and a tree as opening a file
/// reads it.
#[cfg(test)]
pub(super) mod testing {
    use std::io::Cursor;

    use crate::containers::tiff::{Block, Tree, walk};
    use crate::io::{ByteOrder, Source};
    use crate::limits::Limits;
    use crate::tiff_builder::{IfdId, Order, TiffBuilder};

    /// A source over a file held in memory.
    pub(super) type Src = Source<Cursor<Vec<u8>>>;

    /// `order`, the fixture builder's byte order, as the reader names it.
    pub(super) fn byte_order(order: Order) -> ByteOrder {
        match order {
            Order::Little => ByteOrder::Little,
            Order::Big => ByteOrder::Big,
        }
    }

    /// The file that `build` describes in a one-IFD little-endian TIFF
    /// file, read into a source and a tree.
    pub(super) fn file(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> (Src, Tree) {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd = builder.ifd();
        build(&mut builder, ifd);
        read(builder.build().bytes)
    }

    /// The TIFF file `bytes`, read into a source and a tree.
    pub(super) fn read(bytes: Vec<u8>) -> (Src, Tree) {
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        (src, tree)
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{self, Src};
    use super::*;
    use crate::containers::tiff::tags::{
        BITS_PER_SAMPLE, COMPRESSION, IMAGE_WIDTH, NEW_SUBFILE_TYPE, PHOTOMETRIC_INTERPRETATION,
        PIXEL_X_DIMENSION, PIXEL_Y_DIMENSION, SAMPLES_PER_PIXEL, TILE_WIDTH,
    };
    use crate::containers::tiff::tags::{DNG_PRIVATE_DATA, MAKER_NOTE, MODEL, ORIENTATION};
    use crate::containers::tiff::tags::{JPEG_INTERCHANGE_FORMAT, JPEG_INTERCHANGE_FORMAT_LENGTH};
    use crate::containers::tiff::{Block, walk};
    use crate::error::{Error, ErrorKind};
    use crate::formats::makernote::sony;
    use crate::geometry::{Point, Size};
    use crate::io::BLOCK_SIZE;
    use crate::jpeg_builder::JpegBuilder;
    use crate::jpeg_stub::jpeg_stub;
    use crate::metadata::focus::FocusLayout;
    use crate::orientation::Orientation;
    use crate::preview::PreviewFormat;
    use crate::testing::{FAR, FailsFar};
    use crate::tiff_builder::{ASCII, IfdId, Order, RawValue, SHORT, TiffBuilder};
    use crate::tiff_picture::{self, Sample};
    use std::cell::RefCell;
    use std::io::{Cursor, SeekFrom};
    use std::rc::Rc;

    /// A one-IFD TIFF file whose Make is `make`, read into a source and a
    /// tree.
    fn file(make: &str) -> (Src, Tree) {
        testing::file(|builder, ifd| {
            builder.ascii(ifd, MAKE, make);
        })
    }

    fn yes(_: &mut Src, _: &Tree) -> Result<bool> {
        Ok(true)
    }

    fn no(_: &mut Src, _: &Tree) -> Result<bool> {
        Ok(false)
    }

    fn fails(_: &mut Src, _: &Tree) -> Result<bool> {
        Err(Error::malformed("claims failed", 3))
    }

    /// Claims a file whose Make is "Nikon", reading the tag's value through
    /// the source, as a real format does.
    fn nikon(src: &mut Src, tree: &Tree) -> Result<bool> {
        Ok(tree.ifd0().ascii(src, MAKE)?.as_deref() == Some("Nikon"))
    }

    /// One preview, its offset `offset`, so that each spec's result can be
    /// told apart.
    fn one_preview(offset: u64) -> Parsed {
        Parsed {
            previews: vec![Preview::new(
                offset,
                1,
                Size {
                    width: 1,
                    height: 1,
                },
                PreviewFormat::Jpeg,
                Orientation::NoTransforms,
            )],
            metadata: Metadata::default(),
            entries: Entries::new(),
            cipher: Cipher::None,
        }
    }

    fn parse_1(_: &mut Src, _: &Tree, _: &Limits) -> Result<Parsed> {
        Ok(one_preview(1))
    }

    fn parse_2(_: &mut Src, _: &Tree, _: &Limits) -> Result<Parsed> {
        Ok(one_preview(2))
    }

    fn parse_fails(_: &mut Src, _: &Tree, _: &Limits) -> Result<Parsed> {
        Err(Error::unsupported("parse failed"))
    }

    fn spec(
        claims: fn(&mut Src, &Tree) -> Result<bool>,
        parse: fn(&mut Src, &Tree, &Limits) -> Result<Parsed>,
    ) -> FormatSpec<Cursor<Vec<u8>>, Tree> {
        FormatSpec {
            format: Format::Nef,
            claims,
            parse,
        }
    }

    /// The offset of the one preview the first claim found, naming the
    /// spec that read the file; `None` when no spec claimed it.
    fn detected(specs: &[FormatSpec<Cursor<Vec<u8>>, Tree>], make: &str) -> Result<Option<u64>> {
        let (mut src, tree) = file(make);
        let found = first_claim(specs, &mut src, &tree, &Limits::default())?;
        Ok(found.map(|(format, parsed)| {
            assert_eq!(format, Format::Nef);
            parsed.previews[0].byte_range().start
        }))
    }

    /// The formats of `specs`, in order.
    fn formats<S>(specs: &[FormatSpec<Cursor<Vec<u8>>, S>]) -> Vec<Format> {
        specs.iter().map(|spec| spec.format).collect()
    }

    #[test]
    fn every_format_is_in_one_containers_list_in_the_order_of_format_all() {
        let lists = [
            formats(&tiff_specs::<Cursor<Vec<u8>>>()),
            formats(&jpeg_specs()),
        ];
        for format in Format::all() {
            let holding = lists.iter().filter(|list| list.contains(format)).count();
            assert_eq!(holding, 1, "{format:?} is in {holding} lists");
        }
        // Each list holds a format once, in the order of `Format::all`.
        for list in &lists {
            let in_order: Vec<Format> = Format::all()
                .iter()
                .copied()
                .filter(|format| list.contains(format))
                .collect();
            assert_eq!(*list, in_order);
        }
    }

    /// The format detected in the one-IFD TIFF file whose Make is `make`.
    fn detected_in_tiff(make: &str) -> Result<Format> {
        let (mut src, tree) = file(make);
        let structure = Structure::Tiff(tree);
        detect(&mut src, &structure, &Limits::default()).map(|(format, _)| format)
    }

    #[test]
    fn each_vendors_tiff_file_is_detected_as_its_format() {
        assert_eq!(detected_in_tiff("SONY").unwrap(), Format::Arw);
        assert_eq!(detected_in_tiff("NIKON CORPORATION").unwrap(), Format::Nef);
    }

    #[test]
    fn a_tiff_file_no_format_claims_is_of_unknown_format() {
        let err = detected_in_tiff("Canon").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
        assert_eq!(err.offset(), None, "{err:?}");
        assert_eq!(
            err.to_string(),
            "the file is a TIFF file, but not of a format this version recognizes"
        );
    }

    #[test]
    fn a_jpeg_file_no_format_claims_is_of_unknown_format() {
        let mut src = Source::new(Cursor::new(Vec::new())).unwrap();
        let structure = Structure::Jpeg(Segments::default());
        let Err(err) = detect(&mut src, &structure, &Limits::default()) else {
            panic!("a format claimed a JPEG file");
        };
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
        assert_eq!(err.offset(), None, "{err:?}");
        assert_eq!(
            err.to_string(),
            "the file is a JPEG file, but holds no frame header that gives the picture's size \
             and is not lossless"
        );
    }

    #[test]
    fn a_jpeg_file_that_holds_a_picture_is_detected_as_jpeg() {
        let bytes = JpegBuilder::new().build().bytes;
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let structure = Structure::read(&mut src, &Limits::default()).unwrap();
        let (format, _) = detect(&mut src, &structure, &Limits::default()).unwrap();
        assert_eq!(format, Format::Jpeg);
    }

    #[test]
    fn the_first_spec_that_claims_the_file_reads_it() {
        let specs = [
            spec(no, parse_fails),
            spec(yes, parse_1),
            spec(yes, parse_2),
        ];
        assert_eq!(detected(&specs, "Nikon").unwrap(), Some(1));
    }

    #[test]
    fn a_spec_after_the_claiming_one_is_not_consulted() {
        let specs = [spec(yes, parse_1), spec(fails, parse_2)];
        assert_eq!(detected(&specs, "Nikon").unwrap(), Some(1));
    }

    #[test]
    fn no_claim_is_none() {
        let specs = [spec(no, parse_1), spec(no, parse_2)];
        assert_eq!(detected(&specs, "Nikon").unwrap(), None);
    }

    #[test]
    fn a_claim_reads_tag_values_through_the_source() {
        let specs = [spec(nikon, parse_1), spec(yes, parse_2)];
        assert_eq!(detected(&specs, "Nikon").unwrap(), Some(1));
        assert_eq!(detected(&specs, "Canon").unwrap(), Some(2));
    }

    #[test]
    fn an_error_from_a_claim_stops_detection() {
        let specs = [spec(fails, parse_1), spec(yes, parse_2)];
        let err = detected(&specs, "Nikon").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Malformed);
        assert_eq!(err.offset(), Some(3));
    }

    #[test]
    fn an_error_from_the_claiming_parse_is_the_result() {
        let specs = [spec(yes, parse_fails), spec(yes, parse_2)];
        let err = detected(&specs, "Nikon").unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Unsupported);
    }

    #[test]
    fn a_dng_is_claimed_by_no_format() {
        let specs = tiff_specs::<Cursor<Vec<u8>>>();
        for make in ["SONY", "NIKON CORPORATION"] {
            // As Adobe's converter writes it: the camera's Make, a DNG
            // version and a private data block far longer than Sony's
            // four-byte pointer.
            let (mut src, tree) = testing::file(|builder, ifd| {
                builder
                    .ascii(ifd, MAKE, make)
                    .byte(ifd, DNG_VERSION, &[1, 4, 0, 0])
                    .byte(ifd, DNG_PRIVATE_DATA, &[0; 32]);
            });
            assert!(is_dng(&tree), "{make}");
            let found = first_claim(&specs, &mut src, &tree, &Limits::default()).unwrap();
            assert!(found.is_none(), "{make}");
        }
    }

    /// Whether [`is_picture`] takes the Exif standard's sample file for a
    /// picture, once `change` has changed it.
    fn picture_after(change: impl FnOnce(&mut Sample)) -> bool {
        let mut sample = tiff_picture::sample("DSCompany", "Example");
        change(&mut sample);
        let (mut src, tree) = testing::read(sample.bytes());
        is_picture(&mut src, &tree).unwrap()
    }

    /// A SubIFD of `parent` in `sample`'s file, the only one, which holds
    /// what `build` gives it.
    fn subifd(sample: &mut Sample, parent: IfdId, build: impl FnOnce(&mut TiffBuilder, IfdId)) {
        let sub = sample.builder.ifd();
        sample.builder.subifds(parent, &[sub]);
        build(&mut sample.builder, sub);
    }

    /// The PhotometricInterpretation of a color filter array, raw data.
    const CFA: u16 = 32803;

    #[test]
    fn the_standards_sample_file_is_a_picture() {
        assert!(picture_after(|_| {}));
        // The same file in YCbCr: the test reads no other tag of a YCbCr
        // image than its PhotometricInterpretation.
        assert!(picture_after(|sample| {
            let ifd0 = sample.ifd0;
            sample
                .builder
                .remove(ifd0, PHOTOMETRIC_INTERPRETATION)
                .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[6]);
        }));
        // With the NewSubfileType an editor writes, the full-resolution
        // image, which says raw data in a raw file.
        assert!(picture_after(|sample| {
            sample.builder.long(sample.ifd0, NEW_SUBFILE_TYPE, &[0]);
        }));
    }

    #[test]
    fn a_picture_is_one_whatever_its_make() {
        for make in ["NIKON CORPORATION", "SONY", "HASSELBLAD", "Canon", ""] {
            let sample = tiff_picture::sample(make, "Example");
            let (mut src, tree) = testing::read(sample.bytes());
            assert!(is_picture(&mut src, &tree).unwrap(), "{make}");
        }
    }

    #[test]
    fn a_dng_is_no_picture() {
        // Point 1. A DNG may keep an 8-bit RGB image in IFD0.
        assert!(!picture_after(|sample| {
            sample.builder.byte(sample.ifd0, DNG_VERSION, &[1, 4, 0, 0]);
        }));
    }

    #[test]
    fn a_first_ifd_that_describes_no_picture_makes_no_picture() {
        // Point 2, one tag at a time; the finder's tests go through every
        // tag and shape.
        type Change = fn(&mut TiffBuilder, IfdId);
        let changes: [(&str, Change); 7] = [
            ("a reduced copy, as IFD0 of a NEF", |builder, ifd0| {
                builder.long(ifd0, NEW_SUBFILE_TYPE, &[1]);
            }),
            ("12-bit samples", |builder, ifd0| {
                samples(builder, ifd0, &[12, 12, 12]);
            }),
            ("samples of two widths", |builder, ifd0| {
                samples(builder, ifd0, &[16, 16, 8]);
            }),
            ("five samples more than its colors", |builder, ifd0| {
                samples(builder, ifd0, &[8; 8]);
            }),
            (
                "grayscale in tiles, as a Leaf MOS raw file",
                |builder, ifd0| {
                    samples(builder, ifd0, &[16]);
                    builder
                        .remove(ifd0, PHOTOMETRIC_INTERPRETATION)
                        .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[1])
                        .long(ifd0, TILE_WIDTH, &[256]);
                },
            ),
            ("a color filter array", |builder, ifd0| {
                builder.remove(ifd0, PHOTOMETRIC_INTERPRETATION).short(
                    ifd0,
                    PHOTOMETRIC_INTERPRETATION,
                    &[CFA],
                );
            }),
            ("no width", |builder, ifd0| {
                builder.remove(ifd0, IMAGE_WIDTH);
            }),
        ];
        for (what, change) in changes {
            let picture = picture_after(|sample| change(&mut sample.builder, sample.ifd0));
            assert!(!picture, "{what}");
        }
    }

    /// Gives IFD0 `bits` as its BitsPerSample, and as many samples to a
    /// pixel.
    fn samples(builder: &mut TiffBuilder, ifd0: IfdId, bits: &[u16]) {
        let count = u16::try_from(bits.len()).unwrap();
        builder
            .remove(ifd0, BITS_PER_SAMPLE)
            .short(ifd0, BITS_PER_SAMPLE, bits)
            .remove(ifd0, SAMPLES_PER_PIXEL)
            .short(ifd0, SAMPLES_PER_PIXEL, &[count]);
    }

    #[test]
    fn an_editors_export_is_a_picture() {
        // Point 2 as an editor exports a picture: 16-bit or 32-bit samples,
        // an alpha channel or more extra samples, compressed pixels,
        // grayscale, CMYK, tiles. The Make is Nikon's, so a file that were
        // no picture would be claimed as a NEF.
        type Change = fn(&mut TiffBuilder, IfdId);
        fn compressed(builder: &mut TiffBuilder, ifd0: IfdId, code: u16) {
            builder
                .remove(ifd0, COMPRESSION)
                .short(ifd0, COMPRESSION, &[code]);
        }
        fn photometric(builder: &mut TiffBuilder, ifd0: IfdId, code: u16) {
            builder.remove(ifd0, PHOTOMETRIC_INTERPRETATION).short(
                ifd0,
                PHOTOMETRIC_INTERPRETATION,
                &[code],
            );
        }
        let changes: [(&str, Change); 14] = [
            ("16-bit samples", |builder, ifd0| {
                samples(builder, ifd0, &[16, 16, 16]);
            }),
            ("32-bit samples", |builder, ifd0| {
                samples(builder, ifd0, &[32, 32, 32]);
            }),
            ("two extra samples", |builder, ifd0| {
                samples(builder, ifd0, &[8; 5]);
            }),
            ("8-bit grayscale", |builder, ifd0| {
                samples(builder, ifd0, &[8]);
                photometric(builder, ifd0, 1);
            }),
            ("16-bit grayscale, white as zero", |builder, ifd0| {
                samples(builder, ifd0, &[16]);
                photometric(builder, ifd0, 0);
            }),
            ("CMYK", |builder, ifd0| {
                samples(builder, ifd0, &[8; 4]);
                photometric(builder, ifd0, 5);
            }),
            ("RGB in tiles", |builder, ifd0| {
                builder.long(ifd0, TILE_WIDTH, &[256]);
            }),
            ("an alpha channel", |builder, ifd0| {
                samples(builder, ifd0, &[8; 4]);
            }),
            ("16-bit samples and an alpha channel", |builder, ifd0| {
                samples(builder, ifd0, &[16; 4]);
            }),
            ("LZW", |builder, ifd0| compressed(builder, ifd0, 5)),
            ("Deflate", |builder, ifd0| compressed(builder, ifd0, 8)),
            ("PackBits", |builder, ifd0| compressed(builder, ifd0, 32773)),
            ("JPEG", |builder, ifd0| compressed(builder, ifd0, 7)),
            ("no Compression", |builder, ifd0| {
                builder.remove(ifd0, COMPRESSION);
            }),
        ];
        for (what, change) in changes {
            let mut sample = tiff_picture::sample("NIKON CORPORATION", "NIKON D810");
            change(&mut sample.builder, sample.ifd0);
            let (mut src, tree) = testing::read(sample.bytes());
            assert!(is_picture(&mut src, &tree).unwrap(), "{what}");
        }
    }

    #[test]
    fn linear_raw_beside_a_16_bit_picture_makes_no_picture() {
        // Raw data marked only as linear raw, of the picture's own width:
        // its PhotometricInterpretation says raw data, whatever its width.
        let picture = picture_after(|sample| {
            samples(&mut sample.builder, sample.ifd0, &[16, 16, 16]);
            subifd(sample, sample.ifd0, |builder, sub| {
                builder
                    .short(sub, PHOTOMETRIC_INTERPRETATION, &[34892])
                    .short(sub, SAMPLES_PER_PIXEL, &[3])
                    .short(sub, BITS_PER_SAMPLE, &[16, 16, 16]);
            });
        });
        assert!(!picture);
    }

    #[test]
    fn another_ifd_no_wider_than_the_picture_is_no_raw_data() {
        // Point 3 takes samples wider than the picture's own for raw data,
        // not samples wider than 8 bits: a 16-bit picture whose thumbnail
        // is 16-bit too is one. An 8-bit picture beside 16-bit samples, as
        // the Canon EOS-1D's, is none (below).
        for (thumbnail, picture) in [
            (&[16, 16, 16], true),
            (&[8, 8, 8], true),
            (&[32, 32, 32], false),
        ] {
            let mut sample = tiff_picture::sample("NIKON CORPORATION", "NIKON D810");
            samples(&mut sample.builder, sample.ifd0, &[16, 16, 16]);
            let ifd1 = sample.ifd1;
            samples(&mut sample.builder, ifd1, thumbnail);
            let (mut src, tree) = testing::read(sample.bytes());
            assert_eq!(
                is_picture(&mut src, &tree).unwrap(),
                picture,
                "thumbnail of {thumbnail:?}"
            );
        }
    }

    #[test]
    fn raw_data_in_another_ifd_makes_no_picture() {
        // Point 3. The Mamiya ZD's shape: a picture-shaped IFD0 that is
        // not marked as a copy, and a color filter array in its SubIFD.
        assert!(!picture_after(|sample| {
            subifd(sample, sample.ifd0, |builder, sub| {
                builder.short(sub, PHOTOMETRIC_INTERPRETATION, &[CFA]);
            });
        }));
        // The Canon EOS-1D's: 16-bit samples in IFD1.
        assert!(!picture_after(|sample| {
            let ifd1 = sample.ifd1;
            sample.builder.remove(ifd1, BITS_PER_SAMPLE).short(
                ifd1,
                BITS_PER_SAMPLE,
                &[16, 16, 16],
            );
        }));
        // Each other sign of raw data, in a SubIFD of IFD0 and in one of
        // IFD1: tiles, and the full-resolution image.
        type Raw = fn(&mut TiffBuilder, IfdId);
        let signs: [Raw; 2] = [
            |builder, sub| {
                builder.long(sub, TILE_WIDTH, &[256]);
            },
            |builder, sub| {
                builder.long(sub, NEW_SUBFILE_TYPE, &[0]);
            },
        ];
        for (i, sign) in signs.into_iter().enumerate() {
            assert!(
                !picture_after(|sample| subifd(sample, sample.ifd0, sign)),
                "sign {i}, under IFD0"
            );
            assert!(
                !picture_after(|sample| subifd(sample, sample.ifd1, sign)),
                "sign {i}, under IFD1"
            );
        }
    }

    #[test]
    fn another_ifd_that_holds_no_raw_data_leaves_a_picture() {
        // A SubIFD with a reduced copy, as a preview is stored.
        assert!(picture_after(|sample| {
            subifd(sample, sample.ifd0, |builder, sub| {
                builder
                    .long(sub, NEW_SUBFILE_TYPE, &[1])
                    .short(sub, COMPRESSION, &[6]);
            });
        }));
    }

    #[test]
    fn an_ifd_whose_role_cannot_be_read_says_nothing() {
        // IFD1's PhotometricInterpretation as two values: what IFD1 holds
        // is unknown, which costs IFD1 alone.
        assert!(picture_after(|sample| {
            let ifd1 = sample.ifd1;
            sample
                .builder
                .remove(ifd1, PHOTOMETRIC_INTERPRETATION)
                .short(ifd1, PHOTOMETRIC_INTERPRETATION, &[2, 2]);
        }));
    }

    #[test]
    fn the_ifds_that_hold_no_image_are_not_asked_for_raw_data() {
        // What would say raw data in an image's IFD, in the Exif IFD, in a
        // GPS IFD and in an Interoperability IFD.
        assert!(picture_after(|sample| {
            let (gps, interop) = (sample.builder.ifd(), sample.builder.ifd());
            sample
                .builder
                .gps(sample.ifd0, gps)
                .interop(sample.exif, interop);
            for ifd in [sample.exif, gps, interop] {
                sample
                    .builder
                    .long(ifd, NEW_SUBFILE_TYPE, &[0])
                    .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
                    .long(ifd, TILE_WIDTH, &[256]);
            }
        }));
    }

    /// Adds `width` and `height` to the Exif IFD of `sample` as its
    /// PixelXDimension and PixelYDimension, each where it is given.
    fn pixel_dimensions(sample: &mut Sample, width: Option<u32>, height: Option<u32>) {
        if let Some(width) = width {
            sample
                .builder
                .long(sample.exif, PIXEL_X_DIMENSION, &[width]);
        }
        if let Some(height) = height {
            sample
                .builder
                .long(sample.exif, PIXEL_Y_DIMENSION, &[height]);
        }
    }

    #[test]
    fn exif_size_tags_of_the_pictures_size_or_one_alone_leave_a_picture() {
        // Point 4. Both, of the picture's 640 by 480; then one alone, of
        // any value.
        for (width, height) in [
            (Some(640), Some(480)),
            (Some(7216), None),
            (None, Some(5412)),
        ] {
            assert!(
                picture_after(|sample| pixel_dimensions(sample, width, height)),
                "{width:?} by {height:?}"
            );
        }
        // Both as SHORTs, the other type Exif gives them.
        assert!(picture_after(|sample| {
            sample
                .builder
                .short(sample.exif, PIXEL_X_DIMENSION, &[640])
                .short(sample.exif, PIXEL_Y_DIMENSION, &[480]);
        }));
    }

    #[test]
    fn exif_size_tags_of_another_size_make_no_picture() {
        // Phase One's and Leaf's shape: a small picture in IFD0, and the
        // real picture's size in the Exif IFD. Then each side alone off.
        for (width, height) in [(7216, 5412), (641, 480), (640, 479), (480, 640)] {
            assert!(
                !picture_after(|sample| pixel_dimensions(sample, Some(width), Some(height))),
                "{width} by {height}"
            );
        }
    }

    #[test]
    fn an_exif_size_tag_of_another_shape_is_not_held() {
        // The width as two values, beside a height of another size: the
        // Exif IFD does not hold both, so the two say nothing.
        assert!(picture_after(|sample| {
            sample
                .builder
                .long(sample.exif, PIXEL_X_DIMENSION, &[7216, 7216])
                .long(sample.exif, PIXEL_Y_DIMENSION, &[5412]);
        }));
    }

    #[test]
    fn a_reader_failure_while_telling_a_picture_is_an_io_error() {
        // IFD1's BitsPerSample stored past the first cached block, among
        // the picture's pixels: the test for raw data reads it.
        let mut sample = tiff_picture::sample("DSCompany", "Example");
        let far = u32::try_from(2 * FAR).unwrap();
        sample.builder.remove(sample.ifd1, BITS_PER_SAMPLE).raw(
            sample.ifd1,
            BITS_PER_SAMPLE,
            SHORT,
            3,
            RawValue::Offset(far),
        );
        let mut src = Source::new(FailsFar(Cursor::new(sample.bytes()))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = is_picture(&mut src, &tree).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    }

    #[test]
    fn a_tiff_picture_is_claimed_by_the_tiff_reader_alone_whatever_its_make() {
        // Every claim is asked, not only up to the first that says yes: no
        // other format may take the picture, so the order does not decide.
        let specs = tiff_specs::<Cursor<Vec<u8>>>();
        for make in ["NIKON CORPORATION", "SONY", "HASSELBLAD", "DSCompany"] {
            let sample = tiff_picture::sample(make, "Example");
            let (mut src, tree) = testing::read(sample.bytes());
            for spec in &specs {
                let claimed = (spec.claims)(&mut src, &tree).unwrap();
                assert_eq!(
                    claimed,
                    spec.format == Format::Tiff,
                    "{make}: {:?}",
                    spec.format
                );
            }
            let (format, _) = detect(&mut src, &Structure::Tiff(tree), &Limits::default())
                .unwrap_or_else(|err| panic!("{make}: {err:?}"));
            assert_eq!(format, Format::Tiff, "{make}");
        }
    }

    #[test]
    fn a_utf8_make_is_text_and_a_utf8_entry_counts_where_any_type_does() {
        // Exif 3.0 lets a camera write its Make in UTF-8, and Exif 3.1 gives
        // the Make as "ASCII or UTF-8": such a Make is read as one of type
        // ASCII is, padding and all. A DNGVersion counts by its presence,
        // of any type the IFD reader keeps, UTF-8 among them.
        let (mut src, tree) = testing::file(|builder, ifd| {
            builder
                .raw(ifd, MAKE, 129, 8, RawValue::Offset(512))
                .raw(ifd, DNG_VERSION, 129, 1, RawValue::Inline([0; 4]))
                .blob_at(512, b" NIKON \0");
        });
        assert!(make_starts_with(&mut src, &tree, b"NIKON").unwrap());
        assert!(!make_starts_with(&mut src, &tree, b"SONY").unwrap());
        assert!(is_dng(&tree));
    }

    #[test]
    fn a_file_without_a_dng_version_is_not_a_dng() {
        let (_, tree) = file("SONY");
        assert!(!is_dng(&tree));
    }

    /// Whether the Make of the file that `build` describes starts with
    /// `name`, as [`make_starts_with`] reads it.
    fn make_of(build: impl FnOnce(&mut TiffBuilder, IfdId), name: &[u8]) -> Result<bool> {
        let (mut src, tree) = testing::file(build);
        make_starts_with(&mut src, &tree, name)
    }

    /// Whether the Make `make`, as ASCII, starts with `name`.
    fn starts_with(make: &str, name: &[u8]) -> bool {
        make_of(
            |builder, ifd| {
                builder.ascii(ifd, MAKE, make);
            },
            name,
        )
        .unwrap()
    }

    #[test]
    fn a_make_that_starts_with_the_name_starts_with_it() {
        assert!(starts_with("NIKON CORPORATION", b"NIKON"));
        assert!(starts_with("NIKON", b"NIKON"));
    }

    #[test]
    fn a_make_is_compared_without_regard_to_case() {
        assert!(starts_with("nikon corporation", b"NIKON"));
        assert!(starts_with("Hasselblad", b"HASSELBLAD"));
    }

    #[test]
    fn a_make_with_spaces_at_either_end_starts_with_the_name() {
        assert!(starts_with("  NIKON CORPORATION  ", b"NIKON"));
    }

    #[test]
    fn a_make_padded_with_nuls_starts_with_the_name() {
        // The builder adds one NUL; the value holds three. Cutting the text
        // at the first NUL cannot change a prefix test, so this checks only
        // that the padding does no harm.
        assert!(starts_with("NIKON\0\0", b"NIKON"));
    }

    #[test]
    fn a_make_of_another_manufacturer_does_not_start_with_the_name() {
        assert!(!starts_with("Canon", b"NIKON"));
    }

    #[test]
    fn a_make_shorter_than_the_name_does_not_start_with_it() {
        assert!(!starts_with("NIKO", b"NIKON"));
    }

    #[test]
    fn a_make_with_the_name_inside_it_but_not_first_does_not_start_with_it() {
        assert!(!starts_with("MYNIKON", b"NIKON"));
    }

    #[test]
    fn an_empty_make_does_not_start_with_the_name() {
        assert!(!starts_with("", b"NIKON"));
    }

    #[test]
    fn a_missing_make_does_not_start_with_the_name() {
        let starts = make_of(
            |builder, ifd| {
                // A tag that is not Make, for an IFD0 that needs an entry
                // and nothing else.
                builder.short(ifd, ORIENTATION, &[1]);
            },
            b"NIKON",
        );
        assert!(!starts.unwrap());
    }

    #[test]
    fn a_make_that_is_not_text_does_not_start_with_the_name() {
        let starts = make_of(
            |builder, ifd| {
                builder.byte(ifd, MAKE, b"NIKON\0");
            },
            b"NIKON",
        );
        assert!(!starts.unwrap());
    }

    #[test]
    fn a_make_too_long_to_read_is_an_error() {
        // A Make of more bytes than the 1 MiB one value may take under the
        // default limits, inside the file.
        let count: u32 = 1024 * 1024 + 1;
        let err = make_of(
            |builder, ifd| {
                builder.raw(ifd, MAKE, ASCII, count, RawValue::Offset(4096));
                builder.pad_to(4096 + u64::from(count));
            },
            b"NIKON",
        )
        .expect_err("the Make is too long");
        assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{err:?}");
        assert_eq!(err.offset(), Some(4096));
    }

    /// What a Nikon file's Exif IFD holds as its MakerNote in the tests of
    /// the layout: none at all, as in an editor's re-save that drops it; a
    /// block that starts with Nikon's signature but whose inner TIFF header
    /// cannot be read, so that the reader reads no MakerNote; and one the
    /// reader reads, whose IFD holds only its version.
    const MAKERNOTES: [(&str, Option<&[u8]>); 3] = [
        ("no MakerNote", None),
        (
            "an unreadable MakerNote",
            Some(b"Nikon\0\x02\x11\0\0XX\0\0\0\0\0\0\0\0\0\0"),
        ),
        (
            "a readable MakerNote",
            Some(b"Nikon\0\x02\x11\0\0II\x2A\0\x08\0\0\0\x01\0\x01\0\x07\0\x04\0\0\0\x30\x32\x31\x31\0\0\0\0"),
        ),
    ];

    /// The TIFF structure of a Nikon file whose IFD0's Model is `model`,
    /// when there is one, and whose Exif IFD holds `makernote` as its
    /// MakerNote, when there is one.
    fn nikon_tiff(model: Option<&str>, makernote: Option<&[u8]>) -> Vec<u8> {
        let mut tiff = TiffBuilder::new(Order::Little);
        let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
        tiff.ascii(ifd0, MAKE, "NIKON CORPORATION").exif(ifd0, exif);
        if let Some(model) = model {
            tiff.ascii(ifd0, MODEL, model);
        }
        if let Some(makernote) = makernote {
            let block = tiff.blob(makernote);
            tiff.undefined_blob(exif, MAKER_NOTE, block);
        }
        tiff.build().bytes
    }

    /// The format and the metadata detection gives the file `bytes`, read
    /// as opening a file reads it.
    fn detected_metadata(bytes: Vec<u8>) -> (Format, Metadata) {
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let structure = Structure::read(&mut src, &Limits::default()).unwrap();
        let (format, parsed) = detect(&mut src, &structure, &Limits::default()).unwrap();
        (format, parsed.metadata)
    }

    /// The metadata of the Nikon file whose Model is `model` and whose
    /// MakerNote is `makernote`, as a NEF file and as a JPEG file whose
    /// Exif segment holds the same TIFF structure, each with its format,
    /// which is checked.
    fn nikon_files(model: Option<&str>, makernote: Option<&[u8]>) -> [(Format, Metadata); 2] {
        let tiff = nikon_tiff(model, makernote);
        let mut jpeg = JpegBuilder::new();
        jpeg.exif(&tiff).frame(640, 480, 0xC0);
        let files = [
            detected_metadata(tiff),
            detected_metadata(jpeg.build().bytes),
        ];
        assert_eq!([files[0].0, files[1].0], [Format::Nef, Format::Jpeg]);
        files
    }

    /// Checks that `layout` is the D600's, by values written here from the
    /// record in the NEF notes rather than read from the table: its Model,
    /// its 6016 by 4016 frame, its 39 points, and point 38, B1, the top of
    /// the leftmost column, at (1812, 1705) with a box of 164 by 164.
    fn assert_the_d600_layout(layout: Option<FocusLayout>, what: &str) {
        let layout = layout.unwrap_or_else(|| panic!("{what}: no layout"));
        assert_eq!(layout.recorded_model(), "NIKON D600", "{what}");
        assert_eq!(
            layout.frame(),
            Size {
                width: 6016,
                height: 4016
            },
            "{what}"
        );
        assert_eq!(layout.points().len(), 39, "{what}");
        let point_38 = layout
            .point(38)
            .unwrap_or_else(|| panic!("{what}: no point 38"));
        assert_eq!(point_38.center(), Point { x: 1812, y: 1705 }, "{what}");
        assert_eq!(
            point_38.size(),
            Size {
                width: 164,
                height: 164
            },
            "{what}"
        );
    }

    #[test]
    fn a_file_of_a_body_with_a_table_gives_its_layout_whatever_its_makernote() {
        // The layout depends on the Model alone: a D600 file gives it with
        // no MakerNote, with one that cannot be read and with one that
        // can, as a NEF file and as a JPEG file alike.
        for (what, makernote) in MAKERNOTES {
            for (format, metadata) in nikon_files(Some("NIKON D600"), makernote) {
                let what = format!("{format:?}, {what}");
                assert_eq!(
                    metadata.camera().recorded_model(),
                    Some("NIKON D600"),
                    "{what}"
                );
                assert_the_d600_layout(metadata.focus_layout(), &what);
            }
        }
    }

    #[test]
    fn a_body_without_a_table_gives_no_layout() {
        // The D610, whose layout is the D600's but whose table raw-files
        // does not have, the Z 9, a Model that only starts with the D600's,
        // and no Model at all, whatever the MakerNote holds.
        for model in [
            Some("NIKON D610"),
            Some("NIKON Z 9"),
            Some("NIKON D6000"),
            None,
        ] {
            for (what, makernote) in MAKERNOTES {
                for (format, metadata) in nikon_files(model, makernote) {
                    let what = format!("{model:?}, {format:?}, {what}");
                    assert_eq!(metadata.camera().recorded_model(), model, "{what}");
                    assert_eq!(metadata.focus_layout(), None, "{what}");
                }
            }
        }
    }

    #[test]
    fn the_layout_is_found_by_the_model_as_trimmed() {
        // The Model padded with spaces, or cut by a NUL before more text,
        // is the D600's once the text rule has trimmed it, as
        // `Camera::recorded_model` gives it; in lower case, or with a
        // space inside, it is another Model's.
        for (model, layout) in [
            ("NIKON D600   ", true),
            ("NIKON D600\0SPARE", true),
            ("   NIKON D600", true),
            ("nikon d600", false),
            ("NIKON  D600", false),
        ] {
            for (format, metadata) in nikon_files(Some(model), None) {
                let what = format!("{model:?}, {format:?}");
                if layout {
                    assert_eq!(
                        metadata.camera().recorded_model(),
                        Some("NIKON D600"),
                        "{what}"
                    );
                    assert_the_d600_layout(metadata.focus_layout(), &what);
                } else {
                    assert_eq!(metadata.focus_layout(), None, "{what}");
                }
            }
        }
    }

    #[test]
    fn a_make_the_nef_claim_takes_need_not_name_a_maker() {
        // The NEF claim takes a Make that starts with NIKON in any case,
        // as the JPEG reader's choice of MakerNote does through the same
        // `make_starts_with`, while `Camera::make` knows only the whole
        // texts files have shown (ADR022): such a file opens as a NEF with
        // no maker.
        for make in ["Nikon", "NIKON CORP"] {
            let mut tiff = TiffBuilder::new(Order::Little);
            let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
            tiff.ascii(ifd0, MAKE, make).exif(ifd0, exif);
            let (format, metadata) = detected_metadata(tiff.build().bytes);
            assert_eq!(format, Format::Nef, "{make}");
            assert_eq!(metadata.camera().recorded_make(), Some(make), "{make}");
            assert_eq!(metadata.camera().make(), None, "{make}");
        }
    }

    /// A reader that writes down where each of its reads starts, so that a
    /// test sees which of the source's cached blocks are loaded, and in
    /// what order.
    struct Recording {
        inner: Cursor<Vec<u8>>,
        starts: Rc<RefCell<Vec<u64>>>,
    }

    impl Read for Recording {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.starts.borrow_mut().push(self.inner.position());
            self.inner.read(buf)
        }
    }

    impl Seek for Recording {
        fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
            self.inner.seek(pos)
        }
    }

    /// A private directory read for the test of the order of the steps: it
    /// reads the first bytes of the fifth cached block, and finds none.
    fn private_in_the_fifth_block<R: Read + Seek>(
        src: &mut Source<R>,
        _: &Tree,
        _: &Limits,
    ) -> Result<Lookup<Ifd>> {
        src.bytes(4 * BLOCK_SIZE, 4)?;
        Ok(Lookup::Absent)
    }

    #[test]
    fn a_tiff_based_file_is_read_in_the_order_of_its_steps() {
        // The MakerNote in the second block, the preview's JPEG in the
        // third, the Model's text in the fourth and what the private
        // directory reads in the fifth: each step of `parse_tiff` loads
        // its own block, after the walk has loaded the first.
        let mut builder = TiffBuilder::new(Order::Little);
        let (ifd0, exif) = (builder.ifd(), builder.ifd());
        builder.ascii(ifd0, MAKE, "SONY").exif(ifd0, exif);
        // A Sony MakerNote IFD of one entry, WhiteBalance, held in its
        // entry, without a header.
        let mut makernote = vec![1, 0, 0x15, 0x01, 4, 0, 1, 0, 0, 0];
        makernote.extend([0; 8]);
        let makernote = builder.blob_at(BLOCK_SIZE, &makernote);
        builder.undefined_blob(exif, MAKER_NOTE, makernote);
        let jpeg = builder.blob_at(2 * BLOCK_SIZE, &jpeg_stub(160, 120, 0xC0));
        builder
            .long_blob(ifd0, JPEG_INTERCHANGE_FORMAT, jpeg)
            .long_blob_len(ifd0, JPEG_INTERCHANGE_FORMAT_LENGTH, jpeg);
        builder.blob_at(3 * BLOCK_SIZE, b"ILCE-7M2\0");
        let model_at = u32::try_from(3 * BLOCK_SIZE).unwrap();
        builder.raw(ifd0, MODEL, ASCII, 9, RawValue::Offset(model_at));
        builder.pad_to(5 * BLOCK_SIZE);
        let starts = Rc::new(RefCell::new(Vec::new()));
        let reader = Recording {
            inner: Cursor::new(builder.build().bytes),
            starts: Rc::clone(&starts),
        };
        let mut src = Source::new(reader).unwrap();
        let limits = Limits::default();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &limits).unwrap();
        assert_eq!(*starts.borrow(), [0], "the walk reads the first block");
        starts.borrow_mut().clear();

        let parsed = parse_tiff::<sony::MakerNote, _>(
            &mut src,
            &tree,
            &limits,
            Some(private_in_the_fifth_block),
        )
        .unwrap();
        let blocks: Vec<u64> = starts
            .borrow()
            .iter()
            .map(|start| start / BLOCK_SIZE)
            .collect();
        // The MakerNote, the private directory, the previews, the standard
        // tags.
        assert_eq!(blocks, [1, 4, 2, 3]);
        // Each step found what it read.
        assert_eq!(parsed.previews.len(), 1);
        assert_eq!(
            parsed.metadata.camera.recorded_model.as_deref(),
            Some("ILCE-7M2")
        );
        assert!(parsed.entries.directories().contains(&Directory::MakerNote));
    }

    /// A packet of one property, a rating of 3.
    const PACKET: &[u8] = b"<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\
        <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
        <rdf:Description xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" xmp:Rating=\"3\"/>\
        </rdf:RDF></x:xmpmeta>";

    #[test]
    fn an_embedded_packet_is_read_within_the_file_and_the_cap() {
        // Ten bytes, then the packet, then ten more.
        let mut bytes = vec![b'-'; 10];
        bytes.extend_from_slice(PACKET);
        bytes.extend_from_slice(&[b'-'; 10]);
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        let len = u64::try_from(PACKET.len()).unwrap();
        let packet = 10..10 + len;
        let rating = Xmp::default().with_property(crate::namespaces::XMP, "Rating", "3");
        let read = |src: &mut Src, range: Range<u64>, cap: u64| {
            let limits = Limits::default().with_max_value_bytes(cap);
            embedded_xmp(src, range, &limits).expect("damage is no error")
        };
        assert_eq!(read(&mut src, packet.clone(), len), Some(rating));
        // One byte over the cap; running past the end of the file, which
        // no caller passes but which costs only the packet; and bytes that
        // are not the whole packet.
        assert_eq!(read(&mut src, packet.clone(), len - 1), None);
        assert_eq!(read(&mut src, 10..10 + len + 11, u64::MAX), None);
        assert_eq!(read(&mut src, 10..10 + len - 1, len), None);
    }

    #[test]
    fn a_failing_reader_while_reading_an_embedded_packet_is_an_io_error() {
        // The packet past the first cached block, where the reader fails.
        let mut bytes = vec![0; usize::try_from(FAR).unwrap()];
        bytes.extend_from_slice(PACKET);
        let len = u64::try_from(bytes.len()).unwrap();
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let packet = FAR..len;
        let err = embedded_xmp(&mut src, packet, &Limits::default()).expect_err("the reader fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    }
}
