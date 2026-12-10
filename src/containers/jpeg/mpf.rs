// SPDX-License-Identifier: GPL-3.0-or-later

//! The MPF index of a JPEG file: where the large thumbnails the file holds
//! after its first image lie.
//!
//! The Multi-Picture Format (MPF), CIPA DC-007, lets one JPEG file hold
//! several images, each a whole JPEG stream: the main image first, then
//! others. A decoder stops at the first image's EOI, so the others are
//! found only through the index in the first image's MPF segment. Each
//! entry of the index gives its image a type. The large thumbnails are
//! smaller copies of the picture, and they are the file's previews,
//! checked as every preview is. A gain map, a frame of a panorama, an
//! original kept from before an edit, or an image of undefined type is not
//! a copy of the picture, so it is not a preview (ADR014).
//!
//! [`index`] reads the index inside the [`Block`] that [`segments`] gives:
//! the MP header at the block's base, then the MP Index IFD, which the TIFF
//! container reads as it reads a MakerNote's IFD ([`ifd_in`]). Of the
//! index's tags, only MPEntry ([`MP_ENTRY`]) is read. [`ranges`] keeps the
//! first large thumbnail of each class, by the type [`class`] reads, and
//! [`range`] turns each into the byte range of an image. The raw view
//! lists the MP Index IFD's entries.
//!
//! Only a failure of the reader is an error. Whatever else the segment
//! holds costs only the images it touches, as damage costs a MakerNote
//! reader only its own block ([`skip_damage`]).
//!
//! The JPEG notes describe the segment, its MP Entries and the images of
//! the camera files (`docs/formats/jpeg/container-and-metadata.md`,
//! section 7).
//!
//! [`segments`]: super::segments

use std::io::{Read, Seek};
use std::ops::Range;

use crate::containers::tiff::{Block, Ifd, ifd_in, parse_header};
use crate::error::{Result, skip_damage};
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;

/// The MP tag that lists the images the file holds (MPEntry): an
/// UNDEFINED value of one MP Entry per image, 16 bytes each, the first
/// image's first (DC-007 Table 3, p. 12; Figure 7, p. 13).
///
/// The MP tags are the Multi-Picture Format's own, not TIFF or Exif tags,
/// so this one is named here, beside its one reader, and not with the TIFF
/// container's tags.
const MP_ENTRY: u16 = 0xB002;

/// The rule of the one tag this reader reads: MPEntry, of type UNDEFINED
/// alone, as DC-007 gives it, of any count, which the reader checks is a
/// whole number of entries (ADR011).
mod rules {
    use crate::containers::tiff::{FieldType, Rule};

    pub(super) const MP_ENTRY: Rule<Vec<u8>> = Rule::new(super::MP_ENTRY, &[FieldType::Undefined]);
}

/// The length of one MP Entry: the attribute, the size and the offset, 4
/// bytes each, then two entry numbers of 2 bytes (DC-007 Figure 7, p. 13).
const ENTRY_LEN: usize = 16;

/// The MP type of a large thumbnail of class 1. Classes 1 to 5 are the
/// types 0x010001 to 0x010005 (DC-007 Table 4, p. 15; Figure 9, p. 16).
const LARGE_THUMBNAIL: u32 = 0x01_0001;

/// How many classes of large thumbnails there are. A file holds at most
/// one large thumbnail of each class (DC-007 6.1, p. 29).
const CLASSES: usize = 5;

/// The bits of an MP Entry's attribute that hold the MP type, its low 24.
/// The top 8 hold three flags, two reserved bits and the image data
/// format (DC-007 Figure 8, p. 14).
const MP_TYPE: u32 = 0x00FF_FFFF;

/// The MPF index of a JPEG file, as [`index`] reads it.
#[derive(Clone, Debug)]
pub(crate) struct Index {
    /// The MP Index IFD, read inside the MPF segment.
    pub(crate) ifd: Ifd,
    /// The byte ranges in the file of the large thumbnails the index lists,
    /// the first of each class, in the order of their entries.
    pub(crate) images: Vec<Range<u64>>,
}

/// The MPF index in `mpf`: its MP Index IFD, and the byte ranges in the
/// file of the large thumbnails it lists, the first of each class, in the
/// order of their entries.
///
/// `mpf` is the block [`segments`](super::segments) gives: its base is the
/// MP header, which has the shape of a TIFF header (DC-007 5.2.2.1, p. 11),
/// and its bounds run from there to the end of the MPF segment. An MP
/// header or an MP Index IFD that cannot be read gives no index, and an
/// MPEntry that does not hold together gives the index with no ranges.
///
/// Only large thumbnails are kept, at most five, so a list of thousands of
/// entries costs the preview finder at most five images to check
/// ([`ranges`]).
///
/// A range is checked here only for overflow ([`range`]). The block bounds
/// the index and not the images, which lie after the first image's EOI,
/// outside the segment. A range may run past the end of the file, be
/// empty, or hold no image. The preview finder checks each one, as every
/// candidate, so that each rule is applied in one place.
///
/// # Errors
///
/// `Io` when the reader fails. Nothing the segment holds is an error.
pub(crate) fn index<R: Read + Seek>(
    src: &mut Source<R>,
    mpf: &Block,
    limits: &Limits,
) -> Result<Option<Index>> {
    let Some(header) = skip_damage(parse_header(src, mpf))? else {
        return Ok(None);
    };
    let Ok(ifd) = ifd_in(src, mpf, header.ifd0, header.order, limits)? else {
        return Ok(None);
    };
    let images = listed_images(src, mpf, &ifd)?;
    Ok(Some(Index { ifd, images }))
}

/// The ranges of the large thumbnails that `ifd`, the MP Index IFD of
/// `mpf`, lists. None when its MPEntry is missing, of a type its rule does
/// not allow, or cannot be read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn listed_images<R: Read + Seek>(
    src: &mut Source<R>,
    mpf: &Block,
    ifd: &Ifd,
) -> Result<Vec<Range<u64>>> {
    let Some(value) = ifd.get(src, rules::MP_ENTRY)? else {
        return Ok(Vec::new());
    };
    Ok(ranges(mpf, ifd.order(), &value))
}

/// The ranges of the large thumbnails that `value`, MPEntry's value in
/// byte order `order`, lists in `mpf`; none when the value is not a whole
/// number of entries.
///
/// Of each class, only the first entry in the value's order that gives a
/// range is kept, as the specification allows one large thumbnail per
/// class. An entry that gives none ([`range`]), such as one at offset 0,
/// the main image's, takes no class. A later entry of a class already
/// kept is left out, even when the finder then finds no image at the
/// first, so a list gives at most five ranges whatever it holds. Every
/// entry of another type is left out: the main image's, a frame of a
/// multi-frame file, an original kept from before an edit, a gain map, an
/// image of undefined type, and one of a type the specification does not
/// list.
///
/// The entries are those the value holds. NumberOfImages (0xB001), which
/// says how many images the file holds, is not read, so a count that
/// disagrees with the value can neither send the reader past it nor hide an
/// entry.
fn ranges(mpf: &Block, order: ByteOrder, value: &[u8]) -> Vec<Range<u64>> {
    let (entries, rest) = value.as_chunks::<ENTRY_LEN>();
    if !rest.is_empty() {
        return Vec::new();
    }
    let mut kept = [false; CLASSES];
    let mut images = Vec::new();
    for entry in entries {
        let Some(class_kept) = class(order, entry).and_then(|class| kept.get_mut(class)) else {
            continue;
        };
        if *class_kept {
            continue;
        }
        if let Some(image) = range(mpf, order, entry) {
            *class_kept = true;
            images.push(image);
        }
    }
    images
}

/// The class of the large thumbnail that `entry` describes, in byte order
/// `order`, from 0 for class 1 to 4 for class 5; `None` when its MP type is
/// another.
///
/// The MP type is read from the attribute alone, its low 24 bits
/// ([`MP_TYPE`]). The flags and the image data format above them are not
/// read: an entry with any of them set is still of its type. A JPEG image
/// is the only format the specification defines, and the finder checks that
/// each image is one.
fn class(order: ByteOrder, entry: &[u8; ENTRY_LEN]) -> Option<usize> {
    let [a0, a1, a2, a3, ..] = *entry;
    let mp_type = order.u32([a0, a1, a2, a3]) & MP_TYPE;
    let class = usize::try_from(mp_type.checked_sub(LARGE_THUMBNAIL)?).ok()?;
    (class < CLASSES).then_some(class)
}

/// The range of the image that `entry` describes, in byte order `order`:
/// from the MP header of `mpf` plus the entry's offset, where the image's
/// SOI lies (DC-007 5.2.3.3.3, p. 16), over the entry's size. The image is
/// not searched for: only its offset says where it starts.
///
/// `None` for the file's first image, whose offset is 0. The specification
/// gives 0 to the first image only, and an offset of 0 points at the MP
/// header, inside the first image, where no other image can start. So an
/// entry is taken for the first image by its offset, wherever it stands in
/// the value, and a first entry with another offset gives a range as any
/// other; [`ranges`] keeps it only if its type is a large thumbnail's.
///
/// `None` also when the range's start or end would pass the largest
/// offset. That cannot happen on a file a reader can hold: the MP header
/// lies inside the file, and the offset and the size are 32-bit numbers.
/// The sums are checked all the same.
fn range(mpf: &Block, order: ByteOrder, entry: &[u8; ENTRY_LEN]) -> Option<Range<u64>> {
    // The attribute, which `class` has read, and the two dependent images'
    // entry numbers are not read here.
    let [_, _, _, _, s0, s1, s2, s3, o0, o1, o2, o3, _, _, _, _] = *entry;
    let size = order.u32([s0, s1, s2, s3]);
    let offset = order.u32([o0, o1, o2, o3]);
    if offset == 0 {
        return None;
    }
    let start = mpf.at(offset)?;
    let end = start.checked_add(u64::from(size))?;
    Some(start..end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorKind;
    use crate::containers::jpeg::segments;
    use crate::jpeg_builder::{Built, JpegBuilder};
    use crate::testing::{FAR, FailsFar};
    use crate::tiff_builder::{ORDERS, Order};
    use std::io::Cursor;

    /// The TIFF structure of the Exif segments the tests build: a
    /// little-endian header with IFD0 at 8, and an empty IFD0. Nothing here
    /// reads it.
    const TIFF: [u8; 14] = [b'I', b'I', 42, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    /// Bytes that stand for the 12 before the large thumbnail of the Canon
    /// G7 X file, which are not zeros, and whose meaning is unknown. These
    /// hold `FF D8 FF`, as if an image started there, so that a reader that
    /// searched for one instead of following the offset would land on
    /// them.
    const G7_X_BYTES: [u8; 12] = [
        0x01, 0x02, 0xFF, 0xD8, 0xFF, 0xE1, 0x00, 0x10, 0x0A, 0x0B, 0x0C, 0x0D,
    ];

    /// The MPF block that [`segments`] finds in `bytes`.
    fn mpf_block(bytes: &[u8]) -> Block {
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        segments(&mut src, &Limits::default())
            .unwrap()
            .expect("a JPEG file")
            .mpf
            .expect("an MPF segment")
    }

    /// The images of the index in `mpf`, as [`index`] reads it within
    /// `limits`: none when there is no index.
    fn images<R: Read + Seek>(
        src: &mut Source<R>,
        mpf: &Block,
        limits: &Limits,
    ) -> Result<Vec<Range<u64>>> {
        Ok(index(src, mpf, limits)?.map_or_else(Vec::new, |index| index.images))
    }

    /// The images of the file `bytes`, read within `limits`, from the MPF
    /// block that [`segments`] finds in it.
    fn images_within(bytes: &[u8], limits: &Limits) -> Vec<Range<u64>> {
        let block = mpf_block(bytes);
        let mut src = Source::new(Cursor::new(bytes)).unwrap();
        images(&mut src, &block, limits).expect("only a reader's failure is an error")
    }

    /// The images of the file `bytes`, read within the default limits.
    fn images_of(bytes: &[u8]) -> Vec<Range<u64>> {
        images_within(bytes, &Limits::default())
    }

    /// The plainest layout of three entries, the main image's first: an
    /// Exif segment and the MPF index, then the main image and two large
    /// thumbnails right after its EOI, one after the other, of 640 by 424
    /// (class 1) and 1620 by 1080 (class 2), the sizes the D5300 file
    /// holds.
    fn back_to_back(order: Order) -> JpegBuilder {
        let mut builder = JpegBuilder::new();
        builder
            .exif(&TIFF)
            .mpf(order)
            .mpf_image(640, 424, &[], 1)
            .mpf_image(1620, 1080, &[], 1);
        builder
    }

    /// A file laid out as the D5300's: JFIF, Exif and the MPF index, then
    /// the main image and two large thumbnails, of 640 by 424 and 1620 by
    /// 1080, each after zeros up to a multiple of 512 bytes.
    fn d5300(order: Order) -> JpegBuilder {
        let mut builder = JpegBuilder::new();
        builder
            .jfif()
            .exif(&TIFF)
            .mpf(order)
            .mpf_image(640, 424, &[], 512)
            .mpf_image(1620, 1080, &[], 512);
        builder
    }

    /// A file laid out as the Sony files are: Exif and the MPF
    /// index, then the main image and one large thumbnail of 1616 by 1080
    /// after zeros up to a multiple of 512 bytes, then zeros.
    fn sony(order: Order) -> JpegBuilder {
        let mut builder = JpegBuilder::new();
        builder
            .exif(&TIFF)
            .mpf(order)
            .mpf_image(1616, 1080, &[], 512)
            .pad(1000);
        builder
    }

    /// A file laid out as the Canon G7 X's: Exif and the MPF index, then
    /// the main image and one large thumbnail of 1620 by 1080 at a multiple
    /// of 512 bytes, after 12 bytes that are not zeros, [`G7_X_BYTES`].
    fn g7_x(order: Order) -> JpegBuilder {
        let mut builder = JpegBuilder::new();
        builder
            .exif(&TIFF)
            .mpf(order)
            .mpf_image(1620, 1080, &G7_X_BYTES, 512);
        builder
    }

    /// Checks that the images of `built` are those the builder placed, each
    /// a whole stub from SOI to EOI.
    fn assert_images(built: &Built, what: &str) {
        let found = images_of(&built.bytes);
        assert_eq!(found, built.mpf_images(), "{what}");
        assert!(!found.is_empty(), "{what}");
        for range in found {
            let start = usize::try_from(range.start).unwrap();
            let end = usize::try_from(range.end).unwrap();
            assert_eq!(built.bytes[start..start + 2], [0xFF, 0xD8], "{what}");
            assert_eq!(built.bytes[end - 2..end], [0xFF, 0xD9], "{what}");
        }
    }

    /// Where the `n`th image of `built` lies, counted from the MP header,
    /// as its entry writes it.
    fn offset_of(built: &Built, n: usize) -> u32 {
        u32::try_from(built.mpf_image(n).start - built.mpf_header()).unwrap()
    }

    #[test]
    fn the_large_thumbnails_after_the_main_image_are_found() {
        for order in ORDERS {
            let built = back_to_back(order).build();
            assert_eq!(built.mpf_images().len(), 2);
            // Right after the main image's EOI, one after the other.
            assert_eq!(built.mpf_image(0).start, built.image_end());
            assert_eq!(built.mpf_image(1).start, built.mpf_image(0).end);
            assert_images(&built, &format!("back to back {order:?}"));
            // Each after zeros, at a multiple of 512 bytes.
            let built = d5300(order).build();
            for image in built.mpf_images() {
                assert_eq!(image.start % 512, 0);
            }
            assert_images(&built, &format!("D5300 {order:?}"));
        }
    }

    #[test]
    fn an_image_after_zeros_is_found_at_its_offset() {
        for order in ORDERS {
            let built = sony(order).build();
            let image = built.mpf_image(0);
            assert_eq!(image.start % 512, 0);
            let start = usize::try_from(image.start).unwrap();
            let image_end = usize::try_from(built.image_end()).unwrap();
            assert!(built.bytes[image_end..start].iter().all(|&b| b == 0));
            assert!(start > image_end, "zeros before the image");
            assert_images(&built, &format!("Sony {order:?}"));
        }
    }

    #[test]
    fn an_image_after_bytes_that_are_not_zeros_is_found_at_its_offset() {
        for order in ORDERS {
            let built = g7_x(order).build();
            let image = built.mpf_image(0);
            assert_eq!(image.start % 512, 0);
            let start = usize::try_from(image.start).unwrap();
            assert_eq!(built.bytes[start - 12..start], G7_X_BYTES);
            assert_images(&built, &format!("G7 X {order:?}"));
        }
    }

    #[test]
    fn a_file_without_images_after_the_first_lists_none() {
        // The index lists the main image alone.
        for order in ORDERS {
            let mut builder = JpegBuilder::new();
            builder.exif(&TIFF).mpf(order);
            assert_eq!(images_of(&builder.build().bytes), []);
        }
    }

    #[test]
    fn an_mp_header_that_is_not_one_gives_no_images() {
        let headers: [[u8; 8]; 6] = [
            // No byte-order mark.
            *b"XX\x2A\0\x08\0\0\0",
            *b"IM\x2A\0\x08\0\0\0",
            // Another number than 42, BigTIFF's 43 among them.
            *b"II\x2B\0\x08\0\0\0",
            *b"MM\0\x2B\0\0\0\x08",
            // 42 in the other byte order.
            *b"II\0\x2A\0\0\0\x08",
            [0; 8],
        ];
        for order in ORDERS {
            for header in headers {
                let mut builder = back_to_back(order);
                builder.mpf_header(header);
                assert_eq!(images_of(&builder.build().bytes), [], "{header:02X?}");
            }
        }
        // A segment too short to hold the MP header: the identifier and 7
        // bytes of a header.
        let mut builder = JpegBuilder::new();
        builder
            .app2(b"MPF\0II\x2A\0\x08\0\0")
            .mpf_image(640, 424, &[], 1);
        assert_eq!(images_of(&builder.build().bytes), []);
    }

    #[test]
    fn an_index_outside_the_block_gives_no_images() {
        /// An MP header in byte order `order` whose index lies at `at`.
        fn header_to(order: Order, at: u32) -> [u8; 8] {
            let mut header = order.mark().to_vec();
            header.extend_from_slice(&order.u16(42));
            header.extend_from_slice(&order.u32(at));
            header.try_into().unwrap()
        }
        for order in ORDERS {
            let built = back_to_back(order).build();
            let block = mpf_block(&built.bytes);
            let len = u32::try_from(block.bounds().end - block.base()).unwrap();
            // At the end of the segment, with its count inside but its
            // entries not, and far past it; the main image and the
            // thumbnails follow the segment, so a reader that left it would
            // find bytes there.
            for at in [len, len - 2, len - 10, 0x00FF_FFFF, u32::MAX] {
                let mut builder = back_to_back(order);
                builder.mpf_header(header_to(order, at));
                assert_eq!(images_of(&builder.build().bytes), [], "{order:?} {at}");
            }

            // A copy of the MP Index IFD in a comment right after the
            // segment, past its marker and length: an index that would list
            // the images, its MPEntry value inside the segment, were it not
            // outside the block.
            let header = usize::try_from(block.base()).unwrap();
            let ifd = built.bytes[header + 8..header + 50].to_vec();
            let mut builder = back_to_back(order);
            builder
                .segment(0xFE, &ifd)
                .mpf_header(header_to(order, len + 4));
            let built = builder.build();
            assert_eq!(images_of(&built.bytes), [], "{order:?}");
            // Read in a block that does not end with the segment, the copy
            // gives the images.
            let block = mpf_block(&built.bytes);
            let unbounded = Block::new(block.base(), block.base()..u64::MAX);
            let mut src = Source::new(Cursor::new(&built.bytes[..])).unwrap();
            let found = images(&mut src, &unbounded, &Limits::default()).unwrap();
            assert_eq!(found, built.mpf_images(), "{order:?}");
        }
    }

    #[test]
    fn an_index_with_more_entries_than_the_limit_gives_no_images() {
        // The MP Index IFD has 3 entries.
        for order in ORDERS {
            let built = back_to_back(order).build();
            let limits = Limits::default().with_max_ifd_entries(2);
            assert_eq!(images_within(&built.bytes, &limits), []);
            let limits = Limits::default().with_max_ifd_entries(3);
            assert_eq!(images_within(&built.bytes, &limits), built.mpf_images());
        }
    }

    #[test]
    fn a_missing_mp_entry_gives_no_images() {
        for order in ORDERS {
            let mut builder = back_to_back(order);
            builder.mpf_entry_tag(0xB00F);
            assert_eq!(images_of(&builder.build().bytes), []);
        }
    }

    #[test]
    fn an_mp_entry_that_does_not_hold_together_still_gives_the_index() {
        // The MP Index IFD holds MPFVersion, NumberOfImages and MPEntry:
        // with MPEntry missing or of a type its rule does not allow, the
        // index is still read, with its IFD and no images.
        for order in ORDERS {
            let mut missing = back_to_back(order);
            missing.mpf_entry_tag(0xB00F);
            let mut of_type_byte = back_to_back(order);
            of_type_byte.mpf_entry_type(1);
            for (case, builder) in [("missing", missing), ("BYTE", of_type_byte)] {
                let bytes = builder.build().bytes;
                let block = mpf_block(&bytes);
                let mut src = Source::new(Cursor::new(&bytes[..])).unwrap();
                let found = index(&mut src, &block, &Limits::default())
                    .unwrap()
                    .expect("the index");
                assert!(found.images.is_empty(), "{case} ({order:?})");
                let tags: Vec<u16> = found.ifd.entries().iter().map(|e| e.tag()).collect();
                assert_eq!(tags.len(), 3, "{case} ({order:?})");
                assert!(tags.contains(&0xB000), "{case} ({order:?})");
            }
        }
    }

    #[test]
    fn an_mp_header_or_index_ifd_that_cannot_be_read_gives_no_index() {
        for order in ORDERS {
            let mut builder = back_to_back(order);
            builder.mpf_header(*b"XX\0\x2A\0\0\0\x08");
            let bytes = builder.build().bytes;
            let block = mpf_block(&bytes);
            let mut src = Source::new(Cursor::new(&bytes[..])).unwrap();
            assert!(
                index(&mut src, &block, &Limits::default())
                    .unwrap()
                    .is_none()
            );
            let limits = Limits::default().with_max_ifd_entries(2);
            let bytes = back_to_back(order).build().bytes;
            let block = mpf_block(&bytes);
            let mut src = Source::new(Cursor::new(&bytes[..])).unwrap();
            assert!(index(&mut src, &block, &limits).unwrap().is_none());
        }
    }

    #[test]
    fn an_mp_entry_of_another_type_gives_no_images() {
        // BYTE values are read as bytes too, and ASCII ones have 1-byte
        // values as well, so the value lies where it would.
        const BYTE: u16 = 1;
        const ASCII: u16 = 2;
        for order in ORDERS {
            for typ in [BYTE, ASCII] {
                let mut builder = back_to_back(order);
                builder.mpf_entry_type(typ);
                assert_eq!(images_of(&builder.build().bytes), [], "type {typ}");
            }
        }
    }

    #[test]
    fn an_mp_entry_not_a_multiple_of_16_bytes_gives_no_images() {
        // Three entries are 48 bytes. Lengths that hold whole entries and
        // some more, or fewer bytes than one.
        for order in ORDERS {
            for len in [1, 4, 15, 17, 40, 47, 49] {
                let mut builder = back_to_back(order);
                builder.mpf_entry_len(len);
                assert_eq!(images_of(&builder.build().bytes), [], "{len}");
            }
        }
    }

    #[test]
    fn the_entries_are_those_the_value_holds() {
        // The segment's length follows the value's, so each file places its
        // images where its own build says.
        for order in ORDERS {
            // Two entries: the main image's and the first thumbnail's.
            let mut builder = back_to_back(order);
            builder.mpf_entry_len(32);
            let built = builder.build();
            assert_eq!(images_of(&built.bytes), [built.mpf_image(0)]);
            // A fourth entry of zeros, which has offset 0.
            let mut builder = back_to_back(order);
            builder.mpf_entry_len(64);
            let built = builder.build();
            assert_eq!(images_of(&built.bytes), built.mpf_images());
            // No entry at all.
            let mut builder = back_to_back(order);
            builder.mpf_entry_len(0);
            assert_eq!(images_of(&builder.build().bytes), []);
        }
    }

    #[test]
    fn number_of_images_is_not_trusted() {
        for order in ORDERS {
            let built = back_to_back(order).build();
            for count in [0, 1, 2, 4, 1000, u32::MAX] {
                let mut builder = back_to_back(order);
                builder.mpf_number_of_images(count);
                assert_eq!(
                    images_of(&builder.build().bytes),
                    built.mpf_images(),
                    "{order:?} {count}"
                );
            }
        }
    }

    #[test]
    fn an_offset_of_0_is_the_first_image_wherever_it_stands() {
        for order in ORDERS {
            let built = back_to_back(order).build();
            // The last entry given offset 0 is taken for the first image.
            let mut builder = back_to_back(order);
            builder.mpf_entry_offset(2, 0);
            assert_eq!(images_of(&builder.build().bytes), [built.mpf_image(0)]);
            // The first entry given another offset and the type of a large
            // thumbnail of class 3 is kept as any other: here the second
            // thumbnail's, with the main image's size.
            let mut builder = back_to_back(order);
            builder
                .mpf_entry_offset(0, offset_of(&built, 1))
                .mpf_entry_attribute(0, 0x8001_0003);
            let start = built.mpf_image(1).start;
            let first = start..start + built.image_end();
            let mut expected = vec![first];
            expected.extend(built.mpf_images());
            assert_eq!(images_of(&builder.build().bytes), expected);
            // With the main image's type, it is left out by its type.
            let mut builder = back_to_back(order);
            builder.mpf_entry_offset(0, offset_of(&built, 1));
            assert_eq!(images_of(&builder.build().bytes), built.mpf_images());
        }
    }

    #[test]
    fn an_image_past_the_end_of_the_file_is_kept() {
        for order in ORDERS {
            let built = back_to_back(order).build();
            let len = u64::try_from(built.bytes.len()).unwrap();
            let header = built.mpf_header();
            // Wholly past the end.
            let mut builder = back_to_back(order);
            builder.mpf_entry_offset(1, 0x7FFF_0000);
            let found = images_of(&builder.build().bytes);
            let size = built.mpf_image(0).end - built.mpf_image(0).start;
            let start = header + 0x7FFF_0000;
            assert_eq!(found, [start..start + size, built.mpf_image(1)]);
            assert!(found[0].start > len);
            // Starting inside the file and running past its end.
            let mut builder = back_to_back(order);
            builder.mpf_entry_size(2, u32::MAX);
            let found = images_of(&builder.build().bytes);
            let start = built.mpf_image(1).start;
            let end = start + u64::from(u32::MAX);
            assert_eq!(found, [built.mpf_image(0), start..end]);
            assert!(found[1].end > len);
        }
    }

    #[test]
    fn an_image_of_size_0_is_kept() {
        // The finder drops it as an empty candidate.
        for order in ORDERS {
            let built = back_to_back(order).build();
            let mut builder = back_to_back(order);
            builder.mpf_entry_size(1, 0);
            let start = built.mpf_image(0).start;
            assert_eq!(
                images_of(&builder.build().bytes),
                [start..start, built.mpf_image(1)]
            );
        }
    }

    #[test]
    fn the_ranges_follow_the_entries_order() {
        // The two thumbnails' entries swapped: the second image is listed
        // first.
        for order in ORDERS {
            let built = back_to_back(order).build();
            let first = built.mpf_image(0);
            let second = built.mpf_image(1);
            let mut builder = back_to_back(order);
            builder
                .mpf_entry_offset(1, offset_of(&built, 1))
                .mpf_entry_size(1, u32::try_from(second.end - second.start).unwrap())
                .mpf_entry_offset(2, offset_of(&built, 0))
                .mpf_entry_size(2, u32::try_from(first.end - first.start).unwrap());
            assert_eq!(images_of(&builder.build().bytes), [second, first]);
        }
    }

    /// The attribute of the entries that do not test it: a large thumbnail
    /// of class 1, with every bit above the MP type set, so that no reader
    /// of the size and the offset may take it for either.
    const THUMBNAIL: u32 = 0xFF01_0001;

    /// An MP Entry with `attribute`, `size` and `offset` in byte order
    /// `order`, and entry numbers that are not zeros, as no reader of the
    /// size and the offset may take them for either.
    fn entry(order: ByteOrder, attribute: u32, size: u32, offset: u32) -> [u8; ENTRY_LEN] {
        let mut entry = [0xEE; ENTRY_LEN];
        let u32_bytes = |n: u32| match order {
            ByteOrder::Little => n.to_le_bytes(),
            ByteOrder::Big => n.to_be_bytes(),
        };
        entry[0..4].copy_from_slice(&u32_bytes(attribute));
        entry[4..8].copy_from_slice(&u32_bytes(size));
        entry[8..12].copy_from_slice(&u32_bytes(offset));
        entry
    }

    #[test]
    fn an_entry_whose_start_or_end_would_overflow_is_dropped() {
        // A file cannot put the MP header high enough for the sums to
        // overflow, so a block whose base is there stands for it.
        let base = u64::MAX - 100;
        let block = Block::new(base, base..u64::MAX);
        // Each entry alone, since a list keeps one large thumbnail per
        // class.
        for order in [ByteOrder::Little, ByteOrder::Big] {
            for (size, offset, kept) in [
                // The end at the largest offset: kept.
                (50, 50, Some(base + 50..u64::MAX)),
                // The start past it.
                (1, 101, None),
                (0, u32::MAX, None),
                // The end past it.
                (51, 50, None),
                (u32::MAX, 1, None),
                // At the largest offset, empty: kept.
                (0, 100, Some(u64::MAX..u64::MAX)),
            ] {
                let value = entry(order, THUMBNAIL, size, offset);
                assert_eq!(
                    ranges(&block, order, &value),
                    Vec::from_iter(kept),
                    "{order:?} {size} {offset}"
                );
            }
        }
    }

    #[test]
    fn the_size_and_the_offset_are_read_from_their_own_fields() {
        // Every field different, in both byte orders: the size 0x0102_0304
        // and the offset 0x0A0B_0C0D.
        let block = Block::new(1000, 1000..2000);
        for order in [ByteOrder::Little, ByteOrder::Big] {
            let value = entry(order, THUMBNAIL, 0x0102_0304, 0x0A0B_0C0D);
            let start = 1000 + 0x0A0B_0C0D;
            let image = start..start + 0x0102_0304;
            assert_eq!(ranges(&block, order, &value), [image], "{order:?}");
        }
    }

    /// The range of an entry of size 10 at offset 20 in a block based at
    /// 1000, as the tests below write it.
    const AT_20: Range<u64> = 1020..1030;

    /// The MP types of the large thumbnails of classes 1 to 5 (DC-007
    /// Table 4, p. 15).
    const LARGE_THUMBNAILS: [u32; 5] = [0x01_0001, 0x01_0002, 0x01_0003, 0x01_0004, 0x01_0005];

    /// MP types that are not a large thumbnail's, in order (DC-007 Table 4,
    /// p. 15; Figure 9, p. 16):
    ///
    /// - 0x000000, undefined;
    /// - 0x010000 and 0x010006, the codes before class 1 and after class
    ///   5, and 0x010101, class 1 with a reserved bit set, none of which
    ///   the specification lists;
    /// - 0x020001 to 0x020003, the panorama, disparity and multi-angle
    ///   images;
    /// - 0x030000, the baseline primary image;
    /// - 0x040000, an original kept for preservation;
    /// - 0x050000, a gain map;
    /// - 0x810001, a type addition image;
    /// - 0xFFFFFF, every bit of the MP type set.
    const OTHER_TYPES: [u32; 12] = [
        0x00_0000, 0x01_0000, 0x01_0006, 0x01_0101, 0x02_0001, 0x02_0002, 0x02_0003, 0x03_0000,
        0x04_0000, 0x05_0000, 0x81_0001, 0xFF_FFFF,
    ];

    #[test]
    fn only_a_large_thumbnail_is_kept() {
        let block = Block::new(1000, 1000..2000);
        for order in [ByteOrder::Little, ByteOrder::Big] {
            for mp_type in LARGE_THUMBNAILS {
                let value = entry(order, 0x4000_0000 | mp_type, 10, 20);
                let found = ranges(&block, order, &value);
                assert_eq!(found, [AT_20], "{order:?} {mp_type:06X}");
            }
            for mp_type in OTHER_TYPES {
                let value = entry(order, 0x4000_0000 | mp_type, 10, 20);
                let found = ranges(&block, order, &value);
                assert_eq!(found, [], "{order:?} {mp_type:06X}");
            }
        }
    }

    #[test]
    fn the_flags_and_the_image_data_format_leave_the_type_as_it_is() {
        // Each bit of the attribute's top byte alone, then all eight: the
        // three flags, the two reserved bits and the image data format's
        // three bits.
        let block = Block::new(1000, 1000..2000);
        for order in [ByteOrder::Little, ByteOrder::Big] {
            for top in (0..8).map(|bit| 1_u32 << bit).chain([0xFF]) {
                let bits = top << 24;
                let value = entry(order, bits | 0x01_0002, 10, 20);
                let found = ranges(&block, order, &value);
                assert_eq!(found, [AT_20], "{order:?} {bits:08X}");
                let value = entry(order, bits | 0x05_0000, 10, 20);
                let found = ranges(&block, order, &value);
                assert_eq!(found, [], "{order:?} {bits:08X}");
            }
        }
    }

    #[test]
    fn the_first_large_thumbnail_of_each_class_is_kept() {
        let block = Block::new(1000, 1000..2000);
        for order in [ByteOrder::Little, ByteOrder::Big] {
            let at = |mp_type: u32, offset| entry(order, 0x4000_0000 | mp_type, 10, offset);
            // After the main image's entry and a gain map, classes 2, 1,
            // 2, 5, 1, 3, 4, 5 and 4: the first of each class is kept, in
            // the list's order.
            let value = [
                entry(order, 0xA003_0000, 900, 0),
                at(0x05_0000, 10),
                at(0x01_0002, 20),
                at(0x01_0001, 30),
                at(0x01_0002, 40),
                at(0x01_0005, 50),
                at(0x01_0001, 60),
                at(0x01_0003, 70),
                at(0x01_0004, 80),
                at(0x01_0005, 90),
                at(0x01_0004, 100),
            ]
            .concat();
            let kept = [1020..1030, 1030..1040, 1050..1060, 1070..1080, 1080..1090];
            assert_eq!(ranges(&block, order, &value), kept, "{order:?}");
            // A first entry that gives no range, at offset 0, takes no
            // class: the next of its class is kept.
            let value = [at(0x01_0002, 0), at(0x01_0002, 40)].concat();
            let next = 1040..1050;
            assert_eq!(ranges(&block, order, &value), [next], "{order:?}");
        }
    }

    #[test]
    fn a_full_segment_of_one_class_gives_one_image() {
        // As many entries as a segment holds beside its identifier, the MP
        // header and an MP Index IFD of the three tags the specification
        // requires, every one a large thumbnail of class 1 at an offset of
        // its own: only the first is kept, so the finder checks one image.
        let entries = (usize::from(u16::MAX) - 2 - 4 - 8 - (2 + 3 * 12 + 4)) / ENTRY_LEN;
        assert_eq!(entries, 4_092);
        let block = Block::new(1000, 1000..u64::MAX);
        for order in [ByteOrder::Little, ByteOrder::Big] {
            let value: Vec<u8> = (0..entries)
                .flat_map(|n| entry(order, 0x4001_0001, 10, 20 + 10 * u32::try_from(n).unwrap()))
                .collect();
            assert_eq!(ranges(&block, order, &value), [AT_20], "{order:?}");
        }
    }

    /// A file whose MP header lies at `header`, behind a comment that fills
    /// the bytes before it.
    fn mpf_at(header: u64, order: Order) -> Built {
        // SOI, the comment's marker and length, the MPF segment's marker,
        // length and identifier.
        let comment = usize::try_from(header - 2 - 4 - 4 - 4).unwrap();
        let mut builder = JpegBuilder::new();
        builder
            .segment(0xFE, &vec![0x20; comment])
            .mpf(order)
            .mpf_image(640, 424, &[], 1);
        let built = builder.build();
        assert_eq!(built.mpf_header(), header);
        built
    }

    #[test]
    fn a_failing_reader_is_an_error() {
        // The reader fails at the MP header, at the MP Index IFD, which
        // follows its 8 bytes, and at MPEntry's value, which follows the
        // IFD's 42.
        for order in ORDERS {
            for header in [FAR, FAR - 8, FAR - 50] {
                let built = mpf_at(header, order);
                let block = mpf_block(&built.bytes);
                let mut src = Source::new(FailsFar(Cursor::new(built.bytes.clone()))).unwrap();
                let err =
                    images(&mut src, &block, &Limits::default()).expect_err("the reader fails");
                assert_eq!(err.kind(), ErrorKind::Io, "{order:?} {header}: {err:?}");
                // Read without the failure, the same bytes give the image.
                assert_eq!(images_of(&built.bytes), built.mpf_images());
            }
            // With the whole index before the failure, the image is found,
            // although it lies past it.
            let built = mpf_at(FAR - 50 - 16 * 2, order);
            let block = mpf_block(&built.bytes);
            let mut src = Source::new(FailsFar(Cursor::new(built.bytes.clone()))).unwrap();
            let found = images(&mut src, &block, &Limits::default()).unwrap();
            assert_eq!(found, built.mpf_images());
            assert!(found[0].start >= FAR);
        }
    }

    #[test]
    fn every_truncated_file_gives_images_or_none() {
        for order in ORDERS {
            let built = d5300(order).build();
            let whole = mpf_block(&built.bytes);
            for cut in 0..=built.bytes.len() {
                let bytes = built.truncated(cut);
                let mut src = Source::new(Cursor::new(&bytes[..])).unwrap();
                // With the block of the whole file, which runs past the end
                // of the cut one, and with the block found in the cut one.
                let found = images(&mut src, &whole, &Limits::default())
                    .expect("only a reader's failure is an error");
                // The images are not checked against the file: once the
                // index is whole, every one is listed.
                let index_end = usize::try_from(whole.bounds().end).unwrap();
                if cut >= index_end {
                    assert_eq!(found, built.mpf_images(), "cut at {cut}");
                } else {
                    assert_eq!(found, [], "cut at {cut}");
                }
                if let Some(block) = segments(&mut src, &Limits::default())
                    .unwrap()
                    .and_then(|found| found.mpf)
                {
                    images(&mut src, &block, &Limits::default())
                        .expect("only a reader's failure is an error");
                }
            }
        }
    }

    #[test]
    fn every_damaged_byte_of_the_segment_gives_images_or_none() {
        for order in ORDERS {
            let built = d5300(order).build();
            let block = mpf_block(&built.bytes);
            // From the segment's marker to its end.
            let start = usize::try_from(block.base()).unwrap() - 8;
            let end = usize::try_from(block.bounds().end).unwrap();
            for at in start..end {
                for value in [0x00, 0xFF, !built.bytes[at]] {
                    let mut bytes = built.bytes.clone();
                    bytes[at] = value;
                    let mut src = Source::new(Cursor::new(&bytes[..])).unwrap();
                    if let Some(block) = segments(&mut src, &Limits::default())
                        .unwrap()
                        .and_then(|found| found.mpf)
                    {
                        images(&mut src, &block, &Limits::default())
                            .expect("only a reader's failure is an error");
                    }
                }
            }
        }
    }
}
