// SPDX-License-Identifier: GPL-3.0-or-later

//! The Nikon NEF reader: how the crate recognizes a NEF file, and how it
//! finds the file's previews and reads its metadata.
//!
//! A NEF file is a TIFF file written by a Nikon camera, with Nikon's own
//! additions inside: a MakerNote, compressed raw data. The NRW files of
//! Coolpix cameras are of the same TIFF family, and are read the same way.
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a file is a NEF, by IFD0's Make, and by
//!   whether the file is a picture.
//! - [`parse`] reads the file as every TIFF-based format does
//!   ([`parse_tiff`]), with [`nikon`], the reader every format whose files
//!   carry Nikon's MakerNote shares.
//!
//! A Nikon camera writes several JPEG previews beside the raw data: in the
//! SubIFDs, in IFD0 on some recent bodies, and in the MakerNote's
//! PreviewIFD. Most bodies keep, beside the JPEGs, a small thumbnail of
//! plain pixels in IFD0, a preview of pixels. The shared TIFF preview
//! finder finds them all over the whole tree. The PreviewIFD's JPEG is the
//! one candidate from outside the tree, out of the MakerNote that the NEF
//! reader reads once for the whole file ([`parse_tiff`]).
//!
//! Which body puts which preview where, and at what size, is in the NEF
//! notes (`docs/formats/nef/container-and-previews.md`, sections 3 and 4).
//!
//! Nothing the file holds is an error of this reader's. Damage costs only
//! what it touches ([`skip_damage`](crate::error::skip_damage)), and only
//! a failure of the reader is an error.
//!
//! The NEF notes say where a NEF keeps each of these
//! (`docs/formats/nef/container-and-previews.md` and
//! `docs/formats/nef/makernote-and-metadata.md`).

use std::io::{Read, Seek};

use super::{
    FormatSpec, Parsed, first_ifd_is_tiled, is_dng, is_picture, make_starts_with, parse_tiff,
};
use crate::containers::tiff::Tree;
use crate::error::Result;
use crate::format::Format;
use crate::formats::makernote::{Reader, nikon};
use crate::io::Source;
use crate::limits::Limits;

/// The NEF format's entry in the TIFF container's list of formats.
pub(crate) fn spec<R: Read + Seek>() -> FormatSpec<R, Tree> {
    FormatSpec {
        format: Format::Nef,
        claims,
        parse,
    }
}

/// Whether the file whose TIFF structure is `tree` is a NEF. It is when
/// all four hold:
///
/// - it is not a DNG ([`is_dng`]);
/// - its IFD0 is not stored in tiles ([`first_ifd_is_tiled`]), as no
///   NEF's or NRW's measured is;
/// - it is not a picture ([`is_picture`]);
/// - its IFD0's Make starts with `NIKON`, the Nikon reader's
///   [`MAKE`](Reader::MAKE) ([`make_starts_with`]).
///
/// Nikon writes `NIKON` on the Coolpix E5700 and P7800, and `NIKON
/// CORPORATION` on every other body checked: the prefix covers both
/// (`docs/formats/nef/makernote-and-metadata.md`, section 8.3). The
/// MakerNote's `Nikon` signature does not decide, as no MakerNote's look
/// does ([`Reader::MAKE`]). Neither does the file's name.
///
/// The Make alone does not tell a NEF from the TIFF picture that some
/// Nikon bodies write in place of a JPEG: both carry it. What IFD0
/// describes does. A NEF's holds a small copy of the picture and says so,
/// and a TIFF picture's holds the picture itself
/// (`docs/formats/tiff/container-and-metadata.md`, section 2). The
/// picture is asked before the Make, so that a picture is read as TIFF
/// whatever its Make, even one too long to read. That costs a NEF no
/// read: its IFD0 fails on tags held in their entries, NewSubfileType
/// among them, before any value is read. A tiled IFD0 is refused before
/// the Make too, so that an editor's tiled export that is no picture,
/// such as grayscale in tiles, is not taken for a NEF.
///
/// # Errors
///
/// As for [`make_starts_with`] and [`is_picture`].
fn claims<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    Ok(!is_dng(tree)
        && !first_ifd_is_tiled(tree)
        && !is_picture(src, tree)?
        && make_starts_with(src, tree, nikon::MakerNote::MAKE)?)
}

/// Reads the previews, the metadata and the entries of a NEF file that
/// [`claims`] accepted, as every TIFF-based format reads them
/// ([`parse_tiff`]), with the Nikon MakerNote reader. The MakerNote adds
/// the JPEG of its PreviewIFD to the previews, and its PreviewIFD to the
/// entries. A NEF has no private directory.
///
/// # Errors
///
/// `Io` when the reader fails.
fn parse<R: Read + Seek>(src: &mut Source<R>, tree: &Tree, limits: &Limits) -> Result<Parsed> {
    parse_tiff::<nikon::MakerNote, R>(src, tree, limits, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::containers::tiff::tags::{
        CONTRAST, CUSTOM_RENDERED, DNG_PRIVATE_DATA, DNG_VERSION, GAIN_CONTROL,
        JPEG_INTERCHANGE_FORMAT, JPEG_INTERCHANGE_FORMAT_LENGTH, MAKE, MAKER_NOTE,
        NEW_SUBFILE_TYPE, SATURATION, SCENE_CAPTURE_TYPE, SHARPNESS,
    };
    use crate::containers::tiff::{Block, walk};
    use crate::entries::Directory;
    use crate::formats::testing::{file, read};
    use crate::geometry::Size;
    use crate::jpeg_stub::jpeg_stub;
    use crate::metadata::camera_settings::CameraSettings;
    use crate::metadata::camera_settings::exif_processing::{
        Contrast, GainControl, Saturation, SceneCaptureType, Sharpness,
    };
    use crate::metadata::camera_settings::focusing::FocusMode;
    use crate::preview::Preview;
    use crate::testing::size;
    use crate::tiff_builder::{IfdId, Order, TiffBuilder};
    use crate::tiff_picture;
    use std::io::Cursor;

    /// Whether the NEF reader claims the file that `build` describes.
    fn claimed(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> bool {
        let (mut src, tree) = file(build);
        claims(&mut src, &tree).unwrap()
    }

    /// Whether the NEF reader claims a file whose Make is `make`, as ASCII.
    fn claimed_make(make: &str) -> bool {
        claimed(|builder, ifd| {
            builder.ascii(ifd, MAKE, make);
        })
    }

    #[test]
    fn the_make_of_a_nikon_dslr_is_claimed() {
        assert!(claimed_make("NIKON CORPORATION"));
    }

    #[test]
    fn the_make_of_a_nikon_compact_is_claimed() {
        assert!(claimed_make("NIKON"));
    }

    #[test]
    fn a_make_of_type_utf8_is_claimed() {
        // Exif 3.1 gives the Make as "ASCII or UTF-8".
        assert!(claimed(|builder, ifd| {
            builder.utf8(ifd, MAKE, "NIKON CORPORATION");
        }));
    }

    #[test]
    fn the_make_of_another_manufacturer_is_not_claimed() {
        assert!(!claimed_make("Canon"));
    }

    #[test]
    fn a_dng_from_a_nikon_camera_is_not_claimed() {
        // As Adobe's converter writes it: Nikon's Make, a DNG version and a
        // private data block.
        assert!(!claimed(|builder, ifd| {
            builder
                .ascii(ifd, MAKE, "NIKON CORPORATION")
                .byte(ifd, DNG_VERSION, &[1, 4, 0, 0])
                .byte(ifd, DNG_PRIVATE_DATA, &[0; 32]);
        }));
    }

    #[test]
    fn a_tiff_picture_from_a_nikon_camera_is_not_claimed() {
        // The Exif standard's sample uncompressed file under Nikon's Make:
        // the picture itself in IFD0, as a Nikon body writes a TIFF.
        let picture = tiff_picture::sample("NIKON CORPORATION", "NIKON D300S");
        let (mut src, tree) = read(picture.bytes());
        assert!(!claims(&mut src, &tree).unwrap());
    }

    #[test]
    fn a_file_whose_first_ifd_is_a_reduced_copy_is_claimed() {
        // The same file with the mark IFD0 has in a NEF: an RGB thumbnail
        // that says it is a copy.
        let mut picture = tiff_picture::sample("NIKON CORPORATION", "NIKON D300S");
        picture.builder.long(picture.ifd0, NEW_SUBFILE_TYPE, &[1]);
        let (mut src, tree) = read(picture.bytes());
        assert!(claims(&mut src, &tree).unwrap());
    }

    #[test]
    fn a_claimed_file_without_a_jpeg_has_no_previews() {
        let (mut src, tree) = file(|builder, ifd| {
            builder.ascii(ifd, MAKE, "NIKON CORPORATION");
        });
        assert!(claims(&mut src, &tree).unwrap());
        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        assert!(parsed.previews.is_empty());
    }

    #[test]
    fn the_entries_are_those_of_every_directory_of_the_tree() {
        let (mut src, tree) = file(|builder, ifd0| {
            let (exif, gps) = (builder.ifd(), builder.ifd());
            builder
                .ascii(ifd0, MAKE, "NIKON CORPORATION")
                .exif(ifd0, exif)
                .gps(ifd0, gps)
                .short(exif, 0x9207, &[5])
                .byte(gps, 0x0000, &[2, 3, 0, 0]);
        });
        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        let entries = &parsed.entries;
        assert_eq!(
            entries.directories(),
            [Directory::Ifd(0), Directory::Exif, Directory::Gps]
        );
        assert!(entries.entry(Directory::Ifd(0), MAKE).is_some());
        assert!(entries.entry(Directory::Exif, 0x9207).is_some());
        assert!(entries.entry(Directory::Gps, 0x0000).is_some());
    }

    #[test]
    fn the_makernote_ifd_and_its_preview_ifd_follow_the_trees_directories() {
        // A MakerNote of the headerless layout, which the file's own builder
        // writes, its block running through its PreviewIFD.
        let (mut src, tree) = file(|builder, ifd0| {
            let (exif, gps, makernote, preview) =
                (builder.ifd(), builder.ifd(), builder.ifd(), builder.ifd());
            builder
                .ascii(ifd0, MAKE, "NIKON CORPORATION")
                .exif(ifd0, exif)
                .gps(ifd0, gps)
                .byte(gps, 0x0000, &[2, 3, 0, 0]);
            builder
                .short(makernote, 0x0002, &[0, 200])
                .ifd_pointer(makernote, 0x0011, preview)
                .short(preview, 0x0103, &[6]);
            let end = builder.blob(&[0; 4]);
            builder
                .block_through(makernote, end)
                .undefined_ifd(exif, MAKER_NOTE, makernote);
        });
        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        let entries = &parsed.entries;
        assert_eq!(
            entries.directories(),
            [
                Directory::Ifd(0),
                Directory::Exif,
                Directory::Gps,
                Directory::MakerNote,
                Directory::MakerNoteSub(0x0011),
            ]
        );
        assert!(entries.entry(Directory::MakerNote, 0x0002).is_some());
        assert!(
            entries
                .entry(Directory::MakerNoteSub(0x0011), 0x0103)
                .is_some()
        );
    }

    #[test]
    fn the_standard_processing_values_stand_beside_the_makernotes_settings() {
        // Exif's six values of how the camera processed the picture beside
        // a MakerNote whose FocusMode (0x0007) says AF-C: the MakerNote's
        // reader adds its setting and leaves Exif's values as they are.
        let (mut src, tree) = file(|builder, ifd0| {
            let (exif, makernote) = (builder.ifd(), builder.ifd());
            builder
                .ascii(ifd0, MAKE, "NIKON CORPORATION")
                .exif(ifd0, exif)
                .short(exif, CONTRAST, &[1])
                .short(exif, SATURATION, &[2])
                .short(exif, SHARPNESS, &[2])
                .short(exif, SCENE_CAPTURE_TYPE, &[1])
                .short(exif, CUSTOM_RENDERED, &[1])
                .short(exif, GAIN_CONTROL, &[2])
                .ascii(makernote, 0x0007, "AF-C  ")
                .undefined_ifd(exif, MAKER_NOTE, makernote);
        });
        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        let expected = CameraSettings::default()
            .with_focus_mode(FocusMode::Continuous)
            .with_contrast(Contrast::Soft)
            .with_saturation(Saturation::High)
            .with_sharpness(Sharpness::Hard)
            .with_scene_capture_type(SceneCaptureType::Landscape)
            .with_custom_rendered(true)
            .with_gain_control(GainControl::HighGainUp);
        assert_eq!(parsed.metadata.camera_settings, expected);
    }

    /// Adds a stub JPEG of `width` by `height` to the file, and points
    /// `ifd`'s JPEGInterchangeFormat and JPEGInterchangeFormatLength at it.
    fn jpeg(builder: &mut TiffBuilder, ifd: IfdId, width: u16, height: u16) {
        let blob = builder.blob(&jpeg_stub(width, height, 0xC0));
        builder.long_blob(ifd, JPEG_INTERCHANGE_FORMAT, blob);
        builder.long_blob_len(ifd, JPEG_INTERCHANGE_FORMAT_LENGTH, blob);
    }

    #[test]
    fn parse_finds_the_jpegs_of_ifd0_and_a_subifd() {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let sub = builder.ifd();
        builder.ascii(ifd0, MAKE, "NIKON CORPORATION");
        jpeg(&mut builder, ifd0, 160, 120);
        jpeg(&mut builder, sub, 1620, 1080);
        builder.subifds(ifd0, &[sub]);
        let mut src = Source::new(Cursor::new(builder.build().bytes)).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();

        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        let sizes: Vec<Size> = parsed.previews.iter().map(Preview::size).collect();
        assert_eq!(sizes, [size(160, 120), size(1620, 1080)]);
    }

    #[test]
    fn a_file_without_a_makernote_still_gives_its_tree_previews() {
        // An Exif IFD, as every Nikon file has, with no MakerNote in it.
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let exif = builder.ifd();
        builder
            .ascii(ifd0, MAKE, "NIKON CORPORATION")
            .exif(ifd0, exif);
        // ExifVersion.
        builder.undefined(exif, 0x9000, b"0232");
        jpeg(&mut builder, ifd0, 160, 120);
        let mut src = Source::new(Cursor::new(builder.build().bytes)).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();

        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        let sizes: Vec<Size> = parsed.previews.iter().map(Preview::size).collect();
        assert_eq!(sizes, [size(160, 120)]);
    }
}
