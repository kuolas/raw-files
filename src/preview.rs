// SPDX-License-Identifier: GPL-3.0-or-later

//! Previews: the images a camera writes into a file to show the picture,
//! such as the JPEGs beside a RAW file's raw data, the smaller copies a
//! JPEG file carries, the JPEG file itself among them, or pixels, such as
//! a TIFF picture's or a NEF's small thumbnail; which kinds of them are
//! pictures to show; and how to choose among them.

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
/// is gone. It has no public constructor: only a file gives one.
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
/// if let Some(preview) = file.largest_preview() {
///     if let Some(extension) = preview.format().extension() {
///         let range = preview.byte_range();
///         let (start, end) = (usize::try_from(range.start)?, usize::try_from(range.end)?);
///         std::fs::write(format!("preview.{extension}"), &bytes[start..end])?;
///     }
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
    /// ([`PreviewFormat`]).
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// How the preview's bytes are encoded.
    #[must_use]
    pub fn format(&self) -> PreviewFormat {
        self.format
    }

    /// What a viewer must apply to the stored pixels to show the preview
    /// upright. The preview's bytes are not rotated.
    ///
    /// Every preview of a file has the orientation that
    /// [`Metadata::orientation`](crate::Metadata::orientation) gives for
    /// the file.
    #[must_use]
    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    /// Where the preview's bytes are in the file, as a range of byte
    /// offsets.
    ///
    /// A caller that already holds the whole file in memory can borrow the
    /// preview from it with this range instead of having it copied.
    #[must_use]
    pub fn byte_range(&self) -> Range<u64> {
        // Never saturates for a range the preview finder produced.
        self.offset..self.offset.saturating_add(self.length)
    }

    /// How many bytes the preview takes in the file.
    #[must_use]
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
/// the Exif standard's words for pixels stored as they are. "Sensor RGB" is
/// raw-files' own term for the sensor's values.
///
/// A JPEG stream is a file of its own, with a media type and an
/// extension. Pixels are not: [`mime_type`](Self::mime_type) and
/// [`extension`](Self::extension) are `None` for them, and a caller hands
/// them to an image library or encodes them itself.
///
/// Not every kind of pixels is a picture to show. Some are the sensor's own
/// values, whose colors are wrong until a program converts them.
/// [`is_ready_to_show`](Self::is_ready_to_show) tells the two apart.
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
///
/// assert!(PreviewFormat::Rgb8.is_ready_to_show());
/// assert!(!PreviewFormat::SensorRgb16.is_ready_to_show());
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
    /// The sensor's own red, green and blue, with a byte for each. It is a
    /// picture of the scene that is not ready to show
    /// ([`is_ready_to_show`](Self::is_ready_to_show)).
    ///
    /// The pixels lie as those of [`Rgb8`](Self::Rgb8) do, and take as many
    /// bytes. Their numbers mean something else:
    ///
    /// - The colors are in no standard color space. Shown as they are, they
    ///   look wrong.
    /// - On the files measured, the numbers went through a tone curve, so twice
    ///   the number is not twice the light.
    /// - It may show more than the photo, such as the sensor's borders. The
    ///   preview does not say where the photo lies in it, so a place in the
    ///   photo, such as a focus point, cannot be scaled onto it.
    ///
    /// Only a CR2 gives such a preview ([`Format::Cr2`](crate::Format::Cr2)),
    /// from early bodies such as the EOS 20D and the EOS 5D.
    SensorRgb8,
    /// The sensor's own red, green and blue, with two bytes for each, the
    /// low byte first. It is a picture of the scene that is not ready to show
    /// ([`is_ready_to_show`](Self::is_ready_to_show)).
    ///
    /// The pixels lie as those of [`Rgb8`](Self::Rgb8) do: rows from the
    /// top, each pixel its red, green and blue, with no padding. The
    /// preview's [`byte_len`](Preview::byte_len) is exactly its width times
    /// its height times 6.
    ///
    /// - The colors are in no standard color space. Shown as they are, they
    ///   look wrong.
    /// - On the files measured, the numbers are linear: they rise evenly with
    ///   the light. None takes more than 14 bits.
    /// - A white balance may be in them already, and so may the black level,
    ///   the number that stands for no light. The preview does not say
    ///   whether they are.
    /// - It may show more than the photo, such as the sensor's borders. The
    ///   preview does not say where the photo lies in it, so a place in the
    ///   photo, such as a focus point, cannot be scaled onto it.
    ///
    /// Only a CR2 gives such a preview
    /// ([`Format::Cr2`](crate::Format::Cr2)).
    ///
    /// # Examples
    ///
    /// Takes the red, green and blue of every pixel from a preview's bytes:
    ///
    /// ```
    /// fn pixels(bytes: &[u8]) -> Vec<[u16; 3]> {
    ///     let sample = |low: usize, pixel: &[u8]| u16::from_le_bytes([pixel[low], pixel[low + 1]]);
    ///     bytes
    ///         .chunks_exact(6)
    ///         .map(|pixel| [sample(0, pixel), sample(2, pixel), sample(4, pixel)])
    ///         .collect()
    /// }
    ///
    /// // One pixel: 1024, 2048 and 1536.
    /// assert_eq!(pixels(&[0, 4, 0, 8, 0, 6]), [[1024, 2048, 1536]]);
    /// ```
    SensorRgb16,
}

impl PreviewFormat {
    /// Whether a preview of this kind is a picture that a program can show
    /// once it has decoded it and applied the
    /// [`orientation`](Preview::orientation).
    ///
    /// `false` for the sensor's own values,
    /// [`SensorRgb8`](Self::SensorRgb8) and
    /// [`SensorRgb16`](Self::SensorRgb16): a program has to convert their
    /// colors first.
    ///
    /// [`CameraFile::largest_preview`](crate::CameraFile::largest_preview) and
    /// [`CameraFile::preview_at_least`](crate::CameraFile::preview_at_least)
    /// choose only among the kinds for which it is `true`. A program that
    /// chooses from [`CameraFile::previews`](crate::CameraFile::previews) by a
    /// rule of its own asks this method too. It also answers for a kind added
    /// later, which a wildcard arm cannot.
    ///
    /// # Examples
    ///
    /// The smallest preview to show, for a grid of thumbnails:
    ///
    /// ```
    /// use raw_files::Preview;
    ///
    /// /// `previews` is what `CameraFile::previews` gives, smallest first.
    /// fn smallest_to_show(previews: &[Preview]) -> Option<&Preview> {
    ///     previews
    ///         .iter()
    ///         .find(|preview| preview.format().is_ready_to_show())
    /// }
    /// ```
    #[must_use]
    pub fn is_ready_to_show(self) -> bool {
        match self {
            Self::Jpeg | Self::Rgb8 => true,
            Self::SensorRgb8 | Self::SensorRgb16 => false,
        }
    }

    /// How many bytes each pixel takes; `None` for a JPEG stream, whose pixels
    /// have no fixed length.
    pub(crate) fn bytes_per_pixel(self) -> Option<u64> {
        match self {
            Self::Jpeg => None,
            Self::Rgb8 | Self::SensorRgb8 => Some(3),
            Self::SensorRgb16 => Some(6),
        }
    }

    /// The encoding's name as a person would say it, for an information
    /// panel: "JPEG", "Uncompressed RGB", "Sensor RGB, 8 bits" or
    /// "Sensor RGB, 16 bits". [`Display`](fmt::Display) writes the same.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Jpeg => "JPEG",
            Self::Rgb8 => "Uncompressed RGB",
            Self::SensorRgb8 => "Sensor RGB, 8 bits",
            Self::SensorRgb16 => "Sensor RGB, 16 bits",
        }
    }

    /// The media type of the encoding, for an HTTP header or a clipboard:
    /// `image/jpeg` for a JPEG stream. `None` for pixels, which are no
    /// file of their own.
    #[must_use]
    pub fn mime_type(self) -> Option<&'static str> {
        match self {
            Self::Jpeg => Some("image/jpeg"),
            Self::Rgb8 | Self::SensorRgb8 | Self::SensorRgb16 => None,
        }
    }

    /// The usual file name extension for the encoding, in lower case and
    /// without the dot, for saving a preview to its own file: `jpg` for a
    /// JPEG stream. `None` for pixels, which a caller encodes before it
    /// saves them.
    #[must_use]
    pub fn extension(self) -> Option<&'static str> {
        match self {
            Self::Jpeg => Some("jpg"),
            Self::Rgb8 | Self::SensorRgb8 | Self::SensorRgb16 => None,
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

/// The largest of `previews` that is ready to show
/// ([`PreviewFormat::is_ready_to_show`]), from `previews` already ordered by
/// [`sort`]. `None` when none is.
pub(crate) fn largest(previews: &[Preview]) -> Option<Preview> {
    previews
        .iter()
        .rfind(|preview| preview.format.is_ready_to_show())
        .copied()
}

/// The smallest preview at least `size`, as wide as its width and as tall
/// as its height, from `previews` already ordered by [`sort`]. It chooses
/// among those that are ready to show, as [`largest`] does.
///
/// The comparison uses the stored size, before the orientation is applied:
/// the caller knows the orientation and can swap its box, and the preview
/// chosen is the same bytes either way. When none is large enough, the
/// [`largest`] is returned, so a caller asking for more than the file has
/// still gets the best there is. `None` only when none is ready to show.
pub(crate) fn at_least(previews: &[Preview], size: Size) -> Option<Preview> {
    previews
        .iter()
        .filter(|preview| preview.format.is_ready_to_show())
        .find(|preview| preview.size.width >= size.width && preview.size.height >= size.height)
        .copied()
        .or_else(|| largest(previews))
}

#[cfg(test)]
mod tests;
