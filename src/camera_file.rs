// SPDX-License-Identifier: GPL-3.0-or-later

//! The file handle: a camera file opened, a RAW file, a JPEG or a TIFF
//! picture, its format detected, its previews and its boxes listed and its
//! metadata kept, ready to read a preview.

use std::fmt;
use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::containers::Structure;
use crate::entries::{Directory, Entries, Entry, FieldType, Value};
use crate::error::{Error, Result};
use crate::file_box::{self, BoxType, FileBox};
use crate::format::Format;
use crate::formats::{self, Cipher, RawSource};
use crate::geometry::Size;
use crate::io::{self, SharedReader, Source};
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::options::Options;
use crate::preview::{self, Preview};
use crate::raw_frame::RawFrame;
use crate::raw_image::RawImage;

/// An open camera file: its format, its previews, what the camera recorded
/// about the picture, every entry of its directories, and the reader to
/// fetch a preview's bytes or an entry's value from.
///
/// It opens the camera files raw-files reads: RAW files, Nikon's NEF, Sony's
/// ARW and Adobe's DNG, and the JPEG and TIFF pictures cameras write beside
/// them or instead of them. Of a Canon CR3 it gives the previews, the metadata of
/// the standard tags, the lens's identifier, the camera's settings and its state, the
/// entries and the [boxes](Self::boxes). Of a Canon CR2 it gives the same but for
/// the boxes, which it does not have.
/// [`format`](Self::format) says which a file is, and [`Format::is_raw`] whether it holds raw data. A JPEG file is one of
/// its own previews, its whole byte range. A preview may also be pixels,
/// as the file stores them: a TIFF picture's picture, the small
/// thumbnail most NEF files keep, or a small picture of the sensor's own values
/// in a CR2 ([`PreviewFormat`](crate::PreviewFormat)).
///
/// Opening reads the file's structure and the values the metadata needs,
/// not the whole file. It reads a few blocks of 64 KiB, kept in a cache. A
/// long value outside them, such as an XMP packet, takes a read of its own.
/// The crate's [guarantees](crate#guarantees) say what else it reads. The previews are listed with their sizes, and a preview's
/// bytes are read only when asked for. So showing a preview costs the
/// opening plus that preview, whether the file is on a disk, on a network
/// share or in memory. Any other value of an entry is read when
/// [`read_value`](Self::read_value) asks for it. The samples of the raw data
/// are read and decoded only by [`read_raw_image`](Self::read_raw_image) and
/// [`read_raw_frame`](Self::read_raw_frame).
///
/// `R` is any reader that can seek: a [`File`] from [`open`](Self::open),
/// a `Cursor<&[u8]>` from [`from_bytes`](Self::from_bytes), or anything
/// else through [`from_reader`](Self::from_reader). To open with other
/// [`Limits`], use [`Options`].
///
/// Reading takes `&self`, so a program reads an entry's value or a
/// preview's bytes while it goes through the list it came from.
///
/// A `CameraFile<R>` is [`Send`] when `R` is, and [`Sync`] when `R` is
/// [`Send`]: the reader sits behind a lock, and the library keeps no global
/// state, so files can be opened and read on a thread pool.
///
/// Threads that share one handle read from the file one at a time. How long
/// one waits for another depends on what the other does:
///
/// - Reading a preview, an entry's value or a box is one read. Another thread's
///   read waits until it ends.
/// - Decoding raw data, with [`read_raw_image`](Self::read_raw_image) or
///   [`read_raw_frame`](Self::read_raw_frame), takes many reads, and works on
///   the bytes between them. Another thread's read waits for such a read, not
///   for the image. So a program can show a preview while it decodes.
///
/// A program that wants two reads at once opens the file twice.
///
/// # Examples
///
/// Save the smallest preview that fills a 1024 × 768 box, with the
/// orientation it must be shown in, when it is a JPEG stream or another
/// format with a file of its own:
///
/// ```no_run
/// use std::fs;
///
/// use raw_files::{CameraFile, Size};
///
/// fn main() -> raw_files::Result<()> {
///     let file = CameraFile::open("DSC_0001.NEF")?;
///     println!("a {} file", file.format());
///     let Some(preview) = file.preview_at_least(Size { width: 1024, height: 768 }) else {
///         println!("no previews");
///         return Ok(());
///     };
///     let Some(extension) = preview.format().extension() else {
///         println!("a preview of pixels, which an image library encodes");
///         return Ok(());
///     };
///     let mut bytes = Vec::new();
///     file.read_preview_into(&preview, &mut bytes)?;
///     fs::write(format!("preview.{extension}"), &bytes)?;
///     println!(
///         "{} pixels. To show it upright: {}",
///         preview.size(),
///         preview.orientation(),
///     );
///     Ok(())
/// }
/// ```
pub struct CameraFile<R> {
    /// Behind a lock so that a read takes `&self`; see
    /// [`source`](Self::source).
    src: Mutex<Source<R>>,
    format: Format,
    /// Smallest first, as [`preview::sort`] orders them.
    previews: Vec<Preview>,
    metadata: Metadata,
    entries: Entries,
    /// How the records the file's MakerNote hides are read back, found
    /// when the file was opened; see
    /// [`read_deciphered_value`](Self::read_deciphered_value).
    cipher: Cipher,
    /// What reading the raw data needs, found when the file was opened;
    /// `None` when the file is a picture. See
    /// [`read_raw_image`](Self::read_raw_image).
    raw: Option<RawSource>,
    /// The boxes of the file itself, each with those inside it; empty when
    /// the file is not built from boxes.
    boxes: Vec<FileBox>,
    limits: Limits,
}

impl CameraFile<File> {
    /// Opens the camera file at `path`, a RAW file, a JPEG or a TIFF
    /// picture, with the default [`Limits`].
    ///
    /// The format is detected from the file's content, never from its
    /// extension, so a renamed file opens as what it is. The library opens
    /// the `File` itself; see [`from_reader`](Self::from_reader) on buffering.
    ///
    /// This is [`Options::new().open(path)`](Options::open).
    ///
    /// # Errors
    ///
    /// [`Io`](crate::ErrorKind::Io) if the file cannot be opened, and
    /// otherwise as for [`from_reader`](Self::from_reader).
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Options::new().open(path)
    }
}

impl<'a> CameraFile<Cursor<&'a [u8]>> {
    /// Opens a camera file that is already in memory, such as a file read
    /// whole or mapped into memory, with the default [`Limits`].
    ///
    /// The same handle and the same code path as a file on disk. A preview's
    /// [`byte_range`](Preview::byte_range) lets a caller borrow its bytes
    /// from `bytes` instead of copying them.
    ///
    /// This is [`Options::new().from_bytes(bytes)`](Options::from_bytes).
    ///
    /// # Errors
    ///
    /// As for [`from_reader`](CameraFile::from_reader).
    pub fn from_bytes(bytes: &'a [u8]) -> Result<Self> {
        Options::new().from_bytes(bytes)
    }
}

impl<R: Read + Seek> CameraFile<R> {
    /// Opens the camera file that `reader` reads, with the default
    /// [`Limits`].
    ///
    /// The file starts at the reader's start, whatever its position, and
    /// the format is detected from its content.
    ///
    /// Pass the `File` or reader as it is. Wrapping it in a
    /// [`std::io::BufReader`] gains nothing. The library reads whole
    /// blocks through a cache of its own, and seeks before every read, so
    /// the wrapper's buffer is never used.
    ///
    /// The reader is taken by value, and an open that fails drops it. Pass
    /// `&mut reader` to keep it: a mutable reference to a reader is a
    /// reader too.
    ///
    /// This is [`Options::new().from_reader(reader)`](Options::from_reader).
    ///
    /// # Errors
    ///
    /// - [`UnknownFormat`](crate::ErrorKind::UnknownFormat) if the file is
    ///   not a RAW file, a JPEG file or a TIFF picture this version
    ///   recognizes, or is a JPEG file cut short before its frame header. So is
    ///   a movie or a picture built from boxes that is no CR3.
    /// - [`Malformed`](crate::ErrorKind::Malformed) if its structure is
    ///   damaged.
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) if reading its
    ///   structure would cross one of the [`Limits`]. The Make of a NEF
    ///   or ARW file longer than [`Limits::max_value_bytes`] does.
    /// - [`Io`](crate::ErrorKind::Io) if the reader fails.
    ///
    /// A limit crossed inside a JPEG file's Exif or MPF segment is not an
    /// error. It costs at most what that segment holds, as damage there
    /// does: the Exif values and the thumbnail, or the MPF list's large
    /// thumbnails.
    ///
    /// # Examples
    ///
    /// Keep the reader, to give it to another library when raw-files does
    /// not read the file:
    ///
    /// ```
    /// use std::io::{Cursor, Read, Seek};
    ///
    /// use raw_files::{CameraFile, ErrorKind};
    ///
    /// # fn main() -> std::io::Result<()> {
    /// let mut reader = Cursor::new(b"GIF89a");
    /// let err = CameraFile::from_reader(&mut reader).unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::UnknownFormat);
    ///
    /// reader.rewind()?;
    /// let mut start = [0; 3];
    /// reader.read_exact(&mut start)?;
    /// assert_eq!(&start, b"GIF");
    /// # Ok(())
    /// # }
    /// ```
    pub fn from_reader(reader: R) -> Result<Self> {
        Options::new().from_reader(reader)
    }

    /// Opens the file that `reader` reads under `limits`: the one place a
    /// file is opened, which [`Options`] calls.
    ///
    /// Reads the structure of the file's container, which the file's first
    /// bytes name, and asks the formats that container can hold, in order,
    /// whether the file is of that format; the first that says yes reads
    /// its previews and its metadata.
    pub(crate) fn new(reader: R, limits: Limits) -> Result<Self> {
        let mut src = Source::new(reader)?;
        // The container first: a file of no container the crate knows is
        // refused before any format is asked, and each format is asked
        // only about a structure its own container read.
        let structure = Structure::read(&mut src, formats::BRANDS, &limits)?;
        let (format, parsed) = formats::detect(&mut src, &structure, &limits)?;
        let boxes = structure.into_boxes();
        Ok(Self::from_parts(src, format, parsed, boxes, limits))
    }

    /// The handle over `src`, of format `format`, with what its reader
    /// found in `parsed`: the previews, in any order, the metadata and the
    /// entries; and with `boxes`, those of the file itself.
    fn from_parts(
        src: Source<R>,
        format: Format,
        parsed: formats::Parsed,
        boxes: Vec<FileBox>,
        limits: Limits,
    ) -> Self {
        let formats::Parsed {
            mut previews,
            metadata,
            entries,
            cipher,
            raw,
        } = parsed;
        preview::sort(&mut previews);
        Self {
            src: Mutex::new(src),
            format,
            previews,
            metadata,
            entries,
            cipher,
            raw,
            boxes,
            limits,
        }
    }

    /// The file's format, as detected from its content.
    #[must_use]
    pub fn format(&self) -> Format {
        self.format
    }

    /// The limits that the file is read under: those of the [`Options`] that
    /// opened it, or [`Limits::default`].
    ///
    /// [`Mosaic::balanced`](crate::Mosaic::balanced) takes limits of its own. A
    /// program passes these to hold its samples to the same cap.
    #[must_use]
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// The file's previews, smallest first: by pixel area, then by byte
    /// length.
    ///
    /// A RAW file's are the JPEG images the camera embedded in it, and the
    /// small thumbnail most NEF files and many DNG files keep as pixels
    /// ([`PreviewFormat::Rgb8`](crate::PreviewFormat::Rgb8)). A DNG may hold
    /// none, and [`Format::Dng`] says which of its images are none. A CR3 has
    /// three, or none when its pictures are HEVC. A CR2 has two JPEGs, or three where a
    /// large thumbnail lies behind its JPEG picture, and a small picture of the sensor's
    /// own values ([`PreviewFormat::SensorRgb16`](crate::PreviewFormat::SensorRgb16) or
    /// [`PreviewFormat::SensorRgb8`](crate::PreviewFormat::SensorRgb8)). A TIFF
    /// picture's are its picture and its thumbnail, each when the file
    /// stores it as one run of uncompressed 8-bit RGB pixels, and the JPEGs
    /// it holds, such as the preview in a Nikon MakerNote. A JPEG file's
    /// are the smaller copies of the picture it carries, and the file
    /// itself:
    ///
    /// - the thumbnail of its Exif segment, a JPEG stream or, stored
    ///   uncompressed, pixels;
    /// - the large thumbnails its Multi-Picture Format (MPF) list holds, at
    ///   most one of each of the five classes;
    /// - on some Nikon bodies, the preview in its MakerNote;
    /// - the file itself, its whole byte range, which on the camera files
    ///   checked is the largest: reading it reads the whole file, under
    ///   [`Limits::max_preview_bytes`].
    ///
    /// The other images an MPF list may hold are not previews: a gain map,
    /// a frame of a panorama or of a stereo pair, an original kept from
    /// before an edit, an image of undefined type, and a second large
    /// thumbnail of a class. Which is which is read from the type the list
    /// gives each image.
    ///
    /// A preview longer than [`Limits::max_preview_bytes`] is listed all
    /// the same, as the file holds it: reading it fails with
    /// [`LimitExceeded`](crate::ErrorKind::LimitExceeded) until the cap is
    /// raised.
    ///
    /// Empty when the file holds no preview that raw-files gives. A JPEG
    /// preview's size is measured from its own data, not taken from the
    /// tags that describe it. A preview of pixels has its directory's size,
    /// which the length of its pixels bears out
    /// ([`Preview::size`]).
    ///
    /// The list has every preview, also one that is not ready to show, such as
    /// the sensor's own values. A program that chooses from it by a rule of its
    /// own asks
    /// [`PreviewFormat::is_ready_to_show`](crate::PreviewFormat::is_ready_to_show).
    ///
    /// # Examples
    ///
    /// Read the bytes of every preview:
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use raw_files::CameraFile;
    ///
    /// fn print_previews(path: &Path) -> raw_files::Result<()> {
    ///     let file = CameraFile::open(path)?;
    ///     for preview in file.previews() {
    ///         let bytes = file.read_preview(preview)?;
    ///         println!("{} pixels, {} bytes", preview.size(), bytes.len());
    ///     }
    ///     Ok(())
    /// }
    /// # fn main() -> raw_files::Result<()> {
    /// #     // A JPEG file of the repository, which a packaged crate leaves out.
    /// #     let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/nikon-z9-fx.jpg");
    /// #     if Path::new(path).exists() {
    /// #         print_previews(Path::new(path))?;
    /// #     }
    /// #     Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn previews(&self) -> &[Preview] {
        &self.previews
    }

    /// What the camera recorded about the picture, read when the file was
    /// opened: the camera and the software that wrote the file, when the
    /// picture was taken, its exposure, the camera's settings, the lens,
    /// the orientation, the sizes and where the camera focused.
    ///
    /// Reading it reads nothing from the file, so it never fails.
    /// [`Metadata`] says which parts are always there, and what `None`
    /// means for the others.
    ///
    /// # Examples
    ///
    /// Print when a picture was taken, and with which camera:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("DSC_0001.NEF")?;
    ///     let metadata = file.metadata();
    ///     if let Some(time) = metadata.capture_time() {
    ///         println!("taken at {time}");
    ///     }
    ///     if let Some(name) = metadata.camera().display_name() {
    ///         println!("with a {name}");
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    /// Every entry of every TIFF directory of the file that raw-files walks,
    /// as the file records it: its directory, tag, field type and count,
    /// and where its value lies, beneath the values
    /// [`metadata`](Self::metadata) reads from them.
    ///
    /// The directories are those of a raw file's or a TIFF picture's TIFF structure, or
    /// of a JPEG's Exif segment: IFD0 and the directories chained after it,
    /// the SubIFDs, and the Exif, GPS and Interoperability IFDs; then a
    /// Nikon, Sony or Canon MakerNote's IFD, with Nikon's preview IFD, also where a
    /// converter keeps it in a DNG; and an ARW's
    /// private directory, SR2Private; and a JPEG's Multi-Picture Format
    /// index. Those of a CR3 are the four that boxes hold: IFD0, the Exif and
    /// the GPS IFD, and Canon's MakerNote; then those of its timed metadata, an Exif
    /// and three MakerNote directories on every file measured. Records a maker enciphers are
    /// entries like any other, whose bytes are given as stored. Each entry was checked when the
    /// file was opened; one that could not be is left out, and counted by
    /// [`Entries::skipped_entries`]. A directory that a link leads to and that
    /// could not be read is left out whole, and listed by
    /// [`Entries::skipped_directories`]. A CR3's directories lie in boxes and in
    /// its timed metadata, with no link to them, so one left out is not listed.
    ///
    /// Reading the entries reads nothing from the file, so it never fails;
    /// [`read_value`](Self::read_value) reads an entry's value.
    ///
    /// # Examples
    ///
    /// List every entry with its value's short form, or why the value could
    /// not be read:
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use raw_files::CameraFile;
    ///
    /// fn print_entries(path: &Path) -> raw_files::Result<()> {
    ///     let file = CameraFile::open(path)?;
    ///     for entry in file.entries() {
    ///         let value = match file.read_value(entry) {
    ///             Ok(value) => value.display().to_string(),
    ///             Err(err) => format!("({err})"),
    ///         };
    ///         println!(
    ///             "{} 0x{:04X} {} {} x {} {value}",
    ///             entry.directory(),
    ///             entry.tag(),
    ///             entry.name().unwrap_or(""),
    ///             entry.field_type(),
    ///             entry.count(),
    ///         );
    ///     }
    ///     Ok(())
    /// }
    /// # fn main() -> raw_files::Result<()> {
    /// #     // A NEF file of the repository, which a packaged crate leaves out.
    /// #     let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/nikon-z9-dx.nef");
    /// #     if Path::new(path).exists() {
    /// #         print_entries(Path::new(path))?;
    /// #     }
    /// #     Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn entries(&self) -> &Entries {
        &self.entries
    }

    /// Reads the value of `entry`, as the file records it, in the byte order
    /// of its directory. A MakerNote record that its maker hides is given as
    /// hidden; [`read_deciphered_value`](Self::read_deciphered_value) gives
    /// it deciphered.
    ///
    /// A value the entry holds itself, of four bytes or fewer, or of up to
    /// eight in the 64-bit form of TIFF, is read from the entry, without
    /// touching the reader, so without waiting for another thread's read. Any
    /// other is read from the
    /// file each time it is asked for: at most [`Limits::max_value_bytes`]
    /// bytes are read into memory, and a value of numbers, such as SHORTs or
    /// RATIONALs, is decoded into a vector of as many bytes again, so the
    /// most held at once is twice the cap. Bytes and text are kept as read.
    ///
    /// # Errors
    ///
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) if the value is
    ///   longer than [`Limits::max_value_bytes`] allows, at the value's
    ///   offset, before anything is allocated or read.
    /// - [`Malformed`](crate::ErrorKind::Malformed) if the value does not
    ///   lie inside this file. That happens when `entry` came from another
    ///   file, since an `Entry` is `Copy` and carries no tie to its file.
    ///   The value of an entry of another file that does lie inside this
    ///   one is read from this file.
    /// - [`Io`](crate::ErrorKind::Io) if the reader fails, as it does when
    ///   the file has shrunk since it was opened.
    ///
    /// # Examples
    ///
    /// Print the camera's Make as text, and the GPS version as numbers:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, Directory, Value, tags};
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("DSC_0001.NEF")?;
    ///     let entries = file.entries();
    ///     if let Some(make) = entries.entry(Directory::Ifd(0), tags::tiff::MAKE) {
    ///         println!("{:?}", file.read_value(&make)?.to_text());
    ///     }
    ///     if let Some(version) = entries.entry(Directory::Gps, tags::gps::GPS_VERSION_ID) {
    ///         if let Value::Byte(bytes) = file.read_value(&version)? {
    ///             println!("GPS version {bytes:?}");
    ///         }
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn read_value(&self, entry: &Entry) -> Result<Value> {
        // A value held in the entry needs no reader, so it takes no lock.
        if let Some(value) = entry.held_value() {
            return Ok(value);
        }
        entry.read(&mut self.source(), self.limits.max_value_bytes())
    }

    /// Reads the value of `entry` deciphered, when it is a record that a
    /// camera maker hides: the whole record, its plain head included, as
    /// the camera wrote it before it was enciphered, in the variant
    /// [`read_value`](Self::read_value) gives.
    ///
    /// Two makers hide the bytes of a few MakerNote records, which
    /// [`read_value`](Self::read_value) gives as the file records them:
    ///
    /// - Sony enciphers 0x2010, 0x900B, 0x9050, 0x9400 to 0x9406, 0x940A,
    ///   0x940C, 0x940E and 0x9416, byte by byte, with no key. A record
    ///   that a program enciphered a second time is deciphered once, and so
    ///   given as the camera enciphered it.
    /// - Nikon encrypts ShotInfo (0x0091), ColorBalance (0x0097) and
    ///   LensData (0x0098) at most of their versions, the four ASCII digits
    ///   each starts with. The key was found when the file was opened, from
    ///   the file: from its serial number and shutter count, through two
    ///   tables measured on files, or from values the file records in the
    ///   clear and the record repeats.
    ///
    /// The same holds in a JPEG file's MakerNote. Nothing marks such an
    /// entry among the [`entries`](Self::entries): this read tells which
    /// ones are. What a deciphered record's bytes mean depends on the body
    /// and the version; [`metadata`](Self::metadata) gives the values
    /// raw-files reads from them.
    ///
    /// `Ok(None)` when the entry is not a hidden record: an entry outside
    /// the MakerNote IFD, under any other tag, of a type other than
    /// UNDEFINED or BYTE, or one of Nikon's records at a version it does
    /// not encrypt or with no version. Nothing is read from the file for an
    /// entry outside the MakerNote IFD, under any other tag or of another
    /// type. In a file that gives a key, a record that ends before the byte
    /// its version is encrypted from is given as it is: nothing of it was
    /// encrypted.
    ///
    /// # Errors
    ///
    /// - [`Unsupported`](crate::ErrorKind::Unsupported) if the record is
    ///   hidden and raw-files cannot decipher it: a Nikon record at a
    ///   version whose encryption is not known, or an encrypted one in a
    ///   file that gives no key. The encryption is not known of a version
    ///   no measured file holds.
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded),
    ///   [`Malformed`](crate::ErrorKind::Malformed) and
    ///   [`Io`](crate::ErrorKind::Io) as for [`read_value`](Self::read_value).
    ///
    /// # Examples
    ///
    /// Print each record a file hides, deciphered, or why it could not be:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, ErrorKind};
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("DSC_0001.NEF")?;
    ///     for entry in file.entries() {
    ///         match file.read_deciphered_value(entry) {
    ///             Ok(Some(value)) => println!("0x{:04X} {}", entry.tag(), value.display()),
    ///             Ok(None) => {}
    ///             Err(err) if err.kind() == ErrorKind::Unsupported => {
    ///                 println!("0x{:04X} not deciphered: {err}", entry.tag());
    ///             }
    ///             Err(err) => return Err(err),
    ///         }
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn read_deciphered_value(&self, entry: &Entry) -> Result<Option<Value>> {
        // A record is bytes: an entry of another type is none, and is
        // not read, whatever its length.
        if entry.directory() != Directory::MakerNote
            || !matches!(entry.field_type(), FieldType::Byte | FieldType::Undefined)
            || !self.cipher.hides(entry.tag())
        {
            return Ok(None);
        }
        let mut value = self.read_value(entry)?;
        let (Value::Byte(record) | Value::Undefined(record)) = &mut value else {
            return Ok(None);
        };
        Ok(self.cipher.decipher(entry.tag(), record)?.then_some(value))
    }

    /// The largest preview that is ready to show: the last of
    /// [`previews`](Self::previews) whose kind
    /// [is a picture to show](crate::PreviewFormat::is_ready_to_show). `None`
    /// when the file has none.
    ///
    /// For a JPEG file, it is the file itself, unless an image the file
    /// carries has more pixels.
    #[must_use]
    pub fn largest_preview(&self) -> Option<Preview> {
        preview::largest(&self.previews)
    }

    /// The smallest preview at least `size`, as wide as its width and as
    /// tall as its height, for filling a box of that size without reading
    /// more than it needs. It chooses among the previews
    /// [ready to show](crate::PreviewFormat::is_ready_to_show), as
    /// [`largest_preview`](Self::largest_preview) does.
    ///
    /// The comparison uses the size as stored, before the preview's
    /// [`orientation`](Preview::orientation) is applied: for a box that the
    /// orientation turns, ask for the box turned, its height as the width
    /// and its width as the height. When no preview is that large, the
    /// largest is returned, so asking for more than the file holds still
    /// gives the best there is. `None` only when the file has no preview that
    /// is ready to show.
    #[must_use]
    pub fn preview_at_least(&self, size: Size) -> Option<Preview> {
        preview::at_least(&self.previews, size)
    }

    /// Reads the bytes of `preview`, exactly as they are stored in the
    /// file, into a new buffer.
    ///
    /// To read several previews, or the previews of many files, reuse one
    /// buffer with [`read_preview_into`](Self::read_preview_into) instead.
    ///
    /// # Errors
    ///
    /// As for [`read_preview_into`](Self::read_preview_into).
    pub fn read_preview(&self, preview: &Preview) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        self.read_preview_into(preview, &mut buf)?;
        Ok(buf)
    }

    /// Reads the bytes of `preview`, exactly as they are stored in the
    /// file, into `buf`.
    ///
    /// `buf` is cleared first, then holds the preview's bytes and nothing
    /// else. Its capacity is kept, so a caller filling a grid of thumbnails
    /// can pass the same buffer for every file and stop reallocating once
    /// it has grown to the largest preview. On error, `buf` is left empty.
    ///
    /// # Errors
    ///
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) if the preview
    ///   is longer than [`Limits::max_preview_bytes`] allows, at the
    ///   preview's offset, before anything is allocated or read. It is
    ///   also returned, whatever the limits, when the preview's bytes
    ///   cannot be held in memory on this platform: a length past what a
    ///   `Vec` can hold, or an allocation that fails.
    /// - [`Malformed`](crate::ErrorKind::Malformed) if the preview does not
    ///   lie inside this file. That happens when `preview` came from
    ///   another file, since a `Preview` is `Copy` and carries no tie to
    ///   its file.
    /// - [`Io`](crate::ErrorKind::Io) if the reader fails.
    pub fn read_preview_into(&self, preview: &Preview, buf: &mut Vec<u8>) -> Result<()> {
        let offset = preview.byte_range().start;
        if preview.byte_len() > self.limits.max_preview_bytes() {
            buf.clear();
            return Err(Error::limit(
                "the preview is longer than max_preview_bytes allows",
                offset,
            ));
        }
        self.source().read_into(offset, preview.byte_len(), buf)
    }

    /// Decodes the raw data of the file into an image of its own, which no
    /// longer needs the file: the samples as the file stores them, decoded
    /// and not developed, with what the file says about them.
    ///
    /// In a file with several raw frames, it is the first.
    /// [`raw_frames`](Self::raw_frames) lists them all, and
    /// [`read_raw_frame`](Self::read_raw_frame) reads any of them.
    ///
    /// `Ok(None)` when the file holds no raw data: a JPEG file or a TIFF
    /// picture. An error is always about raw data the file does hold, and
    /// costs nothing else: the previews and the metadata were read when the
    /// file was opened.
    ///
    /// The raw data of a Canon CR3 is not decoded, whatever the camera. The error
    /// names its compression, CRX, and says whether it is lossless or lossy where
    /// [`CameraSettings::raw_compression`](crate::CameraSettings::raw_compression)
    /// does. Nor is that of a small raw in a Canon CR2, which Canon calls sRAW or mRAW.
    /// The error names it.
    ///
    /// This version decodes these layouts:
    ///
    /// - Nikon's compressed raw data, lossless and lossy, of 12 and 14 bits.
    ///   Nikon's DSLRs, Nikon 1 and Z bodies and the Coolpix A write it, some
    ///   of them as medium and small raws too.
    /// - Nikon's High Efficiency and High Efficiency\*, which many Z bodies write,
    ///   in a build with the [Cargo feature](crate#the-cargo-feature) `jpeg-xs`.
    ///   Its samples take 14 bits. Without the feature, the error names it.
    /// - Sony's lossy compressed raw data, which the cameras' menus call
    ///   Compressed. Most Sony bodies from the DSLR-A700 on write it. Its
    ///   samples take 15 bits, or 14 on the NEX-3 and NEX-5. ARW 6.0 is
    ///   another layout, which is not decoded.
    /// - Sony's lossless compressed raw data at its full size, which the menus
    ///   call Lossless Compressed, or its L size. Many Sony bodies write it, the
    ///   ILCE-1 the first. Its samples take 14 bits.
    /// - Sony's lossless compressed M and S sizes, and the small raw of the D4S
    ///   and the D810. The camera has already demosaiced them.
    /// - The lossless raw data of Sony's first DSLRs: the DSLR-A100, A200, A230,
    ///   A290, A300, A330, A350, A380 and A390. Its samples take 12 bits.
    /// - Uncompressed samples of 14 bits, each in a 16-bit word. Many Nikon
    ///   DSLRs and Sony bodies write it, and the DSC-R1 in its SR2 files.
    /// - Uncompressed samples of 12 or 14 bits, packed with no bits between
    ///   them. Many Nikon DSLRs and Z bodies write it, and the DSLR-A850 and
    ///   DSLR-A900.
    /// - The raw data of Nikon's compact cameras: that of the NRW files, and of
    ///   the NEF files of the E5400, E5700, E8400 and E8800. Its samples take 12
    ///   bits. The Coolpix P330, P7700 and P7800 store them in the upper
    ///   bits of 16, and the image gives the 16.
    /// - The mosaic of a Canon CR2, lossless JPEG that fills the image in vertical
    ///   slices. Canon's DSLRs before CR3, the first EOS M bodies and many PowerShots
    ///   write it. Its samples take 12 or 14 bits.
    /// - The mosaic of a DNG as lossless JPEG. Phones, drones and Pentax, Ricoh
    ///   and Leica bodies write it, and Adobe's converters.
    /// - The uncompressed mosaic of a DNG, of whole numbers of 8 to 16 bits. Phones,
    ///   drones and Leica, Pentax, Ricoh and Sigma bodies write it.
    /// - The linear raw of a DNG, stored in either of these two ways. Of three
    ///   samples a pixel, some phones and programs write it, and it comes as a
    ///   [`LinearRaw`](crate::LinearRaw). Of one, monochrome cameras and film
    ///   scanners do, and it comes as a [`Monochrome`](crate::Monochrome).
    ///
    /// A table that a DNG has for its samples is applied. No other layout of a DNG
    /// is decoded.
    ///
    /// For the raws the camera has demosaiced, the image is a
    /// [`YCbCr`](crate::YCbCr): three planes, the place of the picture and the
    /// chroma's zero, the last two when the file records them. It has no levels
    /// and no gains.
    ///
    /// For every other one but linear raw, the image is a
    /// [`Mosaic`](crate::Mosaic) with its pattern. These are what else it holds,
    /// when the file records it. Linear raw holds what is said here of a DNG, with a
    /// level for each sample of a pixel. A `Monochrome` has no gains.
    ///
    /// - **The place of the picture**, when the file records one.
    /// - **The black level** of a Nikon body that writes BlackLevel in its
    ///   MakerNote (tag 0x003D). The D750, D7200 and D850 and the Z bodies
    ///   do, and the D600, D800 and D7100 do not. The recorded number is on
    ///   the scale of 14-bit samples, whatever the file's depth. So in a file
    ///   of 12 bits, the level to develop with is a quarter of it. Seven compact
    ///   cameras, such as the Coolpix P950, record one number for the whole grid
    ///   (tag 0x0014), on the samples' own scale.
    /// - **The black level of a Sony file**, from Sony's encrypted directory,
    ///   which is read here and never when a file is opened.
    ///   [`entries`](Self::entries) does not list that directory. The DSLR-A100
    ///   has none, and records no level.
    /// - **The white level** of a Sony file that records the DNG standard's
    ///   WhiteLevel (tag 0xC61D), as version 2.3.3 of Sony's format and later
    ///   ones do. The ILCE-9 was the first. In lossy compressed files the
    ///   samples clip a little below the recorded number, at 16372, so that is
    ///   the level to develop with. The encrypted directory holds another number
    ///   under that name, 15360 in every file. It is not given, since samples
    ///   above it are not clipped. No NEF file is known to record a white
    ///   level.
    /// - **The gains of the white balance as shot**, of nearly every body.
    ///   Nikon's come from the MakerNote's WB_RBLevels (tag 0x000C), or from
    ///   its ColorBalance (0x0097) on the D100, D2H, D50, D70 and D70s, which
    ///   write no WB_RBLevels. Those of six compact cameras, such as the
    ///   Coolpix P7000, come from tag 0x0014. The E5700 gives none. Sony's
    ///   come from the encrypted directory, and the DSLR-A100's from a block
    ///   that IFD0 points at. The D1 gives none: its picture was not made with
    ///   the numbers it records.
    ///
    /// - **The levels and the gains of a Canon CR2**, from its MakerNote. Most bodies
    ///   record a black level for each color, and an average too. The level to develop
    ///   with is one number for the whole grid: the average, or else the mean of the
    ///   four. Some of the oldest bodies and the PowerShot G9 record no black level. The
    ///   white level is given as recorded alone, since few files clip at it.
    ///   [`Mosaic::recorded_white_level`](crate::Mosaic::recorded_white_level) shows how
    ///   a program can start from it. Every public CR2 file has gains, but for a multiple
    ///   exposure, which gives none: its samples seem to be balanced already.
    /// - **The levels and the gains of a DNG**, from the tags that its
    ///   specification has for them. A file with no BlackLevel or no WhiteLevel has
    ///   the specification's default as the level to develop with, and no recorded
    ///   one. The gains come from AsShotNeutral. A file that has AsShotWhiteXY in
    ///   its place gives none.
    /// - **The active area and the layout of the places** of a DNG.
    ///
    /// A DNG can ask for steps of processing that must not be left out.
    /// [`RawImage::opcode_list`] gives them, and shows how to ask whether there is
    /// one.
    ///
    /// Some things that the DNG specification defines are in no measured file, and
    /// are checked on files built in the tests alone:
    ///
    /// - a black level that differs by row or column;
    /// - a staggered layout;
    /// - an active area from an odd row or column;
    /// - uncompressed samples of 9, 11, 13 or 15 bits;
    /// - linear raw whose levels differ from one sample of a pixel to the next, or
    ///   whose colors are in another order than red, green and blue;
    /// - samples stored in another order than rows of whole pixels: rows or columns
    ///   in interleaved fields, the pixels of a tile in blocks, or a plane for each
    ///   color of linear raw. The image has them in rows. Blocks that the
    ///   specification does not describe are refused.
    ///
    /// A value that is damaged or out of range is `None`, and costs nothing
    /// else.
    ///
    /// **Measured levels.** Where a file records no black or white level, the
    /// one to develop with can be a level raw-files measured on other files
    /// of its body, such as the D600 or the Z 9. The
    /// [notes on measured levels](https://github.com/kuolas/raw-files/blob/master/docs/formats/measured-levels.md)
    /// list the bodies, with the bit depth, the compression and the ISO
    /// settings each level is given for.
    /// [`recorded_black_levels`](crate::Mosaic::recorded_black_levels) and
    /// [`recorded_white_level`](crate::Mosaic::recorded_white_level) tell a
    /// recorded level from a measured one: they are `None` for the latter.
    ///
    /// A damaged file may give an image with samples that are lost.
    /// [`RawImage::damage`] counts those the decoder knows of, and
    /// [`RawDamage`](crate::RawDamage) says what damage cannot be told. A
    /// program that wants no image with known damage checks it.
    ///
    /// Each call reads and decodes the whole raw data again, tens of
    /// megabytes of it, so a program keeps the image. Other threads can read
    /// from the same handle meanwhile, as [`CameraFile`] says.
    ///
    /// # Errors
    ///
    /// - [`Unsupported`](crate::ErrorKind::Unsupported) if the raw data is
    ///   stored in a way this build does not decode. The error's text
    ///   names the way. That of a DNG that takes a reader of a newer version of
    ///   its specification names the version. A CR3 always gives this error, also
    ///   when a cap or damage leaves it without a raw size.
    /// - [`Malformed`](crate::ErrorKind::Malformed) if what the file says
    ///   of its raw data is wrong:
    ///   - it has no width or height, or a pattern that contradicts itself, or
    ///     linear raw has not one color for each sample of a pixel;
    ///   - a strip or a tile runs past the end of the file, as in a file cut
    ///     short, or they are too small or too few for the picture;
    ///   - a tile reduces its chroma in another way than the file says;
    ///   - what a Nikon MakerNote says of the compression is cut short or
    ///     does not hold together, or the curve of a lossy compressed Sony file
    ///     does not;
    ///   - with the Cargo feature `jpeg-xs`, High Efficiency data states another
    ///     length or size than the file does.
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) if a cap is in
    ///   the way:
    ///   - the samples take more than [`Limits::max_raw_image_bytes`], which
    ///     is checked before their memory is allocated, or more memory than the
    ///     platform can give;
    ///   - the list of the strips or tiles, or what a Nikon MakerNote says of the
    ///     compression, is longer than [`Limits::max_value_bytes`];
    ///   - a cap on the directories left out the one that describes the raw
    ///     data, or the MakerNote.
    /// - [`Io`](crate::ErrorKind::Io) if the reader fails.
    ///
    /// # Examples
    ///
    /// Read the raw data, and say what a file gives in its place:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, ErrorKind, RawImage};
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("DSC00001.ARW")?;
    ///     match file.read_raw_image() {
    ///         Ok(Some(RawImage::Mosaic(mosaic))) => {
    ///             println!("{} samples, {}", mosaic.size(), mosaic.pattern());
    ///             if let Some(damage) = mosaic.damage() {
    ///                 println!(
    ///                     "{} out of range, {} missing",
    ///                     damage.out_of_range_samples(),
    ///                     damage.missing_samples(),
    ///                 );
    ///             }
    ///         }
    ///         Ok(Some(image)) => println!("{}, no mosaic", image.size()),
    ///         Ok(None) => println!("a picture, with no raw data"),
    ///         Err(err) if err.kind() == ErrorKind::Unsupported => {
    ///             println!("only the previews: {err}");
    ///         }
    ///         Err(err) => return Err(err),
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn read_raw_image(&self) -> Result<Option<RawImage>> {
        match &self.raw {
            Some(raw) => raw
                .read(&mut SharedReader::source(&self.src), &self.limits)
                .map(Some),
            None => Ok(None),
        }
    }

    /// The raw frames the file holds: its raw images, all of one scene, in
    /// the order of [`Entries::directories`]. [`RawFrame`] says what each
    /// gives.
    ///
    /// - A NEF or an ARW has one. A smaller copy of the raw data, which some
    ///   bodies write beside it, is no raw frame.
    /// - A DNG has one for each directory that holds raw data at full size,
    ///   which is one in most files. A pixel shift shot can have several. An
    ///   enhanced image, which a program made from the raw data, is no raw
    ///   frame.
    /// - A JPEG file or a TIFF picture has none.
    /// - A CR3 has one, its full-size raw image, which no directory describes. The
    ///   smaller copy beside it is no raw frame. The second image of a Dual Pixel RAW
    ///   file is not listed, since what it holds is not known.
    /// - A CR2 has one, in the directory that its header leads to. A Dual Pixel RAW file
    ///   has a second one, which is no other shot. It has about half the light of the
    ///   first, so it seems to come from one half of each pixel.
    ///   [`CameraSettings::dual_pixel_raw`](crate::CameraSettings::dual_pixel_raw) tells
    ///   such a file.
    ///
    /// The first is the one [`read_raw_image`](Self::read_raw_image) decodes,
    /// and [`Metadata::raw_size`] is its size.
    ///
    /// Listing a raw frame reads nothing from the file, and does not promise
    /// that this version decodes it. The list is also empty for a raw file
    /// whose raw data no sound directory describes, and for a CR3 or a CR2 with no
    /// [`Metadata::raw_size`]. [`Format::is_raw`] tells such a file from a picture.
    /// [`read_raw_image`](Self::read_raw_image) gives the error that says why, but
    /// for a CR3, whose raw data is refused by its compression in any case.
    ///
    /// # Examples
    ///
    /// Decode every shot of a pixel shift file, one after the other:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("photo.dng")?;
    ///     println!("{} raw frames", file.raw_frames().len());
    ///     for frame in file.raw_frames() {
    ///         let image = file.read_raw_frame(frame)?;
    ///         println!("{} samples, damage: {:?}", image.size(), image.damage());
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn raw_frames(&self) -> &[RawFrame] {
        self.raw.as_ref().map_or(&[], RawSource::frames)
    }

    /// Decodes `frame`, one of this file's [`raw_frames`](Self::raw_frames),
    /// as [`read_raw_image`](Self::read_raw_image) decodes the first. That
    /// method's docs say which layouts are decoded and what an image holds.
    ///
    /// There is no `Option` in the result: a file that lists a raw frame
    /// holds its raw data.
    ///
    /// # Errors
    ///
    /// - [`Malformed`](crate::ErrorKind::Malformed) if this file has no raw
    ///   frame equal to `frame`, one of the same size and directory. That
    ///   happens when `frame` came from another file, since a `RawFrame` is
    ///   `Copy` and carries no tie to its file. When this file has one equal
    ///   to it, that one is read.
    /// - Otherwise as for [`read_raw_image`](Self::read_raw_image).
    pub fn read_raw_frame(&self, frame: &RawFrame) -> Result<RawImage> {
        match &self.raw {
            Some(raw) => raw.read_frame(&mut SharedReader::source(&self.src), frame, &self.limits),
            None => Err(formats::foreign_frame()),
        }
    }

    /// The boxes of a file built from boxes, as a Canon CR3 is, in the order of
    /// the file. Each [`FileBox`] gives the boxes inside it. Empty for any other
    /// file, such as a NEF or a JPEG.
    ///
    /// The boxes are read when the file is opened. The list has those of the
    /// file itself and, inside each box that raw-files knows to hold boxes,
    /// those that are there. [`FileBox::children`] says what ends a list early.
    ///
    /// Listing the boxes reads nothing from the file, so it never fails.
    /// [`read_box`](Self::read_box) reads what is in one.
    ///
    /// # Examples
    ///
    /// Say how much each box of the file holds:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("IMG_0001.CR3")?;
    ///     for file_box in file.boxes() {
    ///         println!("{}: {} bytes", file_box.box_type(), file_box.payload_len());
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn boxes(&self) -> &[FileBox] {
        &self.boxes
    }

    /// The first box of type `box_type` among the [`boxes`](Self::boxes) of the
    /// file itself. `None` for a file that has none, such as a NEF.
    ///
    /// It does not look inside a box. [`FileBox::first_child`] does, one level
    /// at a time.
    ///
    /// # Examples
    ///
    /// Count the tracks of a CR3, which are inside its `moov` box:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    /// use raw_files::box_types::iso;
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("IMG_0001.CR3")?;
    ///     if let Some(movie) = file.first_box(iso::MOOV) {
    ///         let inside = movie.children().iter();
    ///         let tracks = inside.filter(|found| found.box_type() == iso::TRAK);
    ///         println!("{} tracks", tracks.count());
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn first_box(&self, box_type: BoxType) -> Option<&FileBox> {
        file_box::first_of(&self.boxes, box_type)
    }

    /// Reads the payload of `file_box`, exactly as the file stores it: the bytes
    /// of its [`payload_range`](FileBox::payload_range).
    ///
    /// The box of a CR3 that holds the picture data, `mdat`, is longer than the
    /// default cap. A program with the file in memory takes it by its range.
    ///
    /// # Errors
    ///
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) if the payload is
    ///   longer than [`Limits::max_box_bytes`] allows, at the payload's offset,
    ///   before anything is allocated or read. It is also returned, whatever the
    ///   limits, when this platform cannot hold the bytes in memory.
    /// - [`Malformed`](crate::ErrorKind::Malformed) if the box does not lie
    ///   inside this file. That happens when `file_box` came from another file,
    ///   since a `FileBox` carries no tie to its file. A box of another file that
    ///   does lie inside this one is read from this file.
    /// - [`Io`](crate::ErrorKind::Io) if the reader fails.
    ///
    /// # Examples
    ///
    /// Print the version text of a CR3's format, from Canon's box inside `moov`:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    /// use raw_files::box_types::{canon, extended, iso};
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("IMG_0001.CR3")?;
    ///     let version = file
    ///         .first_box(iso::MOOV)
    ///         .and_then(|movie| movie.first_child(extended::CANON))
    ///         .and_then(|canon_box| canon_box.first_child(canon::CNCV));
    ///     if let Some(version) = version {
    ///         println!("{}", String::from_utf8_lossy(&file.read_box(version)?));
    ///     }
    ///     Ok(())
    /// }
    /// ```
    pub fn read_box(&self, file_box: &FileBox) -> Result<Vec<u8>> {
        let start = file_box.payload_range().start;
        let len = file_box.payload_len();
        if len > self.limits.max_box_bytes() {
            return Err(Error::limit(
                "the box is longer than max_box_bytes allows",
                start,
            ));
        }
        let mut bytes = Vec::new();
        self.source().read_into(start, len, &mut bytes)?;
        Ok(bytes)
    }

    /// Returns the reader, giving up the handle.
    ///
    /// The reader's position is unspecified: seek before reading from it.
    #[must_use = "the handle and its reader are dropped if the result is not used"]
    pub fn into_inner(self) -> R {
        // Recovered from a panicked read as `source` recovers it.
        let src = self
            .src
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        src.into_inner()
    }

    /// The source, locked for one read; the lock is released when the
    /// guard is dropped, at the end of the read's statement.
    ///
    /// A lock left poisoned by a read that panicked is taken all the same, as
    /// [`io::lock`] says. Decoding raw data takes many reads, so it locks the
    /// source for each of them, through a [`SharedReader`].
    ///
    /// Nothing called while the guard is held reaches the handle, so a
    /// thread never waits for a lock it holds.
    fn source(&self) -> MutexGuard<'_, Source<R>> {
        io::lock(&self.src)
    }
}

/// Shows the format, the previews, the metadata, the number of entries, the
/// number of boxes at every depth and the limits the file is read under. It
/// never shows the reader, which need not be `Debug`, nor each entry or box,
/// which would bury the rest.
impl<R> fmt::Debug for CameraFile<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CameraFile")
            .field("format", &self.format)
            .field("previews", &self.previews)
            .field("metadata", &self.metadata)
            .field("entries", &self.entries.len())
            .field("boxes", &file_box::count(&self.boxes))
            .field("limits", &self.limits)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
