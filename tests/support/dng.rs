// SPDX-License-Identifier: GPL-3.0-or-later

//! A small DNG file built in code, laid out as Adobe's converter lays one
//! out, for the tests of the DNG reader and the seeds of the `open` fuzz
//! target.
//!
//! - IFD0 holds the Make, DNGVersion 1.4.0.0, a preview as uncompressed
//!   8-bit RGB pixels, an exposure time, as a file without an Exif IFD
//!   keeps it, and an XMP packet of one property.
//! - The first SubIFD describes the raw data: a mosaic of 16-bit samples, in
//!   one strip of lossless JPEG, of which only the headers are sound. Its
//!   active area leaves a border, and its crop leaves more.
//! - The second describes a JPEG preview.
//! - The third describes an enhanced image, larger than the raw data here so
//!   that a reader that takes the largest directory gives a wrong size.

use super::jpeg_stub::{jpeg_stub, stub};
use super::tiff_builder::{IfdId, Order, TiffBuilder};

/// The size of the preview in pixels.
pub const PREVIEW_SIZE: (u32, u32) = (8, 6);

/// The size of the raw data.
pub const RAW_SIZE: (u32, u32) = (24, 16);

/// The raw data's active area: its top, left, bottom and right.
const ACTIVE_AREA: [u32; 4] = [2, 4, 16, 24];

/// The size of the crop, which starts at column 2 and row 1 of the active
/// area.
pub const CROP_SIZE: (u32, u32) = (16, 12);

/// The exposure time, in seconds.
pub const EXPOSURE_TIME: (u32, u32) = (1, 250);

/// The XMP packet: a rating of 3.
pub const PACKET: &str = "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\
    <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
    <rdf:Description rdf:about=\"\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" \
    xmp:Rating=\"3\"/></rdf:RDF></x:xmpmeta>";

/// A built DNG, with where its two previews lie.
pub struct DngFile {
    pub bytes: Vec<u8>,
    pub pixels: u64,
    pub jpeg: u64,
}

/// The tags that say what a directory's image is: NewSubfileType, ImageWidth
/// and ImageLength, BitsPerSample, Compression, PhotometricInterpretation and
/// SamplesPerPixel.
fn image(
    builder: &mut TiffBuilder,
    ifd: IfdId,
    subfile: u32,
    (width, height): (u32, u32),
    bits: &[u16],
    [compression, photometric]: [u16; 2],
) {
    builder
        .long(ifd, 0x00FE, &[subfile])
        .long(ifd, 0x0100, &[width])
        .long(ifd, 0x0101, &[height])
        .short(ifd, 0x0102, bits)
        .short(ifd, 0x0103, &[compression])
        .short(ifd, 0x0106, &[photometric])
        .short(ifd, 0x0115, &[u16::try_from(bits.len()).unwrap()]);
}

/// The DNG of the module's layout, in byte order `order`, whose Make is
/// `make`.
pub fn dng_file(order: Order, make: &str) -> DngFile {
    dng_file_in(TiffBuilder::new(order), make)
}

/// The DNG of the module's layout, whose Make is `make`, in the file that `builder`
/// starts: of either byte order, and of either form of TIFF.
pub fn dng_file_in(mut builder: TiffBuilder, make: &str) -> DngFile {
    let (ifd0, raw, preview, enhanced) =
        (builder.ifd(), builder.ifd(), builder.ifd(), builder.ifd());
    builder
        .ascii(ifd0, 0x010F, make)
        .byte(ifd0, 0xC612, &[1, 4, 0, 0])
        .rational(ifd0, 0x829A, &[EXPOSURE_TIME])
        .byte(ifd0, 0x02BC, PACKET.as_bytes())
        .subifds(ifd0, &[raw, preview, enhanced]);
    image(&mut builder, ifd0, 1, PREVIEW_SIZE, &[8; 3], [1, 2]);
    image(&mut builder, raw, 0, RAW_SIZE, &[16], [7, 32803]);
    builder
        .long(raw, 0xC61F, &[2, 1])
        .long(raw, 0xC620, &[CROP_SIZE.0, CROP_SIZE.1])
        .long(raw, 0xC68D, &ACTIVE_AREA);
    image(&mut builder, preview, 1, (160, 120), &[8; 3], [7, 6]);
    let larger = (RAW_SIZE.0 * 2, RAW_SIZE.1 * 2);
    image(&mut builder, enhanced, 16, larger, &[16; 3], [52546, 34892]);
    let mut strip = |ifd, bytes: &[u8]| {
        let blob = builder.blob(bytes);
        builder
            .long_blob(ifd, 0x0111, blob)
            .long_blob_len(ifd, 0x0117, blob);
        blob
    };
    let (width, height) = PREVIEW_SIZE;
    let pixels = strip(
        ifd0,
        &vec![0x80; usize::try_from(width * height * 3).unwrap()],
    );
    let side = |side| u16::try_from(side).unwrap();
    strip(raw, &jpeg_stub(side(RAW_SIZE.0), side(RAW_SIZE.1), 0xC3));
    let jpeg = strip(preview, &stub((160, 120)));
    strip(enhanced, &[0xFF, 0x0A]);
    let built = builder.build();
    DngFile {
        pixels: built.blob_offset(pixels),
        jpeg: built.blob_offset(jpeg),
        bytes: built.bytes,
    }
}
