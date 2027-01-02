// SPDX-License-Identifier: GPL-3.0-or-later

//! The MakerNote readers: one for each camera maker whose MakerNote
//! raw-files reads.
//!
//! A MakerNote is a camera maker's own metadata, the value of the Exif tag
//! MakerNote, in a layout each maker sets. It records what the standard
//! tags lack, such as the point where the camera focused. A reader here
//! serves every format whose files carry its MakerNote: NEF, ARW, CR2 or CR3
//! files, JPEG files, whose Exif segment holds the same MakerNote, TIFF
//! pictures, and DNG files made from a raw file. It never depends on a format's
//! folder.
//!
//! - [`nikon`] reads Nikon's MakerNote: its small preview, the visible
//!   image size, the focus point, the camera settings and the values older
//!   bodies record only there.
//! - [`sony`] reads Sony's MakerNote: the focus point and the camera
//!   settings.
//! - [`canon`] reads Canon's MakerNote: the camera, the lens, the camera
//!   settings, how the camera processed the picture and the camera's state.
//! - [`points`] holds the tables of a body's autofocus points, which no
//!   file records.
//!
//! Every maker's reader has the same shape, the trait [`Reader`], so that
//! a format reads any maker's MakerNote in the same steps:
//!
//! - the file's Make chooses the reader ([`Reader::MAKE`]). A NEF or an ARW
//!   is claimed by it, so its reader is known. Any other file's is found in a
//!   list ([`lookup_by_make`]). A CR2 is Canon's by its header, whatever its
//!   Make. A CR3 is by its brand, and has its MakerNote in a box, so its reader
//!   asks [`canon`] itself;
//! - the reader's [`lookup`](Reader::lookup) starts from the MakerNote's
//!   block, a [`MakerNoteBlock`], as the Exif IFD records it or as a converter
//!   moved it into a DNG. It tells its maker's layout
//!   by the block's first bytes, where the maker has more than one. Then it reads the IFD that holds the
//!   maker's tags, inside the block, so that every value read from it lies
//!   inside the MakerNote;
//! - the format asks the MakerNote for the values it adds, told what kind
//!   of [`Picture`] the file holds ([`Reader::metadata`]), for its own
//!   preview ([`Reader::preview_candidate`]) and for its directories in the
//!   raw view ([`Reader::add_entries`]).
//!
//! Nothing the block holds is an error. Damage costs the MakerNote, or
//! the one value it touches, never the file
//! ([`skip_damage`]).
//!
//! Every color temperature a MakerNote gives is held to one bound,
//! whatever its maker ([`checked_color_temperature`]). The offset from UTC of
//! the camera's clock fills the times that Exif leaves without one in one way
//! too ([`fill_missing_offset`]).
//!
//! The notes say how each maker lays out its block
//! (`docs/formats/nef/makernote-and-metadata.md`, section 1,
//! `docs/formats/arw/makernote-and-metadata.md`, section 1, and
//! `docs/formats/cr3/makernote-and-metadata.md`, section 7).

use std::io::{Read, Seek};
use std::ops::Range;

use crate::containers::tiff::tags::{DNG_PRIVATE_DATA, MAKER_NOTE};
use crate::containers::tiff::{Block, Entry, Ifd, Tree, ifd_in};
use crate::entries::{Directory, Entries, Lookup, SkippedDirectory};
use crate::error::{Error, ErrorKind, Result, skip_damage};
use crate::formats::make_starts_with;
use crate::formats::preview_finder::Candidate;
use crate::formats::standard_tags::Standard;
use crate::geometry::Rectangle;
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;
use crate::metadata::Metadata;

pub(in crate::formats) mod canon;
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
    /// ([`make_starts_with`]).
    ///
    /// Make decides which maker's reader reads a file's MakerNote, never
    /// what the MakerNote looks like. Nikon's editing software writes
    /// Nikon-style MakerNotes into the files of other makes, and leaves
    /// their Make as it was. A Sony MakerNote without a header, as an
    /// ARW's is, holds nothing that names Sony.
    const MAKE: &'static [u8];

    /// The MakerNote of the file in `src` whose bytes are `block`, read
    /// within `limits`.
    ///
    /// [`Lookup::Absent`] when the block is of no layout this reader
    /// reads. [`Lookup::Skipped`] when the IFD that holds the
    /// maker's tags does not hold together: the raw view lists it as
    /// skipped.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn lookup<R: Read + Seek>(
        src: &mut Source<R>,
        block: &MakerNoteBlock,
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

/// The MakerNote that the Exif IFD of `tree` records, looked up by the reader
/// `M` within `limits` ([`MakerNoteBlock::find`], [`Reader::lookup`]).
/// [`Lookup::Absent`] when the Exif IFD records none.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn lookup<M: Reader, R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
) -> Result<Lookup<M>> {
    match MakerNoteBlock::find(tree) {
        Some(block) => M::lookup(src, &block, limits),
        None => Ok(Lookup::Absent),
    }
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

/// A MakerNote whose maker shows only in the file's Make, read once by that
/// maker's reader, which every use of it starts from: the MakerNote readers'
/// trait ([`Reader`]), for the one source type `R`. It lets a format hold any
/// maker's MakerNote as one value: a picture file's, and that of a DNG made
/// from a raw file. `Reader` itself cannot be held so, since its methods are
/// generic over the source.
pub(in crate::formats) trait MakerNote<R> {
    /// `standard`, with the values the MakerNote adds, read from `src` by
    /// its maker's reader for the kind of picture that `picture` says, with
    /// the records it hides read back by `cipher` ([`Reader::metadata`]).
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn metadata(
        &self,
        src: &mut Source<R>,
        standard: Standard,
        picture: Picture,
        cipher: Cipher,
    ) -> Result<Metadata>;

    /// Where the MakerNote's preview is, as a candidate for the shared
    /// finder ([`Reader::preview_candidate`]).
    fn preview_candidate(&self) -> Option<Candidate>;

    /// Adds the MakerNote's directories to `entries`
    /// ([`Reader::add_entries`]).
    fn add_entries(&self, entries: &mut Entries);

    /// How the records the MakerNote hides are read back, with what the
    /// file gives to decipher them, read from `src` and from `standard`
    /// ([`Reader::cipher`]).
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn cipher(&self, src: &mut Source<R>, standard: &Metadata) -> Result<Cipher>;
}

impl<M: Reader, R: Read + Seek> MakerNote<R> for M {
    fn metadata(
        &self,
        src: &mut Source<R>,
        standard: Standard,
        picture: Picture,
        cipher: Cipher,
    ) -> Result<Metadata> {
        Reader::metadata(self, src, standard, picture, cipher)
    }

    fn preview_candidate(&self) -> Option<Candidate> {
        Reader::preview_candidate(self)
    }

    fn add_entries(&self, entries: &mut Entries) {
        Reader::add_entries(self, entries);
    }

    fn cipher(&self, src: &mut Source<R>, standard: &Metadata) -> Result<Cipher> {
        Reader::cipher(self, src, standard)
    }
}

/// A maker of the list of [`makers`]: the name its Make
/// starts with, and how its reader looks the MakerNote up.
struct Maker<R> {
    /// The name the maker's Make starts with ([`Reader::MAKE`]).
    make: &'static [u8],
    /// The maker's reader's [`Reader::lookup`], giving a [`MakerNote`].
    lookup: ReadMakerNote<R>,
}

/// How a maker's reader looks up a MakerNote, as [`Reader::lookup`] does.
type ReadMakerNote<R> =
    fn(&mut Source<R>, &MakerNoteBlock, &Limits) -> Result<Lookup<Box<dyn MakerNote<R>>>>;

impl<R: Read + Seek> Maker<R> {
    /// The maker whose MakerNote `M` reads.
    fn read_by<M: Reader + 'static>() -> Self {
        Self {
            make: M::MAKE,
            lookup: |src, block, limits| {
                Ok(M::lookup(src, block, limits)?
                    .map(|makernote| Box::new(makernote) as Box<dyn MakerNote<R>>))
            },
        }
    }
}

/// Every maker whose MakerNote is read by the Make alone, one line each.
/// IFD0's Make is compared with each maker's name in this order, as the
/// raw formats' claims compare it ([`make_starts_with`]). No Make starts
/// with two of their names, so the order does not matter.
///
/// The test of Sony's Make is the ARW claim's first. The claim's second
/// test, a Hasselblad Make with Sony's private pointer, is a raw file's
/// structure, which a picture file and a DNG lack.
fn makers<R: Read + Seek>() -> [Maker<R>; 3] {
    [
        Maker::read_by::<nikon::MakerNote>(),
        Maker::read_by::<sony::MakerNote>(),
        Maker::read_by::<canon::MakerNote>(),
    ]
}

/// The maker that the IFD0 of `tree` names in its Make ([`makers`]).
/// `None` for any other Make, or none.
///
/// # Errors
///
/// As for [`make_starts_with`].
fn maker<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<Option<Maker<R>>> {
    for maker in makers() {
        if make_starts_with(src, tree, maker.make)? {
            return Ok(Some(maker));
        }
    }
    Ok(None)
}

/// The MakerNote of the file in `src`, whose TIFF structure is `tree`, read
/// within `limits` by the reader of the maker that IFD0's Make names
/// ([`maker`]). Make decides, as in a raw file ([`Reader::MAKE`]). `find` gives
/// the MakerNote's block, and is asked only once the maker is known.
///
/// [`Lookup::Absent`] when there is no block, and under any other Make: no other
/// maker's MakerNote is read. A Make that cannot be read is taken for another
/// maker's, so that it costs only the MakerNote. [`Lookup::Skipped`] when the
/// maker's reader lists its IFD as skipped.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn lookup_by_make<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
    find: impl FnOnce(&mut Source<R>) -> Result<Option<MakerNoteBlock>>,
) -> Result<Lookup<Box<dyn MakerNote<R>>>> {
    let Some(maker) = skip_damage(maker(src, tree))?.flatten() else {
        return Ok(Lookup::Absent);
    };
    match find(src)? {
        Some(block) => (maker.lookup)(src, &block, limits),
        None => Ok(Lookup::Absent),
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
    /// A DNG's that a converter made from a raw file, whose MakerNote it kept.
    /// What the MakerNote says is read as in that raw file, so a code that means
    /// something else there than in a picture file means what it does there. How
    /// the raw data is compressed and how large the picture is are the DNG's own
    /// to say, since the converter may have changed both (ADR011).
    Converted,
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
    /// No MakerNote raw-files reads, or one that hides no record: Canon's,
    /// or a Nikon MakerNote of the short-header layout, whose tags are numbered
    /// in a scheme of their own.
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

/// Reads `data` as the fuzz target of Canon's MakerNote does: as a directory
/// of Canon's tags ([`canon::fuzz`]).
#[cfg(any(test, fuzzing))]
pub(crate) fn fuzz_canon_makernote(data: &[u8]) -> Option<Metadata> {
    canon::fuzz(data)
}

/// A MakerNote's block: where its bytes lie in the file, where its offsets
/// count from, and what led to it.
///
/// A layout with a TIFF header of its own, such as Nikon's embedded
/// layout, takes only where the bytes lie ([`range`](Self::range)), and
/// reads its IFD from that header. A layout whose offsets count from the
/// header of the TIFF structure that holds the MakerNote, as Sony's, Canon's and
/// Nikon's headerless layout do, reads its IFD through the block
/// ([`ifd_at`](Self::ifd_at)).
#[derive(Debug)]
pub(in crate::formats) struct MakerNoteBlock {
    /// The bytes, and where their offsets count from. The bounds lie inside
    /// the file, and their end is not before their start.
    block: Block,
    /// The byte order of the TIFF structure the camera wrote the MakerNote
    /// in.
    order: ByteOrder,
    /// The directory and the tag of the entry that holds the MakerNote.
    link: (Directory, u16),
}

impl MakerNoteBlock {
    /// The MakerNote's block of the file whose IFDs are `tree`, as its Exif
    /// IFD records it. `None` when the file has no Exif IFD or no MakerNote,
    /// or when the MakerNote is not bytes stored out of line
    /// ([`Entry::byte_range`]).
    ///
    /// Its offsets count from the Exif IFD's base, the header of the TIFF
    /// structure that holds the MakerNote: the start of a RAW file, or the
    /// TIFF header inside a JPEG file's Exif segment. Its byte order is that
    /// structure's.
    pub(in crate::formats) fn find(tree: &Tree) -> Option<Self> {
        let exif = tree.exif()?;
        let range = exif.entry(MAKER_NOTE).and_then(Entry::byte_range)?;
        Some(Self {
            block: Block::new(exif.block().base(), range),
            order: exif.order(),
            link: (Directory::Exif, MAKER_NOTE),
        })
    }

    /// The block of a MakerNote that a converter moved out of a raw file and
    /// into the DNGPrivateData of IFD0, where its bytes are now `range`. It
    /// began at the offset `first` of the raw file, whose byte order was
    /// `order`.
    pub(in crate::formats) fn converted(range: Range<u64>, first: u32, order: ByteOrder) -> Self {
        Self {
            block: Block::moved(first.into(), range),
            order,
            link: (Directory::Ifd(0), DNG_PRIVATE_DATA),
        }
    }

    /// Where the block's bytes lie in the file.
    pub(in crate::formats) fn range(&self) -> &Range<u64> {
        self.block.bounds()
    }

    /// The byte order of the TIFF structure the camera wrote the MakerNote
    /// in: the order [`ifd_at`](Self::ifd_at) reads a layout's numbers in.
    pub(in crate::formats) fn order(&self) -> ByteOrder {
        self.order
    }

    /// The offset at which the block began in the file it was written in.
    #[cfg(test)]
    pub(in crate::formats) fn first(&self) -> u64 {
        self.block.offset_of(self.range().start).unwrap()
    }

    /// The block's first `max` bytes, or all of them when the block is
    /// shorter: where a reader looks for its maker's header, never past the
    /// block's end.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn first_bytes<R: Read + Seek>(&self, src: &mut Source<R>, max: u64) -> Result<Vec<u8>> {
        let range = self.range();
        let len = range.end.saturating_sub(range.start);
        src.bytes(range.start, len.min(max))
    }

    /// The IFD `skip` bytes into the block, read within `limits` as the
    /// structure that held the MakerNote reads its own IFDs: its offsets
    /// count from that structure's header, and its numbers are in that
    /// structure's byte order.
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
        let Some(offset) = ifd_offset(&self.block, skip) else {
            return Ok(Err(ErrorKind::Malformed));
        };
        ifd_in(src, &self.block, offset.into(), self.order, limits)
    }

    /// The MakerNote IFD `skip` bytes into the block, as [`ifd_at`]
    /// reads it, or the directory the raw view lists as skipped in its
    /// place: held by the entry that led to the MakerNote, at the position of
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
        Ok(self.looked(found, self.range().start.checked_add(skip)))
    }

    /// `found`, the MakerNote IFD read at position `at` in the file, or the
    /// directory the raw view lists as skipped in its place.
    fn looked(&self, found: std::result::Result<Ifd, ErrorKind>, at: Option<u64>) -> Lookup<Ifd> {
        let (directory, tag) = self.link;
        match found {
            Ok(ifd) => Lookup::Found(ifd),
            Err(kind) => Lookup::Skipped(SkippedDirectory::new(directory, Some(tag), at, kind)),
        }
    }
}

/// The offset of an IFD `skip` bytes into the MakerNote whose block is
/// `block`, as a TIFF offset of 32 bits is written ([`Block::offset_of`]).
/// `None` when the IFD lies before the header its offsets count from, or more
/// than the 32-bit range past it.
///
/// No offset in the structure counts back from its header, so an IFD
/// before the header is one no offset could reach. The Exif IFD's entry
/// counts from the same base, so a MakerNote never starts before it.
fn ifd_offset(block: &Block, skip: u64) -> Option<u32> {
    let at = block.bounds().start.checked_add(skip)?;
    u32::try_from(block.offset_of(at)?).ok()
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

/// Gives `offset`, the offset from UTC that a MakerNote records for the camera's
/// clock, in minutes east of UTC, to the times of `metadata` that the standard tags
/// gave without one: the capture time and the digitized time, each on its own. An
/// offset of Exif's always stays.
///
/// An offset belongs to a time, so a time that is not there gets nothing. One beyond
/// the bound of every offset gives none
/// ([`DateTime::with_offset_minutes`](crate::datetime::DateTime::with_offset_minutes)).
fn fill_missing_offset(metadata: &mut Metadata, offset: i16) {
    for time in [&mut metadata.capture_time, &mut metadata.digitized_time] {
        if let Some(recorded) = *time
            && recorded.offset_minutes().is_none()
            && let Ok(with_offset) = recorded.with_offset_minutes(offset)
        {
            *time = Some(with_offset);
        }
    }
}

#[cfg(test)]
mod tests;
