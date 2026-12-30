// SPDX-License-Identifier: GPL-3.0-or-later

//! The boxes of a file built from boxes, as a Canon CR3 is: [`FileBox`], one
//! box with its place in the file and the boxes inside it, and [`BoxType`],
//! the four characters that say what a box is.

use std::fmt;
use std::mem;
use std::ops::Range;

/// One box of a file built from boxes, as a Canon CR3 is.
///
/// MP4 and HEIF files are built from boxes too, which ISO/IEC 14496-12
/// defines. A box has a size, a type of four characters and a payload. The
/// payload of some boxes is more boxes, which [`children`](Self::children)
/// gives.
///
/// [`CameraFile::boxes`](crate::CameraFile::boxes) lists the boxes of a file,
/// and [`CameraFile::read_box`](crate::CameraFile::read_box) reads the payload
/// of one. Only a file gives a `FileBox`, so it has no public constructor.
///
/// A `FileBox` owns the boxes inside it, so it is `Clone` and not `Copy`.
///
/// # Examples
///
/// Print every box of a file, each below the one that holds it:
///
/// ```no_run
/// use raw_files::{CameraFile, FileBox};
///
/// fn print_boxes(boxes: &[FileBox], depth: usize) {
///     for file_box in boxes {
///         let indent = "  ".repeat(depth);
///         println!("{indent}{} at {:?}", file_box.box_type(), file_box.byte_range());
///         print_boxes(file_box.children(), depth + 1);
///     }
/// }
///
/// fn main() -> raw_files::Result<()> {
///     let file = CameraFile::open("IMG_0001.CR3")?;
///     print_boxes(file.boxes(), 0);
///     Ok(())
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FileBox {
    box_type: BoxType,
    extended_type: Option<[u8; 16]>,
    start: u64,
    payload_start: u64,
    end: u64,
    children: Vec<FileBox>,
}

impl FileBox {
    /// The box of type `box_type`, and of `extended_type` when it is a `uuid`
    /// box, that lies at `bytes` in the file and whose payload starts at
    /// `payload_start`. It holds no boxes until
    /// [`set_children`](Self::set_children) gives it some.
    ///
    /// The payload starts inside `bytes` or at its end, which the box walk
    /// checks.
    pub(crate) fn new(
        box_type: BoxType,
        extended_type: Option<[u8; 16]>,
        bytes: Range<u64>,
        payload_start: u64,
    ) -> Self {
        Self {
            box_type,
            extended_type,
            start: bytes.start,
            payload_start,
            end: bytes.end,
            children: Vec::new(),
        }
    }

    /// Sets the boxes inside this one.
    pub(crate) fn set_children(&mut self, children: Vec<FileBox>) {
        self.children = children;
    }

    /// The four characters that say what the box is, such as `moov`.
    ///
    /// The type `uuid` says only that a company defined the box:
    /// [`extended_type`](Self::extended_type) says which box it is.
    #[must_use]
    pub fn box_type(&self) -> BoxType {
        self.box_type
    }

    /// The 16 bytes that say which box a `uuid` box is. `None` for a box of any
    /// other type.
    ///
    /// [`box_types::extended`](crate::box_types::extended) names those that
    /// raw-files reads.
    #[must_use]
    pub fn extended_type(&self) -> Option<[u8; 16]> {
        self.extended_type
    }

    /// Where the whole box lies in the file, its size and its type included.
    #[must_use]
    pub fn byte_range(&self) -> Range<u64> {
        self.start..self.end
    }

    /// Where the payload of the box lies in the file: every byte after its
    /// size, its type and, in a `uuid` box, its
    /// [`extended_type`](Self::extended_type).
    ///
    /// Many boxes start their payload with a version and flags, four bytes that
    /// are part of this range. The standard has a narrower payload for such a
    /// box, without them. Nothing in a box says whether it has them.
    ///
    /// A program that has the file in memory takes the payload from it by this
    /// range, and copies nothing.
    #[must_use]
    pub fn payload_range(&self) -> Range<u64> {
        self.payload_start..self.end
    }

    /// The boxes inside this one, in the order of the file.
    ///
    /// Empty for a box that raw-files does not know to hold boxes. That is one
    /// that holds something else, such as a JPEG, and also one of a type or a
    /// version it does not know.
    ///
    /// The boxes may start after the payload does. A few boxes have a count or
    /// other fields first.
    ///
    /// Three things end the list early:
    ///
    /// - a box whose size cannot be right. It and what follows it in this box
    ///   are not listed, since only its size says where the next box starts;
    /// - the cap on the number of boxes ([`Limits::max_boxes`](crate::Limits::max_boxes));
    /// - the cap on how deep they nest
    ///   ([`Limits::max_box_depth`](crate::Limits::max_box_depth)), at which a
    ///   box is listed without those inside it.
    ///
    /// No error says so. A sign of it is a last child that ends before the
    /// payload does.
    #[must_use]
    pub fn children(&self) -> &[FileBox] {
        &self.children
    }

    /// The first box of type `box_type` among the [`children`](Self::children).
    ///
    /// Two `uuid` boxes have one `BoxType`, so a program finds one of them by
    /// its [`extended_type`](Self::extended_type).
    ///
    /// # Examples
    ///
    /// Find the box where a CR3 file keeps the version text of its format:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    /// use raw_files::box_types::{canon, extended, iso};
    ///
    /// fn main() -> raw_files::Result<()> {
    ///     let file = CameraFile::open("IMG_0001.CR3")?;
    ///     let movie = file.boxes().iter().find(|found| found.box_type() == iso::MOOV);
    ///     let version = movie
    ///         .and_then(|movie| {
    ///             let mut inside = movie.children().iter();
    ///             inside.find(|found| found.extended_type() == Some(extended::CANON))
    ///         })
    ///         .and_then(|canon_box| canon_box.child(canon::CNCV));
    ///     if let Some(version) = version {
    ///         let text = file.read_box(version)?;
    ///         println!("{}", String::from_utf8_lossy(&text));
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn child(&self, box_type: BoxType) -> Option<&FileBox> {
        self.children
            .iter()
            .find(|child| child.box_type == box_type)
    }
}

/// Drops the boxes inside from a list, not each inside the drop of the one
/// around it. Otherwise a file read without a cap on depth could use up the stack
/// where it is opened, when the boxes of a file that is refused are dropped.
impl Drop for FileBox {
    fn drop(&mut self) {
        let mut left = mem::take(&mut self.children);
        while let Some(mut inner) = left.pop() {
            left.append(&mut inner.children);
        }
    }
}

/// How many boxes `boxes` lists, those inside each included.
///
/// It keeps the boxes still to count in a list of its own, so boxes nested
/// without a cap do not use up the stack.
pub(crate) fn count(boxes: &[FileBox]) -> usize {
    let mut counted: usize = 0;
    let mut left = vec![boxes];
    while let Some(boxes) = left.pop() {
        counted = counted.saturating_add(boxes.len());
        left.extend(boxes.iter().map(FileBox::children));
    }
    counted
}

/// The type of a box: the four characters that say what it is, such as
/// `moov`.
///
/// It prints as those characters. The standard has them from the space to the
/// tilde of ASCII. Any other byte, and the backslash, prints as `\x` and two
/// digits, such as `\xA9`.
///
/// [`box_types`](crate::box_types) has a constant for each type that raw-files
/// reads.
///
/// # Examples
///
/// ```
/// use raw_files::{BoxType, box_types};
///
/// let movie = BoxType::new(*b"moov");
/// assert_eq!(movie, box_types::iso::MOOV);
/// assert_eq!(movie.to_string(), "moov");
/// assert_eq!(movie.to_bytes(), [0x6D, 0x6F, 0x6F, 0x76]);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoxType([u8; 4]);

impl BoxType {
    /// The type whose four characters are `bytes`, in the order of the file.
    #[must_use]
    pub const fn new(bytes: [u8; 4]) -> Self {
        Self(bytes)
    }

    /// The four characters, in the order of the file.
    #[must_use]
    pub const fn to_bytes(self) -> [u8; 4] {
        self.0
    }
}

impl fmt::Display for BoxType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            match byte {
                b'\\' => f.write_str("\\x5C")?,
                0x20..=0x7E => write!(f, "{}", char::from(byte))?,
                _ => write!(f, "\\x{byte:02X}")?,
            }
        }
        Ok(())
    }
}

/// Shows the characters as text, such as `BoxType("moov")`.
impl fmt::Debug for BoxType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = self.to_string().replace('"', "\\\"");
        write!(f, "BoxType(\"{text}\")")
    }
}

#[cfg(test)]
mod tests;
