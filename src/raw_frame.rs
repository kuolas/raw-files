// SPDX-License-Identifier: GPL-3.0-or-later

//! Raw frames: the raw images a file holds of one scene, as the file
//! describes them, before any of them is decoded.

use crate::{Directory, Size};

/// One of the raw images a file holds of one scene: its size, and the
/// directory that describes it, if one does.
///
/// Most raw files hold one. Two kinds of file can hold several:
///
/// - a pixel shift shot. The camera moves its sensor a little between exposures, and
///   a Pentax K-1 writes four of them into one DNG;
/// - a Canon CR2 of Dual Pixel RAW. Both of its frames are of the same exposure. The
///   second has about half the light of the first, so it seems to come from one half
///   of each pixel.
///   [`CameraSettings::dual_pixel_raw`](crate::CameraSettings::dual_pixel_raw) tells
///   such a file from one with several shots.
///
/// [`CameraFile::raw_frames`](crate::CameraFile::raw_frames) lists them.
///
/// A `RawFrame` describes the image and does not hold its samples.
/// [`CameraFile::read_raw_frame`](crate::CameraFile::read_raw_frame) reads and
/// decodes them. It is a small `Copy` value, kept after the handle is gone. It
/// has no public constructor and no `Default`: only a file gives one.
///
/// It has nothing to do with the frame of a focus point
/// ([`Focus::frame`](crate::Focus::frame)), which is the size of the picture
/// that the point is measured on.
///
/// # Examples
///
/// List the raw frames of a file, each with a value from its own directory:
///
/// ```no_run
/// use raw_files::{CameraFile, tags};
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.dng")?;
/// for frame in file.raw_frames() {
///     println!("{} samples", frame.size());
///     let Some(directory) = frame.directory() else {
///         continue;
///     };
///     if let Some(white) = file.entries().entry(directory, tags::tiff::WHITE_LEVEL) {
///         println!("{directory}: {}", file.read_value(&white)?.display());
///     }
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RawFrame {
    size: Size,
    directory: Option<Directory>,
}

impl RawFrame {
    /// The frame of `size` that `directory` describes, if one does.
    pub(crate) fn new(size: Size, directory: Option<Directory>) -> Self {
        Self { size, directory }
    }

    /// The columns and rows of the frame as the file stores it, the border
    /// around the picture included. The image it decodes to has this size
    /// ([`RawImage::size`](crate::RawImage::size)).
    ///
    /// The first frame's is
    /// [`Metadata::raw_size`](crate::Metadata::raw_size).
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// The directory that describes the frame, whose entries say more of it
    /// ([`Entries::in_directory`](crate::Entries::in_directory)).
    ///
    /// `None` where no directory describes the raw data: in a DSLR-A100's file, and
    /// in a CR3, whose boxes describe it.
    #[must_use]
    pub fn directory(&self) -> Option<Directory> {
        self.directory
    }
}
