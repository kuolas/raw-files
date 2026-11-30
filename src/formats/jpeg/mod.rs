// SPDX-License-Identifier: MIT OR Apache-2.0

//! The JPEG reader: how the crate recognizes a JPEG file, and how it finds
//! the file's previews and reads its metadata.
//!
//! A JPEG file is a picture as a camera writes it, beside its raw file or
//! instead of it, or as an editor exports it. It is one JPEG stream, with
//! the camera's metadata in an Exif segment before the picture's frame
//! header. Smaller copies of the picture often follow its end, listed in an
//! MPF segment. raw-files opens it as a format of its own, through the
//! same handle and into the same types as a raw file (ADR014). It holds no
//! raw data.
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a file is a JPEG, by the frame header the JPEG
//!   container kept ([`picture`]).
//! - [`parse`] walks the Exif segment's TIFF structure, and reads its
//!   standard metadata with the shared reader. Then it reads the MakerNote
//!   with the reader of the maker that IFD0's Make names ([`lookup`]), one
//!   of the list of [`makers`].
//! - [`metadata`] sets the picture's own size, and keeps the focus points
//!   only when their frame has the picture's shape. `parse` then reads the
//!   first XMP segment's packet.
//! - `parse` then reads the MPF list, and [`previews`] checks the
//!   candidates with the shared finder and adds the file itself.
//!
//! Damage costs only what it touches, as in a raw file. A TIFF header or an
//! IFD0 that cannot be read, or a limit of the caller's [`Limits`] crossed
//! while walking the Exif segment, gives no tree. That costs the segment's
//! values and its thumbnail, never the file, which opens with its own
//! preview, its image size and its MPF list's large thumbnails. A
//! MakerNote that does not hold together costs what it would have given,
//! an XMP packet that does not parse costs only itself, and an MPF list
//! that does not hold together costs only its large thumbnails. Only a
//! failure of the reader is an error.
//!
//! What cameras write in a JPEG, segment by segment, is in the JPEG notes
//! (`docs/formats/jpeg/container-and-metadata.md`, sections 4, 6, 7 and
//! 10).

use std::io::{Read, Seek};

use super::makernote::nikon;
use super::makernote::sony;
use super::makernote::{Cipher, Picture, Reader};
use super::tiff_metadata::{self, RawStorage, Standard};
use super::tiff_previews::{self, Candidate};
use super::{FormatSpec, JPEG_UNCLAIMED, Parsed, embedded_xmp, make_starts_with, resource_iim};
use crate::camera_settings::CameraSettings;
use crate::container::jpeg::{Frame, Segments, mpf};
use crate::container::tiff::{Tree, walk};
use crate::entries::{Directory, Entries, Lookup};
use crate::error::{Error, Result, skip_damage};
use crate::format::Format;
use crate::geometry::Size;
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::orientation::Orientation;
use crate::preview::{Preview, PreviewFormat};

/// The JPEG format's entry in the JPEG container's list of formats.
pub(crate) fn spec<R: Read + Seek>() -> FormatSpec<R, Segments> {
    FormatSpec {
        format: Format::Jpeg,
        claims,
        parse,
    }
}

/// The frame header of the picture the file holds: the first frame header
/// of the file, when it gives a size and is not lossless; `None` otherwise.
/// A lossless frame keeps every sample value exactly, which is how some raw
/// files store their raw data, not a picture to show
/// ([`Frame::is_lossless`]).
///
/// [`segments`](crate::container::jpeg::segments) keeps a frame header
/// only when neither side is zero, so a frame header that gives no size
/// never reaches here.
fn picture(segments: &Segments) -> Option<Frame> {
    segments.frame.filter(|frame| !frame.is_lossless())
}

/// Whether the file whose segments are `segments` is a JPEG file: whether
/// its first frame header gives a size and is not lossless ([`picture`]).
///
/// Nothing else decides. A file without an Exif segment, or whose Exif
/// segment is damaged, is a JPEG all the same, and the file's name is never
/// looked at. It reads nothing: the container read the frame header
/// already.
///
/// # Errors
///
/// None. It returns a `Result` because every format's claim does.
fn claims<R: Read + Seek>(_: &mut Source<R>, segments: &Segments) -> Result<bool> {
    Ok(picture(segments).is_some())
}

/// Reads the previews, the metadata and the entries of a JPEG file that
/// [`claims`] accepted.
///
/// The Exif segment's TIFF structure, when there is one, is walked within
/// `limits`, and the shared reader reads its standard metadata. Then:
///
/// - **The MakerNote** is read once, within `limits`, by the reader of the
///   maker that IFD0's Make names ([`lookup`]). It gives the values
///   the standard tags lack, as in a raw file.
/// - **The previews' candidates** are three kinds:
///   - the thumbnail in IFD1 of the Exif segment's structure, which the
///     shared finder gathers as in a raw file (CIPA DC-008 4.5.8, pp. 25
///     to 26);
///   - the JPEG of the Nikon MakerNote's PreviewIFD, as a Nikon D70's JPEG
///     holds one ([`MakerNote::preview_candidate`]);
///   - the large thumbnails of the MPF list, the first of each class, read
///     within `limits` ([`mpf::index`]).
/// - **The entries** are those of the Exif segment's tree, then those of
///   the MakerNote's directories ([`MakerNote::add_entries`]), then the MP
///   Index IFD's.
/// - **The cipher** of the records the MakerNote hides is its maker's,
///   with Nikon's key found from the file ([`MakerNote::cipher`]), read
///   from the standard tags' values as in a raw file.
///
/// [`metadata`] sets the picture's size and keeps the focus points that
/// fit it, after the MakerNote is read and before the MPF list. The XMP
/// packet is the first XMP segment's, read and parsed within `limits`
/// ([`embedded_xmp`]); an XMP packet in the Exif segment's IFD0 is not
/// read. The IIM block is resource 1028 of Photoshop's image resources,
/// the first, in the APP13 segments of Photoshop's joined in file order
/// ([`resource_iim`]); IFD0's tags 0x83BB and 0x8649 in the Exif segment
/// are not read, as XMP Part 3 says it holds neither (p. 75).
/// [`previews`] checks the candidates.
///
/// # Errors
///
/// `Io` when the reader fails. `UnknownFormat`, with the message detection
/// gives a JPEG file no format claims, for segments that [`claims`]
/// refuses, which detection never passes here.
fn parse<R: Read + Seek>(
    src: &mut Source<R>,
    segments: &Segments,
    limits: &Limits,
) -> Result<Parsed> {
    let Some(frame) = picture(segments) else {
        return Err(Error::unknown_format(JPEG_UNCLAIMED));
    };
    let size = Size {
        width: u32::from(frame.width),
        height: u32::from(frame.height),
    };
    // A TIFF header or an IFD0 that cannot be read, or a limit crossed
    // while walking, costs the tree, not the file.
    let tree = match &segments.exif {
        Some(exif) => skip_damage(walk(src, exif, limits))?,
        None => None,
    };
    let (standard, mut candidates, makernote) = match &tree {
        Some(tree) => (
            tiff_metadata::read(src, tree)?,
            tiff_previews::tree_candidates(src, tree)?,
            lookup(src, tree, limits)?,
        ),
        None => (Standard::default(), Vec::new(), Lookup::Absent),
    };
    let cipher = match &makernote {
        Lookup::Found(makernote) => makernote.cipher(src, &standard.metadata)?,
        Lookup::Skipped(_) | Lookup::Absent => Cipher::None,
    };
    let mut metadata = metadata(
        src,
        standard,
        makernote.as_ref().found().map(Box::as_ref),
        cipher,
        size,
    )?;
    metadata.xmp = match &segments.xmp {
        Some(packet) => embedded_xmp(src, packet.clone(), limits)?,
        None => None,
    };
    metadata.iim = resource_iim(src, &segments.photoshop, limits)?;
    candidates.extend(
        makernote
            .as_ref()
            .found()
            .and_then(|makernote| makernote.preview_candidate()),
    );
    // The entries of the Exif segment's tree, walked once, or none when it
    // does not walk, as it then gives no metadata. Then the MakerNote's,
    // then the MP Index IFD's, which the MPF segment holds apart from it.
    let mut entries = tree.as_ref().map_or_else(Entries::new, Entries::of_tree);
    match &makernote {
        Lookup::Found(makernote) => makernote.add_entries(&mut entries),
        Lookup::Skipped(skipped) => entries.skip(*skipped),
        Lookup::Absent => {}
    }
    let index = match &segments.mpf {
        Some(block) => mpf::index(src, block, limits)?,
        None => None,
    };
    if let Some(index) = index {
        entries.push(Directory::MpIndex, &index.ifd);
        candidates.extend(index.images.into_iter().filter_map(|image| {
            Some(Candidate {
                offset: image.start,
                length: image.end.checked_sub(image.start)?,
            })
        }));
    }
    let previews = previews(src, &candidates, size, metadata.orientation, limits)?;
    Ok(Parsed {
        previews,
        metadata,
        entries,
        cipher,
    })
}

/// The metadata of a JPEG file whose picture is `size`: `standard`, with
/// the values `makernote` adds, read from `src`, the records it hides read
/// back by `cipher`. `standard` is what the
/// shared reader read from the Exif segment's tree, or the default when
/// there is none.
///
/// The image size is `size`, the frame header's, the picture's own (T.81
/// B.2.2 and Figure B.3, p. 35), whatever sizes the tree gives. The Exif
/// pixel dimensions are not read, since an editor may leave them unchanged.
/// There is no raw size, raw bit depth, raw compression or storage of raw
/// data: a JPEG holds no raw data. All are set before the MakerNote's
/// values are read, so that its reader takes the sizes for the JPEG's and
/// finds no raw data to say how it is compressed. With no raw size,
/// CropArea gives no image size, and a crop is placed on the picture's
/// pixels (ADR014). Whether the Exif IFD holds a ColorSpace is kept as
/// read, so that the MakerNote's color space never overrules it.
///
/// The focus points, and the layout placed on the picture, are each kept
/// only when their frame has the picture's shape, to within one pixel of
/// rounding in either size, in the stored orientation
/// ([`Size::same_shape`], ADR014). A camera's own JPEG passes,
/// and so does an export scaled from it. An export cut to another shape, or
/// turned upright in its pixels, gives no point, even when it keeps the
/// camera's MakerNote. The test sees only the points the MakerNote reader
/// gave, so three cases come out otherwise:
///
/// - a Nikon crop-mode JPEG cut again passes. Its points are placed on the
///   export's own pixels, and are misplaced if the cut changed the shape
///   (ADR015).
/// - a D600 JPEG cut or scaled to exactly the Medium size passes, read as
///   a Medium JPEG. Its points are placed in the Medium window, by far
///   misplaced on a cut (ADR018).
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
fn metadata<R: Read + Seek>(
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
        from_default_crop: false,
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

/// The previews of a JPEG file whose picture is `size`: those of
/// `candidates` that the shared finder accepts ([`tiff_previews::check`]),
/// then the file itself. Every preview takes `orientation`, the metadata's,
/// from IFD0 of the Exif segment, or none without one. The candidates are
/// probed within `limits`.
///
/// The file itself is its whole byte range, exactly as stored, with `size`,
/// built from the frame header the claim checked, not probed again. A
/// viewer opens the whole file, and a decoder stops at the main image's end
/// marker. So the MPF images and any padding after it do no harm (CIPA
/// DC-008 4.7, p. 99). No other preview starts at the file's first byte:
/// the thumbnail lies inside the Exif segment, and an MPF image after the
/// main image.
///
/// # Errors
///
/// `Io` when the reader fails.
fn previews<R: Read + Seek>(
    src: &mut Source<R>,
    candidates: &[Candidate],
    size: Size,
    orientation: Orientation,
    limits: &Limits,
) -> Result<Vec<Preview>> {
    let mut previews = tiff_previews::check(src, candidates, orientation, limits)?;
    previews.push(Preview::new(
        0,
        src.len(),
        size,
        PreviewFormat::Jpeg,
        orientation,
    ));
    Ok(previews)
}

/// The MakerNote of a JPEG file, read once by its maker's reader, which
/// every use of it starts from: the MakerNote readers' trait
/// ([`Reader`]), for a JPEG's picture and the one source type `R`. It
/// lets the JPEG reader hold any maker's MakerNote as one value, since
/// which maker's it is shows only in the file's Make. `Reader` itself
/// cannot be held so, since its methods are generic over the source.
trait MakerNote<R> {
    /// `standard`, with the values the MakerNote adds, read from `src` by
    /// its maker's reader for a JPEG's picture, with the records it hides
    /// read back by `cipher` ([`Reader::metadata`], [`Picture::Jpeg`]).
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
        Reader::metadata(self, src, standard, Picture::Jpeg, cipher)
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

/// A maker whose MakerNote the JPEG reader reads: the name its Make starts
/// with, and how its reader looks the MakerNote up.
struct Maker<R> {
    /// The name the maker's Make starts with ([`Reader::MAKE`]).
    make: &'static [u8],
    /// The maker's reader's [`Reader::lookup`], giving a [`MakerNote`].
    lookup: ReadMakerNote<R>,
}

/// How a maker's reader looks up the MakerNote of a JPEG file, as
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

/// Every maker whose MakerNote the JPEG reader reads, one line each. IFD0's
/// Make is compared with each maker's name in this order, as the raw
/// formats' claims compare it ([`make_starts_with`]). No Make starts with
/// two of their names, so the order does not matter.
///
/// The test of Sony's Make is the ARW claim's first. The claim's second
/// test, a Hasselblad Make with Sony's private pointer, is a raw file's
/// structure, which a JPEG lacks.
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

/// The MakerNote of the JPEG file in `src`, whose Exif segment's TIFF
/// structure is `tree`, read within `limits` by the reader of the maker
/// that IFD0's Make names ([`maker`]). Make decides, as in a raw file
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
fn lookup<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    limits: &Limits,
) -> Result<Lookup<Box<dyn MakerNote<R>>>> {
    Ok(match skip_damage(maker(src, tree))?.flatten() {
        Some(maker) => (maker.lookup)(src, tree, limits)?,
        None => Lookup::Absent,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera_settings::{
        CameraSettings, ColorSpace, Contrast, FocusMode, GainControl, MeteringMode, Saturation,
        SceneCaptureType, Sharpness,
    };
    use crate::container::jpeg::segments;
    use crate::container::tiff::tags::{
        BITS_PER_SAMPLE, COLOR_SPACE, COMPRESSION, CONTRAST, CUSTOM_RENDERED, GAIN_CONTROL,
        IMAGE_LENGTH, IMAGE_WIDTH, INTEROP_INDEX, MAKE, MAKER_NOTE, METERING_MODE,
        PHOTOMETRIC_INTERPRETATION, SATURATION, SCENE_CAPTURE_TYPE, SHARPNESS,
    };
    use crate::entries::Directory;
    use crate::error::ErrorKind;
    use crate::jpeg_builder::JpegBuilder;
    use crate::testing::{FAR, FailsFar};
    use crate::tiff_builder::{ORDERS, Order, TiffBuilder};
    use std::io::Cursor;

    /// The bytes of the file `builder` describes, with its segments as the
    /// JPEG container reads them.
    fn read(builder: &JpegBuilder) -> (Vec<u8>, Segments) {
        let bytes = builder.build().bytes;
        let mut src = Source::new(Cursor::new(bytes.clone())).unwrap();
        let found = segments(&mut src, &Limits::default())
            .unwrap()
            .expect("a JPEG file");
        (bytes, found)
    }

    /// Whether the JPEG reader claims the file `builder` describes.
    fn claimed(builder: &JpegBuilder) -> bool {
        let (bytes, found) = read(builder);
        claims(&mut Source::new(Cursor::new(bytes)).unwrap(), &found).unwrap()
    }

    /// A file whose main image has the frame header marker `marker`.
    fn with_marker(marker: u8) -> JpegBuilder {
        let mut builder = JpegBuilder::new();
        builder.frame(640, 480, marker);
        builder
    }

    #[test]
    fn a_frame_header_that_gives_a_size_is_claimed() {
        for marker in [0xC0, 0xC1, 0xC2] {
            assert!(claimed(&with_marker(marker)), "{marker:02X}");
        }
    }

    #[test]
    fn a_lossless_frame_header_is_not_claimed() {
        for marker in [0xC3, 0xC7, 0xCB, 0xCF] {
            assert!(!claimed(&with_marker(marker)), "{marker:02X}");
        }
    }

    #[test]
    fn a_file_without_a_frame_header_before_its_scan_is_not_claimed() {
        // SOS before the main image's frame header: the walk ends there.
        let mut builder = JpegBuilder::new();
        builder.segment(0xDA, &[1, 1, 0x00, 0, 63, 0]);
        assert!(!claimed(&builder));
    }

    #[test]
    fn parse_refuses_what_the_claim_refuses() {
        let (bytes, lossless) = read(&with_marker(0xC3));
        for found in [Segments::default(), lossless] {
            let mut src = Source::new(Cursor::new(bytes.clone())).unwrap();
            let Err(err) = parse(&mut src, &found, &Limits::default()) else {
                panic!("parsed segments the claim refuses: {found:?}");
            };
            assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
            assert_eq!(err.to_string(), JPEG_UNCLAIMED);
        }
    }

    #[test]
    fn a_failing_reader_is_an_io_error() {
        // The Exif segment past `FAR`, behind a comment: walking its TIFF
        // structure fails.
        let tiff = [b'I', b'I', 42, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut exif = JpegBuilder::new();
        exif.segment(0xFE, &[0x20; 60_000])
            .segment(0xFE, &[0x20; 60_000])
            .exif(&tiff);
        // An MPF image past `FAR`, behind zeros: probing it fails.
        let mut mpf = JpegBuilder::new();
        mpf.mpf(Order::Little)
            .after_eoi(&vec![0; usize::try_from(FAR).unwrap()])
            .mpf_image(640, 424, &[], 1);
        for (case, builder) in [("Exif", exif), ("MPF", mpf)] {
            let (bytes, found) = read(&builder);
            assert!(u64::try_from(bytes.len()).unwrap() > FAR, "{case}");
            // Read without the failure, the same bytes give their previews.
            let mut src = Source::new(Cursor::new(bytes.clone())).unwrap();
            parse(&mut src, &found, &Limits::default()).unwrap();

            let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
            let Err(err) = parse(&mut src, &found, &Limits::default()) else {
                panic!("{case}: the reader fails");
            };
            assert_eq!(err.kind(), ErrorKind::Io, "{case}: {err:?}");
        }
    }

    /// What parsing a JPEG file gives when its reader fails past `FAR`,
    /// where the file holds the MakerNote `block`, under IFD0's Make
    /// `make`. The Exif segment's TIFF structure starts 1,024 bytes before
    /// `FAR`, behind a comment, with IFD0 and the Exif IFD before `FAR` and
    /// the MakerNote 2,048 bytes in, after it: reading the MakerNote fails.
    /// The same bytes, read without the failure, are checked to open.
    fn parsed_when_the_makernote_fails(make: &str, block: &[u8]) -> Result<Parsed> {
        const MAKER_NOTE_AT: u64 = 2048;
        let mut tiff = TiffBuilder::new(Order::Little);
        let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
        tiff.ascii(ifd0, MAKE, make).exif(ifd0, exif);
        let makernote = tiff.blob_at(MAKER_NOTE_AT, block);
        tiff.undefined_blob(exif, MAKER_NOTE, makernote);
        // SOI, the comment's marker and length, then the Exif segment's
        // marker, length and identifier come before the TIFF header: 16
        // bytes besides the comment's payload.
        let comment = usize::try_from(FAR - 1024 - 16).unwrap();
        let mut builder = JpegBuilder::new();
        builder
            .segment(0xFE, &vec![0x20; comment])
            .exif(&tiff.build().bytes);
        let built = builder.build();
        let header = built.exif_tiff(0).start;
        assert_eq!(header, FAR - 1024, "{make}");
        assert!(header + MAKER_NOTE_AT >= FAR, "{make}");
        let (bytes, found) = read(&builder);
        // Read without the failure, the same bytes open.
        let mut src = Source::new(Cursor::new(bytes.clone())).unwrap();
        parse(&mut src, &found, &Limits::default()).unwrap();

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        parse(&mut src, &found, &Limits::default())
    }

    /// Checks that the file of [`parsed_when_the_makernote_fails`] with the
    /// MakerNote `block` fails with an `Io` error under IFD0's Make `make`,
    /// which reads the MakerNote, and opens under another maker's, which
    /// does not.
    fn assert_only_its_make_reads(make: &str, block: &[u8]) {
        let Err(err) = parsed_when_the_makernote_fails(make, block) else {
            panic!("{make}: the reader fails");
        };
        assert_eq!(err.kind(), ErrorKind::Io, "{make}: {err:?}");
        let parsed = parsed_when_the_makernote_fails("Canon", block)
            .expect("another make's MakerNote is not read");
        assert_eq!(
            parsed.metadata.camera.recorded_make.as_deref(),
            Some("Canon")
        );
    }

    #[test]
    fn a_failing_reader_inside_a_nikon_makernote_is_an_io_error() {
        // The signature, the version, two zero bytes and an inner TIFF
        // header whose MakerNote IFD has no entries.
        let mut block = b"Nikon\0\x02\x11\0\0II\x2A\0\x08\0\0\0".to_vec();
        block.extend_from_slice(&[0; 6]);
        assert_only_its_make_reads("NIKON CORPORATION", &block);
    }

    #[test]
    fn a_failing_reader_inside_a_sony_makernote_is_an_io_error() {
        // The `SONY DSC` header, then an IFD of one entry, FocusMode, one
        // BYTE 3, with no next IFD, little-endian as the file is.
        let mut block = b"SONY DSC \0\0\0\x01\0".to_vec();
        block.extend_from_slice(&[0x1B, 0x20, 0x01, 0, 0x01, 0, 0, 0, 0x03, 0, 0, 0]);
        block.extend_from_slice(&[0; 4]);
        assert_only_its_make_reads("SONY", &block);
    }

    #[test]
    fn a_jpeg_keeps_the_camera_settings_its_exif_segment_records() {
        // Under each Make, through each way the MakerNote is read: Nikon's,
        // whose IFD holds one entry, its version; Sony's, as the test above
        // builds it, whose one entry, its FocusMode of 3, AF-C, adds the
        // focus mode; and none, under another maker's Make.
        let mut nikon = b"Nikon\0\x02\x11\0\0II\x2A\0\x08\0\0\0".to_vec();
        nikon.extend_from_slice(&[0x01, 0, 0x01, 0, 0x07, 0, 0, 0, 0x04, 0, 0, 0]);
        nikon.extend_from_slice(b"0211");
        nikon.extend_from_slice(&[0; 4]);
        let mut sony = b"SONY DSC \0\0\0\x01\0".to_vec();
        sony.extend_from_slice(&[0x1B, 0x20, 0x01, 0, 0x01, 0, 0, 0, 0x03, 0, 0, 0]);
        sony.extend_from_slice(&[0; 4]);
        for (make, block) in [
            ("NIKON CORPORATION", &nikon[..]),
            ("SONY", &sony[..]),
            ("Canon", &[][..]),
        ] {
            let mut tiff = TiffBuilder::new(Order::Little);
            let (ifd0, exif, interop) = (tiff.ifd(), tiff.ifd(), tiff.ifd());
            tiff.ascii(ifd0, MAKE, make)
                .exif(ifd0, exif)
                .interop(exif, interop)
                .short(exif, METERING_MODE, &[5])
                .short(exif, COLOR_SPACE, &[65535])
                .short(exif, CONTRAST, &[1])
                .short(exif, SATURATION, &[2])
                .short(exif, SHARPNESS, &[2])
                .short(exif, SCENE_CAPTURE_TYPE, &[3])
                .short(exif, CUSTOM_RENDERED, &[1])
                .short(exif, GAIN_CONTROL, &[1])
                .ascii(interop, INTEROP_INDEX, "R03");
            if !block.is_empty() {
                let makernote = tiff.blob(block);
                tiff.undefined_blob(exif, MAKER_NOTE, makernote);
            }
            let mut builder = JpegBuilder::new();
            builder.exif(&tiff.build().bytes).frame(640, 480, 0xC0);
            let (bytes, found) = read(&builder);
            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let parsed = parse(&mut src, &found, &Limits::default()).unwrap();
            let exif = CameraSettings::default()
                .with_metering_mode(MeteringMode::MultiSegment)
                .with_color_space(ColorSpace::AdobeRgb)
                .with_contrast(Contrast::Soft)
                .with_saturation(Saturation::High)
                .with_sharpness(Sharpness::Hard)
                .with_scene_capture_type(SceneCaptureType::NightScene)
                .with_custom_rendered(true)
                .with_gain_control(GainControl::LowGainUp);
            let expected = match make {
                "SONY" => exif.with_focus_mode(FocusMode::Continuous),
                _ => exif,
            };
            assert_eq!(parsed.metadata.camera_settings, expected, "{make}");
        }
    }

    #[test]
    fn a_jpeg_gives_no_raw_value_whatever_its_exif_tree_holds() {
        // IFD0 of the Exif segment holds the tags of raw data: a color
        // filter array of 6000 by 4000 pixels, of 14 bits, uncompressed. A
        // JPEG holds no raw data, so none of it is read.
        for order in ORDERS {
            let mut tiff = TiffBuilder::new(order);
            let ifd0 = tiff.ifd();
            tiff.ascii(ifd0, MAKE, "NIKON CORPORATION")
                .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[32803])
                .long(ifd0, IMAGE_WIDTH, &[6000])
                .long(ifd0, IMAGE_LENGTH, &[4000])
                .short(ifd0, BITS_PER_SAMPLE, &[14])
                .short(ifd0, COMPRESSION, &[1]);
            let mut builder = JpegBuilder::new();
            builder.exif(&tiff.build().bytes).frame(640, 480, 0xC0);
            let (bytes, found) = read(&builder);
            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let parsed = parse(&mut src, &found, &Limits::default()).unwrap();
            assert_eq!(parsed.metadata.raw_size, None, "{order:?}");
            assert_eq!(
                parsed.metadata.camera_settings,
                CameraSettings::default(),
                "{order:?}"
            );
        }
    }

    #[test]
    fn an_exif_color_space_keeps_the_nikon_makernotes_out() {
        // A Nikon MakerNote whose IFD holds one entry, its ColorSpace, one
        // SHORT 2, Adobe RGB. Beside an Exif ColorSpace that is
        // "uncalibrated" with no index, as a program that rewrote the JPEG
        // may leave it, the color space is Exif's: none. Without an Exif
        // ColorSpace, it is the MakerNote's.
        let mut nikon = b"Nikon\0\x02\x11\0\0II\x2A\0\x08\0\0\0".to_vec();
        nikon.extend_from_slice(&[0x01, 0, 0x1E, 0, 0x03, 0, 0x01, 0, 0, 0, 0x02, 0, 0, 0]);
        nikon.extend_from_slice(&[0; 4]);
        for (exif_color_space, expected) in [(true, None), (false, Some(ColorSpace::AdobeRgb))] {
            let mut tiff = TiffBuilder::new(Order::Little);
            let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
            tiff.ascii(ifd0, MAKE, "NIKON CORPORATION").exif(ifd0, exif);
            if exif_color_space {
                tiff.short(exif, COLOR_SPACE, &[65535]);
            }
            let makernote = tiff.blob(&nikon);
            tiff.undefined_blob(exif, MAKER_NOTE, makernote);
            let mut builder = JpegBuilder::new();
            builder.exif(&tiff.build().bytes).frame(640, 480, 0xC0);
            let (bytes, found) = read(&builder);
            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let parsed = parse(&mut src, &found, &Limits::default()).unwrap();
            assert_eq!(
                parsed.metadata.camera_settings.color_space, expected,
                "Exif ColorSpace {exif_color_space}"
            );
        }
    }

    #[test]
    fn the_entries_are_those_of_the_exif_tree_or_none() {
        let mut tiff = TiffBuilder::new(Order::Big);
        let (ifd0, exif, interop, gps) = (tiff.ifd(), tiff.ifd(), tiff.ifd(), tiff.ifd());
        tiff.ascii(ifd0, MAKE, "Canon")
            .exif(ifd0, exif)
            .gps(ifd0, gps)
            .interop(exif, interop)
            .short(exif, METERING_MODE, &[5])
            .ascii(interop, INTEROP_INDEX, "R98")
            .byte(gps, 0x0000, &[2, 3, 0, 0]);
        let exif_bytes = tiff.build().bytes;
        // Bytes that are not a TIFF header: the segment does not walk.
        let not_tiff = b"no TIFF header here".to_vec();
        for (segment, expected) in [
            (
                Some(&exif_bytes),
                &[
                    Directory::Ifd(0),
                    Directory::Exif,
                    Directory::Interop,
                    Directory::Gps,
                ][..],
            ),
            (Some(&not_tiff), &[]),
            (None, &[]),
        ] {
            let mut builder = JpegBuilder::new();
            if let Some(segment) = segment {
                builder.exif(segment);
            }
            builder.frame(640, 480, 0xC0);
            let (bytes, found) = read(&builder);
            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let parsed = parse(&mut src, &found, &Limits::default()).unwrap();
            let directories: Vec<Directory> = parsed.entries.directories().to_vec();
            assert_eq!(directories, expected, "{segment:?}");
            assert_eq!(parsed.entries.is_empty(), expected.is_empty());
        }
    }

    #[test]
    fn the_mp_index_is_listed_after_the_exif_tree_with_or_without_it() {
        let mut tiff = TiffBuilder::new(Order::Little);
        let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
        tiff.ascii(ifd0, MAKE, "Canon").exif(ifd0, exif);
        tiff.short(exif, METERING_MODE, &[5]);
        let exif_bytes = tiff.build().bytes;
        for (with_exif, expected) in [
            (
                true,
                &[Directory::Ifd(0), Directory::Exif, Directory::MpIndex][..],
            ),
            (false, &[Directory::MpIndex]),
        ] {
            let mut builder = JpegBuilder::new();
            if with_exif {
                builder.exif(&exif_bytes);
            }
            builder.mpf(Order::Big).mpf_image(640, 424, &[], 1);
            let (bytes, found) = read(&builder);
            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let parsed = parse(&mut src, &found, &Limits::default()).unwrap();
            let directories: Vec<Directory> = parsed.entries.directories().to_vec();
            assert_eq!(directories, expected, "Exif {with_exif}");
            // MPFVersion, NumberOfImages and MPEntry.
            assert_eq!(parsed.entries.in_directory(Directory::MpIndex).len(), 3);
            assert!(parsed.entries.entry(Directory::MpIndex, 0xB002).is_some());
            // The large thumbnail is still a preview.
            assert_eq!(parsed.previews.len(), 2, "Exif {with_exif}");
        }
    }

    /// The MakerNote layouts the JPEG tests build into an Exif segment.
    #[derive(Clone, Copy, Debug)]
    enum Layout {
        /// Nikon's, with a TIFF header of its own after `Nikon\0`, its
        /// version and two NULs: a MakerNote IFD whose 0x0011 leads to a
        /// PreviewIFD.
        NikonEmbedded,
        /// Nikon's of the early Coolpix bodies: a bare MakerNote IFD whose
        /// offsets count from the segment's TIFF header, its block running
        /// through its PreviewIFD.
        NikonHeaderless,
        /// Nikon's of the Coolpix E700 to E950: the same IFD after the 8
        /// bytes `Nikon\0\1\0`, read only in a little-endian segment, and
        /// with no PreviewIFD whatever its tag 0x0011 holds.
        NikonShortHeader,
        /// Sony's, its IFD after the `SONY DSC` header, its offsets counted
        /// from the segment's TIFF header.
        Sony,
    }

    /// The four SHORTs the tests' MakerNote IFDs store out of line under
    /// tag 0x0102, so that reading them back takes the right base.
    const SHORTS: [u16; 4] = [10, 20, 30, 40];

    /// The bytes of an Exif segment's TIFF structure in byte order
    /// `order`, under IFD0's Make `make`, whose Exif IFD holds a MakerNote
    /// of layout `layout`: an IFD of a SHORT under 0x0101 and [`SHORTS`]
    /// under 0x0102, with, for Nikon, a PreviewIFD of one SHORT.
    fn exif_with_makernote(order: Order, make: &str, layout: Layout) -> Vec<u8> {
        let mut tiff = TiffBuilder::new(order);
        let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
        tiff.ascii(ifd0, MAKE, make).exif(ifd0, exif);
        tiff.short(exif, METERING_MODE, &[5]);
        match layout {
            Layout::NikonEmbedded => {
                let mut inner = TiffBuilder::new(order);
                let (makernote, preview) = (inner.ifd(), inner.ifd());
                inner
                    .short(makernote, 0x0101, &[7])
                    .short(makernote, 0x0102, &SHORTS)
                    .ifd_pointer(makernote, 0x0011, preview)
                    .short(preview, 0x0103, &[6]);
                let mut block = b"Nikon\0\x02\x11\0\0".to_vec();
                block.extend_from_slice(&inner.build().bytes);
                let blob = tiff.blob(&block);
                tiff.undefined_blob(exif, MAKER_NOTE, blob);
            }
            Layout::NikonHeaderless | Layout::NikonShortHeader => {
                let (makernote, preview) = (tiff.ifd(), tiff.ifd());
                if let Layout::NikonShortHeader = layout {
                    tiff.prefix(makernote, b"Nikon\0\x01\0");
                }
                tiff.short(makernote, 0x0101, &[7])
                    .short(makernote, 0x0102, &SHORTS)
                    .ifd_pointer(makernote, 0x0011, preview)
                    .short(preview, 0x0103, &[6]);
                let end = tiff.blob(&[0; 4]);
                tiff.block_through(makernote, end)
                    .undefined_ifd(exif, MAKER_NOTE, makernote);
            }
            Layout::Sony => {
                let makernote = tiff.ifd();
                tiff.prefix(makernote, b"SONY DSC \0\0\0")
                    .short(makernote, 0x0101, &[7])
                    .short(makernote, 0x0102, &SHORTS);
                tiff.undefined_ifd(exif, MAKER_NOTE, makernote);
            }
        }
        tiff.build().bytes
    }

    #[test]
    fn a_makernotes_directories_come_after_the_exif_tree_and_before_the_mp_index() {
        let nikon = [Directory::MakerNote, Directory::MakerNoteSub(0x0011)];
        for order in ORDERS {
            let short_header: &[Directory] = match order {
                Order::Little => &[Directory::MakerNote],
                Order::Big => &[],
            };
            for (make, layout, makers) in [
                ("NIKON CORPORATION", Layout::NikonEmbedded, &nikon[..]),
                ("NIKON", Layout::NikonHeaderless, &nikon[..]),
                ("NIKON", Layout::NikonShortHeader, short_header),
                ("SONY", Layout::Sony, &[Directory::MakerNote][..]),
                // Another maker's Make: the MakerNote is the Exif entry's
                // bytes alone.
                ("Canon", Layout::Sony, &[][..]),
            ] {
                let mut builder = JpegBuilder::new();
                // A comment first, so that the segment's TIFF header lies
                // well into the file.
                builder
                    .segment(0xFE, &[0x20; 300])
                    .exif(&exif_with_makernote(order, make, layout))
                    .mpf(Order::Big)
                    .mpf_image(640, 424, &[], 1);
                let (bytes, found) = read(&builder);
                let mut src = Source::new(Cursor::new(bytes)).unwrap();
                let parsed = parse(&mut src, &found, &Limits::default()).unwrap();
                let entries = &parsed.entries;
                let mut expected = vec![Directory::Ifd(0), Directory::Exif];
                expected.extend_from_slice(makers);
                expected.push(Directory::MpIndex);
                let what = format!("{order:?}, {make}, {layout:?}");
                assert_eq!(entries.directories(), expected, "{what}");
                if makers.is_empty() {
                    continue;
                }
                let tags: Vec<u16> = entries
                    .in_directory(Directory::MakerNote)
                    .iter()
                    .map(crate::Entry::tag)
                    .collect();
                let expected_tags: &[u16] = match layout {
                    Layout::Sony => &[0x0101, 0x0102],
                    _ => &[0x0011, 0x0101, 0x0102],
                };
                assert_eq!(tags, expected_tags, "{what}");
                // Read from the base its layout counts from: the inner
                // header, or the segment's TIFF header.
                let shorts = entries.entry(Directory::MakerNote, 0x0102).unwrap();
                assert_eq!(
                    shorts.read(&mut src, 64).unwrap(),
                    crate::Value::Short(SHORTS.to_vec()),
                    "{what}"
                );
                if makers.len() == 2 {
                    let preview = entries.entry(Directory::MakerNoteSub(0x0011), 0x0103);
                    let value = preview.unwrap().read(&mut src, 64).unwrap();
                    assert_eq!(value, crate::Value::Short(vec![6]), "{what}");
                }
            }
        }
    }
}
