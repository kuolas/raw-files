// SPDX-License-Identifier: GPL-3.0-or-later

//! The error type: what went wrong, by category, and where in the file;
//! and the crate's rule for damage, [`skip_damage`], which turns damage in
//! the file into `None` and keeps a failure of the reader as an error.

use std::borrow::Cow;
use std::fmt;
use std::io;

/// A specialized [`Result`](std::result::Result) whose error defaults to
/// raw-files' [`Error`].
///
/// # Examples
///
/// A function that opens a file returns `Result<T>`, and `?` passes the
/// error on. The error type can also be named, as for a constructor that
/// refuses its arguments:
///
/// ```
/// use raw_files::{CameraFile, ErrorKind, Rational, Result, ValueError};
///
/// /// How many previews a file holds.
/// fn preview_count(bytes: &[u8]) -> Result<usize> {
///     Ok(CameraFile::from_bytes(bytes)?.previews().len())
/// }
///
/// let err = preview_count(b"not a camera file").unwrap_err();
/// assert_eq!(err.kind(), ErrorKind::UnknownFormat);
///
/// let refused: Result<Rational, ValueError> = Rational::new(1, 0);
/// assert_eq!(refused, Err(ValueError::ZeroDenominator));
/// ```
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// An error from reading a camera file: a RAW file, a JPEG or a TIFF
/// picture.
///
/// [`kind()`](Error::kind) says what went wrong, by category, and
/// [`offset()`](Error::offset) says where, when that is known.
/// An error that came from the reader keeps the [`io::Error`] as its
/// [`source()`](std::error::Error::source).
///
/// `Error` is neither `Clone` nor `PartialEq`, since the [`io::Error`] it
/// may keep is neither. Compare errors by their [`kind()`](Error::kind).
///
/// # Examples
///
/// Say what went wrong. An I/O error's own text does not say what the
/// reader reported, so that is printed from its source:
///
/// ```
/// use std::error::Error as _;
/// use std::io;
///
/// use raw_files::{CameraFile, Error, ErrorKind};
///
/// fn describe(err: &Error) -> String {
///     match (err.kind(), err.source()) {
///         (ErrorKind::Io, Some(cause)) => format!("could not read the file: {cause}"),
///         (ErrorKind::Malformed, _) => format!("the file is damaged: {err}"),
///         _ => format!("cannot read this file: {err}"),
///     }
/// }
///
/// // `?` turns a reader's error into this one, as `from` does.
/// let err = Error::from(io::Error::other("the card was removed"));
/// assert_eq!(describe(&err), "could not read the file: the card was removed");
/// assert_eq!(err.offset(), None);
///
/// // A TIFF header whose first directory starts at byte 8, where the
/// // file ends.
/// let err = CameraFile::from_bytes(b"II*\0\x08\0\0\0").unwrap_err();
/// assert_eq!(
///     describe(&err),
///     "the file is damaged: data runs past the end of the file at byte 8",
/// );
/// assert_eq!(err.offset(), Some(8));
/// ```
// Boxed so that the error is one pointer wide and `Result<T>` stays small.
pub struct Error(Box<Inner>);

struct Inner {
    kind: ErrorKind,
    message: Cow<'static, str>,
    offset: Option<u64>,
    source: Option<io::Error>,
}

/// The category of an [`Error`].
///
/// More categories may be added, so a `match` on this type needs a wildcard
/// arm. The categories order as they are listed, and a new category is
/// added after the existing ones, so an order once observed holds.
///
/// As text, [`name`](Self::name) and [`Display`](fmt::Display), a
/// category is a few lowercase words with no final period, such as
/// "malformed file", so that it reads in front of an error's own text.
/// An [`Error`]'s own text is its message, followed by the byte offset
/// when it is known; it does not name the category. An I/O error's own
/// message is "I/O error", the name of its category: what the reader
/// reported is the error's [`source()`](std::error::Error::source).
///
/// # Examples
///
/// Name the category before the error's own text, as a log line would:
///
/// ```
/// use raw_files::{CameraFile, ErrorKind};
///
/// // A TIFF header whose first directory starts at byte 8, where the
/// // file ends.
/// let err = CameraFile::from_bytes(b"II*\0\x08\0\0\0").unwrap_err();
/// assert_eq!(err.kind(), ErrorKind::Malformed);
/// assert_eq!(
///     format!("{}: {err}", err.kind()),
///     "malformed file: data runs past the end of the file at byte 8",
/// );
/// ```
///
/// Tell a damaged file from one that crosses a limit. The same bytes give
/// either, by the limits they are opened under:
///
/// ```
/// use raw_files::{CameraFile, ErrorKind, Limits, Options};
///
/// // A TIFF header whose first directory starts at byte 8, where the
/// // file ends.
/// let header = b"II*\0\x08\0\0\0";
/// let damaged = CameraFile::from_bytes(header).unwrap_err();
/// assert_eq!(damaged.kind(), ErrorKind::Malformed);
///
/// // The same bytes, opened under a limit of no directories at all.
/// let limits = Limits::default().with_max_ifds(0);
/// let capped = Options::new().with_limits(limits).from_bytes(header).unwrap_err();
/// assert_eq!(capped.kind(), ErrorKind::LimitExceeded);
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ErrorKind {
    /// The reader failed, including when the file shrank while it was being
    /// read.
    Io,
    /// The file is not a RAW file, a JPEG file or a TIFF picture that this
    /// version of raw-files recognizes.
    ///
    /// A JPEG file is of unknown format too when it has no frame header
    /// that gives the picture's size, as one cut short before it. So is a
    /// JPEG file whose picture is stored lossless. So is a file built from boxes
    /// that is no CR3, such as an MP4 movie or a HEIF picture.
    UnknownFormat,
    /// The file was recognized, but this variant of its format, or this
    /// feature of it, is not supported. This version of raw-files returns
    /// it for two things:
    ///
    /// - raw data stored in a way it does not decode, which the error's
    ///   text names
    ///   ([`CameraFile::read_raw_image`](crate::CameraFile::read_raw_image)).
    ///   Where a [Cargo feature](crate#the-cargo-feature) that is off would add
    ///   the decoder, the text names the feature too;
    /// - a record a camera maker enciphers that it cannot decipher
    ///   ([`CameraFile::read_deciphered_value`](crate::CameraFile::read_deciphered_value)).
    Unsupported,
    /// The file contradicts itself or its format. A read gives it too for
    /// a preview, an entry or a raw frame that another file gave and this
    /// one does not have.
    Malformed,
    /// Reading the file would cross a limit set by
    /// [`Limits`](crate::Limits), or needs more memory than this platform
    /// can give.
    LimitExceeded,
}

impl ErrorKind {
    /// The category's name, in lowercase and with no final period, for a
    /// log line or a table of counts: "I/O error", "unknown format",
    /// "unsupported file", "malformed file" or "limit exceeded".
    /// [`Display`](fmt::Display) writes the same.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Io => "I/O error",
            Self::UnknownFormat => "unknown format",
            Self::Unsupported => "unsupported file",
            Self::Malformed => "malformed file",
            Self::LimitExceeded => "limit exceeded",
        }
    }
}

impl fmt::Display for ErrorKind {
    /// Writes [`name`](ErrorKind::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl Error {
    fn new(
        kind: ErrorKind,
        message: Cow<'static, str>,
        offset: Option<u64>,
        source: Option<io::Error>,
    ) -> Self {
        Self(Box::new(Inner {
            kind,
            message,
            offset,
            source,
        }))
    }

    /// Returns the category of this error.
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        self.0.kind
    }

    /// Returns the byte offset where the problem was found, when it is
    /// known. It counts in the bytes that were read: the file's, or those
    /// given to [`Xmp::from_bytes`](crate::Xmp::from_bytes) or
    /// [`Iim::from_bytes`](crate::Iim::from_bytes).
    ///
    /// - [`Malformed`](ErrorKind::Malformed) and
    ///   [`LimitExceeded`](ErrorKind::LimitExceeded) give one. A raw frame
    ///   of another file is the exception, since no byte of this file is
    ///   wrong.
    /// - [`UnknownFormat`](ErrorKind::UnknownFormat) and
    ///   [`Unsupported`](ErrorKind::Unsupported) give `None`: the error is
    ///   about the whole file or record.
    /// - [`Io`](ErrorKind::Io) gives one when the file ended before the
    ///   length it had when it was opened. Otherwise it gives `None`.
    #[must_use]
    pub fn offset(&self) -> Option<u64> {
        self.0.offset
    }
}

// The constructors the rest of the crate builds errors with.
impl Error {
    /// The file contradicts itself or its format at byte `offset`.
    pub(crate) fn malformed(message: impl Into<Cow<'static, str>>, offset: u64) -> Self {
        Self::new(ErrorKind::Malformed, message.into(), Some(offset), None)
    }

    /// What was asked for is another file's, and this file has none like it.
    /// There is no offset, since no byte of this file is wrong.
    pub(crate) fn of_another_file(message: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorKind::Malformed, message.into(), None, None)
    }

    /// The file is not a RAW file, a JPEG file or a TIFF picture this
    /// version recognizes.
    pub(crate) fn unknown_format(message: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorKind::UnknownFormat, message.into(), None, None)
    }

    /// The file is recognized, but this variant or feature is not supported.
    pub(crate) fn unsupported(message: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorKind::Unsupported, message.into(), None, None)
    }

    /// Reading on from byte `offset` would cross a limit.
    pub(crate) fn limit(message: impl Into<Cow<'static, str>>, offset: u64) -> Self {
        Self::new(ErrorKind::LimitExceeded, message.into(), Some(offset), None)
    }

    /// The reader failed with `source` while reading at byte `offset`.
    ///
    /// For a reader error whose place in the file matters, such as the file
    /// ending early because it shrank after it was opened. Other reader
    /// errors convert with `From<io::Error>`, without an offset, so that they
    /// convert back to the original [`io::Error`].
    pub(crate) fn io_at(source: io::Error, offset: u64) -> Self {
        Self::new(
            ErrorKind::Io,
            Cow::Borrowed("I/O error"),
            Some(offset),
            Some(source),
        )
    }
}

/// Turns damage in the file into `None`, keeping only a failure of the
/// reader as an error.
///
/// The rule wherever damage should cost only the part of the file it
/// touches. For example, past IFD0, an IFD that cannot be parsed or a tag
/// value that cannot be read costs the walk only what it would have led
/// to, the preview finder skips an IFD whose tags it cannot read, and a
/// NEF MakerNote that does not hold together costs only its own preview. An
/// `Io` error is not damage: it says nothing about the file, and the
/// reader may fail again on the next read.
pub(crate) fn skip_damage<T>(result: Result<T>) -> Result<Option<T>> {
    Ok(damage_kind(result)?.ok())
}

/// As [`skip_damage`], keeping what the damage was: the value, or the kind
/// of what stopped the read in its place, `LimitExceeded` for a cap of
/// [`Limits`](crate::Limits) and `Malformed` for any other damage. A
/// failure of the reader stays an error.
///
/// For a reader that lists a directory it left out with the cause, as
/// [`Entries::skipped_directories`](crate::Entries::skipped_directories)
/// gives it.
pub(crate) fn damage_kind<T>(result: Result<T>) -> Result<std::result::Result<T, ErrorKind>> {
    match result {
        Ok(value) => Ok(Ok(value)),
        Err(err) => match err.kind() {
            ErrorKind::Io => Err(err),
            ErrorKind::LimitExceeded => Ok(Err(ErrorKind::LimitExceeded)),
            _ => Ok(Err(ErrorKind::Malformed)),
        },
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Error")
            .field("kind", &self.0.kind)
            .field("message", &self.0.message)
            .field("offset", &self.0.offset)
            .field("source", &self.0.source)
            .finish()
    }
}

// The source's own text is left out: callers reach it through `source()`.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.message)?;
        if let Some(offset) = self.0.offset {
            write!(f, " at byte {offset}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0
            .source
            .as_ref()
            .map(|source| source as &(dyn std::error::Error + 'static))
    }
}

/// Converts a reader's error to an [`ErrorKind::Io`] error without an offset,
/// keeping the [`io::Error`] as its source.
///
/// An [`io::Error`] that wraps a raw-files error, as converting an [`Error`]
/// to an [`io::Error`] does, gives that error back unchanged, with its kind
/// and offset.
impl From<io::Error> for Error {
    fn from(source: io::Error) -> Self {
        match source.downcast::<Error>() {
            Ok(err) => err,
            Err(source) => Self::new(
                ErrorKind::Io,
                Cow::Borrowed("I/O error"),
                None,
                Some(source),
            ),
        }
    }
}

/// Converts the error to an [`io::Error`], for callers working in terms of
/// `io::Result`.
///
/// An error that came from the reader converts back to the original
/// [`io::Error`], unchanged, unless it carries a byte offset. Otherwise the
/// raw-files error is wrapped, and stays reachable through
/// [`io::Error::get_ref`]. The wrapper's [`io::ErrorKind`] is the reader's own
/// for [`ErrorKind::Io`], [`Unsupported`](io::ErrorKind::Unsupported) for
/// [`ErrorKind::Unsupported`], and
/// [`InvalidData`](io::ErrorKind::InvalidData) otherwise.
impl From<Error> for io::Error {
    fn from(mut err: Error) -> Self {
        if err.0.kind == ErrorKind::Io
            && err.0.offset.is_none()
            && let Some(source) = err.0.source.take()
        {
            return source;
        }
        // No wildcard arm: a new `ErrorKind` needs its own decision here.
        let kind = match err.0.kind {
            ErrorKind::Io => err
                .0
                .source
                .as_ref()
                .map_or(io::ErrorKind::Other, io::Error::kind),
            ErrorKind::Unsupported => io::ErrorKind::Unsupported,
            ErrorKind::UnknownFormat | ErrorKind::Malformed | ErrorKind::LimitExceeded => {
                io::ErrorKind::InvalidData
            }
        };
        io::Error::new(kind, err)
    }
}

#[cfg(test)]
mod tests;
