// SPDX-License-Identifier: GPL-3.0-or-later

//! A Nikon camera's TIFF picture: the Exif standard's sample uncompressed
//! file ([`tiff_picture`](super::tiff_picture)) with a Nikon MakerNote
//! that holds a small JPEG, as one TIFF a D810 wrote holds one
//! (`docs/formats/tiff/container-and-metadata.md`, section 1.3). The
//! tests of the TIFF reader and the `open` fuzz seed build it.

use std::ops::Range;

use super::jpeg_stub::stub;
use super::nef::{AF_INFO2, MAKER_NOTE, PREVIEW_JPEG, nikon_makernote, z9_af_info2};
use super::tiff_builder::Order;
use super::tiff_picture::sample_sized;

/// The Nikon MakerNote's image quality, as ASCII text such as `FINE`
/// (Quality).
const QUALITY: u16 = 0x0004;

/// The Nikon MakerNote's JPEG compression, one SHORT: 3 is optimal
/// quality (JPGCompression).
const JPG_COMPRESSION: u16 = 0x0044;

/// The Make of Nikon's bodies.
pub const NIKON: &str = "NIKON CORPORATION";

/// The standard's sample file, as [`sample_sized`] builds it with a
/// picture of `picture`, under [`NIKON`] and the Model `NIKON Z 9`, with a
/// Nikon MakerNote in its Exif IFD; and where the MakerNote's JPEG lies in
/// the file.
///
/// The MakerNote is of the layout NEF files use ([`nikon_makernote`]),
/// big-endian, version 2.11, as the D810's TIFF records it. Its PreviewIFD
/// holds a stub JPEG of [`PREVIEW_JPEG`], the D810's size. Its IFD holds
/// the Z 9's AFInfo2 ([`z9_af_info2`]), whose frame is 3:2, and a Quality
/// `FINE` and a JPGCompression 3, which a Nikon JPEG would give as its
/// own.
pub fn nikon_tiff(picture: (u32, u32)) -> (Vec<u8>, Range<u64>) {
    let mut sample = sample_sized(NIKON, "NIKON Z 9", picture);
    let jpeg = stub(PREVIEW_JPEG);
    let (block, at) = nikon_makernote(Order::Big, [0x02, 0x11], &jpeg, |inner, ifd| {
        inner
            .undefined(ifd, AF_INFO2, &z9_af_info2(Order::Big))
            .ascii(ifd, QUALITY, "FINE   ")
            .short(ifd, JPG_COMPRESSION, &[3]);
    });
    let blob = sample.builder.blob(&block);
    sample.builder.undefined_blob(sample.exif, MAKER_NOTE, blob);
    let built = sample.builder.build();
    let start = built.blob_offset(blob) + at;
    let end = start + u64::try_from(jpeg.len()).expect("a short stub");
    (built.bytes, start..end)
}
