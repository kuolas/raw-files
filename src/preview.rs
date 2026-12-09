// SPDX-License-Identifier: GPL-3.0-or-later

//! Previews: the images a camera writes into a file to show the picture,
//! such as the JPEGs beside a RAW file's raw data, the smaller copies a
//! JPEG file carries, the JPEG file itself among them, or pixels, such as
//! a TIFF picture's or a NEF's small thumbnail; and how to choose among
//! them.

use std::fmt;
use std::ops::Range;

use crate::{Orientation, Size};

/// One preview the file holds, an image of the picture that a camera or an
/// editor wrote into it, or the file itself when it is a JPEG: where its
/// bytes are, its size, its format and the orientation a viewer must apply.
///
/// A `Preview` describes the image; it does not hold its bytes.
/// [`CameraFile::read_preview`](crate::CameraFile::read_preview) reads
/// them, exactly as the file stores them: a JPEG stream, or pixels
/// ([`PreviewFormat`]). It is a small `Copy` value, kept after the handle
/// is gone.
///
/// The size of a JPEG preview comes from its own frame header, never from
/// the tags that describe the preview: those are often missing, zero or
/// wrong. The size of a preview of pixels is its directory's, which the
/// length of its pixels bears out ([`size`](Self::size)).
///
/// # Examples
///
/// A `Preview` describes where the bytes are, so a caller that holds the file
/// in memory need not copy them: this borrows the largest preview from the
/// buffer and saves it under the extension its format uses, when it is a
/// format with a file of its own.
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let bytes = std::fs::read("photo.nef")?;
/// let file = CameraFile::from_bytes(&bytes)?;
/// if let Some(preview) = file.largest_preview()
///     && let Some(extension) = preview.format().extension()
/// {
///     let range = preview.byte_range();
///     let (start, end) = (usize::try_from(range.start)?, usize::try_from(range.end)?);
///     std::fs::write(format!("preview.{extension}"), &bytes[start..end])?;
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Preview {
    offset: u64,
    length: u64,
    size: Size,
    format: PreviewFormat,
    orientation: Orientation,
}

impl Preview {
    /// A preview of `length` bytes starting at byte `offset` of the file,
    /// `size` pixels as stored, in `format`, shown upright by applying
    /// `orientation`.
    ///
    /// The caller has checked that `offset + length` lies inside the file,
    /// so the sum does not overflow.
    pub(crate) fn new(
        offset: u64,
        length: u64,
        size: Size,
        format: PreviewFormat,
        orientation: Orientation,
    ) -> Self {
        Self {
            offset,
            length,
            size,
            format,
            orientation,
        }
    }

    /// The width and height in pixels, as stored, before the
    /// [`orientation`](Self::orientation) is applied.
    ///
    /// A JPEG preview's size is read from its frame header rather than
    /// from the file's tags. A preview of pixels has no header: its size is
    /// the one its directory gives, and the preview is offered only when
    /// its length is exactly the bytes that size takes
    /// ([`PreviewFormat::Rgb8`]).
    pub fn size(&self) -> Size {
        self.size
    }

    /// How the preview's bytes are encoded.
    pub fn format(&self) -> PreviewFormat {
        self.format
    }

    /// What a viewer must apply to the stored pixels to show the preview
    /// upright. The preview's bytes are not rotated.
    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    /// Where the preview's bytes are in the file, as a range of byte
    /// offsets.
    ///
    /// A caller that already holds the whole file in memory can borrow the
    /// preview from it with this range instead of having it copied.
    pub fn byte_range(&self) -> Range<u64> {
        // Never saturates for a range the preview finder produced.
        self.offset..self.offset.saturating_add(self.length)
    }

    /// How many bytes the preview takes in the file.
    pub fn byte_len(&self) -> u64 {
        self.length
    }
}

/// How a preview's bytes are encoded.
///
/// `PreviewFormat` is `#[non_exhaustive]`: other encodings may be added as
/// more formats are supported, so a `match` on it needs a wildcard arm.
/// It orders as its variants are listed, and a new variant is added after
/// the existing ones, so an order once observed holds.
///
/// As text, [`name`](Self::name) and [`Display`](fmt::Display), an
/// encoding is its name as a person would say it: "JPEG", as
/// [`Format::Jpeg`](crate::Format::Jpeg)'s name is, or "Uncompressed RGB",
/// the Exif standard's words for pixels stored as they are.
///
/// A JPEG stream is a file of its own, with a media type and an
/// extension. Pixels are not: [`mime_type`](Self::mime_type) and
/// [`extension`](Self::extension) are `None` for them, and a caller hands
/// them to an image library or encodes them itself.
///
/// # Examples
///
/// ```
/// use raw_files::PreviewFormat;
///
/// assert_eq!(PreviewFormat::Jpeg.mime_type(), Some("image/jpeg"));
/// assert_eq!(PreviewFormat::Jpeg.extension(), Some("jpg"));
/// assert_eq!(PreviewFormat::Jpeg.to_string(), "JPEG");
///
/// assert_eq!(PreviewFormat::Rgb8.mime_type(), None);
/// assert_eq!(PreviewFormat::Rgb8.extension(), None);
/// assert_eq!(PreviewFormat::Rgb8.to_string(), "Uncompressed RGB");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PreviewFormat {
    /// A baseline or progressive JPEG stream, which any image viewer shows.
    Jpeg,
    /// Pixels as the file stores them, uncompressed: rows from the top,
    /// each row its pixels from the left, each pixel its red, green and
    /// blue bytes in that order, with no padding between pixels or rows.
    /// The preview's [`byte_len`](Preview::byte_len) is exactly its width
    /// times its height times 3.
    ///
    /// Such a preview is the picture of a TIFF picture, or the thumbnail
    /// beside it: the Exif standard's uncompressed RGB image (CIPA
    /// DC-008-2026, 4.5.2). It is also the small thumbnail most NEF files
    /// keep, 160 by 120 pixels, and a JPEG's Exif thumbnail when it is
    /// stored uncompressed. Its colors are in the color space the metadata
    /// gives.
    ///
    /// # Examples
    ///
    /// Takes the red, green and blue of the pixel in column `x` and row
    /// `y` of the stored image, before the orientation is applied, from a
    /// preview's bytes:
    ///
    /// ```
    /// use raw_files::Size;
    ///
    /// fn pixel(bytes: &[u8], size: Size, x: u32, y: u32) -> Option<[u8; 3]> {
    ///     if x >= size.width || y >= size.height {
    ///         return None;
    ///     }
    ///     let index = (u64::from(y) * u64::from(size.width) + u64::from(x)) * 3;
    ///     let start = usize::try_from(index).ok()?;
    ///     let rgb = bytes.get(start..start.checked_add(3)?)?;
    ///     rgb.try_into().ok()
    /// }
    ///
    /// // Two pixels in one row: red, then blue.
    /// let bytes = [255, 0, 0, 0, 0, 255];
    /// let size = Size { width: 2, height: 1 };
    /// assert_eq!(pixel(&bytes, size, 1, 0), Some([0, 0, 255]));
    /// assert_eq!(pixel(&bytes, size, 2, 0), None);
    /// ```
    Rgb8,
}

impl PreviewFormat {
    /// The encoding's name as a person would say it, for an information
    /// panel: "JPEG" or "Uncompressed RGB". [`Display`](fmt::Display)
    /// writes the same.
    pub fn name(self) -> &'static str {
        match self {
            Self::Jpeg => "JPEG",
            Self::Rgb8 => "Uncompressed RGB",
        }
    }

    /// The media type of the encoding, for an HTTP header or a clipboard:
    /// `image/jpeg` for a JPEG stream. `None` for pixels, which are no
    /// file of their own.
    pub fn mime_type(self) -> Option<&'static str> {
        match self {
            Self::Jpeg => Some("image/jpeg"),
            Self::Rgb8 => None,
        }
    }

    /// The usual file name extension for the encoding, in lower case and
    /// without the dot, for saving a preview to its own file: `jpg` for a
    /// JPEG stream. `None` for pixels, which a caller encodes before it
    /// saves them.
    pub fn extension(self) -> Option<&'static str> {
        match self {
            Self::Jpeg => Some("jpg"),
            Self::Rgb8 => None,
        }
    }
}

impl fmt::Display for PreviewFormat {
    /// Writes [`name`](PreviewFormat::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Orders `previews` smallest first: by pixel area, then by byte length.
///
/// The area is a `u64`, so it cannot overflow. The sort is stable:
/// previews equal in both keep their order.
pub(crate) fn sort(previews: &mut [Preview]) {
    previews.sort_by_key(|preview| (preview.size.area(), preview.length));
}

/// The smallest preview at least `size`, as wide as its width and as tall
/// as its height, from `previews` already ordered by [`sort`].
///
/// The comparison uses the stored size, before the orientation is applied:
/// the caller knows the orientation and can swap its box, and the preview
/// chosen is the same bytes either way. When none is large enough, the
/// largest is returned, so a caller asking for more than the file has still
/// gets the best there is. `None` only when there are no previews.
pub(crate) fn at_least(previews: &[Preview], size: Size) -> Option<Preview> {
    previews
        .iter()
        .find(|preview| preview.size.width >= size.width && preview.size.height >= size.height)
        .or(previews.last())
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{assert_names, assert_ordered, size};

    /// A JPEG preview of `width` by `height` pixels, `length` bytes at
    /// `offset`, upright.
    fn preview(offset: u64, length: u64, width: u32, height: u32) -> Preview {
        Preview::new(
            offset,
            length,
            size(width, height),
            PreviewFormat::Jpeg,
            Orientation::NoTransforms,
        )
    }

    /// The offsets of `previews`, in order: each test gives its previews
    /// distinct offsets, so these name them.
    fn offsets(previews: &[Preview]) -> Vec<u64> {
        previews.iter().map(|preview| preview.offset).collect()
    }

    #[test]
    fn getters_return_what_was_given() {
        let preview = Preview::new(
            100,
            2_000,
            size(640, 480),
            PreviewFormat::Jpeg,
            Orientation::Rotate90,
        );
        assert_eq!(preview.size(), size(640, 480));
        assert_eq!(preview.format(), PreviewFormat::Jpeg);
        assert_eq!(preview.orientation(), Orientation::Rotate90);
        assert_eq!(preview.byte_range(), 100..2_100);
        assert_eq!(preview.byte_len(), 2_000);
    }

    #[test]
    fn every_preview_format_name_is_the_one_documented_and_display_writes_it() {
        // The match has no wildcard arm, so a variant added later does not
        // compile until it is named here, beside the list it belongs in.
        // Once it is in the list, the names fail until its name is listed.
        let all = [PreviewFormat::Jpeg, PreviewFormat::Rgb8];
        for format in all {
            match format {
                PreviewFormat::Jpeg | PreviewFormat::Rgb8 => {}
            }
        }
        // The names are stable once released: a program may show or store
        // them, so a changed one fails here.
        assert_names(&all, PreviewFormat::name, &["JPEG", "Uncompressed RGB"]);
        assert_ordered(&all);
    }

    #[test]
    fn jpeg_mime_type_and_extension() {
        assert_eq!(PreviewFormat::Jpeg.mime_type(), Some("image/jpeg"));
        assert_eq!(PreviewFormat::Jpeg.extension(), Some("jpg"));
    }

    #[test]
    fn pixels_have_no_mime_type_or_extension() {
        assert_eq!(PreviewFormat::Rgb8.mime_type(), None);
        assert_eq!(PreviewFormat::Rgb8.extension(), None);
    }

    #[test]
    fn sort_orders_by_area_ascending() {
        let mut previews = [
            preview(1, 10, 1_620, 1_080),
            preview(2, 10, 160, 120),
            preview(3, 10, 8_256, 5_504),
            preview(4, 10, 640, 480),
        ];
        sort(&mut previews);
        assert_eq!(offsets(&previews), [2, 4, 1, 3]);
    }

    #[test]
    fn sort_breaks_an_area_tie_by_byte_length() {
        let mut previews = [preview(1, 900, 640, 480), preview(2, 500, 640, 480)];
        sort(&mut previews);
        assert_eq!(offsets(&previews), [2, 1]);
    }

    #[test]
    fn sort_keeps_the_order_of_equal_previews() {
        // Two sizes, interleaved, and enough of them that an unstable sort
        // would reorder the equal ones; a handful would not show it.
        let mut previews: Vec<Preview> = (0..64)
            .map(|offset| match offset % 2 {
                0 => preview(offset, 500, 640, 480),
                _ => preview(offset, 100, 160, 120),
            })
            .collect();
        sort(&mut previews);
        let odd = (0..64).filter(|offset| offset % 2 == 1);
        let even = (0..64).filter(|offset| offset % 2 == 0);
        assert_eq!(offsets(&previews), odd.chain(even).collect::<Vec<_>>());
    }

    #[test]
    fn sort_orders_equal_areas_by_byte_length_not_by_width() {
        // 1600 × 100 and 400 × 400 cover the same area. The wide one is the
        // smaller file, so it comes first, though ordering by width would
        // put it last.
        let mut previews = [preview(1, 900, 400, 400), preview(2, 500, 1_600, 100)];
        sort(&mut previews);
        assert_eq!(offsets(&previews), [2, 1]);
    }

    #[test]
    fn sort_computes_areas_past_u32_without_overflow() {
        // 65535 × 65535 still fits in u32; 65537 × 65537 is past 2^32, and
        // computed in u32 would wrap to 131073, smaller than the former.
        let mut previews = [
            preview(1, 10, 65_537, 65_537),
            preview(2, 10, 65_535, 65_535),
            preview(3, 10, 160, 120),
        ];
        sort(&mut previews);
        assert_eq!(offsets(&previews), [3, 2, 1]);
    }

    /// Three previews, sorted, as a NEF commonly holds them.
    fn sorted() -> [Preview; 3] {
        let mut previews = [
            preview(1, 10, 160, 120),
            preview(2, 20, 640, 480),
            preview(3, 30, 1_620, 1_080),
        ];
        sort(&mut previews);
        previews
    }

    #[test]
    fn at_least_gives_the_smallest_that_fits() {
        // Both 640 × 480 and 1620 × 1080 fit; the smaller is chosen.
        assert_eq!(
            at_least(&sorted(), size(300, 200)).map(|p| p.offset),
            Some(2)
        );
    }

    #[test]
    fn at_least_accepts_an_exact_fit() {
        assert_eq!(
            at_least(&sorted(), size(640, 480)).map(|p| p.offset),
            Some(2)
        );
    }

    #[test]
    fn at_least_falls_back_to_the_largest() {
        assert_eq!(
            at_least(&sorted(), size(4_000, 3_000)).map(|p| p.offset),
            Some(3)
        );
    }

    #[test]
    fn at_least_of_nothing_is_none() {
        assert_eq!(at_least(&[], size(0, 0)), None);
        assert_eq!(at_least(&[], size(640, 480)), None);
    }

    #[test]
    fn at_least_zero_gives_the_smallest() {
        assert_eq!(at_least(&sorted(), size(0, 0)).map(|p| p.offset), Some(1));
    }

    #[test]
    fn at_least_needs_the_height_as_well_as_the_width() {
        // 640 × 480 is wide enough for 300 × 1000 but not tall enough, so
        // 1620 × 1080 is chosen. Sizes ordered by width and then by height
        // would put 640 × 480 at or above 300 × 1000 and choose it.
        assert_eq!(
            at_least(&sorted(), size(300, 1_000)).map(|p| p.offset),
            Some(3)
        );
    }

    #[test]
    fn at_least_compares_the_stored_size() {
        // Turned upright, 480 × 640 would be 640 × 480 and fit; as stored it
        // is too narrow, so the larger preview is chosen.
        let mut previews = [preview(1, 10, 480, 640), preview(2, 20, 1_620, 1_080)];
        sort(&mut previews);
        assert_eq!(
            at_least(&previews, size(640, 480)).map(|p| p.offset),
            Some(2)
        );
    }
}
