// SPDX-License-Identifier: GPL-3.0-or-later

//! The raw view: every entry of every TIFF directory a file holds, as the
//! file records it, beneath the values raw-files reads from them.
//!
//! The files raw-files reads, camera JPEGs among them, are built from
//! TIFF directories, or hold some, as the boxes of a CR3 do. Each is a table of
//! entries: a tag number, a field type, a count of values and the values
//! themselves, or where they lie. Opening a
//! file keeps every entry of every directory it walks, as an [`Entry`] of
//! an [`Entries`]; an entry's [`Value`] is read only when asked for, as a
//! preview's bytes are. A [`Directory`] names which directory an entry lies
//! in, and a [`FieldType`] how its values are stored; an entry's tag has
//! the name a published standard gives it, where one does (`names`).
//!
//! An entry the directory's reader could not check is left out and counted
//! per directory: one whose type is none of those [`FieldType`] names, whose
//! length overflows, or whose value lies outside the file or the part of it
//! the directory was read in. So every entry listed can be read.
//!
//! A directory the reader could not read is left out whole, and listed with
//! the link that led to it and the cause, as a [`SkippedDirectory`].

mod display;
mod names;
mod skipped;

pub use crate::containers::tiff::FieldType;
pub use display::ValueDisplay;
pub(crate) use skipped::Lookup;
pub use skipped::SkippedDirectory;

use std::borrow::Cow;
use std::fmt;
use std::io::{Read, Seek};
use std::ops::Range;

use crate::containers::tiff::{self, Ifd, Link, Tree};
use crate::error::Result;
use crate::io::{ByteOrder, Source};
use crate::rational::{Rational, SignedRational};
use crate::text::clean_lossy;

/// Which directory of a file an entry lies in, named by what led the reader
/// to it.
///
/// The directories that repeat are numbered in the order the reader finds
/// them, which is the same for every file a camera writes the same way, so
/// a directory and a tag name one entry across those files: IFD0 is
/// `Ifd(0)`, the directory chained after it `Ifd(1)`, and the SubIFDs are
/// numbered from 0 as they are found, each followed by its own SubIFDs.
///
/// A directory reached through two links, such as an IFD1 that is also the
/// Interoperability IFD, is listed once, under the first that led to it:
/// the chain, the SubIFDs and the Exif IFD are followed before the
/// Interoperability and GPS IFDs, and those before the MakerNote's
/// directories and the private one.
///
/// A Canon CR3 is built from boxes. Four of them hold one directory each, and no
/// directory points to another. Each has the name of the directory that a TIFF
/// file keeps the same tags in: [`Ifd(0)`](Self::Ifd), [`Exif`](Self::Exif),
/// [`Gps`](Self::Gps) and [`MakerNote`](Self::MakerNote). So a program finds a tag
/// in a CR3 as in a NEF.
///
/// A CR3 has more directories in its *timed metadata*. That is a track of the file,
/// as its pictures are, whose data is a run of records. Each record has a number for
/// its type, and some hold directories. [`TimedExif`](Self::TimedExif) and
/// [`TimedMakerNote`](Self::TimedMakerNote) name each by the type of its record.
///
/// New variants may be added as raw-files reads more kinds of directory.
///
/// `Display` writes the name a viewer shows: "IFD0", "SubIFD0", "Exif",
/// "GPS", "Interop", "MakerNote", "MakerNote 0x0011", "Private",
/// "MP Index", "Timed Exif 7" and "Timed MakerNote 8".
///
/// # Examples
///
/// ```
/// use raw_files::Directory;
///
/// /// The heading a viewer shows above a directory's entries.
/// fn heading(directory: Directory) -> String {
///     match directory {
///         Directory::MakerNote
///         | Directory::MakerNoteSub(_)
///         | Directory::TimedMakerNote(_) => format!("{directory} (the maker's own tags)"),
///         _ => directory.to_string(),
///     }
/// }
///
/// assert_eq!(heading(Directory::Ifd(0)), "IFD0");
/// assert_eq!(heading(Directory::SubIfd(2)), "SubIFD2");
/// assert_eq!(
///     heading(Directory::MakerNoteSub(0x0011)),
///     "MakerNote 0x0011 (the maker's own tags)",
/// );
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Directory {
    /// A directory of the chain that starts at the file's first: `Ifd(0)`
    /// is IFD0, which every TIFF structure has, and `Ifd(1)` the directory
    /// IFD0 points to as the next, often a thumbnail's. A CR3 has `Ifd(0)`
    /// alone, in its `CMT1` box.
    Ifd(u32),
    /// A SubIFD, a directory that the SubIFDs tag (0x014A) of a directory
    /// of the chain or of another SubIFD points to, numbered from 0 in the
    /// order they are found: the SubIFDs of IFD0, depth first, then those
    /// of IFD1, and so on. A RAW file keeps its raw data and its larger
    /// previews in them.
    SubIfd(u32),
    /// The Exif IFD, which IFD0's tag 0x8769 points to: how the picture was
    /// taken. In a CR3, the directory in the `CMT2` box.
    Exif,
    /// The GPS IFD, which IFD0's tag 0x8825 points to: where the picture
    /// was taken. In a CR3, the directory in the `CMT4` box.
    Gps,
    /// The Interoperability IFD, which the Exif IFD's tag 0xA005 points
    /// to: the rule the file follows.
    Interop,
    /// The MakerNote IFD, the directory of a camera maker's own tags that
    /// the Exif IFD's MakerNote entry (0x927C) holds, in the layouts
    /// raw-files reads: Nikon's, Sony's and Canon's. In a DNG that Adobe's software
    /// made from a raw file, IFD0's DNGPrivateData entry (0xC634) holds it. In a CR3
    /// it is the directory in the `CMT3` box, to which no entry leads. Whose it is, the file's
    /// [`Camera::make`](crate::Camera::make) says. No standard names its
    /// tags, so its entries have no [`name`](Entry::name).
    MakerNote,
    /// A directory that an entry of the MakerNote IFD points to, by that
    /// entry's tag: Nikon's PreviewIFD, which holds where the MakerNote's
    /// small preview lies, is `MakerNoteSub(0x0011)`.
    MakerNoteSub(u16),
    /// The private directory that IFD0's DNGPrivateData entry (0xC634)
    /// points to in a Sony RAW file, called SR2Private: where Sony's
    /// encrypted directory of decoding values lies, and the key to it.
    Private,
    /// The MP Index IFD of a JPEG file's Multi-Picture Format segment: the
    /// images the file holds.
    MpIndex,
    /// The Exif directory of a record of a CR3's timed metadata, by the record's
    /// type. Every file measured has `TimedExif(7)`, with one tag,
    /// SceneCaptureType. Its entries have the [`name`](Entry::name)s of the Exif
    /// IFD's tags.
    TimedExif(u16),
    /// A MakerNote directory of a record of a CR3's timed metadata, by the record's
    /// type: `TimedMakerNote(7)`, `(8)` and `(9)` on every file measured. Some of its
    /// tags are in no other directory of the file, such as Canon's record of the
    /// picture's colors, 0x4001. Its entries have no [`name`](Entry::name), as
    /// those of [`MakerNote`](Self::MakerNote) have none.
    ///
    /// A tag can be in both, with another value: 0x0001, Canon's record of the
    /// camera's settings, differs on some files. The one in
    /// [`MakerNote`](Self::MakerNote) is then right.
    TimedMakerNote(u16),
}

impl fmt::Display for Directory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ifd(n) => write!(f, "IFD{n}"),
            Self::SubIfd(n) => write!(f, "SubIFD{n}"),
            Self::Exif => f.write_str("Exif"),
            Self::Gps => f.write_str("GPS"),
            Self::Interop => f.write_str("Interop"),
            Self::MakerNote => f.write_str("MakerNote"),
            Self::MakerNoteSub(tag) => write!(f, "MakerNote {tag:#06X}"),
            Self::Private => f.write_str("Private"),
            Self::MpIndex => f.write_str("MP Index"),
            Self::TimedExif(record) => write!(f, "Timed Exif {record}"),
            Self::TimedMakerNote(record) => write!(f, "Timed MakerNote {record}"),
        }
    }
}

/// One entry of a directory, as the file records it: its tag, its field
/// type, how many values it holds and where they lie.
///
/// An `Entry` describes the value; it does not hold it.
/// [`CameraFile::read_value`](crate::CameraFile::read_value) reads it, and
/// [`CameraFile::read_deciphered_value`](crate::CameraFile::read_deciphered_value)
/// reads it deciphered, where its maker hides it. Like a
/// [`Preview`](crate::Preview), an entry is a small `Copy` value that only
/// a file gives.
///
/// Every entry listed has been checked when the file was opened: its type
/// is one [`FieldType`] names, its length did not overflow, and its value
/// lies inside the file.
///
/// # Examples
///
/// Describe the Exif IFD's MakerNote entry, and borrow its bytes, the
/// maker's own block, from the file held in memory rather than read them
/// again:
///
/// ```no_run
/// use std::fs;
///
/// use raw_files::{CameraFile, Directory, tags};
///
/// fn main() -> raw_files::Result<()> {
///     let bytes = fs::read("DSC_0001.NEF")?;
///     let file = CameraFile::from_bytes(&bytes)?;
///     let makernote = file.entries().entry(Directory::Exif, tags::exif::MAKER_NOTE);
///     if let Some(entry) = makernote {
///         println!(
///             "{} {} x {}",
///             entry.name().unwrap_or("?"),
///             entry.field_type(),
///             entry.count(),
///         );
///         let block = entry.byte_range().and_then(|range| {
///             let start = usize::try_from(range.start).ok()?;
///             let end = usize::try_from(range.end).ok()?;
///             bytes.get(start..end)
///         });
///         if let Some(block) = block {
///             println!("{} bytes borrowed, none read", block.len());
///         }
///     }
///     Ok(())
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Entry {
    directory: Directory,
    /// The byte order of the directory's numbers, which its values share.
    order: ByteOrder,
    entry: tiff::Entry,
}

impl Entry {
    /// The directory the entry lies in.
    #[must_use]
    pub fn directory(&self) -> Directory {
        self.directory
    }

    /// The entry's tag: what the value means, by the number the file uses.
    #[must_use]
    pub fn tag(&self) -> u16 {
        self.entry.tag()
    }

    /// How the entry's values are stored.
    #[must_use]
    pub fn field_type(&self) -> FieldType {
        self.entry.field_type()
    }

    /// How many values the entry holds, as recorded: for text, its bytes,
    /// the NUL included.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.entry.count()
    }

    /// The length of the value in bytes: the count times the size of one
    /// value of the type.
    #[must_use]
    pub fn value_len(&self) -> u64 {
        self.entry.value_len()
    }

    /// The name a published specification gives the entry's tag in its
    /// kind of directory, such as "DateTimeOriginal" for tag 0x9003 of the
    /// Exif IFD, spelled as the specification spells it; `None` when none
    /// does.
    ///
    /// The names are those of TIFF 6.0, Exif 3.1, DCF 2.0 for the
    /// Interoperability IFD, CIPA DC-007 for the Multi-Picture index, the
    /// DNG specification for the tags it defines, and Adobe's
    /// PageMaker 6.0 TIFF Technical Notes for the SubIFDs tag. A tag a
    /// specification names in one kind of directory has no name in another:
    /// an Exif tag that a camera writes in IFD0 has none there. Each name
    /// has a constant in [`tags`](crate::tags), in the module of its kind
    /// of directory.
    #[must_use]
    pub fn name(&self) -> Option<&'static str> {
        names::name(self.directory, self.tag())
    }

    /// Where the value's bytes lie in the file; `None` when the entry holds
    /// its value itself, as it does a value of four bytes or fewer, and one of
    /// up to eight in the 64-bit form of TIFF.
    ///
    /// A caller that holds the file in memory can borrow the bytes of a
    /// value from it by this range rather than read them.
    #[must_use]
    pub fn byte_range(&self) -> Option<Range<u64>> {
        let start = self.entry.value_offset()?;
        // Checked when the file was opened: the value lies inside it.
        Some(start..start.saturating_add(self.value_len()))
    }

    /// The entry's value, read from `src` under a cap of `cap` bytes, in
    /// the byte order of its directory.
    ///
    /// # Errors
    ///
    /// As for [`tiff::Entry::read`].
    pub(crate) fn read<R: Read + Seek>(&self, src: &mut Source<R>, cap: u64) -> Result<Value> {
        let bytes = self.entry.read(src, cap)?;
        Ok(Value::decode(self.field_type(), self.order, bytes))
    }

    /// The value the entry holds itself, as it holds one of four bytes or
    /// fewer, or eight in the 64-bit form of TIFF, decoded with no source to
    /// read from; `None` when the value lies elsewhere in the file. The same
    /// value [`read`](Self::read) gives.
    pub(crate) fn held_value(&self) -> Option<Value> {
        let bytes = self.entry.held_bytes()?;
        Some(Value::decode(self.field_type(), self.order, bytes))
    }
}

/// An entry's values, as the file records them, each variant holding the
/// values of one [`FieldType`] in the byte order of the entry's directory.
///
/// Nothing is interpreted. A RATIONAL is a [`Rational`] and an SRATIONAL a
/// [`SignedRational`], as recorded, with a zero denominator kept. Text is
/// its bytes, with its NUL and any padding, as
/// [`as_bytes`](Self::as_bytes) gives them and
/// [`to_text`](Self::to_text) cleans them.
///
/// New variants may be added with new field types.
///
/// `Value` has no `Eq` or `Hash`. Nor has it `Display`:
/// [`display`](Self::display) gives a short form to print.
///
/// # Examples
///
/// Print a value, or take its numbers:
///
/// ```
/// use raw_files::{Rational, Value};
///
/// let model = Value::Ascii(b"NIKON Z 9\0".to_vec());
/// assert_eq!(model.display().to_string(), "NIKON Z 9");
/// // A zero denominator is kept, as the file records it.
/// let fractions = vec![
///     Rational { numerator: 28, denominator: 10 },
///     Rational { numerator: 0, denominator: 0 },
/// ];
/// assert_eq!(Value::Rational(fractions).display().to_string(), "28/10 0/0");
///
/// let version = Value::Undefined(b"0230".to_vec());
/// assert_eq!(version.display().to_string(), "30 32 33 30");
/// if let Value::Undefined(bytes) = &version {
///     assert_eq!(bytes, b"0230");
/// }
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// BYTE values.
    Byte(Vec<u8>),
    /// ASCII text, as its bytes.
    Ascii(Vec<u8>),
    /// SHORT values.
    Short(Vec<u16>),
    /// LONG values.
    Long(Vec<u32>),
    /// RATIONAL values, each as the file records it, a zero denominator
    /// included.
    Rational(Vec<Rational>),
    /// SBYTE values.
    SByte(Vec<i8>),
    /// UNDEFINED bytes.
    Undefined(Vec<u8>),
    /// SSHORT values.
    SShort(Vec<i16>),
    /// SLONG values.
    SLong(Vec<i32>),
    /// SRATIONAL values, each as the file records it, a zero denominator
    /// included and each sign on the number that carries it.
    SRational(Vec<SignedRational>),
    /// FLOAT values.
    Float(Vec<f32>),
    /// DOUBLE values.
    Double(Vec<f64>),
    /// IFD values: the offsets of directories, as written.
    Ifd(Vec<u32>),
    /// LONG8 values, which only the 64-bit form of TIFF has.
    Long8(Vec<u64>),
    /// SLONG8 values, which only the 64-bit form of TIFF has.
    SLong8(Vec<i64>),
    /// IFD8 values, which only the 64-bit form of TIFF has: the offsets of
    /// directories, as written.
    Ifd8(Vec<u64>),
    /// UTF-8 text, as its bytes.
    Utf8(Vec<u8>),
}

impl Value {
    /// The values of type `field_type` that `bytes` holds, in byte order
    /// `order`. `bytes` is a whole number of values, as an entry's value
    /// is; a partial value at the end would be left out.
    ///
    /// Bytes are kept as they are; numbers are decoded into one new vector
    /// each, as long as `bytes`, so the most held at once is twice the
    /// value's length.
    fn decode(field_type: FieldType, order: ByteOrder, bytes: Vec<u8>) -> Self {
        let shorts = |bytes: &[u8]| -> Vec<u16> {
            let (chunks, _) = bytes.as_chunks::<2>();
            chunks.iter().map(|&v| order.u16(v)).collect()
        };
        let longs = |bytes: &[u8]| -> Vec<u32> {
            let (chunks, _) = bytes.as_chunks::<4>();
            chunks.iter().map(|&v| order.u32(v)).collect()
        };
        let long8s = |bytes: &[u8]| -> Vec<u64> {
            let (chunks, _) = bytes.as_chunks::<8>();
            chunks.iter().map(|&v| order.u64(v)).collect()
        };
        // A fraction's two numbers, numerator first, as the file stores
        // them. The fractions are built by struct literal: `new` refuses a
        // zero denominator and `known` a zero numerator, and the raw view
        // keeps both, as recorded.
        let fraction = |bytes: [u8; 8]| {
            let (numerator, denominator) = tiff::fraction(bytes, order);
            Rational {
                numerator,
                denominator,
            }
        };
        // A fraction takes the 8 bytes it is read from, so a vector of them
        // is as long as its bytes, as said above.
        const {
            assert!(size_of::<Rational>() == 8 && size_of::<SignedRational>() == 8);
        }
        match field_type {
            FieldType::Byte => Self::Byte(bytes),
            FieldType::Ascii => Self::Ascii(bytes),
            FieldType::Undefined => Self::Undefined(bytes),
            FieldType::Utf8 => Self::Utf8(bytes),
            FieldType::SByte => Self::SByte(bytes.iter().map(|b| b.cast_signed()).collect()),
            FieldType::Short => Self::Short(shorts(&bytes)),
            FieldType::SShort => {
                let (chunks, _) = bytes.as_chunks::<2>();
                Self::SShort(chunks.iter().map(|&v| order.u16(v).cast_signed()).collect())
            }
            FieldType::Long => Self::Long(longs(&bytes)),
            FieldType::Ifd => Self::Ifd(longs(&bytes)),
            FieldType::Long8 => Self::Long8(long8s(&bytes)),
            FieldType::Ifd8 => Self::Ifd8(long8s(&bytes)),
            FieldType::SLong8 => {
                let (chunks, _) = bytes.as_chunks::<8>();
                Self::SLong8(chunks.iter().map(|&v| order.u64(v).cast_signed()).collect())
            }
            FieldType::SLong => {
                let (chunks, _) = bytes.as_chunks::<4>();
                Self::SLong(chunks.iter().map(|&v| order.u32(v).cast_signed()).collect())
            }
            FieldType::Float => {
                let (chunks, _) = bytes.as_chunks::<4>();
                Self::Float(
                    chunks
                        .iter()
                        .map(|&v| f32::from_bits(order.u32(v)))
                        .collect(),
                )
            }
            FieldType::Rational => {
                let (chunks, _) = bytes.as_chunks::<8>();
                Self::Rational(chunks.iter().map(|&v| fraction(v)).collect())
            }
            FieldType::SRational => {
                let (chunks, _) = bytes.as_chunks::<8>();
                Self::SRational(
                    chunks
                        .iter()
                        .map(|&v| {
                            let Rational {
                                numerator,
                                denominator,
                            } = fraction(v);
                            // Each sign stays on the number that carries it.
                            SignedRational {
                                numerator: numerator.cast_signed(),
                                denominator: denominator.cast_signed(),
                            }
                        })
                        .collect(),
                )
            }
            FieldType::Double => {
                let (chunks, _) = bytes.as_chunks::<8>();
                Self::Double(
                    chunks
                        .iter()
                        .map(|&v| f64::from_bits(order.u64(v)))
                        .collect(),
                )
            }
        }
    }

    /// The field type of the values.
    #[must_use]
    pub fn field_type(&self) -> FieldType {
        match self {
            Self::Byte(_) => FieldType::Byte,
            Self::Ascii(_) => FieldType::Ascii,
            Self::Short(_) => FieldType::Short,
            Self::Long(_) => FieldType::Long,
            Self::Rational(_) => FieldType::Rational,
            Self::SByte(_) => FieldType::SByte,
            Self::Undefined(_) => FieldType::Undefined,
            Self::SShort(_) => FieldType::SShort,
            Self::SLong(_) => FieldType::SLong,
            Self::SRational(_) => FieldType::SRational,
            Self::Float(_) => FieldType::Float,
            Self::Double(_) => FieldType::Double,
            Self::Ifd(_) => FieldType::Ifd,
            Self::Long8(_) => FieldType::Long8,
            Self::SLong8(_) => FieldType::SLong8,
            Self::Ifd8(_) => FieldType::Ifd8,
            Self::Utf8(_) => FieldType::Utf8,
        }
    }

    /// How many values there are: the entry's count. For text, its bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            Self::Byte(v) | Self::Ascii(v) | Self::Undefined(v) | Self::Utf8(v) => v.len(),
            Self::Short(v) => v.len(),
            Self::Long(v) | Self::Ifd(v) => v.len(),
            Self::Rational(v) => v.len(),
            Self::SByte(v) => v.len(),
            Self::SShort(v) => v.len(),
            Self::SLong(v) => v.len(),
            Self::SRational(v) => v.len(),
            Self::Float(v) => v.len(),
            Self::Double(v) => v.len(),
            Self::Long8(v) | Self::Ifd8(v) => v.len(),
            Self::SLong8(v) => v.len(),
        }
    }

    /// Whether there are no values: an entry whose count is 0.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The bytes of a value made of bytes, as the file stores them: BYTE,
    /// UNDEFINED, ASCII and UTF-8, text with its NUL and any padding.
    /// `None` for the other types.
    ///
    /// This is a view of the bytes the value holds: nothing is copied.
    #[must_use]
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Byte(v) | Self::Ascii(v) | Self::Undefined(v) | Self::Utf8(v) => Some(v),
            _ => None,
        }
    }

    /// The text of an ASCII or UTF-8 value, cleaned as raw-files cleans
    /// every text it reads: cut at the first NUL, spaces at either end
    /// dropped, and bytes that are not UTF-8 replaced by U+FFFD. `None` for
    /// the other types, and for text that is empty once cleaned.
    ///
    /// Unlike the text values of [`Metadata`](crate::Metadata), which
    /// refuse text longer than 255 bytes as damage, this gives text of any
    /// length.
    ///
    /// The text is borrowed from the value when its cleaned bytes are
    /// UTF-8. It is a new `String` only when a byte had to be replaced.
    /// Either way the value must outlive the text; `into_owned` gives a
    /// `String` that does not depend on it. `as_deref` turns the result into an `Option<&str>`, to compare or
    /// to match on.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Value;
    ///
    /// let make = Value::Ascii(b"SONY       \0".to_vec());
    /// assert_eq!(make.to_text().as_deref(), Some("SONY"));
    /// assert_eq!(Value::Ascii(b"   \0".to_vec()).to_text(), None);
    /// assert_eq!(Value::Short(vec![1]).to_text(), None);
    /// ```
    #[must_use]
    pub fn to_text(&self) -> Option<Cow<'_, str>> {
        match self {
            Self::Ascii(bytes) | Self::Utf8(bytes) => clean_lossy(bytes),
            _ => None,
        }
    }

    /// A short form of the value for people to read, which `{}` prints:
    /// text as [`to_text`](Self::to_text) cleans it, numbers in decimal and
    /// UNDEFINED bytes in hexadecimal. A long value is cut short, its
    /// length given. [`ValueDisplay`] says what each type prints.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Value;
    ///
    /// let size = Value::Short(vec![8256, 5504]);
    /// assert_eq!(format!("{}", size.display()), "8256 5504");
    ///
    /// let table = Value::Undefined(vec![0xFF; 1000]);
    /// assert_eq!(format!("{:.4}", table.display()), "ff ff ff ff … (1000 bytes)");
    /// ```
    #[must_use = "this does not print the value, it returns an object that `{}` prints"]
    pub fn display(&self) -> ValueDisplay<'_> {
        ValueDisplay::new(self)
    }
}

/// Every entry of every directory a file holds, in the file's order:
/// directory by directory, in the order they were found, and within one
/// directory, in the order it lists its entries, which need not be sorted
/// by tag.
///
/// [`CameraFile::entries`](crate::CameraFile::entries) gives them. It has no
/// public constructor: only a file gives one. A tag that a directory lists
/// twice is listed twice; [`entry`](Self::entry) finds the first, as
/// raw-files' own readers do.
///
/// An entry that could not be checked when the file was opened is left
/// out, and [`skipped_entries`](Self::skipped_entries) counts it. A
/// directory that could not be read is left out whole, and
/// [`skipped_directories`](Self::skipped_directories) lists it.
///
/// [`directories`](Self::directories),
/// [`in_directory`](Self::in_directory) and
/// [`skipped_directories`](Self::skipped_directories) are slices, as every
/// list of the API is: they have a length, they can be indexed, and they
/// iterate in both directions.
///
/// # Examples
///
/// Say how many entries each directory lists, and how many it left out,
/// then which directories were left out:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// fn main() -> raw_files::Result<()> {
///     let file = CameraFile::open("DSC_0001.NEF")?;
///     let entries = file.entries();
///     // From a Z 9: "IFD0: 22 entries, 0 left out", then the SubIFDs, Exif
///     // and the rest.
///     for &directory in entries.directories() {
///         println!(
///             "{directory}: {} entries, {} left out",
///             entries.in_directory(directory).len(),
///             entries.skipped_entries(directory),
///         );
///     }
///     // A Z 9 file leaves none out; a DSLR-A100's, the two that IFD0
///     // links to.
///     for skipped in entries.skipped_directories() {
///         let link = match skipped.tag() {
///             Some(tag) => format!("tag {tag:#06X}"),
///             None => "its next-directory pointer".to_owned(),
///         };
///         println!(
///             "a directory {} links to through {link} was left out: {}",
///             skipped.parent(),
///             skipped.kind(),
///         );
///     }
///     Ok(())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Entries {
    entries: Vec<Entry>,
    /// Each directory found, in the order it was found, for
    /// [`directories`](Self::directories) to give as a slice.
    directories: Vec<Directory>,
    /// What is known of each directory of `directories`, at the same
    /// position. Only [`push`](Self::push) adds to the two, one item to
    /// each, so that they cannot fall out of step.
    found: Vec<Found>,
    /// Each directory left out, in the order the readers met them.
    skipped: Vec<SkippedDirectory>,
}

/// One directory of [`Entries`], whose name is at the same position in
/// [`Entries::directories`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Found {
    /// Where the directory lies in the file: the position of its entry
    /// count.
    offset: u64,
    /// Its entries' positions in [`Entries::entries`].
    entries: Range<usize>,
    /// How many of its entries were left out.
    skipped: u32,
}

impl Entries {
    /// No entries, from no directory.
    pub(crate) fn new() -> Self {
        Self {
            entries: Vec::new(),
            directories: Vec::new(),
            found: Vec::new(),
            skipped: Vec::new(),
        }
    }

    /// The entries of every directory of `tree`, in the order the walk
    /// found them, each named by the link that led to it: the chain's by
    /// their step along it, the SubIFDs numbered in the order they come,
    /// and the Exif, GPS and Interoperability IFDs by their kind.
    ///
    /// An IFD the walk reached through two links is in the tree once, at
    /// the first, and so is listed once, under that name.
    ///
    /// Then the links the walk did not follow, each with the name of the
    /// directory that holds it.
    pub(crate) fn of_tree(tree: &Tree) -> Self {
        let mut entries = Self::new();
        let mut subifds: u32 = 0;
        // The name of each IFD of the tree, at its position there.
        let mut names = Vec::new();
        for (link, ifd) in tree.iter() {
            let directory = match link {
                Link::Ifd0 => Directory::Ifd(0),
                Link::Chain(step) => Directory::Ifd(step),
                Link::Sub { .. } => {
                    let directory = Directory::SubIfd(subifds);
                    // At most `Limits::max_ifds` IFDs, a `u32`: this cannot
                    // overflow.
                    subifds = subifds.saturating_add(1);
                    directory
                }
                Link::Exif => Directory::Exif,
                Link::Gps => Directory::Gps,
                Link::Interop => Directory::Interop,
            };
            entries.push(directory, ifd);
            names.push(directory);
        }
        for skipped in tree.skipped() {
            // The walk lists only links held by IFDs of the tree.
            if let Some(&parent) = names.get(skipped.parent) {
                entries.skip(SkippedDirectory::new(
                    parent,
                    skipped.tag,
                    skipped.offset,
                    skipped.kind,
                ));
            }
        }
        entries
    }

    /// Lists `skipped`, a directory left out, after those listed before.
    pub(crate) fn skip(&mut self, skipped: SkippedDirectory) {
        self.skipped.push(skipped);
    }

    /// Adds the entries of `ifd`, a directory found as `directory`, after
    /// those of the directories added before, with the number its reader
    /// left out; nothing when a directory added before lies at the same
    /// position in the file, so that a directory two links lead to is
    /// listed once, under the first. Whether it was added: a reader lists
    /// the directories a skipped one leads to only when it was.
    pub(crate) fn push(&mut self, directory: Directory, ifd: &Ifd) -> bool {
        if self.found.iter().any(|found| found.offset == ifd.offset()) {
            return false;
        }
        let start = self.entries.len();
        let order = ifd.order();
        self.entries
            .extend(ifd.entries().iter().map(|&entry| Entry {
                directory,
                order,
                entry,
            }));
        self.directories.push(directory);
        self.found.push(Found {
            offset: ifd.offset(),
            entries: start..self.entries.len(),
            skipped: ifd.invalid_entries(),
        });
        true
    }

    /// The name of the directory whose entry count lies at byte `offset` of
    /// the file, when one was added.
    pub(crate) fn directory_at(&self, offset: u64) -> Option<Directory> {
        self.directories
            .iter()
            .zip(&self.found)
            .find_map(|(&directory, found)| (found.offset == offset).then_some(directory))
    }

    /// Every entry, in the file's order.
    pub fn iter(&self) -> std::slice::Iter<'_, Entry> {
        self.entries.iter()
    }

    /// The number of entries, of every directory.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether there are no entries: the file holds no directory raw-files
    /// reads, as a JPEG without an Exif segment.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Every directory found, in the order it was found, each once, and
    /// whether or not any of its entries could be listed. Empty when the
    /// file holds none that raw-files reads, as a JPEG with no Exif segment
    /// and no MP Index.
    #[must_use]
    pub fn directories(&self) -> &[Directory] {
        &self.directories
    }

    /// The entries of `directory`, in the order it lists them; empty when
    /// the file has no such directory.
    ///
    /// It is empty too for a directory that was read but whose entries
    /// could not be listed, which [`directories`](Self::directories) still
    /// names. A directory left out whole is in neither:
    /// [`skipped_directories`](Self::skipped_directories) lists it.
    #[must_use]
    pub fn in_directory(&self, directory: Directory) -> &[Entry] {
        self.lookup(directory)
            .and_then(|found| self.entries.get(found.entries.clone()))
            .unwrap_or_default()
    }

    /// The entry of `tag` in `directory`; when the directory lists the tag
    /// more than once, the first, in the order it lists them. `None` when
    /// the file has no such directory, or it has no such entry that could
    /// be listed.
    ///
    /// [`tags`](crate::tags) names the numbers of the tags
    /// [`Entry::name`] has a name for, per kind of directory, such as
    /// [`tags::exif::DATE_TIME_ORIGINAL`](crate::tags::exif::DATE_TIME_ORIGINAL).
    #[must_use]
    pub fn entry(&self, directory: Directory, tag: u16) -> Option<Entry> {
        self.in_directory(directory)
            .iter()
            .find(|entry| entry.tag() == tag)
            .copied()
    }

    /// How many entries of `directory` were left out because they could
    /// not be checked: an unknown type, a length that overflows, or a value
    /// outside the file or the part of it the directory was read in. 0 for
    /// a directory the file does not have.
    #[must_use]
    pub fn skipped_entries(&self, directory: Directory) -> u32 {
        self.lookup(directory).map_or(0, |found| found.skipped)
    }

    /// Each directory left out because it could not be read, with the link
    /// that led to it and the cause, in the order they were met: those the
    /// TIFF structure links to, then those of the MakerNote and of Sony's
    /// private directory. Empty when none was left out.
    /// [`SkippedDirectory`] says what each looks like. Empty for a CR3 too, whose
    /// directories lie in boxes and in its timed metadata: no directory links to one
    /// of them.
    /// [`CameraFile::boxes`](crate::CameraFile::boxes) shows that the box of one
    /// that could not be read is there.
    ///
    /// Never more than [`Limits::max_ifds`](crate::Limits::max_ifds), so a
    /// file cannot make the list long. Each one the TIFF structure links to
    /// counts toward that cap, as a directory read does. The MakerNote's
    /// and Sony's private directory add at most two, and each needs a
    /// directory of the structure read before it, IFD0 or the Exif IFD,
    /// whose place in the count it takes.
    #[must_use]
    pub fn skipped_directories(&self) -> &[SkippedDirectory] {
        &self.skipped
    }

    /// What is known of `directory`, if it was found.
    fn lookup(&self, directory: Directory) -> Option<&Found> {
        let position = self.directories.iter().position(|&d| d == directory)?;
        self.found.get(position)
    }
}

impl<'a> IntoIterator for &'a Entries {
    type Item = &'a Entry;
    type IntoIter = std::slice::Iter<'a, Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

#[cfg(test)]
mod tests;
