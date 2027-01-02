// SPDX-License-Identifier: GPL-3.0-or-later

//! Whole files of a Canon camera built in code around one MakerNote of
//! `tests/support/canon.rs`, in each way a file holds one. Their Exif tags say that a
//! flash fired and that the color space is uncalibrated, with no index to name it, and
//! give the capture time and the digitized time with no offset from UTC. No other
//! standard tag records a value that the MakerNote gives.

use super::canon::{Note, sensor_info, structure};
use super::cr2::{self, Cr2File};
use super::cr3;
use super::dng::{converted_file, dng_file_with};
use super::jpeg_builder::JpegBuilder;
use super::tiff_builder::{IfdId, Order, TiffBuilder};
use super::tiff_picture;

/// The Exif tag of the MakerNote.
const MAKER_NOTE: u16 = 0x927C;

/// The Model of every file here.
const MODEL: &str = "Canon EOS R8";

/// DateTimeOriginal and DateTimeDigitized of every file here.
const TIMES: [(u16, &str); 2] = [
    (0x9003, "2024:05:01 10:20:30"),
    (0x9004, "2024:05:01 11:00:00"),
];

/// Writes what the Exif directory of every file here says: a flash that fired, an
/// uncalibrated color space, and two times in place of any it has.
fn exif_settings(tiff: &mut TiffBuilder, exif: IfdId) {
    tiff.short(exif, 0x9209, &[9])
        .short(exif, 0xA001, &[0xFFFF]);
    for (tag, time) in TIMES {
        tiff.remove(exif, tag).ascii(exif, tag, time);
    }
}

/// A JPEG: the MakerNote is the value of Exif's tag, and its offsets count from the
/// header inside the Exif segment, which is not the start of the file.
pub fn jpeg(note: Note) -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let (ifd0, exif, makernote) = (tiff.ifd(), tiff.ifd(), tiff.ifd());
    tiff.ascii(ifd0, 0x010F, "Canon")
        .ascii(ifd0, 0x0110, MODEL)
        .exif(ifd0, exif);
    exif_settings(&mut tiff, exif);
    note(&mut tiff, makernote);
    tiff.undefined_ifd(exif, MAKER_NOTE, makernote);
    let mut jpeg = JpegBuilder::new();
    jpeg.exif(&tiff.build().bytes).frame(640, 480, 0xC0);
    jpeg.build().bytes
}

/// A TIFF picture of 16 by 10 pixels: the same, counted from the start of the file.
pub fn tiff_picture(note: Note) -> Vec<u8> {
    let mut sample = tiff_picture::sample_sized("Canon", MODEL, (16, 10));
    let makernote = sample.builder.ifd();
    note(&mut sample.builder, makernote);
    // The sample says sRGB.
    sample.builder.remove(sample.exif, 0xA001);
    exif_settings(&mut sample.builder, sample.exif);
    sample
        .builder
        .undefined_ifd(sample.exif, MAKER_NOTE, makernote);
    sample.bytes()
}

/// A DNG with the MakerNote under Exif's tag, as a program that merged raw files
/// wrote it.
pub fn merged_dng(note: Note) -> Vec<u8> {
    let builder = TiffBuilder::new(Order::Little);
    let file = dng_file_with(builder, "Canon", |builder, ifd0| {
        let (exif, makernote) = (builder.ifd(), builder.ifd());
        note(builder, makernote);
        exif_settings(builder, exif);
        builder
            .ascii(ifd0, 0x0110, MODEL)
            .exif(ifd0, exif)
            .undefined_ifd(exif, MAKER_NOTE, makernote);
    });
    file.bytes
}

/// A DNG with the MakerNote in its private data, as Adobe's converters keep one.
/// The offsets are those of the file that [`merged_dng`] gives.
pub fn converted_dng(note: Note) -> Vec<u8> {
    converted_file(Order::Little, &merged_dng(note), |builder, ifd0, _| {
        let exif = builder.ifd();
        exif_settings(builder, exif);
        builder.exif(ifd0, exif);
    })
}

/// A CR3, whose MakerNote is a TIFF structure in a box. Its Exif directory has no
/// name and no range of the lens.
pub fn cr3(note: Note) -> Vec<u8> {
    let mut boxes = cr3::cr3();
    let canon: [&[u8; 4]; 2] = [b"moov", b"uuid"];
    let canon = cr3::at_mut(&mut boxes, &canon);
    canon.child_mut(b"CMT3").before = structure(note);
    let mut exif = TiffBuilder::new(Order::Little);
    let ifd = exif.ifd();
    let (width, height) = cr3::FULL_SIZE;
    exif_settings(&mut exif, ifd);
    exif.short(ifd, 0xA002, &[width])
        .short(ifd, 0xA003, &[height]);
    canon.child_mut(b"CMT2").before = exif.build().bytes;
    cr3::place(&mut boxes);
    cr3::file(&boxes)
}

/// A CR2, whose MakerNote is the value of Exif's tag and has the sensor's size beside the
/// values of `note`. Its picture has the size of the CR3's. Its Interoperability directory
/// has the index of sRGB, as Canon's raw files have whatever the color space.
pub fn cr2_file(note: Note) -> Cr2File {
    let mut file = cr2::cr2();
    file.makernote = file.tiff.ifd();
    note(&mut file.tiff, file.makernote);
    let (width, height) = cr3::FULL_SIZE;
    let (left, top) = (276, 46);
    let borders = [left, top, left + width - 1, top + height - 1];
    file.sensor_info(Some(&sensor_info((6288, 4056), borders)));
    let (first, exif, makernote) = (file.chain[0], file.exif, file.makernote);
    file.tiff
        .remove(first, cr2::MODEL)
        .ascii(first, cr2::MODEL, MODEL)
        .remove(exif, cr2::PIXEL_X_DIMENSION)
        .short(exif, cr2::PIXEL_X_DIMENSION, &[width])
        .remove(exif, cr2::PIXEL_Y_DIMENSION)
        .short(exif, cr2::PIXEL_Y_DIMENSION, &[height])
        .remove(exif, MAKER_NOTE)
        .undefined_ifd(exif, MAKER_NOTE, makernote);
    exif_settings(&mut file.tiff, exif);
    file
}

/// The bytes of [`cr2_file`].
pub fn cr2(note: Note) -> Vec<u8> {
    cr2_file(note).bytes()
}

/// A file of each kind, by name, each around `note`.
pub fn in_every_file(note: Note) -> [(&'static str, Vec<u8>); 6] {
    [
        ("a JPEG", jpeg(note)),
        ("a TIFF picture", tiff_picture(note)),
        ("a merged DNG", merged_dng(note)),
        ("a converted DNG", converted_dng(note)),
        ("a CR2", cr2(note)),
        ("a CR3", cr3(note)),
    ]
}
