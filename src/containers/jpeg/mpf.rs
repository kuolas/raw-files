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
    let start = mpf.at(offset.into())?;
    let end = start.checked_add(u64::from(size))?;
    Some(start..end)
}

#[cfg(test)]
mod tests;
