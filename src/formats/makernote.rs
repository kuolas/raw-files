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
        ifd_in(src, &block, offset, self.order(), limits)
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
mod tests {
    use super::*;
    use crate::containers::tiff::walk;
    use crate::formats::testing::{Src, byte_order};
    use crate::tiff_builder::{
        ASCII, Built, IfdId, ORDERS, Order, RawValue, TiffBuilder, UNDEFINED,
    };
    use std::io::Cursor;

    // Tags that mean nothing here, for entries the tests read back by tag.
    const FIRST: u16 = 0x0101;
    const SECOND: u16 = 0x0102;

    /// The four SHORTs of the MakerNote IFD's second entry, stored out of
    /// line, so that reading them back takes an offset counted from the
    /// right base.
    const SHORTS: [u16; 4] = [10, 20, 30, 40];

    /// A header of 12 bytes before a MakerNote IFD, as Sony's `SONY DSC`
    /// header is.
    const HEADER: &[u8; 12] = b"SONY DSC \0\0\0";

    /// Where the tests of a TIFF structure inside a larger file place its
    /// header, as a JPEG file holds the structure of its Exif segment.
    const POS: u64 = 1000;

    /// A TIFF structure in byte order `order`, as a builder: IFD0 points at
    /// an Exif IFD, which holds ExifVersion; and the Exif IFD.
    fn structure(order: Order) -> (TiffBuilder, IfdId) {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = builder.ifd();
        let exif = builder.ifd();
        builder.exif(ifd0, exif);
        builder.undefined(exif, 0x9000, b"0231");
        (builder, exif)
    }

    /// A TIFF structure in byte order `order` whose MakerNote is an IFD
    /// after `prefix`, holding a SHORT under [`FIRST`], which the entry
    /// holds, and [`SHORTS`] under [`SECOND`]; the structure, and the
    /// MakerNote IFD.
    fn with_makernote(order: Order, prefix: &[u8]) -> (Built, IfdId) {
        let (mut builder, exif) = structure(order);
        let makernote = builder.ifd();
        builder
            .prefix(makernote, prefix)
            .short(makernote, FIRST, &[7])
            .short(makernote, SECOND, &SHORTS);
        builder.undefined_ifd(exif, MAKER_NOTE, makernote);
        (builder.build(), makernote)
    }

    /// The structure `bytes` at position `pos` of a larger file, after
    /// `pos` NULs, read into a source and walked with its header at `pos`
    /// as the base and the bytes from there as the bounds, as a JPEG
    /// file's Exif segment is.
    fn opened_at(bytes: &[u8], pos: u64) -> (Src, Tree) {
        let mut file = vec![0; usize::try_from(pos).unwrap()];
        file.extend_from_slice(bytes);
        let mut src = Source::new(Cursor::new(file)).unwrap();
        let block = Block::new(pos, pos..src.len());
        let tree = walk(&mut src, &block, &Limits::default()).unwrap();
        (src, tree)
    }

    #[test]
    fn the_block_is_the_value_of_the_exif_ifds_makernote() {
        for order in ORDERS {
            for pos in [0, POS] {
                let (built, ifd) = with_makernote(order, HEADER);
                let (mut src, tree) = opened_at(&built.bytes, pos);
                let block = MakerNoteBlock::find(&tree).expect("a block");
                let range = built.ifd_block(ifd);
                let label = format!("{order:?}, {pos}");
                assert_eq!(
                    block.range(),
                    &(pos + range.start..pos + range.end),
                    "{label}"
                );
                assert!(std::ptr::eq(block.exif, tree.exif().unwrap()), "{label}");
                assert_eq!(block.first_bytes(&mut src, 12).unwrap(), HEADER, "{label}");
                assert_eq!(block.first_bytes(&mut src, 4).unwrap(), b"SONY");
            }
        }
    }

    #[test]
    fn the_first_bytes_stop_at_the_blocks_end() {
        for order in ORDERS {
            let (mut builder, exif) = structure(order);
            let blob = builder.blob(b"12345");
            builder.undefined_blob(exif, MAKER_NOTE, blob);
            let (mut src, tree) = opened_at(&builder.build().bytes, 0);
            let block = MakerNoteBlock::find(&tree).expect("a block");
            assert_eq!(block.first_bytes(&mut src, 12).unwrap(), b"12345");
            assert_eq!(block.first_bytes(&mut src, 5).unwrap(), b"12345");
            assert_eq!(block.first_bytes(&mut src, 0).unwrap(), b"");
        }
    }

    #[test]
    fn a_file_without_a_makernote_of_bytes_has_no_block() {
        for order in ORDERS {
            // No Exif IFD, a MakerNote in IFD0 instead.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let blob = builder.blob(b"12345");
            builder.undefined_blob(ifd0, MAKER_NOTE, blob);
            let (_, tree) = opened_at(&builder.build().bytes, 0);
            assert!(MakerNoteBlock::find(&tree).is_none(), "{order:?}");

            // An Exif IFD without a MakerNote.
            let (builder, _) = structure(order);
            let (_, tree) = opened_at(&builder.build().bytes, 0);
            assert!(MakerNoteBlock::find(&tree).is_none(), "{order:?}");

            // A MakerNote of text, and one held in its entry: entries the
            // walk keeps, but whose values are not bytes stored out of line.
            // Offsets written into entries move nothing, so a copy with a
            // stand-in one gives where the text lies.
            let (mut text, exif) = structure(order);
            let blob = text.blob(b"12345");
            let mut probe = text.clone();
            probe.raw(exif, MAKER_NOTE, ASCII, 5, RawValue::Offset(0));
            let at = u32::try_from(probe.build().blob_offset(blob)).unwrap();
            text.raw(exif, MAKER_NOTE, ASCII, 5, RawValue::Offset(at));
            let (mut inline, exif) = structure(order);
            inline.undefined(exif, MAKER_NOTE, b"1234");
            for builder in [text, inline] {
                let (_, tree) = opened_at(&builder.build().bytes, 0);
                let entry = tree.exif().and_then(|exif| exif.entry(MAKER_NOTE));
                assert!(entry.is_some(), "{order:?}");
                assert!(MakerNoteBlock::find(&tree).is_none(), "{order:?}");
            }
        }
    }

    #[test]
    fn the_ifd_counts_from_the_structures_header_in_its_byte_order() {
        // The base at the start of the file and further in, the IFD at the
        // block's start and 12 bytes in. Counted from anywhere but the
        // structure's header, the offset of SHORTS would miss them.
        for order in ORDERS {
            for pos in [0, POS] {
                for prefix in [&b""[..], HEADER] {
                    let (built, ifd) = with_makernote(order, prefix);
                    let (mut src, tree) = opened_at(&built.bytes, pos);
                    let block = MakerNoteBlock::find(&tree).expect("a block");
                    let skip = u64::try_from(prefix.len()).unwrap();
                    let limits = Limits::default();
                    let found = block.ifd_at(&mut src, skip, &limits).unwrap().ok();
                    let found = found.expect("an IFD");
                    let label = format!("{order:?}, {pos}, {skip}");
                    let range = built.ifd_block(ifd);
                    assert_eq!(found.offset(), pos + built.ifd_offset(ifd), "{label}");
                    assert_eq!(found.block().base(), pos, "{label}");
                    assert_eq!(
                        found.block().bounds(),
                        &(pos + range.start..pos + range.end),
                        "{label}"
                    );
                    assert_eq!(found.order(), byte_order(order), "{label}");
                    assert_eq!(found.invalid_entries(), 0, "{label}");
                    assert_eq!(found.u32(&mut src, FIRST).unwrap(), Some(7), "{label}");
                    assert_eq!(
                        found.u32s(&mut src, SECOND).unwrap(),
                        Some(SHORTS.map(u32::from).to_vec()),
                        "{label}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_ifd_that_does_not_hold_together_inside_the_block_gives_none() {
        for order in ORDERS {
            // Two entries whose values the entries hold: the table ends
            // 2 + 24 bytes into the IFD. The file goes on past it, so only
            // the block's end can cut it.
            let (mut builder, exif) = structure(order);
            let ifd = builder.ifd();
            builder.short(ifd, FIRST, &[7]).long(ifd, SECOND, &[8]);
            let mut probe = builder.clone();
            probe.raw(exif, MAKER_NOTE, UNDEFINED, 0, RawValue::Offset(0));
            let at = u32::try_from(probe.build().ifd_offset(ifd)).unwrap();
            let table = 2 + 24;
            let declared = |len: u32| {
                let mut builder = builder.clone();
                builder.raw(exif, MAKER_NOTE, UNDEFINED, len, RawValue::Offset(at));
                opened_at(&builder.build().bytes, 0)
            };
            let limits = Limits::default();

            // The block ends one byte before the table does.
            let (mut src, tree) = declared(table - 1);
            let block = MakerNoteBlock::find(&tree).expect("a block");
            let found = block.ifd_at(&mut src, 0, &limits).unwrap().ok();
            assert!(found.is_none(), "{order:?}");

            // The control: a block that ends with the table gives the IFD,
            // unless it holds more entries than the limits allow.
            let (mut src, tree) = declared(table);
            let block = MakerNoteBlock::find(&tree).expect("a block");
            let found = block.ifd_at(&mut src, 0, &limits).unwrap().ok();
            let found = found.expect("an IFD");
            assert_eq!(found.u32(&mut src, SECOND).unwrap(), Some(8), "{order:?}");
            let limits = Limits::default().with_max_ifd_entries(1);
            let found = block.ifd_at(&mut src, 0, &limits).unwrap().ok();
            assert!(found.is_none(), "{order:?}");
        }
    }

    #[test]
    fn a_makernote_ifd_before_the_base_has_no_offset() {
        // An offset as a TIFF offset is written, counted from the base.
        assert_eq!(ifd_offset(0, 600, 12), Some(612));
        assert_eq!(ifd_offset(1000, 1000, 0), Some(0));
        assert_eq!(ifd_offset(1000, 1600, 12), Some(612));
        // The IFD before the base, whether its block starts there or only
        // the header before it does.
        assert_eq!(ifd_offset(1000, 900, 0), None);
        assert_eq!(ifd_offset(1000, 988, 11), None);
        assert_eq!(ifd_offset(1000, 988, 12), Some(0));
        // The IFD past the 32-bit range from the base, and past the largest
        // position.
        let top = 1000 + u64::from(u32::MAX);
        assert_eq!(ifd_offset(1000, top, 0), Some(u32::MAX));
        assert_eq!(ifd_offset(1000, top, 1), None);
        assert_eq!(ifd_offset(0, u64::MAX, 12), None);
    }
}
