// SPDX-License-Identifier: GPL-3.0-or-later

//! The boxes of a file built from boxes, as a Canon CR3 is: [`FileBox`], one
//! box with its place in the file and the boxes inside it, and [`BoxType`],
//! which says what a box is.

use std::fmt;
use std::mem;
use std::ops::Range;

/// One box of a file built from boxes, as a Canon CR3 is.
///
/// MP4 and HEIF files are built from boxes too, which ISO/IEC 14496-12
/// defines. A box has a size, a type and a payload. The payload of some boxes
/// is more boxes, which [`children`](Self::children) gives.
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
    start: u64,
    payload_start: u64,
    end: u64,
    children: Vec<FileBox>,
}

impl FileBox {
    /// The box of type `box_type` that lies at `bytes` in the file and whose
    /// payload starts at `payload_start`. It holds no boxes until
    /// [`set_children`](Self::set_children) gives it some.
    ///
    /// The payload starts inside `bytes` or at its end, which the box walk
    /// checks.
    pub(crate) fn new(box_type: BoxType, bytes: Range<u64>, payload_start: u64) -> Self {
        Self {
            box_type,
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

    /// What the box is: four characters, such as `moov`, or the 16 bytes of a box
    /// that a company defined.
    #[must_use]
    pub fn box_type(&self) -> BoxType {
        self.box_type
    }

    /// Where the whole box lies in the file, its size and its type included.
    #[must_use]
    pub fn byte_range(&self) -> Range<u64> {
        self.start..self.end
    }

    /// Where the payload of the box lies in the file: every byte after its
    /// size and its type. An [`Extended`](BoxType::Extended) type takes 20 bytes
    /// there, the four of `uuid` and its own 16.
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

    /// How many bytes the payload takes: what
    /// [`CameraFile::read_box`](crate::CameraFile::read_box) reads, and what
    /// [`Limits::max_box_bytes`](crate::Limits::max_box_bytes) caps.
    #[must_use]
    pub fn payload_len(&self) -> u64 {
        self.end - self.payload_start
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
    /// A box can hold several of one type, as `moov` holds a `trak` for each
    /// track. The [`children`](Self::children) give them all.
    /// [`CameraFile::first_box`](crate::CameraFile::first_box) finds a box of the
    /// file itself.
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
    ///     let version = file
    ///         .first_box(iso::MOOV)
    ///         .and_then(|movie| movie.first_child(extended::CANON))
    ///         .and_then(|canon_box| canon_box.first_child(canon::CNCV));
    ///     if let Some(version) = version {
    ///         let text = file.read_box(version)?;
    ///         println!("{}", String::from_utf8_lossy(&text));
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[must_use]
    pub fn first_child(&self, box_type: BoxType) -> Option<&FileBox> {
        first_of(&self.children, box_type)
    }
}

/// The first box of type `box_type` in `boxes`, not one inside them.
pub(crate) fn first_of(boxes: &[FileBox], box_type: BoxType) -> Option<&FileBox> {
    boxes.iter().find(|file_box| file_box.box_type == box_type)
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

/// The type of a box, which says what the box is: four characters, such as
/// `moov`, or the 16 bytes of a box that a company defined.
///
/// The standard has these two forms and no other, so a `match` needs no
/// wildcard arm.
///
/// - A [`Compact`](Self::Compact) type prints as its characters. The standard has
///   them from the space to the tilde of ASCII. Any other byte, and the
///   backslash, prints as `\x` and two digits, such as `\xA9`.
/// - An [`Extended`](Self::Extended) type prints as a UUID does, such as
///   `85c0b687-820f-11e0-8111-f4ce462b6a48`.
///
/// Types are ordered by their bytes, the compact ones first.
///
/// [`box_types`](crate::box_types) has a constant for each type that raw-files
/// reads.
///
/// # Examples
///
/// ```
/// use raw_files::{BoxType, box_types};
///
/// let movie = BoxType::Compact(*b"moov");
/// assert_eq!(movie, box_types::iso::MOOV);
/// assert_eq!(movie.to_string(), "moov");
///
/// let canon = box_types::extended::CANON;
/// assert!(matches!(canon, BoxType::Extended(_)));
/// assert_eq!(canon.to_string(), "85c0b687-820f-11e0-8111-f4ce462b6a48");
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BoxType {
    /// Four characters, in the order of the file. The boxes of the standard have
    /// such a type, and so do most of Canon's.
    ///
    /// No box has the type `uuid`. In a file those four characters say that an
    /// [`Extended`](Self::Extended) type follows.
    Compact([u8; 4]),
    /// The 16 bytes, a UUID, that a company chose for a box of its own, in the
    /// order of the file.
    Extended([u8; 16]),
}

impl fmt::Display for BoxType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BoxType::Compact(characters) => {
                for &byte in characters {
                    match byte {
                        b'\\' => f.write_str("\\x5C")?,
                        0x20..=0x7E => write!(f, "{}", char::from(byte))?,
                        _ => write!(f, "\\x{byte:02X}")?,
                    }
                }
            }
            BoxType::Extended(bytes) => {
                for (at, byte) in bytes.iter().enumerate() {
                    if matches!(at, 4 | 6 | 8 | 10) {
                        f.write_str("-")?;
                    }
                    write!(f, "{byte:02x}")?;
                }
            }
        }
        Ok(())
    }
}

/// Shows the variant with its bytes as `Display` writes them, such as
/// `Compact("moov")`.
impl fmt::Debug for BoxType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let form = match self {
            BoxType::Compact(_) => "Compact",
            BoxType::Extended(_) => "Extended",
        };
        let text = self.to_string().replace('"', "\\\"");
        write!(f, "{form}(\"{text}\")")
    }
}

#[cfg(test)]
mod tests;
