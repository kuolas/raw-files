// SPDX-License-Identifier: GPL-3.0-or-later

//! The TIFF reader: how the crate recognizes a TIFF picture, and how it
//! finds the file's previews and reads its metadata.
//!
//! A TIFF picture is a TIFF file whose first directory holds the picture
//! itself: what some cameras write in place of a JPEG, and editors export.
//! The Exif standard calls a camera's an uncompressed file (CIPA
//! DC-008-2026, 4.5.2 and 4.5.3). An editor may also export grayscale
//! or CMYK, 16-bit or 32-bit samples, extra samples such as an alpha
//! channel, compressed pixels or tiles. raw-files opens it as
//! a format of its own, as it opens a JPEG, through the same handle and
//! into the same types as a raw file (ADR014). It holds no raw data.
//!
//! The parts, in the order a file is read:
//!
//! - [`claims`] says whether a TIFF file is a picture, by the four points
//!   that tell one from a raw file ([`is_picture`]). The Make does not
//!   decide: a picture of any maker is claimed.
//! - [`parse`] reads the MakerNote with the reader of the maker that
//!   IFD0's Make names ([`picture::lookup`]), as every picture format
//!   does, and the standard tags with the shared reader. Then
//!   [`picture::metadata`] sets the picture's own size, IFD0's, and keeps
//!   the focus points only when their frame has the picture's shape.
//! - `parse` then reads IFD0's XMP packet and IIM block, as in a raw file,
//!   checks the JPEGs the tree and the MakerNote declare, and offers the
//!   pixels of the picture and of the thumbnail as previews.
//!
//! A TIFF picture's own pixels, the picture in IFD0 and the thumbnail in
//! IFD1, are previews in [`PreviewFormat::Rgb8`](crate::PreviewFormat::Rgb8)
//! when each lies in the file as one run of 8-bit RGB pixels
//! ([`preview_finder::pixel_preview`]). A picture stored as one JPEG
//! stream is a JPEG preview. A picture whose pixels are not three 8-bit
//! RGB samples, compressed in another way, in tiles, in planes of one
//! sample each, or in strips that are not one run, is no preview, and
//! the file still opens.
//!
//! Damage costs only what it touches, as in a raw file. A MakerNote that
//! does not hold together costs what it would have given, and an XMP
//! packet or an IIM block that does not read costs only itself. Only a
//! failure of the reader is an error.
//!
//! What the file is, and how a picture is told from a raw file, is in the
//! TIFF notes (`docs/formats/tiff/container-and-metadata.md`, sections 1
//! to 3).

use std::io::{Read, Seek};

use super::makernote::Cipher;
use super::picture;
use super::preview_finder::{self, ListBudget};
use super::standard_tags;
use super::{FormatSpec, Parsed, TIFF_UNCLAIMED, embedded_xmp, is_picture, tiff_iim};
use crate::containers::tiff::tags::XMP;
use crate::containers::tiff::{Entry, Ifd, Tree};
use crate::entries::{Entries, Lookup};
use crate::error::{Error, Result};
use crate::format::Format;
use crate::io::Source;
use crate::limits::Limits;

/// The TIFF format's entry in the TIFF container's list of formats.
pub(crate) fn spec<R: Read + Seek>() -> FormatSpec<R, Tree> {
    FormatSpec {
        format: Format::Tiff,
        claims,
        parse,
    }
}

/// Whether the TIFF file whose IFDs are `tree` is a TIFF picture
/// ([`is_picture`]), whatever its Make.
///
/// The NEF and ARW readers claim a file only when it is no picture, so no
/// file is claimed by two formats, and the order of the list does not
/// decide.
///
/// # Errors
///
/// As for [`is_picture`]: `Io` when the reader fails.
fn claims<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<bool> {
    is_picture(src, tree)
}

/// Reads the previews, the metadata and the entries of a TIFF picture that
/// [`claims`] accepted, whose IFDs are `tree`.
///
/// The MakerNote is read once, within `limits`, by the reader of the maker
/// that IFD0's Make names ([`picture::lookup`]), and the standard tags by
/// the shared reader. Then:
///
/// - **The metadata** is the standard tags', with what the MakerNote adds
///   for a picture ([`picture::metadata`]). The image size is IFD0's
///   ImageWidth and ImageLength, as the claim read them
///   ([`preview_finder::picture_size`]). There is no raw size, and no JPEG
///   quality or JPEG compression: the file holds no JPEG the camera wrote,
///   though its MakerNote may record the camera's JPEG setting.
/// - **The XMP packet** is IFD0's tag 0x02BC, read as in a raw file
///   ([`embedded_xmp`]), and **the IIM block** IFD0's tag 0x83BB, else
///   resource 1028 of its tag 0x8649 ([`tiff_iim`]).
/// - **The previews** are the JPEGs the tree's IFDs declare and the
///   MakerNote's own ([`picture::MakerNote::preview_candidate`]), checked
///   as in a raw file ([`preview_finder::declared_candidates`],
///   [`preview_finder::check`]). IFD0 is asked first, whatever its
///   NewSubfileType says, so a picture stored as one JPEG stream is a
///   preview. Then the pixels: first IFD0's picture,
///   whatever its NewSubfileType says ([`preview_finder::pixel_preview`]),
///   then those of the tree's other IFDs that are not raw data, the
///   thumbnail among them ([`preview_finder::pixel_previews`]). Each
///   is shown upright by IFD0's orientation, and a position gives one
///   preview, the first found: so the picture keeps its place against
///   another IFD that names the same bytes. A raw file's finder
///   ([`preview_finder::find`]) takes the same steps but the picture's.
/// - **The entries** are those of every directory of the tree, then the
///   MakerNote's, or the MakerNote IFD listed as skipped.
/// - **The cipher** of the records the MakerNote hides is its maker's,
///   with Nikon's key found from the file ([`picture::MakerNote::cipher`]).
///
/// # Errors
///
/// `Io` when the reader fails. `UnknownFormat`, with the message detection
/// gives a TIFF file no format claims, for a tree whose IFD0 gives no
/// picture's size, which [`claims`] refuses and detection never passes
/// here.
fn parse<R: Read + Seek>(src: &mut Source<R>, tree: &Tree, limits: &Limits) -> Result<Parsed> {
    let Some(size) = preview_finder::picture_size(src, tree.ifd0())? else {
        return Err(Error::unknown_format(TIFF_UNCLAIMED));
    };
    let makernote = picture::lookup(src, tree, limits)?;
    let standard = standard_tags::read(src, tree)?;
    let cipher = match &makernote {
        Lookup::Found(makernote) => makernote.cipher(src, &standard.metadata)?,
        Lookup::Skipped(_) | Lookup::Absent => Cipher::None,
    };
    let found = makernote.as_ref().found().map(Box::as_ref);
    let mut metadata = picture::metadata(src, standard, found, cipher, size)?;
    metadata.camera_settings.jpeg_quality = None;
    metadata.camera_settings.jpeg_compression = None;
    metadata.xmp = match tree.ifd0().entry(XMP).and_then(Entry::byte_range) {
        Some(packet) => embedded_xmp(src, packet, limits)?,
        None => None,
    };
    metadata.iim = tiff_iim(src, tree.ifd0(), limits)?;
    let ifds = preview_finder::image_ifds(src, tree)?;
    // IFD0's own JPEG, as its pixels below, whatever its NewSubfileType
    // says; then the other IFDs'. A position gives one candidate.
    let mut candidates = preview_finder::declared_candidates(src, &[tree.ifd0()]);
    candidates.extend(preview_finder::declared_candidates(src, &ifds));
    candidates.extend(found.and_then(|makernote| makernote.preview_candidate()));
    let orientation = preview_finder::orientation(tree);
    let mut previews = preview_finder::check(src, &candidates, orientation, limits)?;
    let mut budget = ListBudget::default();
    let picture = preview_finder::pixel_preview(src, tree.ifd0(), orientation, &mut budget)?;
    preview_finder::add_new(&mut previews, picture);
    // IFD0 was asked: the others alone, so that its lists are read once.
    let others: Vec<&Ifd> = ifds
        .iter()
        .copied()
        .filter(|&ifd| !std::ptr::eq(ifd, tree.ifd0()))
        .collect();
    let pixels = preview_finder::pixel_previews(src, &others, orientation, &mut budget)?;
    preview_finder::add_new(&mut previews, pixels);
    let mut entries = Entries::of_tree(tree);
    match &makernote {
        Lookup::Found(makernote) => makernote.add_entries(&mut entries),
        Lookup::Skipped(skipped) => entries.skip(*skipped),
        Lookup::Absent => {}
    }
    Ok(Parsed {
        previews,
        metadata,
        entries,
        cipher,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::containers::tiff::{Block, walk};
    use crate::error::ErrorKind;
    use crate::formats::testing;
    use crate::geometry::Size;
    use crate::io::Source;
    use crate::preview::PreviewFormat;
    use crate::testing::{FAR, FarReads};
    use crate::tiff_builder::{LONG, Order, RawValue, TiffBuilder};
    use crate::tiff_picture;
    use std::io::Cursor;

    #[test]
    fn the_pictures_lists_of_strips_are_read_once() {
        // A picture of 1 by 2,048 pixels in 2,048 strips, whose two lists,
        // 8 KiB each, lie past the first cached block. IFD0 is asked alone
        // for its picture, then again among the IFDs, as it is not marked
        // as the full-resolution image: the reader serves each list once.
        const ROWS: u32 = 2_048;
        let at = u32::try_from(2 * FAR).unwrap();
        let list = 4 * ROWS;
        let pixels = at + 2 * list;
        for order in [Order::Little, Order::Big] {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = builder.ifd();
            let offsets: Vec<u8> = (0..ROWS)
                .flat_map(|row| order.u32(pixels + 3 * row))
                .collect();
            let lengths: Vec<u8> = (0..ROWS).flat_map(|_| order.u32(3)).collect();
            builder.blob_at(u64::from(at), &offsets);
            builder.blob_at(u64::from(at + list), &lengths);
            builder.blob_at(u64::from(pixels), &vec![0x80; 3 * 2_048]);
            builder
                .long(ifd0, 0x0100, &[1])
                .long(ifd0, 0x0101, &[ROWS])
                .short(ifd0, 0x0102, &[8, 8, 8])
                .short(ifd0, 0x0106, &[2])
                .short(ifd0, 0x0115, &[3])
                .raw(ifd0, 0x0111, LONG, ROWS, RawValue::Offset(at))
                .raw(ifd0, 0x0117, LONG, ROWS, RawValue::Offset(at + list));
            let reader = FarReads {
                inner: Cursor::new(builder.build().bytes),
                far: 2,
            };
            let mut src = Source::new(reader).unwrap();
            let file_block = Block::file(src.len());
            let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
            let parsed = parse(&mut src, &tree, &Limits::default()).expect("each list read once");
            let shapes: Vec<_> = parsed
                .previews
                .iter()
                .map(|p| (p.format(), p.size()))
                .collect();
            let size = Size {
                width: 1,
                height: ROWS,
            };
            assert_eq!(shapes, [(PreviewFormat::Rgb8, size)], "{order:?}");
        }
    }

    #[test]
    fn parse_refuses_what_the_claim_refuses() {
        // A first IFD of a reduced copy, as a NEF's: no picture.
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        builder.long(ifd0, 0x00FE, &[1]);
        let (mut src, tree) = testing::read(builder.build().bytes);
        assert!(!claims(&mut src, &tree).unwrap());
        let Err(err) = parse(&mut src, &tree, &Limits::default()) else {
            panic!("parsed a tree the claim refuses");
        };
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
        assert_eq!(err.to_string(), TIFF_UNCLAIMED);
    }

    #[test]
    fn the_picture_keeps_its_place_against_an_ifd_that_names_its_bytes() {
        // IFD0 marked as the full-resolution image, as an editor marks it,
        // so raw data to the tree; IFD1 names the picture's first bytes as
        // its 80 × 60 thumbnail. One preview of that position: the picture,
        // asked first.
        let mut sample = tiff_picture::sample("DSCompany", "Example");
        let (width, height) = tiff_picture::THUMBNAIL;
        sample
            .builder
            .long(sample.ifd0, 0x00FE, &[0])
            .remove(sample.ifd1, 0x0111)
            .remove(sample.ifd1, 0x0117)
            .long(sample.ifd1, 0x0111, &[tiff_picture::PICTURE_AT])
            .long(sample.ifd1, 0x0117, &[width * height * 3]);
        let (mut src, tree) = testing::read(sample.bytes());
        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        let shapes: Vec<_> = parsed
            .previews
            .iter()
            .map(|p| (p.format(), p.size(), p.byte_range().start))
            .collect();
        let (width, height) = tiff_picture::PICTURE;
        assert_eq!(
            shapes,
            [(
                PreviewFormat::Rgb8,
                Size { width, height },
                u64::from(tiff_picture::PICTURE_AT)
            )]
        );
    }
}
