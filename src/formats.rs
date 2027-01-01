// SPDX-License-Identifier: GPL-3.0-or-later

//! The formats of the camera files the crate reads, RAW files and the JPEG
//! and TIFF pictures cameras write, and the detection of a file's format.
//!
//! The parts, in the order a file is read:
//!
//! - [`detect`] takes the [`Structure`] the file's container read, and asks
//!   only the formats of that container's list, in order. The first that
//!   claims the file reads it.
//! - Each format is a file named for it (`nef`, `arw`, `jpeg`, `tiff`, `dng`, `cr3`,
//!   `cr2`),
//!   with its parts, if any, in the folder of the same name. It joins its
//!   container's list with a [`FormatSpec`].
//!   [`tiff_specs`] holds NEF, ARW, TIFF, DNG and CR2, [`jpeg_specs`] holds JPEG,
//!   and [`box_specs`] holds CR3. [`BRANDS`] tells the box container which
//!   files to read, and which boxes of their makers' hold boxes.
//! - [`parse_tiff`] reads a raw file of a camera maker's own format on TIFF,
//!   with the reader of its maker's MakerNote. NEF and ARW differ only in
//!   that reader and in ARW's private directory. A DNG has a reader of its
//!   own, since its tags say what each directory holds. So has a CR2, whose
//!   header names the directory of the raw data.
//! - `picture` holds what the picture formats, JPEG and TIFF, share: the
//!   MakerNote read by the maker IFD0's Make names, and the metadata of a
//!   file whose pixels are the picture.
//! - `raw_decoder` decodes the raw data of a file on TIFF, when a caller
//!   asks for it, by the layout the maker's own table gives (`nef`'s and
//!   `arw`'s `raw_layout`). A CR2's is refused, and so is a CR3's, which is in no
//!   directory. `raw_source` is what the handle asks for either.
//! - `preview_finder` finds the previews and `standard_tags` reads the
//!   standard tags, for the formats on TIFF, for the TIFF structure in a
//!   JPEG file's Exif segment and for those in the boxes of a CR3.
//! - `makernote` reads the Nikon, Sony and Canon MakerNotes, apart from the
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
//! and the error names the container. A DNG is DNG's alone, whatever its
//! Make says ([`is_dng`]). A TIFF picture, a TIFF file whose first
//! directory holds the picture itself and not a small copy of it
//! ([`is_picture`]), is TIFF's alone: the NEF and ARW readers refuse it,
//! whatever its Make. A file with a CR2's header is CR2's alone, unless it is a
//! DNG ([`has_cr2_header`]).
//!
//! How each format's files are recognized is in its notes, which
//! `docs/formats/README.md` lists.

mod arw;
mod cr2;
mod cr3;
pub(crate) mod dng;
mod jpeg;
mod makernote;
mod nef;
mod picture;
mod preview_finder;
pub(crate) mod raw_decoder;
pub(crate) mod raw_source;
mod standard_tags;
mod tiff;

use std::io::{Read, Seek};
use std::ops::Range;

pub(crate) use makernote::Cipher;
use makernote::{Picture, Reader, points};
#[cfg(any(test, fuzzing))]
pub(crate) use makernote::{
    fuzz_canon_makernote, fuzz_ciphers, fuzz_menu_block, fuzz_menu_settings,
};
use raw_decoder::Maker;
use raw_decoder::RawDirectories;
pub(crate) use raw_decoder::foreign_frame;
pub(crate) use raw_source::RawSource;
use standard_tags::RawSize;

use crate::containers::Structure;
use crate::containers::boxes::{Boxes, Brand};
use crate::containers::jpeg::Segments;
use crate::containers::photoshop;
use crate::containers::tiff::tags::{DNG_VERSION, IPTC, MAKE, PHOTOSHOP, XMP};
use crate::containers::tiff::{Entry as TiffEntry, FieldType, Form, Ifd, Link, Tree};
use crate::entries::{Directory, Entries, Lookup};
use crate::error::{Error, Result, skip_damage};
use crate::format::Format;
use crate::iim::Iim;
use crate::io::{ByteOrder, Source};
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
    /// What reading the raw data needs; `None` for a picture, which holds none.
    pub raw: Option<RawSource>,
}

/// One format the crate can detect, as two functions over `S`. `S` is the
/// structure its container read from a file: a [`Tree`] on TIFF, the
/// [`Segments`] on JPEG, the [`Boxes`] of a file built from boxes.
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
    vec![
        nef::spec(),
        arw::spec(),
        tiff::spec(),
        dng::spec(),
        cr2::spec(),
    ]
}

/// The specs of the formats whose files are JPEG files, in the order
/// detection tries them, as for [`tiff_specs`].
fn jpeg_specs<R: Read + Seek>() -> Vec<FormatSpec<R, Segments>> {
    vec![jpeg::spec()]
}

/// The specs of the formats whose files are built from boxes, in the order
/// detection tries them, as for [`tiff_specs`].
fn box_specs<R: Read + Seek>() -> Vec<FormatSpec<R, Boxes>> {
    vec![cr3::spec()]
}

/// The brands of the formats of [`box_specs`], for the box container, which
/// knows no maker.
pub(crate) const BRANDS: &[Brand] = &[cr3::BRAND];

/// What detection says of a TIFF file that no format claims, which the
/// TIFF reader's `parse` says too of a file its claim refuses.
const TIFF_UNCLAIMED: &str = "the file is a TIFF file, but not of a format this version recognizes";

/// What detection says of a TIFF file of the 64-bit form that is no DNG.
const BIGTIFF_UNCLAIMED: &str =
    "the file is a BigTIFF file, which this version reads for DNG alone";

/// What detection says of a JPEG file that no format claims, which the
/// JPEG reader's `parse` says too of a file its claim refuses.
const JPEG_UNCLAIMED: &str = "the file is a JPEG file, but holds no frame header that gives \
                              the picture's size and is not lossless";

/// What detection says of a file built from boxes that no format claims. Such
/// movies and pictures lie on the same memory cards as CR3 files.
const BOXES_UNCLAIMED: &str = "the file is built from boxes, as an MP4 or a HEIF file is, but \
                               does not give both the brand and the version text of a CR3";

/// Whether the file whose TIFF structure is `tree` is a DNG: whether its
/// IFD0 holds DNGVersion, which every DNG carries there.
///
/// The DNG reader claims a file by it, and the other readers refuse one,
/// whatever its Make. A DNG keeps the camera maker's name: Adobe's converter
/// leaves `SONY` or `NIKON CORPORATION` in IFD0's Make and adds DNGVersion,
/// and Sony's Xperia phones write DNG with `Sony` as the Make. Without this
/// test, such a file would open as its maker's own format.
///
/// A DNGVersion entry that the IFD parser skipped as damaged is absent from
/// the tree ([`Ifd::entry`](crate::containers::tiff::Ifd::entry)). The file
/// is then taken for one without it: damage costs only what it touches
/// ([`skip_damage`]).
pub(super) fn is_dng(tree: &Tree) -> bool {
    tree.ifd0().entry(DNG_VERSION).is_some()
}

/// Whether the file in `src`, whose TIFF structure is `tree`, starts as a CR2
/// does: a little-endian TIFF header of the 32-bit form, then [`cr2::MARK`], with
/// the first directory at byte 16.
///
/// The CR2 reader claims a file by it, and the readers of NEF, ARW and TIFF refuse
/// one, whatever its Make and whatever its first directory describes. The DNG
/// reader does not ask: a file with a DNGVersion is a DNG.
///
/// All 138 public CR2 files start so, and no other public file built as TIFF is
/// (`docs/formats/cr2/container-and-previews.md`, section 1). The tree is asked
/// first, so that a file of another format costs no read.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn has_cr2_header<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    let ifd0 = tree.ifd0();
    if tree.form() != Form::Bits32
        || ifd0.order() != ByteOrder::Little
        || ifd0.offset() != cr2::FIRST_DIRECTORY
    {
        return Ok(false);
    }
    // The first directory was read from byte 16 on, so these lie in the file.
    Ok(src.bytes(cr2::MARK_AT, 4)? == cr2::MARK)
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
/// Only a file whose TIFF header holds the number 42 passes this test: a file
/// of the 64-bit form, whose header holds 43, is a DNG, or [`detect`] refuses it
/// before it asks. Most Olympus ORF files hold one 16-bit grayscale sample to a pixel,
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
    if tree
        .exif()
        .and_then(standard_tags::exif_pixel_dimensions)
        .is_some_and(|exif| exif != picture.size)
    {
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
/// is over the cap fails to open, unless it is a DNG, a TIFF picture or a
/// file whose first directory is stored in tiles, which the claims rule out
/// before they read the Make.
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
/// `private` reads one, and with the raw size `raw_size` gives, when the
/// format has a rule of its own.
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
///   within `limits` ([`tiff_xmp`]).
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
/// - **What reading the raw data needs** is kept ([`RawDirectories`]): the
///   IFD that gives the raw size, where the picture lies in it
///   ([`Reader::raw_crop`]) and the Model. `maker` takes over the MakerNote,
///   its cipher and the private directory, and keeps what the maker's raw
///   data needs of them. No byte of the raw data is read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse_tiff<M: Reader, R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
    private: Option<PrivateIfd<R>>,
    raw_size: Option<RawSize<R>>,
    maker: fn(Lookup<M>, Cipher, Lookup<Ifd>) -> Maker,
) -> Result<Parsed> {
    let makernote = makernote::lookup::<M, R>(src, tree, limits)?;
    let private = match private {
        Some(read) => read(src, tree, limits)?,
        None => Lookup::Absent,
    };
    let candidate = makernote.as_ref().found().and_then(M::preview_candidate);
    let previews = preview_finder::find(src, tree, candidate.as_slice(), limits)?;
    let mut standard = standard_tags::read_raw(src, tree, raw_size, private.as_ref().found())?;
    let raw_directories = std::mem::take(&mut standard.raw_directories);
    let raw_crop = match &makernote {
        Lookup::Found(makernote) => makernote.raw_crop(src, &standard)?,
        Lookup::Skipped(_) | Lookup::Absent => standard.default_crop,
    };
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
    metadata.xmp = tiff_xmp(src, tree.ifd0(), limits)?;
    metadata.iim = tiff_iim(src, tree.ifd0(), limits)?;
    match &private {
        Lookup::Found(private) => {
            entries.push(Directory::Private, private);
        }
        Lookup::Skipped(skipped) => entries.skip(*skipped),
        Lookup::Absent => {}
    }
    let raw = RawDirectories::new(
        maker(makernote, cipher, private),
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

/// The XMP packet of a TIFF-based file whose IFD0 is `ifd0`: the value of its
/// tag 0x02BC, when that is of type BYTE or UNDEFINED, read and parsed within
/// `limits` ([`embedded_xmp`]). An entry of another type is damage, and so is
/// a value held in the entry itself, of eight bytes at most, too short for a
/// packet: neither gives a packet.
///
/// # Errors
///
/// `Io` when the reader fails.
fn tiff_xmp<R: Read + Seek>(
    src: &mut Source<R>,
    ifd0: &Ifd,
    limits: &Limits,
) -> Result<Option<Xmp>> {
    match ifd0.entry(XMP).and_then(TiffEntry::byte_range) {
        Some(packet) => embedded_xmp(src, packet, limits),
        None => Ok(None),
    }
}

/// The XMP packet a file embeds in the bytes at `packet`: IFD0's tag
/// 0x02BC in a TIFF-based file, the APP1 XMP segment's packet in a JPEG
/// file, the payload of XMP's `uuid` box in a CR3. `None` when the bytes are damage:
///
/// - when they are longer than `limits`' cap on one value
///   ([`Limits::max_value_bytes`]), before anything is read;
/// - when they do not parse as an XMP packet within `limits`
///   ([`Xmp::read`]), whose error says why.
///
/// The packet is read whenever the file is opened, wherever it lies
/// (ADR024). The bytes are read once ([`Source::bytes_once`]). A packet
/// whose blocks the cache still holds from the walk over the directories
/// or the segments costs no read, as almost every measured packet does.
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
/// BYTE or LONG, and is otherwise taken to be absent. So is a value held in the
/// entry itself: one of four bytes or fewer is too short for a dataset, and one of
/// five to eight, in the 64-bit form of TIFF, holds three characters at most.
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

/// Where the bytes of `entry`'s value lie, when it is of type UNDEFINED, BYTE
/// or LONG and is stored out of line, as one longer than eight bytes always
/// is, and one longer than four in the 32-bit form of TIFF. A LONG value's
/// bytes are taken as the file stores them, in either byte order: they are a
/// block of bytes that the writer called numbers.
fn block_range(entry: &TiffEntry) -> Option<Range<u64>> {
    if !matches!(
        entry.field_type(),
        FieldType::Undefined | FieldType::Byte | FieldType::Long
    ) {
        return None;
    }
    let start = entry.value_offset()?;
    Some(start..start.checked_add(entry.value_len())?)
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
/// A TIFF file of the 64-bit form is a DNG's or no format's: the DNG
/// specification allows the form, and no file of another format shows it. No
/// format is asked about one that is no DNG.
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
        Structure::Tiff(tree) if tree.form() == Form::Bits64 && !is_dng(tree) => {
            (None, BIGTIFF_UNCLAIMED)
        }
        Structure::Tiff(tree) => (
            first_claim(&tiff_specs(), src, tree, limits)?,
            TIFF_UNCLAIMED,
        ),
        Structure::Jpeg(segments) => (
            first_claim(&jpeg_specs(), src, segments, limits)?,
            JPEG_UNCLAIMED,
        ),
        Structure::Boxes(boxes) => (
            first_claim(&box_specs(), src, boxes, limits)?,
            BOXES_UNCLAIMED,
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
mod tests;
