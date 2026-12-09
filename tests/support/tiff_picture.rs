// SPDX-License-Identifier: GPL-3.0-or-later

//! A TIFF picture, laid out as the Exif standard lays out its sample
//! uncompressed RGB file (CIPA DC-008-2026, Annex A.1, Tables 39 and 40).
//! Some cameras write such a file in place of a JPEG. The tests of how a
//! picture is told from a raw file, and of the TIFF reader, build this
//! one, and change one tag of it at a time. The integration tests also
//! give it a Nikon MakerNote (`tests/support/nikon_tiff.rs`).
//!
//! The layout, which [`sample`] writes, big-endian as the standard's
//! sample:
//!
//! - IFD0 describes the picture, and holds the 20 entries of Table 40:
//!   - the image: ImageWidth 640 and ImageLength 480, as LONGs;
//!     BitsPerSample 8, 8, 8; Compression 1, uncompressed;
//!     PhotometricInterpretation 2, RGB; SamplesPerPixel 3; and
//!     PlanarConfiguration 1. It has no NewSubfileType;
//!   - where the pixels lie: StripOffsets and StripByteCounts for 96
//!     strips of 5 rows each (RowsPerStrip), 9,600 bytes a strip, one
//!     after the other;
//!   - the rest: ImageDescription `Exif_TIFF_RGB`, the Make and the Model
//!     given, Orientation 1, XResolution and YResolution 72/1,
//!     ResolutionUnit 2, DateTime `2023:09:01 12:00:00`, Copyright
//!     `Copyright,ABCDE,1997`, and the pointer to the Exif IFD.
//! - The Exif IFD holds the sample's eight entries: ExifVersion `0300`;
//!   DateTimeOriginal and DateTimeDigitized, with the DateTime's text;
//!   SubSecTime, SubSecTimeOriginal and SubSecTimeDigitized, `000`;
//!   FlashpixVersion `0100`; and ColorSpace 1. It holds neither
//!   PixelXDimension nor PixelYDimension: the standard gives them to a
//!   compressed file alone.
//! - IFD1, which IFD0's next-IFD pointer leads to, describes the
//!   thumbnail, 80 by 60, with the 13 entries of Table 40: the same image
//!   tags as IFD0, one strip of 14,400 bytes, and the resolution.
//! - The thumbnail's pixels follow the IFDs. The picture's start at
//!   [`PICTURE_AT`], past where the standard's sample has them, at 15,844.
//!   So a longer Make, or the entries and IFDs a test adds, move nothing
//!   the strip offsets point at. The builder fails a test whose
//!   additions reach that offset.
//!
//! The pixels are a pattern and no picture: each byte is its place in its
//! image, modulo 251, so that a test tells any run of them from another.
//! The tags that the shared builder has no constant for are named here.

use super::tiff_builder::{IfdId, Order, TiffBuilder};

/// The image's width in pixels (ImageWidth).
const IMAGE_WIDTH: u16 = 0x0100;
/// The image's height in pixels (ImageLength).
const IMAGE_LENGTH: u16 = 0x0101;
/// The bits of each sample (BitsPerSample).
const BITS_PER_SAMPLE: u16 = 0x0102;
/// How the image's data is compressed (Compression).
const COMPRESSION: u16 = 0x0103;
/// What the samples mean (PhotometricInterpretation).
const PHOTOMETRIC_INTERPRETATION: u16 = 0x0106;
/// What the picture shows, as ASCII text (ImageDescription).
const IMAGE_DESCRIPTION: u16 = 0x010E;
/// The camera's manufacturer, as ASCII text (Make).
const MAKE: u16 = 0x010F;
/// The camera's model, as ASCII text (Model).
const MODEL: u16 = 0x0110;
/// Where each strip of the image's data starts (StripOffsets).
const STRIP_OFFSETS: u16 = 0x0111;
/// What a viewer must do to show the image upright (Orientation).
const ORIENTATION: u16 = 0x0112;
/// The number of samples per pixel (SamplesPerPixel).
const SAMPLES_PER_PIXEL: u16 = 0x0115;
/// How many rows of pixels each strip holds (RowsPerStrip).
const ROWS_PER_STRIP: u16 = 0x0116;
/// How many bytes each strip takes (StripByteCounts).
const STRIP_BYTE_COUNTS: u16 = 0x0117;
/// The pixels per unit across, as a RATIONAL (XResolution).
const X_RESOLUTION: u16 = 0x011A;
/// The pixels per unit down, as a RATIONAL (YResolution).
const Y_RESOLUTION: u16 = 0x011B;
/// Whether a pixel's samples lie together, 1, or each sample in a plane
/// of its own, 2 (PlanarConfiguration).
const PLANAR_CONFIGURATION: u16 = 0x011C;
/// The unit of XResolution and YResolution: 2, the inch (ResolutionUnit).
const RESOLUTION_UNIT: u16 = 0x0128;
/// When the file was last changed, as ASCII text (DateTime).
const DATE_TIME: u16 = 0x0132;
/// Who holds the copyright, as ASCII text (Copyright).
const COPYRIGHT: u16 = 0x8298;
/// The version of the Exif standard the file follows (ExifVersion).
const EXIF_VERSION: u16 = 0x9000;
/// When the picture was taken, as ASCII text (DateTimeOriginal).
const DATE_TIME_ORIGINAL: u16 = 0x9003;
/// When the picture was stored as digital data, as ASCII text
/// (DateTimeDigitized).
const DATE_TIME_DIGITIZED: u16 = 0x9004;
/// The DateTime's fraction of a second, as ASCII digits (SubSecTime).
const SUB_SEC_TIME: u16 = 0x9290;
/// The capture time's fraction of a second, as ASCII digits
/// (SubSecTimeOriginal).
const SUB_SEC_TIME_ORIGINAL: u16 = 0x9291;
/// The digitized time's fraction of a second, as ASCII digits
/// (SubSecTimeDigitized).
const SUB_SEC_TIME_DIGITIZED: u16 = 0x9292;
/// The version of Flashpix the file supports (FlashpixVersion).
const FLASHPIX_VERSION: u16 = 0xA000;
/// The picture's color space: 1, sRGB (ColorSpace).
const COLOR_SPACE: u16 = 0xA001;

/// The picture's width and height in pixels.
pub const PICTURE: (u32, u32) = (640, 480);

/// The thumbnail's width and height in pixels.
pub const THUMBNAIL: (u32, u32) = (80, 60);

/// Where the picture's pixels start, at the first of its strips.
pub const PICTURE_AT: u32 = 0x6000;

/// How many rows of the picture each of its strips holds.
const PICTURE_ROWS_PER_STRIP: u32 = 5;

/// The sample's three samples to a pixel, of 8 bits each.
const SAMPLES: u32 = 3;

/// The date and time the standard's sample records, three times.
const SAMPLE_TIME: &str = "2023:09:01 12:00:00";

/// The sample file while it is built: its builder, and the IFDs a test
/// may change before it takes the file's [`bytes`](Self::bytes).
pub struct Sample {
    /// The builder that holds the whole file.
    pub builder: TiffBuilder,
    /// IFD0, which describes the picture.
    pub ifd0: IfdId,
    /// The Exif IFD.
    pub exif: IfdId,
    /// IFD1, which describes the thumbnail.
    pub ifd1: IfdId,
}

impl Sample {
    /// The file, as the builder now describes it.
    pub fn bytes(&self) -> Vec<u8> {
        self.builder.build().bytes
    }
}

/// The standard's sample file, as the [module documentation](self) lays
/// it out, from a camera whose Make is `make` and whose Model is `model`.
/// The standard's own sample names `DSCompany` and `Example`.
pub fn sample(make: &str, model: &str) -> Sample {
    sample_sized(make, model, PICTURE)
}

/// The standard's sample file, as [`sample`] builds it, with a picture of
/// `width` by `height` pixels in place of [`PICTURE`]. Its strips still
/// hold 5 rows each, the last one fewer when the height is not a multiple
/// of 5. A test whose MakerNote needs a picture of another shape builds
/// one, and the fuzz seed one smaller than the sample's.
pub fn sample_sized(make: &str, model: &str, (width, height): (u32, u32)) -> Sample {
    let mut builder = TiffBuilder::new(Order::Big);
    let (ifd0, exif, ifd1) = (builder.ifd(), builder.ifd(), builder.ifd());

    let row_len = width * SAMPLES;
    let (offsets, lengths): (Vec<u32>, Vec<u32>) = (0..height.div_ceil(PICTURE_ROWS_PER_STRIP))
        .map(|strip| {
            let first = strip * PICTURE_ROWS_PER_STRIP;
            let rows = PICTURE_ROWS_PER_STRIP.min(height - first);
            (PICTURE_AT + first * row_len, rows * row_len)
        })
        .unzip();
    image(&mut builder, ifd0, (width, height));
    builder
        .ascii(ifd0, IMAGE_DESCRIPTION, "Exif_TIFF_RGB")
        .ascii(ifd0, MAKE, make)
        .ascii(ifd0, MODEL, model)
        .long(ifd0, STRIP_OFFSETS, &offsets)
        .short(ifd0, ORIENTATION, &[1])
        .long(ifd0, ROWS_PER_STRIP, &[PICTURE_ROWS_PER_STRIP])
        .long(ifd0, STRIP_BYTE_COUNTS, &lengths)
        .ascii(ifd0, DATE_TIME, SAMPLE_TIME)
        .ascii(ifd0, COPYRIGHT, "Copyright,ABCDE,1997")
        .exif(ifd0, exif)
        .next(ifd0, Some(ifd1));

    builder
        .undefined(exif, EXIF_VERSION, b"0300")
        .ascii(exif, DATE_TIME_ORIGINAL, SAMPLE_TIME)
        .ascii(exif, DATE_TIME_DIGITIZED, SAMPLE_TIME)
        .ascii(exif, SUB_SEC_TIME, "000")
        .ascii(exif, SUB_SEC_TIME_ORIGINAL, "000")
        .ascii(exif, SUB_SEC_TIME_DIGITIZED, "000")
        .undefined(exif, FLASHPIX_VERSION, b"0100")
        .short(exif, COLOR_SPACE, &[1]);

    image(&mut builder, ifd1, THUMBNAIL);
    let thumbnail = builder.blob(&pattern(THUMBNAIL));
    builder
        .long_blob(ifd1, STRIP_OFFSETS, thumbnail)
        .long(ifd1, ROWS_PER_STRIP, &[THUMBNAIL.1])
        .long_blob_len(ifd1, STRIP_BYTE_COUNTS, thumbnail);

    builder.blob_at(u64::from(PICTURE_AT), &pattern((width, height)));
    Sample {
        builder,
        ifd0,
        exif,
        ifd1,
    }
}

/// Gives `ifd` the tags that say what its image is, the same for the
/// picture and the thumbnail but for the size, `width` by `height`:
/// uncompressed RGB of three 8-bit samples to a pixel, with a resolution
/// of 72 pixels to the inch.
fn image(builder: &mut TiffBuilder, ifd: IfdId, (width, height): (u32, u32)) {
    builder
        .long(ifd, IMAGE_WIDTH, &[width])
        .long(ifd, IMAGE_LENGTH, &[height])
        .short(ifd, BITS_PER_SAMPLE, &[8, 8, 8])
        .short(ifd, COMPRESSION, &[1])
        .short(ifd, PHOTOMETRIC_INTERPRETATION, &[2])
        .short(ifd, SAMPLES_PER_PIXEL, &[3])
        .rational(ifd, X_RESOLUTION, &[(72, 1)])
        .rational(ifd, Y_RESOLUTION, &[(72, 1)])
        .short(ifd, PLANAR_CONFIGURATION, &[1])
        .short(ifd, RESOLUTION_UNIT, &[2]);
}

/// The pixels of an image of `width` by `height`: each byte its place in
/// the image, modulo 251. A test compares a preview's bytes with them.
pub fn pattern((width, height): (u32, u32)) -> Vec<u8> {
    (0..width * height * SAMPLES)
        .map(|place| u8::try_from(place % 251).expect("a remainder under 251"))
        .collect()
}
