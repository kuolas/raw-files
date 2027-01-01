// SPDX-License-Identifier: GPL-3.0-or-later

//! The CR2 reader from outside the crate, on small files built in code: how a CR2 is
//! told from other files on TIFF, and which previews, entries and metadata it gives.

#[path = "../support/mod.rs"]
mod support;

use raw_files::{CameraFile, Directory, ErrorKind, Format, Orientation, PreviewFormat, Size};
use support::cr2::{
    BITS_PER_SAMPLE, COMPRESSION, Cr2File, JPEG_INTERCHANGE_FORMAT, JPEG_INTERCHANGE_FORMAT_LENGTH,
    MAKE, MAKER_NOTE, MARK, ORIENTATION, PADDING, PICTURE_SIZE, SMALL_SIZE, STRIP_BYTE_COUNTS,
    STRIP_OFFSETS, THUMBNAIL_SIZE, cr2, cr2_with,
};
use support::jpeg_builder::JpegBuilder;
use support::jpeg_stub::stub;
use support::tiff_builder::Order;
use support::{samples::sizes, size_of};

fn opened(file: &Cr2File) -> CameraFile<std::io::Cursor<Vec<u8>>> {
    open(file.bytes())
}

fn open(bytes: Vec<u8>) -> CameraFile<std::io::Cursor<Vec<u8>>> {
    CameraFile::from_reader(std::io::Cursor::new(bytes)).unwrap()
}

/// The kind of the error that opening `bytes` gives.
fn refused(bytes: &[u8]) -> ErrorKind {
    CameraFile::from_bytes(bytes).unwrap_err().kind()
}

#[test]
fn a_cr2_opens_as_one_whatever_its_make() {
    let mut file = cr2();
    assert_eq!(opened(&file).format(), Format::Cr2);
    let first = file.chain[0];
    file.tiff.remove(first, MAKE);
    assert_eq!(opened(&file).format(), Format::Cr2);
    for make in ["NIKON CORPORATION", "SONY"] {
        file.tiff.remove(first, MAKE).ascii(first, MAKE, make);
        assert_eq!(opened(&file).format(), Format::Cr2, "{make}");
    }
}

#[test]
fn a_file_without_one_byte_of_the_mark_is_no_cr2() {
    let bytes = cr2().bytes();
    for at in 8..12 {
        let mut changed = bytes.clone();
        changed[at] ^= 1;
        assert_eq!(refused(&changed), ErrorKind::UnknownFormat, "byte {at}");
    }
    // The next four bytes lead to the raw data, and do not tell the format.
    let mut changed = bytes;
    changed[12..16].fill(0xFF);
    assert_eq!(open(changed).format(), Format::Cr2);
}

#[test]
fn a_file_whose_first_directory_is_not_right_after_the_mark_is_no_cr2() {
    let mut file = cr2();
    let raw = file.chain[3];
    // Two bytes of zeros between the two, where the offset of the raw data was.
    file.tiff.after_header(&[&MARK[..], &[0; 6]].concat(), None);
    assert_eq!(file.build().ifd_offset(file.chain[0]), 18);
    assert_eq!(refused(&file.bytes()), ErrorKind::UnknownFormat);
    file.tiff.after_header(&MARK, Some(raw));
    assert_eq!(file.build().ifd_offset(file.chain[0]), 16);
    assert_eq!(opened(&file).format(), Format::Cr2);
}

#[test]
fn a_cr2_gives_its_two_jpegs() {
    let mut file = cr2();
    let first = file.chain[0];
    file.tiff
        .remove(first, ORIENTATION)
        .short(first, ORIENTATION, &[8]);
    let built = file.build();
    let opened = opened(&file);
    let previews = opened.previews();
    assert_eq!(sizes(previews), [THUMBNAIL_SIZE, PICTURE_SIZE].map(size_of));
    let [picture, thumbnail, ..] = file.pictures;
    for (preview, (blob, stored)) in previews.iter().zip([
        // The range that the file records, with what follows the JPEG in it.
        (thumbnail, [stub(THUMBNAIL_SIZE), PADDING.to_vec()].concat()),
        (picture, stub(PICTURE_SIZE)),
    ]) {
        assert_eq!(preview.format(), PreviewFormat::Jpeg);
        assert_eq!(preview.orientation(), Orientation::Rotate270);
        assert_eq!(preview.byte_range().start, built.blob_offset(blob));
        assert_eq!(opened.read_preview(preview).unwrap(), stored);
    }
    assert_eq!(opened.largest_preview(), previews.last().copied());
}

#[test]
fn the_small_picture_is_no_preview_whatever_it_says_of_itself() {
    // 8 bits a sample, in exactly three bytes a pixel, is what a picture to show has in
    // other files. 11 public files have 8 bits, and say Compression 6.
    let (width, height) = SMALL_SIZE;
    for (bits, bytes) in [(16, 6), (8, 3)] {
        for compression in [1, 6] {
            let mut file = cr2();
            let third = file.chain[2];
            let len = usize::from(width) * usize::from(height) * bytes;
            let pixels = file.tiff.blob(&vec![0x20; len]);
            file.tiff
                .remove(third, BITS_PER_SAMPLE)
                .short(third, BITS_PER_SAMPLE, &[bits; 3])
                .remove(third, COMPRESSION)
                .short(third, COMPRESSION, &[compression])
                .remove(third, STRIP_OFFSETS)
                .long_blob(third, STRIP_OFFSETS, pixels)
                .remove(third, STRIP_BYTE_COUNTS)
                .long_blob_len(third, STRIP_BYTE_COUNTS, pixels);
            let opened = opened(&file);
            let what = format!("{bits} bits, Compression {compression}");
            assert_eq!(
                sizes(opened.previews()),
                [THUMBNAIL_SIZE, PICTURE_SIZE].map(size_of),
                "{what}"
            );
        }
    }
}

#[test]
fn no_directory_past_the_second_is_asked_for_a_jpeg() {
    // The third says on some files that its strip is a JPEG. Here it is one.
    let mut file = cr2();
    let third = file.chain[2];
    let jpeg = file.tiff.blob(&stub((640, 480)));
    file.tiff
        .remove(third, COMPRESSION)
        .short(third, COMPRESSION, &[6])
        .remove(third, STRIP_OFFSETS)
        .long_blob(third, STRIP_OFFSETS, jpeg)
        .remove(third, STRIP_BYTE_COUNTS)
        .long_blob_len(third, STRIP_BYTE_COUNTS, jpeg);
    assert_eq!(
        sizes(opened(&file).previews()),
        [THUMBNAIL_SIZE, PICTURE_SIZE].map(size_of)
    );
}

/// A camera's JPEG with a large thumbnail behind it, listed in its MPF index.
fn two_pictures() -> JpegBuilder {
    let mut jpeg = JpegBuilder::new();
    let (width, height) = PICTURE_SIZE;
    jpeg.frame(width, height, 0xC0)
        .mpf(Order::Little)
        .mpf_image(1440, 1080, &[], 16)
        .mpf_entry_attribute(1, 0x4001_0002);
    jpeg
}

#[test]
fn a_large_thumbnail_behind_the_jpeg_picture_is_a_preview() {
    let jpeg = two_pictures().build();
    let file = cr2_with(&jpeg.bytes);
    let opened = opened(&file);
    let large = Size {
        width: 1440,
        height: 1080,
    };
    let previews = opened.previews();
    assert_eq!(
        sizes(previews),
        [size_of(THUMBNAIL_SIZE), large, size_of(PICTURE_SIZE)]
    );
    assert_eq!(
        opened.read_preview(&previews[1]).unwrap(),
        stub((1440, 1080))
    );
    // The picture keeps the whole strip, as a JPEG file is a preview whole.
    assert_eq!(opened.read_preview(&previews[2]).unwrap(), jpeg.bytes);
    // The index is not among the entries.
    assert!(!opened.entries().directories().contains(&Directory::MpIndex));
}

#[test]
fn a_large_thumbnail_outside_the_strip_is_left_out() {
    // The strip ends with the thumbnail. One byte less, and it runs past the end.
    let jpeg = two_pictures().build();
    let len = u32::try_from(jpeg.bytes.len()).unwrap();
    for (strip, count) in [(len, 3), (len - 1, 2)] {
        let mut file = cr2_with(&jpeg.bytes);
        let first = file.chain[0];
        file.tiff
            .remove(first, STRIP_BYTE_COUNTS)
            .long(first, STRIP_BYTE_COUNTS, &[strip]);
        assert_eq!(opened(&file).previews().len(), count, "{strip} of {len}");
    }
}

#[test]
fn an_index_inside_the_thumbnail_is_not_read() {
    let mut file = cr2();
    let mut jpeg = JpegBuilder::new();
    jpeg.frame(160, 120, 0xC0)
        .mpf(Order::Little)
        .mpf_image(160, 120, &[], 16)
        .mpf_entry_attribute(1, 0x4001_0002);
    let second = file.chain[1];
    let thumbnail = file.tiff.blob(&jpeg.build().bytes);
    file.tiff
        .remove(second, JPEG_INTERCHANGE_FORMAT)
        .long_blob(second, JPEG_INTERCHANGE_FORMAT, thumbnail)
        .remove(second, JPEG_INTERCHANGE_FORMAT_LENGTH)
        .long_blob_len(second, JPEG_INTERCHANGE_FORMAT_LENGTH, thumbnail);
    assert_eq!(
        sizes(opened(&file).previews()),
        [THUMBNAIL_SIZE, PICTURE_SIZE].map(size_of)
    );
}

#[test]
fn a_cr2_lists_the_entries_of_every_directory() {
    let opened = opened(&cr2());
    let entries = opened.entries();
    assert_eq!(
        entries.directories(),
        [
            Directory::Ifd(0),
            Directory::Exif,
            Directory::Ifd(1),
            Directory::Ifd(2),
            Directory::Ifd(3),
            Directory::Interop,
            Directory::MakerNote,
        ]
    );
    assert!(entries.skipped_directories().is_empty());
    // Canon's own tags are listed by number, since no specification names them.
    for tag in [0xC5D8, 0xC5E0, 0xC640, 0xC6C5] {
        let entry = entries.entry(Directory::Ifd(3), tag).unwrap();
        assert_eq!(entry.name(), None, "{tag:04X}");
    }
}

#[test]
fn a_short_chain_costs_the_directories_past_its_end_alone() {
    for count in 1..4 {
        let mut file = cr2();
        file.end_chain_after(count);
        let opened = opened(&file);
        assert_eq!(opened.previews().len(), count.min(2), "{count}");
        assert_eq!(
            opened.metadata().camera().recorded_model(),
            Some("Canon EOS 40D")
        );
        let last = Directory::Ifd(u32::try_from(count).unwrap());
        assert!(!opened.entries().directories().contains(&last), "{count}");
    }
}

#[test]
fn a_makernote_that_cannot_be_read_costs_itself_alone() {
    let mut file = cr2();
    let exif = file.exif;
    file.tiff
        .remove(exif, MAKER_NOTE)
        .undefined(exif, MAKER_NOTE, &[0xFF; 40]);
    let opened = opened(&file);
    assert_eq!(opened.previews().len(), 2);
    let [skipped] = opened.entries().skipped_directories() else {
        panic!("one directory is left out");
    };
    assert_eq!(skipped.tag(), Some(MAKER_NOTE));
}
