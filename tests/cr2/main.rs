// SPDX-License-Identifier: GPL-3.0-or-later

//! The CR2 reader from outside the crate, on small files built in code: how a CR2 is
//! told from other files on TIFF, which previews, entries and metadata it gives, and
//! where its raw data is found.
//!
//! Then the real CR2 sample files, when they have been downloaded (see
//! [`support::samples::path`]). Their expected values are in files of their own:
//!
//! - `samples.rs`: the previews;
//! - `entries.rs`: the directories, and how many entries each has;
//! - `metadata.rs`: the metadata;
//! - `raw.rs`: the raw data.

mod entries;
mod metadata;
mod raw;
mod samples;
#[path = "../support/mod.rs"]
mod support;

use entries::ENTRIES;
use metadata::{ASPECT_CROPS, METADATA};
use raw::{RAW, SECOND_FRAMES};
use raw_files::{
    CameraFile, Directory, ErrorKind, Format, LensIdentifier, Limits, Options, Orientation,
    PreviewFormat, RawCompression, Size,
};
use samples::SAMPLES;
use support::canon::{EF_NUMBER, rf, sensor_info, with};
use support::canon_files::cr2_file;
use support::cr2::{
    BITS, BITS_PER_SAMPLE, BORDERS, COMPRESSION, Cr2File, IMAGE_LENGTH, IMAGE_WIDTH,
    JPEG_INTERCHANGE_FORMAT, JPEG_INTERCHANGE_FORMAT_LENGTH, LARGE_THUMBNAIL_SIZE, MAKE,
    MAKER_NOTE, MARK, ORIENTATION, PADDING, PATTERN, PHOTO_SIZE, PICTURE_SIZE, RAW_MARK, RAW_SIZE,
    SMALL_SIZE, STRIP_BYTE_COUNTS, STRIP_OFFSETS, THUMBNAIL_SIZE, cr2, cr2_with,
    cr2_with_large_thumbnail, picture_and_large_thumbnail, stream,
};
use support::jpeg_builder::JpegBuilder;
use support::jpeg_stub::stub;
use support::samples::{
    Folder, check, check_aspect_crops, check_entries, check_every, check_metadata,
    check_raw_frames, check_tables, sizes,
};
use support::size_of;
use support::tiff_builder::Order;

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
fn a_cr2_gives_its_two_jpegs_and_the_sensors_values() {
    let mut file = cr2();
    let first = file.chain[0];
    file.tiff
        .remove(first, ORIENTATION)
        .short(first, ORIENTATION, &[8]);
    let built = file.build();
    let opened = opened(&file);
    let previews = opened.previews();
    assert_eq!(
        sizes(previews),
        [SMALL_SIZE, THUMBNAIL_SIZE, PICTURE_SIZE].map(size_of)
    );
    let [picture, thumbnail, small, _] = file.pictures;
    let small_len = usize::try_from(size_of(SMALL_SIZE).area() * 6).unwrap();
    for (preview, (format, blob, stored)) in previews.iter().zip([
        (PreviewFormat::SensorRgb16, small, vec![0x20; small_len]),
        // The range that the file records, with what follows the JPEG in it.
        (
            PreviewFormat::Jpeg,
            thumbnail,
            [stub(THUMBNAIL_SIZE), PADDING.to_vec()].concat(),
        ),
        (PreviewFormat::Jpeg, picture, stub(PICTURE_SIZE)),
    ]) {
        assert_eq!(preview.format(), format);
        assert_eq!(preview.orientation(), Orientation::Rotate270);
        assert_eq!(preview.byte_range().start, built.blob_offset(blob));
        assert_eq!(opened.read_preview(preview).unwrap(), stored);
    }
    assert_eq!(opened.largest_preview(), previews.last().copied());
}

/// [`cr2`], whose third directory says that its samples have `bits` bits and that their
/// Compression is `compression`, for `len` bytes of them in a picture of `size`.
fn with_sensor_values(size: (u16, u16), bits: &[u16], compression: u16, len: usize) -> Cr2File {
    let mut file = cr2();
    let third = file.chain[2];
    let pixels = file.tiff.blob(&vec![0x21; len]);
    for tag in [
        IMAGE_WIDTH,
        IMAGE_LENGTH,
        BITS_PER_SAMPLE,
        COMPRESSION,
        STRIP_OFFSETS,
        STRIP_BYTE_COUNTS,
    ] {
        file.tiff.remove(third, tag);
    }
    file.tiff
        .short(third, IMAGE_WIDTH, &[size.0])
        .short(third, IMAGE_LENGTH, &[size.1])
        .short(third, BITS_PER_SAMPLE, bits)
        .short(third, COMPRESSION, &[compression])
        .long_blob(third, STRIP_OFFSETS, pixels)
        .long_blob_len(third, STRIP_BYTE_COUNTS, pixels);
    file
}

/// How many bytes a picture of `size` takes, with `bytes` for each pixel.
fn bytes_of(size: (u16, u16), bytes: usize) -> usize {
    usize::from(size.0) * usize::from(size.1) * bytes
}

#[test]
fn the_sensors_values_are_a_preview_whatever_their_compression_says() {
    // 21 public files say Compression 6, and the length says that they are not compressed.
    for (bits, bytes, format) in [
        (16, 6, PreviewFormat::SensorRgb16),
        (8, 3, PreviewFormat::SensorRgb8),
    ] {
        for compression in [1, 6] {
            let len = bytes_of(SMALL_SIZE, bytes);
            let opened = opened(&with_sensor_values(
                SMALL_SIZE,
                &[bits; 3],
                compression,
                len,
            ));
            let what = format!("{bits} bits, Compression {compression}");
            let [values, _, _] = opened.previews() else {
                panic!("three previews: {what}");
            };
            assert_eq!(values.format(), format, "{what}");
            assert_eq!(values.size(), size_of(SMALL_SIZE), "{what}");
            let read = opened.read_preview(values).unwrap();
            assert_eq!(read, vec![0x21; len], "{what}");
        }
    }
}

#[test]
fn a_third_directory_of_another_length_or_depth_gives_no_preview() {
    let jpegs = [THUMBNAIL_SIZE, PICTURE_SIZE].map(size_of);
    let (of_16, of_8) = (bytes_of(SMALL_SIZE, 6), bytes_of(SMALL_SIZE, 3));
    for (bits, len) in [
        (&[16, 16, 16][..], of_16 - 1),
        (&[16, 16, 16], of_16 + 1),
        (&[16, 16, 16], of_8),
        (&[8, 8, 8], of_8 - 1),
        (&[8, 8, 8], of_16),
        (&[14, 14, 14], of_16),
        (&[16, 16, 8], of_16),
        (&[16], of_16),
    ] {
        let opened = opened(&with_sensor_values(SMALL_SIZE, bits, 1, len));
        assert_eq!(sizes(opened.previews()), jpegs, "{bits:?}, {len} bytes");
    }
}

#[test]
fn the_sensors_values_are_never_the_preview_chosen_to_show() {
    // As on the files: larger than the thumbnail, and smaller than the picture.
    let between = (432, 288);
    let file = with_sensor_values(between, &[8; 3], 1, bytes_of(between, 3));
    let opened = opened(&file);
    assert_eq!(
        sizes(opened.previews()),
        [THUMBNAIL_SIZE, between, PICTURE_SIZE].map(size_of)
    );
    let picture = opened.previews().last().copied();
    assert_eq!(opened.largest_preview(), picture);
    assert_eq!(opened.preview_at_least(size_of((200, 150))), picture);
    // A program that knows the two kinds to show alone passes the third over.
    let shown: Vec<_> = opened
        .previews()
        .iter()
        .filter_map(|preview| match preview.format() {
            PreviewFormat::Jpeg => Some((preview.size(), "a JPEG decoder")),
            PreviewFormat::Rgb8 => Some((preview.size(), "as it is")),
            _ => None,
        })
        .collect();
    assert_eq!(
        shown,
        [THUMBNAIL_SIZE, PICTURE_SIZE].map(|size| (size_of(size), "a JPEG decoder"))
    );
}

#[test]
fn a_cr2_without_its_jpegs_has_nothing_to_show() {
    let mut file = cr2();
    for ifd in [file.chain[0], file.chain[1]] {
        for tag in [STRIP_OFFSETS, JPEG_INTERCHANGE_FORMAT] {
            file.tiff.remove(ifd, tag);
        }
    }
    let opened = opened(&file);
    assert_eq!(sizes(opened.previews()), [size_of(SMALL_SIZE)]);
    assert_eq!(opened.largest_preview(), None);
    assert_eq!(opened.preview_at_least(size_of((1, 1))), None);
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

#[test]
fn a_large_thumbnail_behind_the_jpeg_picture_is_a_preview() {
    let opened = opened(&cr2_with_large_thumbnail());
    let previews = opened.previews();
    assert_eq!(
        sizes(previews),
        [
            size_of(SMALL_SIZE),
            size_of(THUMBNAIL_SIZE),
            size_of(LARGE_THUMBNAIL_SIZE),
            size_of(PICTURE_SIZE)
        ]
    );
    assert_eq!(
        opened.read_preview(&previews[2]).unwrap(),
        stub(LARGE_THUMBNAIL_SIZE)
    );
    // The picture keeps the whole strip, as a JPEG file is a preview whole.
    assert_eq!(
        opened.read_preview(&previews[3]).unwrap(),
        picture_and_large_thumbnail()
    );
    // The index is not among the entries.
    assert!(!opened.entries().directories().contains(&Directory::MpIndex));
}

#[test]
fn a_large_thumbnail_outside_the_strip_is_left_out() {
    // The strip ends with the thumbnail. One byte less, and it runs past the end.
    let jpeg = picture_and_large_thumbnail();
    let len = u32::try_from(jpeg.len()).unwrap();
    for (strip, count) in [(len, 4), (len - 1, 3)] {
        let mut file = cr2_with(&jpeg);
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
        [SMALL_SIZE, THUMBNAIL_SIZE, PICTURE_SIZE].map(size_of)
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
        assert_eq!(opened.previews().len(), count.min(3), "{count}");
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
    assert_eq!(opened.previews().len(), 3);
    let [skipped] = opened.entries().skipped_directories() else {
        panic!("one directory is left out");
    };
    assert_eq!(skipped.tag(), Some(MAKER_NOTE));
}

#[test]
fn a_cr2_lists_the_raw_data_that_its_header_leads_to() {
    let opened = opened(&cr2());
    let [frame] = opened.raw_frames() else {
        panic!("one raw frame");
    };
    assert_eq!(frame.size(), size_of(RAW_SIZE));
    assert_eq!(frame.directory(), Some(Directory::Ifd(3)));
    let metadata = opened.metadata();
    assert_eq!(metadata.raw_size(), Some(size_of(RAW_SIZE)));
    assert_eq!(metadata.image_size(), Some(size_of(PHOTO_SIZE)));
    let settings = metadata.camera_settings();
    assert_eq!(settings.raw_bit_depth(), Some(u32::from(BITS)));
    assert_eq!(settings.raw_compression(), Some(RawCompression::Lossless));
    let image = opened.read_raw_image().unwrap().unwrap();
    assert_eq!(image.size(), size_of(RAW_SIZE));
    assert_eq!(opened.read_raw_frame(frame).unwrap(), image);
}

/// Checks that `file` opens with its previews, and gives no raw frame and nothing that
/// only raw data has. Reading the raw data says why.
fn has_no_raw_data(file: &Cr2File, previews: usize, what: &str) {
    let opened = opened(file);
    assert_eq!(opened.format(), Format::Cr2, "{what}");
    assert_eq!(opened.previews().len(), previews, "{what}");
    assert!(opened.raw_frames().is_empty(), "{what}");
    let metadata = opened.metadata();
    assert_eq!(metadata.raw_size(), None, "{what}");
    assert_eq!(metadata.image_size(), None, "{what}");
    assert_eq!(metadata.camera_settings().raw_bit_depth(), None, "{what}");
    assert_eq!(metadata.camera_settings().raw_compression(), None, "{what}");
    let error = opened.read_raw_image().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Malformed, "{what}");
    assert!(
        error.to_string().contains("the CR2's header"),
        "{what}: {error}"
    );
}

#[test]
fn a_header_that_leads_to_no_raw_directory_gives_no_raw_data() {
    for count in 1..4 {
        let mut file = cr2();
        file.end_chain_after(count);
        has_no_raw_data(&file, count.min(3), &format!("a chain of {count}"));
    }
    // The header leads to another directory: two of the chain, and one beside it.
    let mut file = cr2();
    for other in [file.chain[0], file.chain[2], file.exif] {
        file.tiff.after_header(&MARK, Some(other));
        has_no_raw_data(&file, 3, "another directory");
    }
    // It leads past the end of the file, or to the middle of the raw directory.
    let at = u32::try_from(cr2().build().ifd_offset(file.chain[3])).unwrap();
    for offset in [0, at + 2, u32::MAX] {
        let mark = [&MARK[..], &offset.to_le_bytes()].concat();
        file.tiff.after_header(&mark, None);
        has_no_raw_data(&file, 3, &format!("offset {offset}"));
    }
}

/// Without the raw data there is no picture's size to place the focus points and the crop
/// of the aspect ratio in. Every other value stays.
#[test]
fn a_cr2_without_raw_data_keeps_what_needs_no_size() {
    let file = opened(&cr2_file(rf));
    let whole = file.metadata();
    assert!(whole.focus_points().is_some() && whole.aspect_crop().is_some());
    let mut ended = cr2_file(rf);
    ended.end_chain_after(1);
    let mut without_size = cr2_file(rf);
    without_size.sensor_info(None);
    for file in [ended, without_size] {
        let opened = opened(&file);
        let metadata = opened.metadata();
        assert_eq!(metadata.image_size(), None);
        assert_eq!(metadata.focus_points(), None);
        assert_eq!(metadata.aspect_crop(), None);
        assert_eq!(metadata.lens(), whole.lens());
        assert_eq!(metadata.camera_state(), whole.camera_state());
        let (settings, expected) = (metadata.camera_settings(), whole.camera_settings());
        assert_eq!(settings.focus_mode(), expected.focus_mode());
        assert_eq!(settings.focus_area_mode(), expected.focus_area_mode());
        assert_eq!(settings.picture_style(), expected.picture_style());
        assert!(settings.picture_style().is_some() && metadata.lens().identifier().is_some());
    }
}

#[test]
fn a_makernote_is_read_whatever_the_make_says() {
    let mut file = cr2();
    let first = file.chain[0];
    file.tiff
        .remove(first, MAKE)
        .ascii(first, MAKE, "NIKON CORPORATION");
    let identifier = opened(&file).metadata().lens().identifier();
    assert_eq!(identifier, Some(LensIdentifier::CanonEf(EF_NUMBER)));
}

#[test]
fn a_raw_directory_outside_the_chain_is_not_taken() {
    // One with both tags, where only the Exif tag leads.
    let mut file = cr2();
    let exif = file.exif;
    file.tiff
        .long(exif, RAW_MARK, &[1])
        .long(exif, PATTERN, &[1])
        .after_header(&MARK, Some(exif));
    has_no_raw_data(&file, 3, "the Exif directory");
}

#[test]
fn a_raw_directory_without_one_of_its_two_tags_is_not_taken() {
    for tag in [RAW_MARK, PATTERN] {
        let mut file = cr2();
        let raw = file.chain[3];
        file.tiff.remove(raw, tag);
        has_no_raw_data(&file, 3, &format!("without {tag:04X}"));
    }
}

#[test]
fn a_cr2_without_a_sound_sensor_info_gives_no_raw_data() {
    let sound = sensor_info(RAW_SIZE, BORDERS);
    let mut file = cr2();
    has_no_raw_data(file.sensor_info(None), 3, "none");
    has_no_raw_data(
        file.sensor_info(Some(&with(sound.clone(), &[(1, 0)]))),
        3,
        "no width",
    );
    has_no_raw_data(
        file.sensor_info(Some(&with(sound, &[(0, 2)]))),
        3,
        "another length",
    );
    // The size that Exif gives does not stand in.
    let exif = file.exif;
    file.sensor_info(Some(&sensor_info(RAW_SIZE, BORDERS)));
    file.tiff.remove(exif, MAKER_NOTE);
    has_no_raw_data(&file, 3, "no MakerNote");
}

#[test]
fn a_makernote_that_a_cap_left_out_says_so_of_the_raw_data() {
    let mut file = cr2();
    for tag in 0x5000..0x5020 {
        file.tiff.short(file.makernote, tag, &[0]);
    }
    let bytes = file.bytes();
    let kind = |cap| {
        let limits = Limits::default().with_max_ifd_entries(cap);
        let opened = Options::new()
            .with_limits(limits)
            .from_bytes(&bytes)
            .unwrap();
        assert_eq!(opened.previews().len(), 3);
        opened.read_raw_image().map_err(|error| error.kind()).err()
    };
    assert_eq!(kind(30), Some(ErrorKind::LimitExceeded));
    // Under a cap that the MakerNote keeps, its raw data is read.
    assert_eq!(kind(60), None);
}

#[test]
fn a_cap_on_a_directory_that_raw_data_does_not_need_is_not_blamed() {
    // The header leads nowhere, and a cap leaves the Interoperability directory out.
    let mut file = cr2();
    file.tiff.after_header(&[&MARK[..], &[0; 4]].concat(), None);
    for tag in 0x5000..0x5020 {
        file.tiff.short(file.interop, tag, &[0]);
    }
    let limits = Limits::default().with_max_ifd_entries(30);
    let bytes = file.bytes();
    let opened = Options::new()
        .with_limits(limits)
        .from_bytes(&bytes)
        .unwrap();
    let [skipped] = opened.entries().skipped_directories() else {
        panic!("one directory is left out");
    };
    assert_eq!(skipped.kind(), ErrorKind::LimitExceeded);
    let error = opened.read_raw_image().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Malformed, "{error}");
}

#[test]
fn borders_outside_the_raw_data_leave_the_image_its_size() {
    let mut file = cr2();
    file.sensor_info(Some(&sensor_info(RAW_SIZE, [4, 2, 24, 13])));
    let opened = opened(&file);
    assert_eq!(opened.metadata().raw_size(), Some(size_of(RAW_SIZE)));
    assert_eq!(opened.metadata().image_size(), Some(size_of(RAW_SIZE)));
}

#[test]
fn raw_data_that_is_no_lossless_jpeg_has_no_depth_and_no_compression() {
    let of = |bytes: Vec<u8>| {
        let opened = opened(cr2().raw_strips(&[&bytes]));
        // The directory and the size are sound, so the frame is listed.
        assert_eq!(opened.raw_frames().len(), 1);
        assert_eq!(opened.previews().len(), 3);
        let settings = opened.metadata().camera_settings();
        (settings.raw_bit_depth(), settings.raw_compression())
    };
    // The standard allows 2 to 16 bits.
    for bits in [0, 1, 2, 12, 15, 16, 17, 255] {
        let mut bytes = stream(RAW_SIZE, BITS);
        let header = bytes.windows(2).position(|at| at == [0xFF, 0xC3]).unwrap();
        assert_eq!(bytes[header + 4], BITS);
        bytes[header + 4] = bits;
        let sound = (2..=16).contains(&bits);
        let compression = sound.then_some(RawCompression::Lossless);
        assert_eq!(
            of(bytes),
            (sound.then_some(bits.into()), compression),
            "{bits}"
        );
    }
    assert_eq!(of(stub((640, 480))), (None, None));
    assert_eq!(of(vec![0; 64]), (None, None));
}

/// The raw frames that `file` lists, each by its size and its directory.
fn frames(file: &Cr2File) -> Vec<(Size, Option<Directory>)> {
    let opened = opened(file);
    let frames = opened.raw_frames().iter();
    frames
        .map(|frame| (frame.size(), frame.directory()))
        .collect()
}

#[test]
fn a_raw_directory_after_the_first_is_a_second_frame_when_it_gives_a_size() {
    let alone = opened(&cr2());
    let first = (size_of(RAW_SIZE), Some(Directory::Ifd(3)));
    for size in [None, Some((0, 16)), Some(RAW_SIZE), Some((400, 300))] {
        let mut file = cr2();
        file.second_raw(size);
        let sound = size.filter(|&(width, _)| width > 0);
        let second = sound.map(|size| (size_of(size), Some(Directory::Ifd(4))));
        let expected: Vec<_> = [first].into_iter().chain(second).collect();
        assert_eq!(frames(&file), expected, "{size:?}");
        // Nothing else of the file changes.
        let opened = opened(&file);
        assert!(opened.entries().directories().contains(&Directory::Ifd(4)));
        assert_eq!(opened.metadata(), alone.metadata(), "{size:?}");
        assert_eq!(opened.previews().len(), 3, "{size:?}");
        assert_eq!(
            opened.read_raw_image().unwrap(),
            alone.read_raw_image().unwrap(),
            "{size:?}"
        );
    }
}

#[test]
fn a_directory_without_one_of_the_two_raw_tags_is_no_second_frame() {
    for tag in [RAW_MARK, PATTERN] {
        let mut file = cr2();
        let second = file.second_raw(Some(RAW_SIZE));
        file.tiff.remove(second, tag);
        assert_eq!(frames(&file).len(), 1, "{tag:#06x}");
    }
}

#[test]
fn only_the_directory_right_after_the_first_is_a_second_frame() {
    // Three directories of raw data: the third is no frame.
    let mut file = cr2();
    let second = file.second_raw(Some(RAW_SIZE));
    let third = file.second_raw(Some(RAW_SIZE));
    file.tiff
        .next(file.chain[3], Some(second))
        .next(second, Some(third));
    let directories = |file: &Cr2File| -> Vec<_> {
        let frames = frames(file).into_iter();
        frames.map(|(_, directory)| directory.unwrap()).collect()
    };
    assert_eq!(directories(&file), [Directory::Ifd(3), Directory::Ifd(4)]);
    // Nor is it in place of a second one that is no directory of raw data.
    file.tiff.remove(second, RAW_MARK);
    assert_eq!(directories(&file), [Directory::Ifd(3)]);
}

#[test]
fn a_second_raw_directory_without_a_first_is_no_frame() {
    let mut file = cr2();
    file.second_raw(Some(RAW_SIZE));
    file.sensor_info(None);
    has_no_raw_data(&file, 3, "no SensorInfo");
}

#[test]
fn dual_pixel_raw_that_was_on_lists_no_second_frame_by_itself() {
    let opened = opened(&cr2_file(rf));
    assert_eq!(
        opened.metadata().camera_settings().dual_pixel_raw(),
        Some(true)
    );
    assert_eq!(opened.raw_frames().len(), 1);
}

#[test]
fn every_cr2_sample_opens_with_its_previews() {
    check_every(
        SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Cr2, Folder::Samples),
    );
}

#[test]
fn every_cr2_sample_gives_its_metadata() {
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Cr2, Folder::Samples),
    );
}

/// One of the sixteen has the crop of an aspect ratio. The size of its picture is that of
/// the whole.
#[test]
fn every_cr2_sample_gives_the_crop_of_its_aspect_ratio() {
    check_aspect_crops(METADATA, ASPECT_CROPS);
}

#[test]
fn every_cr2_samples_raw_data_decodes_or_is_refused_by_name() {
    for second in SECOND_FRAMES {
        assert!(RAW.iter().any(|row| row.file == second.file));
    }
    check_every(
        RAW,
        |expected| expected.file,
        |expected| {
            let mut second = SECOND_FRAMES.iter();
            let second = second.find(|second| second.file == expected.file);
            check_raw_frames(expected, second.map(|second| &second.raw));
        },
    );
}

#[test]
fn every_cr2_samples_entries_are_its_directories_with_their_counts() {
    check_every(ENTRIES, |expected| expected.file, check_entries);
}

#[test]
fn the_sample_list_and_every_table_name_the_same_cr2_files() {
    // The list is compiled in, so this runs without any download.
    let normal =
        |files: Vec<&'static str>| files.into_iter().map(|file| (file, "normal")).collect();
    check_tables(
        "cr2",
        &[
            (
                "previews",
                normal(SAMPLES.iter().map(|row| row.file).collect()),
            ),
            (
                "metadata",
                normal(METADATA.iter().map(|row| row.file).collect()),
            ),
            ("raw data", normal(RAW.iter().map(|row| row.file).collect())),
            (
                "entries",
                normal(ENTRIES.iter().map(|row| row.file).collect()),
            ),
        ],
    );
}
