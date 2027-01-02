// SPDX-License-Identifier: GPL-3.0-or-later

//! A builder of small CR2 files, for the integration tests and the seeds of the
//! fuzz targets.
//!
//! [`cr2`] describes a file laid out as Canon's are: the header with Canon's eight
//! bytes, a chain of four directories with a picture each, and the Exif directory
//! with a MakerNote. The pictures are stubs, and the raw data is a sound stream of a
//! few samples. Every part is an open field, so that a test can break any rule
//! through the [`TiffBuilder`] before it builds the file.
//!
//! What a real file holds is in the CR2 notes
//! (`docs/formats/cr2/container-and-previews.md`).

use super::canon::{self, COLOR_DATA, SENSOR_INFO, sensor_info};
use super::jpeg_builder::JpegBuilder;
use super::jpeg_stub::stub;
use super::lossless_jpeg::{LosslessJpeg, even_codes, uneven_codes};
use super::tiff_builder::{BlobId, Built, IfdId, Order, TiffBuilder};

/// What follows the TIFF header of a CR2: `CR`, then the version, 2.0.
pub const MARK: [u8; 4] = *b"CR\x02\0";

/// The size of the JPEG picture of [`cr2`].
pub const PICTURE_SIZE: (u16, u16) = (1536, 1024);
/// The size of its thumbnail.
pub const THUMBNAIL_SIZE: (u16, u16) = (160, 120);
/// The size of the large thumbnail of [`cr2_with_large_thumbnail`].
pub const LARGE_THUMBNAIL_SIZE: (u16, u16) = (1440, 1080);
/// The size of its small picture, which is no JPEG.
pub const SMALL_SIZE: (u16, u16) = (12, 8);
/// The size of its raw data, by SensorInfo.
pub const RAW_SIZE: (u16, u16) = (24, 16);
/// The first column and row of the photo in the raw data, and the last ones.
pub const BORDERS: [u16; 4] = [4, 2, 21, 13];
/// The size of the photo, which [`BORDERS`] bound.
pub const PHOTO_SIZE: (u16, u16) = (18, 12);
/// The bits of a sample, by the header of the lossless JPEG.
pub const BITS: u8 = 14;
/// What follows the thumbnail in the range that the file records for it.
pub const PADDING: [u8; 6] = [0; 6];

/// The tags of the directories, by what they hold.
pub const IMAGE_WIDTH: u16 = 0x0100;
pub const IMAGE_LENGTH: u16 = 0x0101;
pub const BITS_PER_SAMPLE: u16 = 0x0102;
pub const COMPRESSION: u16 = 0x0103;
pub const PHOTOMETRIC_INTERPRETATION: u16 = 0x0106;
pub const MAKE: u16 = 0x010F;
pub const MODEL: u16 = 0x0110;
pub const STRIP_OFFSETS: u16 = 0x0111;
pub const ORIENTATION: u16 = 0x0112;
pub const SAMPLES_PER_PIXEL: u16 = 0x0115;
pub const ROWS_PER_STRIP: u16 = 0x0116;
pub const STRIP_BYTE_COUNTS: u16 = 0x0117;
pub const PLANAR_CONFIGURATION: u16 = 0x011C;
pub const JPEG_INTERCHANGE_FORMAT: u16 = 0x0201;
pub const JPEG_INTERCHANGE_FORMAT_LENGTH: u16 = 0x0202;
pub const MAKER_NOTE: u16 = 0x927C;
pub const PIXEL_X_DIMENSION: u16 = 0xA002;
pub const PIXEL_Y_DIMENSION: u16 = 0xA003;
/// Canon's two tags that only a directory of raw data has. No specification names
/// them.
pub const RAW_MARK: u16 = 0xC5D8;
pub const PATTERN: u16 = 0xC5E0;
/// Canon's tag of the slices that the samples fill.
pub const SLICES: u16 = 0xC640;
/// Canon's tag of the kind of raw data: 1 for a mosaic.
pub const RAW_KIND: u16 = 0xC6C5;

/// A CR2 to build, with the parts that a test may change.
pub struct Cr2File {
    pub tiff: TiffBuilder,
    /// The chain: the JPEG picture, the thumbnail, the small picture and the raw data.
    pub chain: [IfdId; 4],
    pub exif: IfdId,
    pub interop: IfdId,
    pub makernote: IfdId,
    /// The JPEG picture, the thumbnail with its padding, the small picture and the raw
    /// data.
    pub pictures: [BlobId; 4],
}

impl Cr2File {
    /// The file.
    pub fn build(&self) -> Built {
        self.tiff.build()
    }

    /// The bytes of the file.
    pub fn bytes(&self) -> Vec<u8> {
        self.build().bytes
    }

    /// Ends the chain after its first `count` directories. The header still points to
    /// the directory of the raw data.
    pub fn end_chain_after(&mut self, count: usize) -> &mut Self {
        self.tiff.next(self.chain[count - 1], None);
        self
    }

    /// Adds a directory of raw data at the end of the chain, with Canon's two tags, and
    /// a size if `size` has one. Its data is that of the first.
    pub fn second_raw(&mut self, size: Option<(u16, u16)>) -> IfdId {
        let ifd = self.tiff.ifd();
        self.tiff.next(self.chain[3], Some(ifd));
        raw_entries(&mut self.tiff, ifd, self.pictures[3]);
        if let Some((width, height)) = size {
            self.tiff
                .short(ifd, IMAGE_WIDTH, &[width])
                .short(ifd, IMAGE_LENGTH, &[height]);
        }
        ifd
    }

    /// Puts `strip` in place of the one strip of `ifd`, a directory of raw data.
    pub fn strip_of(&mut self, ifd: IfdId, strip: &[u8]) -> BlobId {
        let blob = self.tiff.blob(strip);
        self.tiff
            .remove(ifd, STRIP_OFFSETS)
            .remove(ifd, STRIP_BYTE_COUNTS)
            .long_blob(ifd, STRIP_OFFSETS, blob)
            .long_blob_len(ifd, STRIP_BYTE_COUNTS, blob);
        blob
    }

    /// Puts `strips` in place of the raw data's one strip.
    pub fn raw_strips(&mut self, strips: &[&[u8]]) -> &mut Self {
        let ifd = self.chain[3];
        if let [strip] = strips {
            self.pictures[3] = self.strip_of(ifd, strip);
            return self;
        }
        self.tiff
            .remove(ifd, STRIP_OFFSETS)
            .remove(ifd, STRIP_BYTE_COUNTS);
        // Past everything else in the file.
        let mut offset = 0x1_0000;
        let mut offsets = Vec::new();
        for strip in strips {
            offsets.push(u32::try_from(offset).unwrap());
            self.tiff.blob_at(offset, strip);
            offset += strip.len() as u64;
        }
        let lengths: Vec<u32> = strips
            .iter()
            .map(|strip| u32::try_from(strip.len()).unwrap())
            .collect();
        self.tiff
            .long(ifd, STRIP_OFFSETS, &offsets)
            .long(ifd, STRIP_BYTE_COUNTS, &lengths);
        self
    }

    /// Writes `numbers` as Canon's list of the slices, or takes it out.
    pub fn slices(&mut self, numbers: Option<&[u16]>) -> &mut Self {
        let ifd = self.chain[3];
        self.tiff.remove(ifd, SLICES);
        if let Some(numbers) = numbers {
            self.tiff.short(ifd, SLICES, numbers);
        }
        self
    }

    /// Writes `numbers` as the MakerNote's SensorInfo, or takes it out.
    pub fn sensor_info(&mut self, numbers: Option<&[u16]>) -> &mut Self {
        self.tiff.remove(self.makernote, SENSOR_INFO);
        if let Some(numbers) = numbers {
            self.tiff.short(self.makernote, SENSOR_INFO, numbers);
        }
        self
    }

    /// Writes `numbers` as the MakerNote's ColorData: as bytes for versions below zero, and
    /// as SHORTs for the others, as Canon does.
    pub fn color_data(&mut self, numbers: &[u16]) -> &mut Self {
        self.tiff.remove(self.makernote, COLOR_DATA);
        if numbers[0].cast_signed() < 0 {
            let bytes: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
            self.tiff.undefined(self.makernote, COLOR_DATA, &bytes);
        } else {
            self.tiff.short(self.makernote, COLOR_DATA, numbers);
        }
        self
    }
}

/// A small CR2 of an EOS 40D, whose MakerNote is [`canon::older`]'s with a SensorInfo.
pub fn cr2() -> Cr2File {
    cr2_with(&stub(PICTURE_SIZE))
}

/// [`cr2`], whose first directory has `picture` as the whole strip of its JPEG.
pub fn cr2_with(picture: &[u8]) -> Cr2File {
    let mut tiff = TiffBuilder::new(Order::Little);
    let chain = [tiff.ifd(), tiff.ifd(), tiff.ifd(), tiff.ifd()];
    let [first, second, third, fourth] = chain;
    let (exif, interop, makernote) = (tiff.ifd(), tiff.ifd(), tiff.ifd());
    tiff.after_header(&MARK, Some(fourth))
        .next(first, Some(second))
        .next(second, Some(third))
        .next(third, Some(fourth));

    let mut thumbnail = stub(THUMBNAIL_SIZE);
    thumbnail.extend(PADDING);
    let (width, height) = SMALL_SIZE;
    let small = vec![0x20; usize::from(width) * usize::from(height) * 6];
    let pictures =
        [&thumbnail, picture, &small, &stream(RAW_SIZE, BITS)].map(|bytes: &[u8]| tiff.blob(bytes));
    // The thumbnail lies before the picture.
    let [thumbnail, picture, small, raw] = pictures;

    let (width, height) = PICTURE_SIZE;
    tiff.short(first, IMAGE_WIDTH, &[width])
        .short(first, IMAGE_LENGTH, &[height])
        .short(first, BITS_PER_SAMPLE, &[8, 8, 8])
        .short(first, COMPRESSION, &[6])
        .ascii(first, MAKE, "Canon")
        .ascii(first, MODEL, "Canon EOS 40D")
        .long_blob(first, STRIP_OFFSETS, picture)
        .short(first, ORIENTATION, &[1])
        .long_blob_len(first, STRIP_BYTE_COUNTS, picture)
        .exif(first, exif);

    tiff.long_blob(second, JPEG_INTERCHANGE_FORMAT, thumbnail)
        .long_blob_len(second, JPEG_INTERCHANGE_FORMAT_LENGTH, thumbnail);

    let (width, height) = SMALL_SIZE;
    tiff.short(third, IMAGE_WIDTH, &[width])
        .short(third, IMAGE_LENGTH, &[height])
        .short(third, BITS_PER_SAMPLE, &[16, 16, 16])
        .short(third, COMPRESSION, &[1])
        .short(third, PHOTOMETRIC_INTERPRETATION, &[2])
        .long_blob(third, STRIP_OFFSETS, small)
        .short(third, SAMPLES_PER_PIXEL, &[3])
        .short(third, ROWS_PER_STRIP, &[height])
        .long_blob_len(third, STRIP_BYTE_COUNTS, small)
        .short(third, PLANAR_CONFIGURATION, &[1]);

    raw_entries(&mut tiff, fourth, raw);

    let (width, height) = PHOTO_SIZE;
    tiff.short(exif, PIXEL_X_DIMENSION, &[width])
        .short(exif, PIXEL_Y_DIMENSION, &[height])
        .undefined_ifd(exif, MAKER_NOTE, makernote)
        .interop(exif, interop)
        .ascii(interop, 0x0001, "R98");
    canon::older(&mut tiff, makernote);
    tiff.short(makernote, SENSOR_INFO, &sensor_info(RAW_SIZE, BORDERS));

    Cr2File {
        tiff,
        chain,
        exif,
        interop,
        makernote,
        pictures: [picture, thumbnail, small, raw],
    }
}

/// [`cr2`], with a large thumbnail behind its JPEG picture, as some compacts and EOS M
/// bodies have one. The MPF index of the picture leads to it.
pub fn cr2_with_large_thumbnail() -> Cr2File {
    cr2_with(&picture_and_large_thumbnail())
}

/// A camera's JPEG with a large thumbnail behind it, listed in its MPF index as one of
/// class 2.
pub fn picture_and_large_thumbnail() -> Vec<u8> {
    let (width, height) = PICTURE_SIZE;
    let mut jpeg = JpegBuilder::new();
    jpeg.frame(width, height, 0xC0).mpf(Order::Little);
    let (width, height) = LARGE_THUMBNAIL_SIZE;
    jpeg.mpf_image(width, height, &[], 16)
        .mpf_entry_attribute(1, 0x4001_0002);
    jpeg.build().bytes
}

/// The entries that every directory of raw data has, for the stream `raw`.
fn raw_entries(tiff: &mut TiffBuilder, ifd: IfdId, raw: BlobId) {
    tiff.short(ifd, COMPRESSION, &[6])
        .long_blob(ifd, STRIP_OFFSETS, raw)
        .long_blob_len(ifd, STRIP_BYTE_COUNTS, raw)
        .long(ifd, RAW_MARK, &[1])
        .long(ifd, PATTERN, &[1])
        .short(ifd, SLICES, &[1, RAW_SIZE.0 / 2, RAW_SIZE.0 / 2])
        .long(ifd, RAW_KIND, &[1]);
}

/// The samples of an image, in the order in which its stream codes them: those of each
/// vertical slice from the top. `widths` are those of the slices, from the left.
pub fn in_slices(samples: &[u16], widths: &[usize]) -> Vec<u16> {
    let width = widths.iter().sum();
    assert_eq!(samples.len() % width, 0, "whole rows");
    let mut stream = Vec::new();
    let mut left = 0;
    for side in widths {
        for row in samples.chunks(width) {
            stream.extend(&row[left..left + side]);
        }
        left += side;
    }
    stream
}

/// The lossless JPEG of a mosaic of `size` in samples of `bits` bits: two components,
/// each with a table of its own, as most files have them. The samples rise slowly.
pub fn stream((width, height): (u16, u16), bits: u8) -> Vec<u8> {
    let samples: Vec<u16> = (0..width * height).map(|place| 1024 + place % 61).collect();
    LosslessJpeg {
        precision: bits,
        width: width / 2,
        height,
        sampling: vec![0x11; 2],
        codes: vec![uneven_codes(), even_codes()],
        ..LosslessJpeg::sony_tile()
    }
    .encode(&samples)
}
