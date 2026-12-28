// SPDX-License-Identifier: GPL-3.0-or-later

//! What the formats of picture files share: files whose pixels are the
//! picture, a JPEG or a TIFF picture, and hold no raw data.
//!
//! A picture file records what a raw file records about the picture, in
//! the same standard tags and MakerNotes, and raw-files reads it into the
//! same types (ADR014). Two things set it apart from a raw file, and each
//! picture format takes them from here:
//!
//! - [`lookup`] reads the MakerNote with the reader of the maker that
//!   IFD0's Make names, one of the list of [`makers`]. A raw format knows
//!   its maker from its claim; a picture format learns it from the Make,
//!   and holds the MakerNote as one value whatever its maker
//!   ([`MakerNote`]).
//! - [`metadata`] gives the metadata the picture's own size, clears every
//!   value of raw data, and keeps the focus points only when their frame
//!   has the picture's shape.

use std::io::{Read, Seek};

use super::make_starts_with;
use super::makernote::nikon;
use super::makernote::sony;
use super::makernote::{Cipher, Picture, Reader};
use super::preview_finder::Candidate;
use super::standard_tags::{RawStorage, Standard};
use crate::containers::tiff::Tree;
use crate::entries::{Entries, Lookup};
use crate::error::{Result, skip_damage};
use crate::geometry::Size;
use crate::io::Source;
use crate::limits::Limits;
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
/// gave, so three cases come out otherwise:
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
        Some(makernote) => makernote.metadata(src, standard, cipher)?,
        None => standard.metadata,
    };
    metadata.focus_points = metadata
        .focus_points
        .filter(|points| points.frame().same_shape(size));
    metadata.placed_focus_layout = metadata
        .placed_focus_layout
        .filter(|layout| layout.frame().same_shape(size));
    Ok(metadata)
}

/// The MakerNote of a picture file, read once by its maker's reader, which
/// every use of it starts from: the MakerNote readers' trait ([`Reader`]),
/// for a picture file's picture and the one source type `R`. It lets a
/// picture format hold any maker's MakerNote as one value, since which
/// maker's it is shows only in the file's Make. `Reader` itself cannot be
/// held so, since its methods are generic over the source.
pub(super) trait MakerNote<R> {
    /// `standard`, with the values the MakerNote adds, read from `src` by
    /// its maker's reader for a picture file's picture, with the records
    /// it hides read back by `cipher` ([`Reader::metadata`],
    /// [`Picture::Rendered`]).
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn metadata(&self, src: &mut Source<R>, standard: Standard, cipher: Cipher)
    -> Result<Metadata>;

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
        cipher: Cipher,
    ) -> Result<Metadata> {
        Reader::metadata(self, src, standard, Picture::Rendered, cipher)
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

/// A maker whose MakerNote a picture format reads: the name its Make
/// starts with, and how its reader looks the MakerNote up.
struct Maker<R> {
    /// The name the maker's Make starts with ([`Reader::MAKE`]).
    make: &'static [u8],
    /// The maker's reader's [`Reader::lookup`], giving a [`MakerNote`].
    lookup: ReadMakerNote<R>,
}

/// How a maker's reader looks up the MakerNote of a picture file, as
/// [`Reader::lookup`] does.
type ReadMakerNote<R> = fn(&mut Source<R>, &Tree, &Limits) -> Result<Lookup<Box<dyn MakerNote<R>>>>;

impl<R: Read + Seek> Maker<R> {
    /// The maker whose MakerNote `M` reads.
    fn read_by<M: Reader + 'static>() -> Self {
        Self {
            make: M::MAKE,
            lookup: |src, tree, limits| {
                Ok(M::lookup(src, tree, limits)?
                    .map(|makernote| Box::new(makernote) as Box<dyn MakerNote<R>>))
            },
        }
    }
}

/// Every maker whose MakerNote a picture format reads, one line each.
/// IFD0's Make is compared with each maker's name in this order, as the
/// raw formats' claims compare it ([`make_starts_with`]). No Make starts
/// with two of their names, so the order does not matter.
///
/// The test of Sony's Make is the ARW claim's first. The claim's second
/// test, a Hasselblad Make with Sony's private pointer, is a raw file's
/// structure, which a picture file lacks.
fn makers<R: Read + Seek>() -> [Maker<R>; 2] {
    [
        Maker::read_by::<nikon::MakerNote>(),
        Maker::read_by::<sony::MakerNote>(),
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

/// The MakerNote of the picture file in `src`, whose TIFF structure is
/// `tree`, read within `limits` by the reader of the maker that IFD0's
/// Make names ([`maker`]). Make decides, as in a raw file
/// ([`Reader::MAKE`]).
///
/// [`Lookup::Absent`] under any other Make: no other maker's MakerNote is
/// read. A Make that cannot be read is taken for another maker's, so that
/// it costs only the MakerNote. [`Lookup::Skipped`] when the maker's
/// reader lists its IFD as skipped.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn lookup<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
) -> Result<Lookup<Box<dyn MakerNote<R>>>> {
    Ok(match skip_damage(maker(src, tree))?.flatten() {
        Some(maker) => (maker.lookup)(src, tree, limits)?,
        None => Lookup::Absent,
    })
}
