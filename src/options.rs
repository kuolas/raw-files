// SPDX-License-Identifier: GPL-3.0-or-later

//! The options a file is opened with.

use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

use crate::camera_file::CameraFile;
use crate::error::Result;
use crate::iim::Iim;
use crate::limits::Limits;
use crate::xmp::Xmp;

/// How to open a camera file, a RAW file, a JPEG or a TIFF picture, or read
/// an XMP sidecar or an IIM block: today, with which [`Limits`].
///
/// The defaults suit untrusted files, and opening with them is what
/// [`CameraFile::open`], [`CameraFile::from_bytes`] and
/// [`CameraFile::from_reader`] do: `CameraFile::open(path)` is
/// `Options::new().open(path)`. Build an `Options` to open files with other
/// limits; more options will join them as the library grows. `Options` is
/// `Clone` and not `Copy`.
///
/// # Examples
///
/// ```
/// use raw_files::{ErrorKind, Limits, Options};
///
/// let limits = Limits::default().with_max_preview_bytes(16 * 1024 * 1024);
/// let options = Options::new().with_limits(limits);
/// assert_eq!(options.limits().max_preview_bytes(), 16 * 1024 * 1024);
/// let err = options.from_bytes(b"not a RAW file").unwrap_err();
/// assert_eq!(err.kind(), ErrorKind::UnknownFormat);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Options {
    limits: Limits,
}

impl Options {
    /// The default options: [`Limits::default()`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the limits that files opened with these options are read
    /// under, in place of those set before; [`limits`](Self::limits) reads
    /// them.
    #[must_use]
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    /// The limits that files opened with these options are read under:
    /// [`Limits::default()`] until [`with_limits`](Self::with_limits) sets
    /// others.
    #[must_use]
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Opens the file at `path` with these options.
    ///
    /// See [`CameraFile::open`], which this is with the default options.
    ///
    /// # Errors
    ///
    /// [`Io`](crate::ErrorKind::Io) if the file cannot be opened, and
    /// otherwise as for [`from_reader`](Self::from_reader).
    pub fn open(&self, path: impl AsRef<Path>) -> Result<CameraFile<File>> {
        self.from_reader(File::open(path)?)
    }

    /// Opens a file that is already in memory with these options.
    ///
    /// See [`CameraFile::from_bytes`], which this is with the default options.
    ///
    /// # Errors
    ///
    /// As for [`from_reader`](Self::from_reader).
    pub fn from_bytes<'a>(&self, bytes: &'a [u8]) -> Result<CameraFile<Cursor<&'a [u8]>>> {
        self.from_reader(Cursor::new(bytes))
    }

    /// Opens the file that `reader` reads with these options.
    ///
    /// See [`CameraFile::from_reader`], which this is with the default options.
    /// The reader is taken by value; pass `&mut reader` to keep it.
    ///
    /// # Errors
    ///
    /// As for [`CameraFile::from_reader`].
    ///
    /// # Examples
    ///
    /// Try a file under tight limits, and keep its reader to try again:
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// use raw_files::{ErrorKind, Limits, Options};
    ///
    /// // A TIFF header whose first directory starts at byte 8, where the
    /// // file ends.
    /// let mut reader = Cursor::new(b"II*\0\x08\0\0\0");
    /// let tight = Options::new().with_limits(Limits::default().with_max_ifds(0));
    /// let capped = tight.from_reader(&mut reader).unwrap_err();
    /// assert_eq!(capped.kind(), ErrorKind::LimitExceeded);
    ///
    /// let damaged = Options::new().from_reader(&mut reader).unwrap_err();
    /// assert_eq!(damaged.kind(), ErrorKind::Malformed);
    /// ```
    pub fn from_reader<R: Read + Seek>(&self, reader: R) -> Result<CameraFile<R>> {
        CameraFile::new(reader, self.limits)
    }

    /// Reads the XMP sidecar file at `path` under these options' limits.
    ///
    /// See [`Xmp::open`], which this is with the default options, for how
    /// sidecars are named.
    ///
    /// # Errors
    ///
    /// [`Io`](crate::ErrorKind::Io) if the file cannot be opened, and
    /// otherwise as for [`xmp_from_reader`](Self::xmp_from_reader).
    pub fn open_xmp(&self, path: impl AsRef<Path>) -> Result<Xmp> {
        self.xmp_from_reader(File::open(path)?)
    }

    /// Reads an XMP packet, or a sidecar file's whole text, from `bytes`
    /// under these options' limits.
    ///
    /// See [`Xmp::from_bytes`], which this is with the default options.
    ///
    /// # Errors
    ///
    /// As for [`Xmp::from_bytes`], with these options' limits.
    pub fn xmp_from_bytes(&self, bytes: &[u8]) -> Result<Xmp> {
        Xmp::read(bytes, &self.limits)
    }

    /// Reads an XMP packet, or a sidecar file's whole text, from `reader`
    /// under these options' limits: at most
    /// [`Limits::max_value_bytes`] of it.
    ///
    /// See [`Xmp::from_reader`], which this is with the default options. The
    /// reader is taken by value; pass `&mut reader` to keep it.
    ///
    /// # Errors
    ///
    /// As for [`Xmp::from_reader`], with these options' limits.
    ///
    /// # Examples
    ///
    /// Try a sidecar under a tight limit, and keep its reader to try again:
    ///
    /// ```
    /// use std::io::{Cursor, Seek};
    ///
    /// use raw_files::{ErrorKind, Limits, Options};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let sidecar = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"/>"#;
    /// let mut reader = Cursor::new(sidecar);
    /// let tight = Options::new().with_limits(Limits::default().with_max_value_bytes(16));
    /// let err = tight.xmp_from_reader(&mut reader).unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    ///
    /// reader.rewind()?;
    /// let xmp = Options::new().xmp_from_reader(&mut reader)?;
    /// assert!(xmp.is_empty());
    /// # Ok(())
    /// # }
    /// ```
    pub fn xmp_from_reader(&self, reader: impl Read) -> Result<Xmp> {
        Xmp::read_from(reader, &self.limits)
    }

    /// Reads an IIM block from `bytes` under these options' limits.
    ///
    /// See [`Iim::from_bytes`], which this is with the default options.
    ///
    /// # Errors
    ///
    /// As for [`Iim::from_bytes`], with these options' limits.
    pub fn iim_from_bytes(&self, bytes: &[u8]) -> Result<Iim> {
        Iim::read(bytes, &self.limits)
    }
}

#[cfg(test)]
mod tests;
