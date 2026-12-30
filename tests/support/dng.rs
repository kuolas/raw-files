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
use raw_files::{CameraFile, Directory};

/// The Exif tag of the MakerNote.
const MAKER_NOTE: u16 = 0x927C;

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
pub fn dng_file_in(builder: TiffBuilder, make: &str) -> DngFile {
    dng_file_with(builder, make, |_, _| {})
}

/// As [`dng_file_in`], with what `change` adds to the file, whose IFD0 it is given.
pub fn dng_file_with(
    mut builder: TiffBuilder,
    make: &str,
    change: impl FnOnce(&mut TiffBuilder, IfdId),
) -> DngFile {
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
    change(&mut builder, ifd0);
    let built = builder.build();
    DngFile {
        pixels: built.blob_offset(pixels),
        jpeg: built.blob_offset(jpeg),
        bytes: built.bytes,
    }
}

/// The DNGPrivateData in which Adobe's converter keeps the MakerNote `note`, which
/// began at the offset `first` of a raw file in the byte order `order`: the block
/// of the MakerNote, then one of another name.
pub fn adobe_private_data(order: Order, first: u32, note: &[u8]) -> Vec<u8> {
    let block = |name: &[u8; 4], data: &[u8]| {
        let len = u32::try_from(data.len()).unwrap();
        [&name[..], &len.to_be_bytes(), data].concat()
    };
    let makernote = block(
        b"MakN",
        &[&order.mark()[..], &first.to_be_bytes(), note].concat(),
    );
    [&b"Adobe\0"[..], &makernote, &block(b"SR2 ", &[0; 20])].concat()
}

/// The DNG, in byte order `order`, that a converter makes from the NEF or ARW file
/// `original`, with what a test of its MakerNote needs: the Make and the Model, the
/// raw size, a crop of the size of `original`'s picture, and the MakerNote in the
/// private data. `change` may add to IFD0, or to the raw data's directory, the
/// second it is given, or take from them.
pub fn converted_file(
    order: Order,
    original: &[u8],
    change: impl FnOnce(&mut TiffBuilder, IfdId, IfdId),
) -> Vec<u8> {
    let file = CameraFile::from_bytes(original).unwrap();
    let note = file.entries().entry(Directory::Exif, MAKER_NOTE).unwrap();
    let range = note.byte_range().unwrap();
    let first = u32::try_from(range.start).unwrap();
    let [start, end] = [range.start, range.end].map(|at| usize::try_from(at).unwrap());
    let written_in = match &original[..2] {
        b"II" => Order::Little,
        _ => Order::Big,
    };
    let private = adobe_private_data(written_in, first, &original[start..end]);
    let metadata = file.metadata();
    let (raw_size, picture) = (metadata.raw_size().unwrap(), metadata.image_size().unwrap());

    let mut builder = TiffBuilder::new(order);
    let (ifd0, raw) = (builder.ifd(), builder.ifd());
    builder
        .ascii(ifd0, 0x010F, metadata.camera().recorded_make().unwrap())
        .ascii(ifd0, 0x0110, metadata.camera().recorded_model().unwrap())
        .ascii(ifd0, 0x0131, "Adobe DNG Converter")
        .byte(ifd0, 0xC612, &[1, 4, 0, 0])
        .byte(ifd0, 0xC634, &private)
        .subifds(ifd0, &[raw]);
    image(
        &mut builder,
        raw,
        0,
        (raw_size.width, raw_size.height),
        &[16],
        [7, 32803],
    );
    builder
        .long(raw, 0xC61F, &[0, 0])
        .long(raw, 0xC620, &[picture.width, picture.height]);
    let strip = builder.blob(&jpeg_stub(24, 16, 0xC3));
    builder
        .long_blob(raw, 0x0111, strip)
        .long_blob_len(raw, 0x0117, strip);
    change(&mut builder, ifd0, raw);
    builder.build().bytes
}
