// SPDX-License-Identifier: GPL-3.0-or-later

//! The MakerNote readers: one for each camera maker whose MakerNote
//! raw-files reads.
//!
//! A MakerNote is a camera maker's own metadata, the value of the Exif tag
//! MakerNote, in a layout each maker sets. It records what the standard
//! tags lack, such as the point where the camera focused. A reader here
//! serves every format whose files carry its MakerNote: NEF or ARW files,
//! JPEG files, whose Exif segment holds the same MakerNote, and TIFF
//! pictures. It never depends on a format's folder.
//!
//! - [`nikon`] reads Nikon's MakerNote: its small preview, the visible
//!   image size, the focus point, the camera settings and the values older
//!   bodies record only there.
//! - [`sony`] reads Sony's MakerNote: the focus point and the camera
//!   settings.
//! - [`points`] holds the tables of a body's autofocus points, which no
//!   file records.
//!
//! Every maker's reader has the same shape, the trait [`Reader`], so that
//! a format reads any maker's MakerNote in the same steps:
//!
//! - the file's Make chooses the reader ([`Reader::MAKE`]);
//! - the reader's [`lookup`](Reader::lookup) starts from the block as the
//!   Exif IFD records it, a [`MakerNoteBlock`]. It tells its maker's layout
//!   by the block's first bytes. Then it reads the IFD that holds the
//!   maker's tags, inside the block, so that every value read from it lies
//!   inside the MakerNote;
//! - the format asks the MakerNote for the values it adds, told what kind
//!   of [`Picture`] the file holds ([`Reader::metadata`]), for its own
//!   preview ([`Reader::preview_candidate`]) and for its directories in the
//!   raw view ([`Reader::add_entries`]).
//!
//! Nothing the block holds is an error. Damage costs the MakerNote, or
//! the one value it touches, never the file
//! ([`skip_damage`](crate::error::skip_damage)).
//!
//! Every color temperature a MakerNote gives is held to one bound,
//! whatever its maker ([`checked_color_temperature`]).
//!
//! The notes say how each maker lays out its block
//! (`docs/formats/nef/makernote-and-metadata.md`, section 1, and
//! `docs/formats/arw/makernote-and-metadata.md`, section 1).

use std::io::{Read, Seek};
use std::ops::Range;

use crate::containers::tiff::tags::MAKER_NOTE;
use crate::containers::tiff::{Block, Entry, Ifd, Tree, ifd_in};
use crate::entries::{Directory, Entries, Lookup, SkippedDirectory};
use crate::error::{Error, ErrorKind, Result};
use crate::formats::preview_finder::Candidate;
use crate::formats::standard_tags::Standard;
use crate::geometry::Rectangle;
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::metadata::Metadata;

pub(in crate::formats) mod nikon;
pub(in crate::formats) mod points;
pub(in crate::formats) mod sony;

use nikon::cipher::Encryption;

/// A maker's MakerNote, read once per file by that maker's reader: what
/// every format asks of it, in the same words whatever the maker.
///
/// A format reads the MakerNote with [`lookup`](Self::lookup), once for
/// the whole file. Then it asks the MakerNote for the values it adds to
/// the standard tags' ([`metadata`](Self::metadata)), for its own preview
/// ([`preview_candidate`](Self::preview_candidate)) and for its
/// directories in the raw view ([`add_entries`](Self::add_entries)). A
/// maker's reader implements it on the structure it reads the MakerNote
/// into, such as [`nikon::MakerNote`].
pub(in crate::formats) trait Reader: Sized {
    /// The name that the maker's cameras write at the start of IFD0's
    /// Make, compared without regard to case
    /// ([`make_starts_with`](crate::formats::make_starts_with)).
    ///
    /// Make decides which maker's reader reads a file's MakerNote, never
    /// what the MakerNote looks like. Nikon's editing software writes
    /// Nikon-style MakerNotes into the files of other makes, and leaves
    /// their Make as it was. A Sony MakerNote without a header, as an
    /// ARW's is, holds nothing that names Sony.
    const MAKE: &'static [u8];

    /// The MakerNote of the file in `src`, whose IFDs are `tree`, read
    /// within `limits`.
    ///
    /// [`Lookup::Absent`] when the file has no MakerNote of a layout this
    /// reader reads. [`Lookup::Skipped`] when the IFD that holds the
    /// maker's tags does not hold together: the raw view lists it as
    /// skipped.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn lookup<R: Read + Seek>(
        src: &mut Source<R>,
        tree: &Tree,
        limits: &Limits,
    ) -> Result<Lookup<Self>>;

    /// The metadata of the file whose MakerNote this is: what the standard
    /// tags gave, `standard`, with what the MakerNote records that they
    /// lack, read from `src`. `picture` says what kind of picture the file
    /// holds, and `cipher` how the records the MakerNote hides are read
    /// back, as [`cipher`](Self::cipher) found it when the file was opened:
    /// a value read through it needs no second search for Nikon's key.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn metadata<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        standard: Standard,
        picture: Picture,
        cipher: Cipher,
    ) -> Result<Metadata>;

    /// Where the visible image lies in the file's raw data, whose size its
    /// [`metadata`](Self::metadata) gives as the image size: the default
    /// crop `standard` holds, or else one the MakerNote records. The
    /// default is for a MakerNote that records none.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn raw_crop<R: Read + Seek>(
        &self,
        _src: &mut Source<R>,
        standard: &Standard,
    ) -> Result<Option<Rectangle>> {
        Ok(standard.default_crop)
    }

    /// Where the MakerNote's own preview is, as a candidate for the shared
    /// finder. `None`, the default, for a MakerNote that holds no preview
    /// of its own.
    fn preview_candidate(&self) -> Option<Candidate> {
        None
    }

    /// Adds the MakerNote's directories to `entries`, the MakerNote IFD
    /// first.
    fn add_entries(&self, entries: &mut Entries);

    /// How the records this MakerNote's maker enciphers are read back,
    /// with what the file gives to decipher them: Nikon's key, read from
    /// `src` and from `standard`, the metadata of the standard tags. Read
    /// once, when the file is opened, for the raw view's second read
    /// ([`Cipher::decipher`]).
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn cipher<R: Read + Seek>(&self, src: &mut Source<R>, standard: &Metadata) -> Result<Cipher>;
}

/// Adds to `entries` what the MakerNote that `M` looked up gives the raw
/// view: its directories ([`Reader::add_entries`]), or the MakerNote IFD
/// listed as skipped in their place. A file without a MakerNote adds
/// nothing.
pub(in crate::formats) fn add_entries_of<M: Reader>(makernote: &Lookup<M>, entries: &mut Entries) {
    match makernote {
        Lookup::Found(makernote) => makernote.add_entries(entries),
        Lookup::Skipped(skipped) => entries.skip(*skipped),
        Lookup::Absent => {}
    }
}

/// What a file's picture is, as the format that read the MakerNote knows
/// it. A reader that places a focus point on a crop needs to know whether
/// the file has pixels of its own to place it on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) enum Picture {
    /// A raw file's, such as a NEF's: the picture is a part of the stored
    /// raw data, which the MakerNote may locate. A raw file has no pixels
    /// of its own, so a crop that the MakerNote does not locate is read as
    /// recorded (ADR012).
    Raw,
    /// A picture file's, a JPEG's or a TIFF picture's: the picture is the
    /// file's own pixels, rendered by the camera or an editor, of the size
    /// the file describes, which the metadata's image size already holds. A
    /// crop that the MakerNote does not locate is placed on those pixels
    /// (ADR015).
    Rendered,
}

/// How the records that a file's MakerNote hides are read back: whose
/// cipher they are in, and what the file gives to decipher them.
///
/// A file's handle keeps it from when the file is opened, so that the raw
/// view's second read
/// ([`CameraFile::read_deciphered_value`](crate::CameraFile::read_deciphered_value))
/// reads only the record. Sony's cipher has no key; Nikon's key is found
/// once, from the file, as it is opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Cipher {
    /// No MakerNote raw-files reads, or a Nikon MakerNote of the
    /// short-header layout, whose tags are numbered in a scheme of their
    /// own: none of its entries is a hidden record.
    #[default]
    None,
    /// Sony's substitution cipher ([`sony::cipher`]).
    Sony,
    /// Nikon's stream cipher, with the file's key; `None` when the file
    /// gives no key ([`nikon::cipher`]).
    Nikon(Option<nikon::cipher::Key>),
}

impl Cipher {
    /// Whether the MakerNote entry of tag `tag` may be a record this
    /// cipher hides: one of Sony's enciphered records, or one of Nikon's
    /// three, whose version says whether it is encrypted.
    pub(crate) fn hides(self, tag: u16) -> bool {
        match self {
            Self::None => false,
            Self::Sony => sony::cipher::is_enciphered(tag),
            Self::Nikon(_) => nikon::cipher::is_record(tag),
        }
    }

    /// Deciphers `record`, the value of the MakerNote entry of tag `tag`,
    /// in place. `true` when it was deciphered, which leaves a Nikon
    /// record that ends before its encryption starts as it is; `false`
    /// when it was not hidden, at a plain version of Nikon's, or under a
    /// tag this cipher hides nothing in.
    ///
    /// # Errors
    ///
    /// `Unsupported` when the record is Nikon's at a version whose
    /// encryption is not known, or at an encrypted version in a file that
    /// gives no key. `record` is then left as it was.
    pub(crate) fn decipher(self, tag: u16, record: &mut [u8]) -> Result<bool> {
        match self {
            Self::None => Ok(false),
            Self::Sony => {
                if !sony::cipher::is_enciphered(tag) {
                    return Ok(false);
                }
                sony::cipher::decipher(record);
                Ok(true)
            }
            Self::Nikon(key) => match nikon::cipher::encryption(tag, record) {
                None | Some(Encryption::Plain) => Ok(false),
                Some(Encryption::Unknown) => Err(Error::unsupported(
                    "the record's version is not one whose encryption raw-files knows",
                )),
                Some(Encryption::From(start)) => {
                    let Some(key) = key else {
                        return Err(Error::unsupported(
                            "the file gives no key to decrypt the record",
                        ));
                    };
                    key.apply(record, start);
                    Ok(true)
                }
            },
        }
    }
}

/// Deciphers `data` by each maker's cipher, as the fuzz target of the
/// ciphers does: whole as a Sony record ([`sony::cipher::fuzz`]), and
/// split into a Nikon file's clues and records
/// ([`nikon::cipher::fuzz`]).
#[cfg(any(test, fuzzing))]
pub(crate) fn fuzz_ciphers(data: &[u8]) {
    sony::cipher::fuzz(data);
    nikon::cipher::fuzz(data);
}

/// Reads `data` as the fuzz target of Nikon's plain record of menu
/// settings does: a byte that picks the body and the byte order, then the
/// record ([`nikon::fuzz_menu_settings`]).
#[cfg(any(test, fuzzing))]
pub(crate) fn fuzz_menu_settings(data: &[u8]) {
    nikon::fuzz_menu_settings(data);
}

/// Reads `data` as the fuzz target of a Z body's menu block does: a byte
/// that picks the layout and the plain values the file records, seven
/// bytes of plain values, then the decrypted block
/// ([`nikon::fuzz_menu_block`]).
#[cfg(any(test, fuzzing))]
pub(crate) fn fuzz_menu_block(data: &[u8]) {
    nikon::fuzz_menu_block(data);
}

/// A MakerNote's block as the Exif IFD records it: where the block's bytes
/// lie, and the Exif IFD whose MakerNote it is.
///
/// A layout with a TIFF header of its own, such as Nikon's embedded
/// layout, takes only where the bytes lie ([`range`](Self::range)), and
/// reads its IFD from that header. A layout whose offsets count from the
/// header of the TIFF structure that holds the MakerNote, as Sony's and
/// Nikon's headerless layout do, reads its IFD through the block
/// ([`ifd_at`](Self::ifd_at)).
#[derive(Debug)]
struct MakerNoteBlock<'a> {
    /// The Exif IFD whose MakerNote entry holds the block. Its base is the
    /// header of the TIFF structure that holds the MakerNote: the start of
    /// a RAW file, or the TIFF header inside a JPEG file's Exif segment.
    /// Its byte order is that structure's.
    exif: &'a Ifd,
    /// Where the block's bytes lie in the file: the MakerNote entry's
    /// value. It lies inside the file, and its end is not before its start.
    range: Range<u64>,
}

impl<'a> MakerNoteBlock<'a> {
    /// The MakerNote's block of the file whose IFDs are `tree`. `None` when
    /// the file has no Exif IFD or no MakerNote, or when the MakerNote is
    /// not bytes stored out of line ([`Entry::byte_range`]).
    fn find(tree: &'a Tree) -> Option<Self> {
        let exif = tree.exif()?;
        let range = exif.entry(MAKER_NOTE).and_then(Entry::byte_range)?;
        Some(Self { exif, range })
    }

    /// Where the block's bytes lie in the file.
    fn range(&self) -> &Range<u64> {
        &self.range
    }

    /// The byte order of the TIFF structure that holds the MakerNote, the
    /// Exif IFD's: the order [`ifd_at`](Self::ifd_at) reads a layout's
    /// numbers in.
    fn order(&self) -> ByteOrder {
        self.exif.order()
    }

    /// The block's first `max` bytes, or all of them when the block is
    /// shorter: where a reader looks for its maker's header, never past the
    /// block's end.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn first_bytes<R: Read + Seek>(&self, src: &mut Source<R>, max: u64) -> Result<Vec<u8>> {
        let len = self.range.end.saturating_sub(self.range.start);
        src.bytes(self.range.start, len.min(max))
    }

    /// The IFD `skip` bytes into the block, read within `limits` as the
    /// structure that holds the MakerNote reads its own IFDs. Its offsets
    /// count from that structure's header, and its numbers are in that
    /// structure's byte order, both the Exif IFD's.
    ///
    /// The IFD is read inside the block ([`ifd_in`]), so every value read
    /// from it lies inside the MakerNote. In its place, the kind of what
    /// refused it: `Malformed` when no offset counted from that header
    /// reaches the IFD ([`ifd_offset`]), or when the IFD does not hold
    /// together inside the block; `LimitExceeded` when a cap of `limits`
    /// refuses it.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn ifd_at<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        skip: u64,
        limits: &Limits,
    ) -> Result<std::result::Result<Ifd, ErrorKind>> {
        let base = self.exif.block().base();
        let Some(offset) = ifd_offset(base, self.range.start, skip) else {
            return Ok(Err(ErrorKind::Malformed));
        };
        let block = Block::new(base, self.range.clone());
        ifd_in(src, &block, offset.into(), self.order(), limits)
    }

    /// The MakerNote IFD `skip` bytes into the block, as [`ifd_at`]
    /// reads it, or the directory the raw view lists as skipped in its
    /// place: held by the Exif IFD's MakerNote entry, at the position of
    /// the IFD in the file.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    ///
    /// [`ifd_at`]: Self::ifd_at
    fn makernote_ifd_at<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        skip: u64,
        limits: &Limits,
    ) -> Result<Lookup<Ifd>> {
        let found = self.ifd_at(src, skip, limits)?;
        Ok(self.looked(found, self.range.start.checked_add(skip)))
    }

    /// `found`, the MakerNote IFD read at position `at` in the file, or the
    /// directory the raw view lists as skipped in its place.
    fn looked(&self, found: std::result::Result<Ifd, ErrorKind>, at: Option<u64>) -> Lookup<Ifd> {
        match found {
            Ok(ifd) => Lookup::Found(ifd),
            Err(kind) => Lookup::Skipped(SkippedDirectory::new(
                Directory::Exif,
                Some(MAKER_NOTE),
                at,
                kind,
            )),
        }
    }
}

/// The offset of an IFD `skip` bytes into a MakerNote that starts at
/// `start`, as a TIFF offset is written: counted from `base`, the header of
/// the structure that holds the MakerNote. `None` when the IFD lies before
/// the base, or more than the 32-bit range past it.
///
/// No offset in the structure counts back from its header, so an IFD
/// before the header is one no offset could reach. The Exif IFD's entry
/// counts from the same base, so a MakerNote never starts before it: that
/// check only keeps the subtraction from wrapping.
fn ifd_offset(base: u64, start: u64, skip: u64) -> Option<u32> {
    start
        .checked_add(skip)
        .and_then(|at| at.checked_sub(base))
        .and_then(|offset| u32::try_from(offset).ok())
}

/// The highest color temperature, in kelvin, that a MakerNote's value
/// gives: 99,999 K, the largest number of five digits. It is the most a
/// Nikon white balance text may hold for a chosen color temperature
/// ([`nikon`]'s `MAX_KELVIN_DIGITS`).
const MAX_COLOR_TEMPERATURE: u32 = 99_999;

/// `kelvin`, a color temperature a MakerNote records, when it is from 1 to
/// [`MAX_COLOR_TEMPERATURE`]. 0, which a maker writes where it records no
/// temperature, gives `None`. So does a number past the bound, which is no
/// temperature a camera is set to.
fn checked_color_temperature(kelvin: u32) -> Option<u32> {
    (1..=MAX_COLOR_TEMPERATURE)
        .contains(&kelvin)
        .then_some(kelvin)
}

#[cfg(test)]
mod tests;
