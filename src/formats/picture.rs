// SPDX-License-Identifier: GPL-3.0-or-later

//! What the formats of picture files share: files whose pixels are the
//! picture, a JPEG or a TIFF picture, and hold no raw data.
//!
//! A picture file records what a raw file records about the picture, in
//! the same standard tags and MakerNotes, and raw-files reads it into the
//! same types (ADR014). Two things set it apart from a raw file:
//!
//! - its maker is not known from the format's claim, only from IFD0's Make, so
//!   its MakerNote is read by [`lookup_by_make`](super::makernote::lookup_by_make).
//! - [`metadata`] gives the metadata the picture's own size, clears every
//!   value of raw data, and keeps the focus points only when their frame
//!   has the picture's shape.

use std::io::{Read, Seek};

use super::makernote::{Cipher, MakerNote, Picture};
use super::standard_tags::{RawStorage, Standard};
use crate::error::Result;
use crate::geometry::Size;
use crate::io::Source;
use crate::metadata::Metadata;
use crate::metadata::camera_settings::CameraSettings;

/// The metadata of a picture file whose picture is `size`: `standard`,
/// with the values `makernote` adds, read from `src`, the records it hides
/// read back by `cipher`. `standard` is what the shared reader read from
/// the file's tree, or the default when there is none.
///
/// The image size is `size`, the picture's own, which its format reads from
/// where the picture is described: a JPEG's frame header (T.81 B.2.2 and
/// Figure B.3, p. 35), or a TIFF picture's IFD0 (CIPA DC-008-2026, 4.5.2).
/// The tree's other sizes do not change it. A TIFF picture whose IFD0 says
/// it is the full-resolution image, holds samples wider than 8 bits or is
/// stored in tiles would else get a raw size from the shared reader, which
/// takes such an IFD for raw data. The Exif pixel dimensions are not read,
/// since an editor may leave them unchanged. There is no raw size, raw bit
/// depth, raw compression or storage of raw data: a picture file holds no
/// raw data. All are set before the MakerNote's values are read, so that
/// its reader takes the sizes for the picture's and finds no raw data to
/// say how it is compressed. With no raw size, CropArea gives no image
/// size, and a crop is placed on the picture's pixels (ADR014). Whether the
/// Exif IFD holds a ColorSpace is kept as read, so that the MakerNote's
/// color space never overrules it.
///
/// The focus points, and the layout placed on the picture, are each kept
/// only when their frame has the picture's shape, to within one pixel of
/// rounding in either size, in the stored orientation
/// ([`Size::same_shape`], ADR014). A camera's own picture passes, and so
/// does an export scaled from it. An export cut to another shape, or
/// turned upright in its pixels, gives no point, even when it keeps the
/// camera's MakerNote. The test sees only the points the MakerNote reader
/// gave, so four cases come out otherwise:
///
/// - a Nikon crop-mode picture cut again passes. Its points are placed on
///   the export's own pixels, and are misplaced if the cut changed the
///   shape (ADR015).
/// - a D600 picture cut or scaled to exactly the Medium JPEG's size
///   passes, read as a Medium JPEG. Its points are placed in the Medium
///   window, by far misplaced on a cut (ADR018).
/// - an export scaled from such a Medium JPEG takes the whole frame, since
///   the window is kept for the Medium size alone, and gives no point. At
///   about 750 pixels tall or less, the one pixel of rounding passes the
///   whole frame, and the point lands under a pixel off.
/// - a square cut of a Canon compact's picture passes where the focus frame is 100 by
///   100. Its points are misplaced.
///
/// The notes measure the Medium window and these exports
/// (`docs/formats/nef/autofocus-points.md`, section 2.9).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn metadata<R: Read + Seek>(
    src: &mut Source<R>,
    standard: Standard,
    makernote: Option<&dyn MakerNote<R>>,
    cipher: Cipher,
    size: Size,
) -> Result<Metadata> {
    let standard = Standard {
        metadata: Metadata {
            raw_size: None,
            image_size: Some(size),
            camera_settings: CameraSettings {
                raw_bit_depth: None,
                raw_compression: None,
                ..standard.metadata.camera_settings
            },
            ..standard.metadata
        },
        raw_storage: RawStorage::default(),
        default_crop: None,
        raw_directories: Vec::new(),
        ..standard
    };
    let mut metadata = match makernote {
        Some(makernote) => makernote.metadata(src, standard, Picture::Rendered, cipher)?,
        None => standard.metadata,
    };
    keep_points_that_fit(&mut metadata, Some(size));
    Ok(metadata)
}

/// Keeps the focus points of `metadata`, and the layout placed on the picture,
/// each only when its frame has the shape of the picture, whose size is `size`
/// ([`Size::same_shape`], ADR014). Neither is kept for a picture of no known size.
pub(super) fn keep_points_that_fit(metadata: &mut Metadata, size: Option<Size>) {
    let fits = |frame: Size| size.is_some_and(|size| frame.same_shape(size));
    metadata
        .focus_points
        .take_if(|points| !fits(points.frame()));
    metadata
        .placed_focus_layout
        .take_if(|layout| !fits(layout.frame()));
}
