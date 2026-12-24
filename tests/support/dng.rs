// SPDX-License-Identifier: GPL-3.0-or-later

//! A small DNG file built in code, laid out as Adobe's converter lays one
//! out, for the tests of the DNG reader and the seeds of the `open` fuzz
//! target.
//!
//! - IFD0 holds the Make, DNGVersion 1.4.0.0 and a preview as uncompressed
//!   8-bit RGB pixels.
//! - The first SubIFD describes the raw data: a mosaic of 16-bit samples, in
//!   one strip.
//! - The second describes a JPEG preview.
//! - The third describes an enhanced image, larger than the raw data here so
//!   that a reader that takes the largest directory gives a wrong size.

use super::jpeg_stub::stub;
use super::tiff_builder::{IfdId, Order, TiffBuilder};

/// The size of the preview in pixels.
pub const PREVIEW_SIZE: (u32, u32) = (8, 6);

/// The size of the raw data.
pub const RAW_SIZE: (u32, u32) = (24, 16);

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
    let mut builder = TiffBuilder::new(order);
    let (ifd0, raw, preview, enhanced) =
        (builder.ifd(), builder.ifd(), builder.ifd(), builder.ifd());
    builder
        .ascii(ifd0, 0x010F, make)
        .byte(ifd0, 0xC612, &[1, 4, 0, 0])
        .subifds(ifd0, &[raw, preview, enhanced]);
    image(&mut builder, ifd0, 1, PREVIEW_SIZE, &[8; 3], [1, 2]);
    image(&mut builder, raw, 0, RAW_SIZE, &[16], [1, 32803]);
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
    let length =
        |(width, height): (u32, u32), bytes| usize::try_from(width * height * bytes).unwrap();
    let pixels = strip(ifd0, &vec![0x80; length(PREVIEW_SIZE, 3)]);
    strip(raw, &vec![0x01; length(RAW_SIZE, 2)]);
    let jpeg = strip(preview, &stub((160, 120)));
    strip(enhanced, &[0xFF, 0x0A]);
    let built = builder.build();
    DngFile {
        pixels: built.blob_offset(pixels),
        jpeg: built.blob_offset(jpeg),
        bytes: built.bytes,
    }
}
