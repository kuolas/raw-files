// SPDX-License-Identifier: GPL-3.0-or-later

//! Tiny raw files of Nikon and Sony built in code, whose raw data is as
//! small as a test needs and whose every tag a test can change, for the
//! tests of [`CameraFile::read_raw_image`](raw_files::CameraFile::read_raw_image)
//! and for the seeds of its fuzz target.
//!
//! Each has the layout of the maker's real files, with nothing but what the
//! raw data needs:
//!
//! - IFD0 is a reduced-resolution image with the Make and the Model. It
//!   points at one SubIFD and at the Exif IFD.
//! - The SubIFD is the raw data's, with its strips.
//! - The Exif IFD holds a MakerNote, a bare IFD: Nikon's headerless layout,
//!   and Sony's without a header. Nikon's holds the CropArea a test asks
//!   for, and what says how compressed raw data is to be read.
//! - A Sony file can have a private directory, which IFD0 points at, and the
//!   encrypted directory that one locates ([`EncryptedBlock`]).
//!
//! The strips lie in the file last row first, with a gap between them, so
//! that a reader that ignores a strip's own offset gives wrong samples.

use super::sony_arw1::MinoltaBlock;
use super::sony_private::{EncryptedBlock, add_private};
use super::tiff_builder::{IfdId, Order, TiffBuilder};

/// Where the first of the strips' places in the file is, past every IFD.
pub const STRIPS_AT: u64 = 2048;

/// The same in a file with blocks in its MakerNote, the longest of which
/// takes over 3 KiB.
pub const COMPRESSED_AT: u64 = 8192;

/// The MakerNote's tags for the block that says how Nikon's raw data is
/// compressed: ContrastCurve and NEFLinearizationTable.
pub const CONTRAST_CURVE: u16 = 0x008C;
pub const LINEARIZATION_TABLE: u16 = 0x0096;

/// The bytes between two strips.
const GAP: u64 = 6;

/// The tags of the raw directory, by their TIFF names.
pub const COMPRESSION: u16 = 0x0103;
pub const PHOTOMETRIC_INTERPRETATION: u16 = 0x0106;
pub const STRIP_OFFSETS: u16 = 0x0111;
pub const SAMPLES_PER_PIXEL: u16 = 0x0115;
pub const STRIP_BYTE_COUNTS: u16 = 0x0117;
pub const TILE_WIDTH: u16 = 0x0142;
pub const TILE_LENGTH: u16 = 0x0143;
pub const TILE_OFFSETS: u16 = 0x0144;
pub const TILE_BYTE_COUNTS: u16 = 0x0145;
pub const BITS_PER_SAMPLE: u16 = 0x0102;
pub const IMAGE_WIDTH: u16 = 0x0100;
pub const IMAGE_LENGTH: u16 = 0x0101;
pub const Y_CB_CR_SUB_SAMPLING: u16 = 0x0212;
pub const REFERENCE_BLACK_WHITE: u16 = 0x0214;
pub const CFA_REPEAT_PATTERN_DIM: u16 = 0x828D;
pub const CFA_PATTERN: u16 = 0x828E;
/// SonyRawImageSize.
pub const RAW_IMAGE_SIZE: u16 = 0x7038;
/// SonyRawFileType.
pub const SONY_RAW_FILE_TYPE: u16 = 0x7000;
/// SonyToneCurve.
pub const TONE_CURVE: u16 = 0x7010;

/// Who made a [`RawFile`], and what its MakerNote then holds.
#[derive(Clone, Copy)]
pub enum MadeBy {
    /// Nikon, with this CropArea, if any: left, top, width and height.
    Nikon { crop_area: Option<[u16; 4]> },
    /// Sony.
    Sony,
}

/// A raw file to build: 14-bit samples in 16-bit words, uncompressed,
/// behind an RGGB color filter array, until a test changes a field.
#[derive(Clone)]
pub struct RawFile {
    pub order: Order,
    pub made_by: MadeBy,
    pub model: &'static str,
    pub size: (u32, u32),
    /// The bytes of each strip, in the order of their rows.
    pub strips: Vec<Vec<u8>>,
    /// The size of a second color filter array, in a SubIFD of its own and
    /// marked as a reduced copy, as the Z 6, Z 7 and Z 50 keep one.
    pub reduced_copy: Option<(u32, u32)>,
    /// The size of a second color filter array, in the SubIFD before the raw
    /// data's and not marked as a reduced copy, as the E5700 keeps one.
    pub small_copy_first: Option<(u32, u32)>,
    /// BitsPerSample.
    pub bits: u16,
    /// UNDEFINED values of the MakerNote, each by its tag. With one or more,
    /// Compression is Nikon's own.
    pub blocks: Vec<(u16, Vec<u8>)>,
    /// Sony's encrypted directory, in a little-endian file.
    pub encrypted: Option<EncryptedBlock>,
    /// The block in Minolta's form of Sony's private directory, in such a file.
    pub minolta: Option<Vec<u8>>,
    /// The knots of Sony's compressed raw data, in the raw directory. With
    /// them, Compression is Sony's own.
    pub knots: Option<[u16; 4]>,
    /// SonyRawFileType, which names the layout.
    pub file_type: Option<u16>,
    /// The ISO, in the Exif IFD.
    pub iso: Option<u16>,
    /// Compression, where the fields above do not say it.
    pub compression: Option<u16>,
    /// The size of the raw data in lossless tiles, as Sony records it. With
    /// it, the strips are the tiles, in rows from the top, and `size` is that
    /// of whole ones.
    pub in_tiles: Option<(u32, u32)>,
    /// YCbCrSubSampling. With it, the raw directory is that of a Sony YCbCr raw:
    /// it says so, has three samples a pixel and no pattern.
    pub subsampling: Option<[u16; 2]>,
}

impl RawFile {
    /// A Nikon file in byte order `order`, with a grid of `size`.
    pub fn nikon(order: Order, size: (u32, u32), strips: Vec<Vec<u8>>) -> Self {
        Self {
            order,
            made_by: MadeBy::Nikon { crop_area: None },
            model: "NIKON D4S",
            size,
            strips,
            reduced_copy: None,
            small_copy_first: None,
            bits: 14,
            blocks: Vec::new(),
            encrypted: None,
            minolta: None,
            knots: None,
            file_type: None,
            iso: None,
            compression: None,
            in_tiles: None,
            subsampling: None,
        }
    }

    /// A Nikon file of compressed raw data in one strip, at `bits` bits, that
    /// `block` says how to read.
    pub fn nikon_compressed(
        order: Order,
        size: (u32, u32),
        bits: u16,
        strip: Vec<u8>,
        block: Vec<u8>,
    ) -> Self {
        Self {
            bits,
            blocks: vec![(LINEARIZATION_TABLE, block)],
            ..Self::nikon(order, size, vec![strip])
        }
    }

    /// A Sony file, little-endian as they all are, with a grid of `size`.
    pub fn sony(size: (u32, u32), strips: Vec<Vec<u8>>) -> Self {
        Self {
            order: Order::Little,
            made_by: MadeBy::Sony,
            model: "ILCE-7M4",
            size,
            strips,
            reduced_copy: None,
            small_copy_first: None,
            bits: 14,
            blocks: Vec::new(),
            encrypted: None,
            minolta: None,
            knots: None,
            file_type: None,
            iso: None,
            compression: None,
            in_tiles: None,
            subsampling: None,
        }
    }

    /// A Sony file of compressed raw data in one strip, whose curve goes
    /// through `knots`.
    pub fn sony_compressed(size: (u32, u32), strip: Vec<u8>, knots: [u16; 4]) -> Self {
        Self {
            knots: Some(knots),
            ..Self::sony(size, vec![strip])
        }
    }

    /// A Sony file whose raw data, of `size`, is in `strip` as in the first ARW
    /// files. Its raw directory says 8 rows less.
    pub fn sony_arw1(size: (u32, u32), strip: Vec<u8>) -> Self {
        Self {
            minolta: Some(MinoltaBlock::of_directory(size).bytes()),
            model: "DSLR-A200",
            bits: 12,
            compression: Some(32767),
            file_type: Some(3),
            ..Self::sony((size.0, size.1 - 8), vec![strip])
        }
    }

    /// A Sony file of raw data of `size` in `tiles` of lossless JPEG.
    pub fn sony_lossless(size: (u32, u32), tiles: Vec<Vec<u8>>) -> Self {
        let whole = |side: u32| side.next_multiple_of(512);
        Self {
            in_tiles: Some(size),
            compression: Some(7),
            ..Self::sony((whole(size.0), whole(size.1)), tiles)
        }
    }

    /// A Sony file of a YCbCr raw of `size` in `tiles` of lossless JPEG, whose
    /// chroma has a sample for `subsampling` places of luma, across and down.
    pub fn sony_ycbcr(size: (u32, u32), subsampling: [u16; 2], tiles: Vec<Vec<u8>>) -> Self {
        Self {
            subsampling: Some(subsampling),
            ..Self::sony_lossless(size, tiles)
        }
    }

    /// The bytes of the file.
    pub fn build(&self) -> Vec<u8> {
        self.build_with(|_, _| {})
    }

    /// The bytes of the file, once `change` has changed the tags of its raw
    /// directory, the IFD it is given.
    pub fn build_with(&self, change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
        self.build_with_both(change, |_, _| {})
    }

    /// The bytes of the file, once `change` has changed the tags of its
    /// MakerNote, the IFD it is given.
    pub fn build_with_makernote(&self, change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
        self.build_with_both(|_, _| {}, change)
    }

    /// The bytes of the file, once `change` has changed the tags of its raw
    /// directory, and `change_makernote` those of its MakerNote.
    pub fn build_with_both(
        &self,
        change: impl FnOnce(&mut TiffBuilder, IfdId),
        change_makernote: impl FnOnce(&mut TiffBuilder, IfdId),
    ) -> Vec<u8> {
        let mut builder = TiffBuilder::new(self.order);
        let ifd0 = builder.ifd();
        let raw = builder.ifd();
        let exif = builder.ifd();
        let makernote = builder.ifd();
        let make = match self.made_by {
            MadeBy::Nikon { .. } => "NIKON CORPORATION",
            MadeBy::Sony => "SONY",
        };
        builder
            .long(ifd0, 0x00FE, &[1])
            .ascii(ifd0, 0x010F, make)
            .ascii(ifd0, 0x0110, self.model)
            .exif(ifd0, exif)
            .undefined_ifd(exif, 0x927C, makernote);
        if let Some(iso) = self.iso {
            builder.short(exif, 0x8827, &[iso]);
        }
        let mut children = Vec::new();
        if let Some((width, height)) = self.small_copy_first {
            let copy = builder.ifd();
            builder
                .long(copy, 0x00FE, &[0])
                .long(copy, IMAGE_WIDTH, &[width])
                .long(copy, IMAGE_LENGTH, &[height])
                .short(copy, PHOTOMETRIC_INTERPRETATION, &[32803]);
            children.push(copy);
        }
        children.push(raw);
        if let Some((width, height)) = self.reduced_copy {
            let copy = builder.ifd();
            builder
                .long(copy, 0x00FE, &[1])
                .long(copy, IMAGE_WIDTH, &[width])
                .long(copy, IMAGE_LENGTH, &[height])
                .short(copy, PHOTOMETRIC_INTERPRETATION, &[32803]);
            children.push(copy);
        }
        builder.subifds(ifd0, &children);
        match self.made_by {
            MadeBy::Nikon { crop_area } => {
                builder.undefined(makernote, 0x0001, b"0210");
                if let Some(crop) = crop_area {
                    builder.short(makernote, 0x0045, &crop);
                }
                for (tag, block) in &self.blocks {
                    builder.undefined(makernote, *tag, block);
                }
            }
            MadeBy::Sony => {
                builder.short(makernote, 0xB001, &[388]);
            }
        }

        // The last strip first in the file.
        let mut offsets = vec![0; self.strips.len()];
        let (mut at, mut compression) = if !self.blocks.is_empty() {
            (COMPRESSED_AT, 34713)
        } else if self.knots.is_some() {
            (STRIPS_AT, 32767)
        } else {
            (STRIPS_AT, 1)
        };
        compression = self.compression.unwrap_or(compression);
        for (offset, strip) in offsets.iter_mut().zip(&self.strips).rev() {
            builder.blob_at(at, strip);
            *offset = u32::try_from(at).unwrap();
            at += u64::try_from(strip.len()).unwrap() + GAP;
        }
        let lengths: Vec<u32> = self
            .strips
            .iter()
            .map(|strip| u32::try_from(strip.len()).unwrap())
            .collect();
        builder
            .long(raw, 0x00FE, &[0])
            .long(raw, IMAGE_WIDTH, &[self.size.0])
            .long(raw, IMAGE_LENGTH, &[self.size.1])
            .short(raw, COMPRESSION, &[compression]);
        if let Some(subsampling) = &self.subsampling {
            let reference = [0, 16383, 16384, 16384, 16384, 16384].map(|number| (number, 1));
            builder
                .short(raw, BITS_PER_SAMPLE, &[15; 3])
                .short(raw, PHOTOMETRIC_INTERPRETATION, &[6])
                .short(raw, SAMPLES_PER_PIXEL, &[3])
                .byte(raw, CFA_PATTERN, &[0xFF; 4])
                .short(raw, Y_CB_CR_SUB_SAMPLING, subsampling)
                .rational(raw, REFERENCE_BLACK_WHITE, &reference);
        } else {
            builder
                .short(raw, BITS_PER_SAMPLE, &[self.bits])
                .short(raw, PHOTOMETRIC_INTERPRETATION, &[32803])
                .short(raw, SAMPLES_PER_PIXEL, &[1])
                .byte(raw, CFA_PATTERN, &[0, 1, 1, 2]);
        }
        builder.short(raw, CFA_REPEAT_PATTERN_DIM, &[2, 2]);
        if let Some((width, height)) = self.in_tiles {
            // Beside the tiles, one strip that is all of them, as in Sony's
            // files.
            builder
                .long(raw, STRIP_OFFSETS, &offsets[..1])
                .long(raw, STRIP_BYTE_COUNTS, &[lengths.iter().sum()])
                .short(raw, TILE_WIDTH, &[512])
                .short(raw, TILE_LENGTH, &[512])
                .long(raw, TILE_OFFSETS, &offsets)
                .long(raw, TILE_BYTE_COUNTS, &lengths)
                .long(raw, RAW_IMAGE_SIZE, &[width, height]);
        } else {
            builder
                .long(raw, STRIP_OFFSETS, &offsets)
                .long(raw, STRIP_BYTE_COUNTS, &lengths);
        }
        if let Some(knots) = &self.knots {
            builder.short(raw, TONE_CURVE, knots);
        }
        if let Some(number) = self.file_type {
            builder.short(raw, SONY_RAW_FILE_TYPE, &[number]);
        }
        change(&mut builder, raw);
        change_makernote(&mut builder, makernote);
        // Last, since its pointer holds an offset that any change would move.
        if self.encrypted.is_some() || self.minolta.is_some() {
            let minolta: Option<Vec<u16>> = self.minolta.as_ref().map(|block| {
                let (pairs, []) = block.as_chunks::<2>() else {
                    panic!("a block of an odd length");
                };
                pairs.iter().map(|&pair| u16::from_le_bytes(pair)).collect()
            });
            let encrypted = self.encrypted.as_ref();
            add_private(&mut builder, ifd0, encrypted, minolta.as_deref());
        }
        builder.build().bytes
    }
}

/// `samples` as 16-bit words in byte order `order`.
pub fn words(order: Order, samples: &[u16]) -> Vec<u8> {
    samples.iter().flat_map(|&word| order.u16(word)).collect()
}
