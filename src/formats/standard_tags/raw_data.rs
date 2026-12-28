// SPDX-License-Identifier: GPL-3.0-or-later

//! What the IFD of the raw data records: the raw size, the default crop,
//! the bit depth and how the data is stored (ADR011). The test of a crop,
//! [`crop`], is here too, for a crop of a format's own.
//!
//! What the cameras write in these tags is in the format notes:
//! `docs/formats/nef/makernote-and-metadata.md`, section 8.4, and
//! `docs/formats/arw/makernote-and-metadata.md`, section 9.4.

use std::io::{Read, Seek};

use super::{RawStorage, rules};
use crate::containers::tiff::{Ifd, Link, Rule, Tree};
use crate::error::{Result, skip_damage};
use crate::formats::preview_finder;
use crate::formats::raw_decoder::{self, RawDirectory};
use crate::geometry::{Point, Rectangle, Size};
use crate::io::Source;
use crate::rational::Rational;

/// The IFD that would give a file's raw size, with what a format's own rule
/// for that size ([`RawSize`]) goes by.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Candidate<'a> {
    /// How the walk reached the IFD.
    pub(crate) link: Link,
    /// The IFD: of those that describe raw data and could be read, the one
    /// with the most pixels.
    pub(crate) ifd: &'a Ifd,
    /// Its ImageWidth and ImageLength.
    pub(crate) stored: Size,
    /// The format's private directory, if the file has one.
    pub(crate) private: Option<&'a Ifd>,
    /// The file's IFD0, which holds the camera's Model.
    pub(crate) ifd0: &'a Ifd,
}

/// A format's own rule for the size of its raw data. It gives `None` when the
/// IFD does not describe the raw data after all, so that the file has no raw
/// size.
pub(crate) type RawSize<R> = fn(&mut Source<R>, Candidate<'_>) -> Result<Option<Size>>;

/// What the IFD of the raw data records, as [`raw_data`] reads it.
#[derive(Debug)]
pub(super) struct RawData {
    /// The IFD, with the raw size: its ImageWidth and ImageLength
    /// ([`raw_size`]), or what the format's own rule gives ([`RawSize`]).
    pub(super) directory: RawDirectory,
    /// Where the visible image lies in the raw data, when the IFD records a
    /// default crop that can be trusted ([`default_crop`]).
    pub(super) default_crop: Option<Rectangle>,
    /// The bits each sample holds: the IFD's BitsPerSample, when it is one
    /// SHORT above zero. Sony's YCbCr medium and small raws record three
    /// values, one a sample, and have none.
    pub(super) bit_depth: Option<u32>,
    /// How the data is stored ([`RawStorage`]).
    pub(super) storage: RawStorage,
}

/// What the raw data of the file whose IFDs are `tree` records
/// ([`RawData`]). It all comes from the largest IFD that holds raw data
/// and says how large it is, and it is `None` when no IFD does.
///
/// The IFDs are asked in the tree's order, but the Exif, GPS and
/// Interoperability IFDs, which never hold an image
/// ([`Link::holds_no_image`](crate::containers::tiff::Link::holds_no_image)).
/// An IFD counts as raw data when the preview finder says so
/// ([`preview_finder::is_raw`]). One whose tags that test reads cannot be
/// read is passed over, as the finder passes over it. So is one that says it
/// is a reduced copy ([`preview_finder::is_reduced_copy`]): the Z 6, Z 7 and
/// Z 50 keep a small copy of the raw data, which must not stand in for it
/// when its own IFD is damaged. A raw IFD counts only
/// when [`raw_size`] reads a size from it. Of those, the one with the most
/// pixels gives the raw size, the first on a tie. The Coolpix E5700 writes
/// a 656 by 484 raw image before its 2576 by 1924 one, both full-resolution
/// (sample 4456). The crop is then that IFD's [`default_crop`], `None` when
/// it has none, the bit depth its BitsPerSample and the storage its
/// Compression, byte counts and SonyRawFileType ([`raw_storage`]).
///
/// `own_size`, the format's own rule if it has one, then gives the raw size of
/// that IFD, for `private`, the format's private directory. The crop is checked
/// against it. The rule can also refuse the IFD. The result is then `None`, and
/// no smaller IFD is asked. Which IFD is the largest goes by ImageWidth and
/// ImageLength alone.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn raw_data<R: Read + Seek>(
    src: &mut Source<R>,
    tree: &Tree,
    own_size: Option<RawSize<R>>,
    private: Option<&Ifd>,
) -> Result<Option<RawData>> {
    let mut largest: Option<(Link, &Ifd, Size)> = None;
    for (link, ifd) in tree.iter() {
        if link.holds_no_image() {
            continue;
        }
        if skip_damage(preview_finder::is_raw(src, ifd))? != Some(true)
            || preview_finder::is_reduced_copy(ifd)
        {
            continue;
        }
        let Some(raw) = raw_size(src, ifd)? else {
            continue;
        };
        // Only a larger one replaces it, so the first wins a tie.
        if largest.is_none_or(|(_, _, best)| raw.area() > best.area()) {
            largest = Some((link, ifd, raw));
        }
    }
    let Some((link, ifd, stored)) = largest else {
        return Ok(None);
    };
    let candidate = Candidate {
        link,
        ifd,
        stored,
        private,
        ifd0: tree.ifd0(),
    };
    let size = match own_size {
        Some(own_size) => own_size(src, candidate)?,
        None => Some(stored),
    };
    match size {
        Some(size) => {
            let default_crop = default_crop(src, ifd, whole_area(size))?;
            Ok(Some(described(link, ifd, stored, size, default_crop)))
        }
        None => Ok(None),
    }
}

/// What `ifd`, which the walk reached by `link`, records of a DNG's raw data
/// ([`RawData`]). The raw size is its ImageWidth and ImageLength
/// ([`raw_size`]), and its crop the specification's ([`dng_crop`]). `None`
/// when it does not give both sides.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn dng_raw_data<R: Read + Seek>(
    src: &mut Source<R>,
    link: Link,
    ifd: &Ifd,
) -> Result<Option<RawData>> {
    let Some(size) = raw_size(src, ifd)? else {
        return Ok(None);
    };
    let default_crop = dng_crop(src, ifd, size)?;
    Ok(Some(described(link, ifd, size, size, default_crop)))
}

/// `ifd`, which the walk reached by `link`, as the directory of a DNG's raw
/// data, with its size alone read. `None` when it does not give a width and a
/// height ([`raw_size`]).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn dng_directory<R: Read + Seek>(
    src: &mut Source<R>,
    link: Link,
    ifd: &Ifd,
) -> Result<Option<RawDirectory>> {
    Ok(raw_size(src, ifd)?.map(|size| RawDirectory {
        link,
        ifd: ifd.clone(),
        stored: size,
        size,
    }))
}

/// Where the visible image lies in a DNG's raw data of size `raw`, which
/// `ifd` describes. The crop is the DNG specification's: it counts from the
/// corner of the active area ([`active_area`]), and must lie inside that area.
/// So an active area that cannot be used leaves no crop, since nothing says
/// where one starts.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn dng_crop<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    raw: Size,
) -> Result<Option<Rectangle>> {
    match active_area(src, ifd, raw)? {
        Some(area) => default_crop(src, ifd, area),
        None => Ok(None),
    }
}

/// The part of a DNG's raw data that light reaches, by the ActiveArea of
/// `ifd`, whose raw size is `raw`: four numbers, its top, left, bottom and
/// right. Without the tag it is the whole of the raw data (1.7.1.0, p. 44).
/// `None` when the tag holds anything else or cannot be read, and when the area
/// is empty or does not lie inside the raw data.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn active_area<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    raw: Size,
) -> Result<Option<Rectangle>> {
    let tag = rules::ACTIVE_AREA.tag();
    if ifd.entry(tag).is_none() {
        return Ok((!ifd.has_only_invalid(tag)).then_some(whole_area(raw)));
    }
    let Some([top, left, bottom, right]) = ifd.get(src, rules::ACTIVE_AREA)? else {
        return Ok(None);
    };
    let sides = right.checked_sub(left).zip(bottom.checked_sub(top));
    Ok(sides.and_then(|(width, height)| crop([left, top], [width, height], raw)))
}

/// The whole of raw data of size `raw`, as a rectangle.
fn whole_area(raw: Size) -> Rectangle {
    Rectangle {
        top_left: Point { x: 0, y: 0 },
        size: raw,
    }
}

/// What `ifd`, which the walk reached by `link`, records of the raw data,
/// whose ImageWidth and ImageLength are `stored`, whose raw size is `size` and
/// whose default crop is `default_crop`.
fn described(
    link: Link,
    ifd: &Ifd,
    stored: Size,
    size: Size,
    default_crop: Option<Rectangle>,
) -> RawData {
    RawData {
        default_crop,
        bit_depth: ifd
            .held(rules::BITS_PER_SAMPLE)
            .and_then(|[bits]| (bits > 0).then_some(bits)),
        storage: raw_storage(ifd),
        directory: RawDirectory {
            link,
            ifd: ifd.clone(),
            stored,
            size,
        },
    }
}

/// How the raw data `ifd` describes is stored ([`RawStorage`]): its
/// Compression, the byte count of its one strip, and Sony's own tag for the
/// layout. All are held in their entries, so nothing more is read from the
/// file: the counts of an uncompressed raw stored a row to a strip lie far
/// into the file.
fn raw_storage(ifd: &Ifd) -> RawStorage {
    RawStorage {
        compression: ifd.held(rules::COMPRESSION).map(|[code]| code),
        strip_bytes: ifd.held(rules::STRIP_BYTE_COUNTS).map(|[bytes]| bytes),
        sony_raw_file_type: ifd
            .held(raw_decoder::rules::SONY_RAW_FILE_TYPE)
            .map(|[number]| number),
    }
}

/// The size of the raw data `ifd` describes: its ImageWidth and
/// ImageLength, each of type SHORT, LONG or IFD, each its first value, read
/// alone whatever the count. `None` when either is missing, cannot be read
/// or is zero.
///
/// # Errors
///
/// `Io` when the reader fails.
fn raw_size<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<Size>> {
    let width = ifd.get(src, rules::IMAGE_WIDTH)?;
    let height = ifd.get(src, rules::IMAGE_LENGTH)?;
    Ok(width
        .zip(height)
        .filter(|&(width, height)| width > 0 && height > 0)
        .map(|(width, height)| Size { width, height }))
}

/// Where the visible image lies in the raw data `ifd` describes: at its
/// DefaultCropOrigin, counted from the corner of `area`, of its
/// DefaultCropSize, when the crop can be trusted. `area` is the whole of the
/// raw data, or the part of it that the crop counts in.
///
/// The crop needs both its DefaultCropOrigin, the column and the row where
/// it starts, and its DefaultCropSize, its width and height. Each must be
/// exactly two whole numbers, as [`whole_pair`] reads them, and the crop
/// one that [`crop`] accepts inside `area`. `None` otherwise, for the caller
/// to take the raw size.
///
/// # Errors
///
/// `Io` when the reader fails.
fn default_crop<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    area: Rectangle,
) -> Result<Option<Rectangle>> {
    let origin = (
        rules::DEFAULT_CROP_ORIGIN,
        rules::DEFAULT_CROP_ORIGIN_FRACTIONS,
    );
    let Some([x, y]) = whole_pair(src, ifd, origin)? else {
        return Ok(None);
    };
    let size = (rules::DEFAULT_CROP_SIZE, rules::DEFAULT_CROP_SIZE_FRACTIONS);
    let Some(size) = whole_pair(src, ifd, size)? else {
        return Ok(None);
    };
    Ok(crop([x, y], size, area.size).and_then(|crop| {
        let Point { x, y } = area.top_left;
        let top_left = Point {
            x: crop.top_left.x.checked_add(x)?,
            y: crop.top_left.y.checked_add(y)?,
        };
        Some(Rectangle { top_left, ..crop })
    }))
}

/// The crop at column `x` and row `y`, of `width` by `height`, in raw data
/// of size `raw`, when the crop can be trusted. It can when its size is
/// above zero and it lies inside the raw data
/// ([`Rectangle::fits_inside`]). `None` otherwise.
///
/// The one test for every crop a file records, the DNG default crop here
/// and a format's own, such as Nikon's crop area.
pub(crate) fn crop([x, y]: [u32; 2], [width, height]: [u32; 2], raw: Size) -> Option<Rectangle> {
    let crop = Rectangle {
        top_left: Point { x, y },
        size: Size { width, height },
    };
    (width > 0 && height > 0 && crop.fits_inside(raw)).then_some(crop)
}

/// The two whole numbers a tag of `ifd` holds, in either form the DNG
/// specification allows its crop tags, each with its rule:
///
/// - two integers of type SHORT, LONG or IFD, by the first rule of `rules`;
/// - two fractions of type RATIONAL, each of a whole value, by the second.
///   Two DNG files write such a value over another denominator than 1: 4 as
///   536870912/134217728 (samples 1383 and 1421).
///
/// `None` when the tag is missing, cannot be read, holds a fraction whose value
/// is not whole or whose denominator is zero, or holds other than two values,
/// which is not read.
///
/// # Errors
///
/// `Io` when the reader fails.
fn whole_pair<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    (integers, fractions): (Rule<[u32; 2]>, Rule<[Rational; 2]>),
) -> Result<Option<[u32; 2]>> {
    if let Some(integers) = ifd.get(src, integers)? {
        return Ok(Some(integers));
    }
    let Some([first, second]) = ifd.get(src, fractions)? else {
        return Ok(None);
    };
    let whole = |Rational {
                     numerator,
                     denominator,
                 }: Rational| {
        (numerator.checked_rem(denominator) == Some(0)).then(|| numerator / denominator)
    };
    Ok(whole(first)
        .zip(whole(second))
        .map(|(first, second)| [first, second]))
}

#[cfg(test)]
mod tests;
