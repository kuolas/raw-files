// SPDX-License-Identifier: GPL-3.0-or-later

//! What a DNG made from a NEF or an ARW gives of the camera's MakerNote, which
//! Adobe's converters keep in the DNG's private data: the values the original file
//! gave, and its entries. The files are built in code around the MakerNote of a
//! built raw file, or of one of my Nikon files in `tests/fixtures/`, and one is my own,
//! converted from an ILCE-7M2's ARW.

mod support;

use raw_files::{
    CameraFile, Directory, ErrorKind, FocusMode, Format, Limits, LongExposureNoiseReduction,
    Metadata, Options, PictureStyle, RawCompression, ReleaseMode, Size,
};
use support::arw::arw4_file;
use support::dng::{adobe_private_data, converted_file};
use support::fixtures::{
    D600_FRAME_4, ILCE_7M2_CONVERTED, Z9_1X1, Z9_DX, Z9_PINPOINT, d600_frame, fixture, read_fixture,
};
use support::nef::{z9_file, z9_file_with};
use support::tiff_builder::{ORDERS, Order};

/// The tag of the private data.
const PRIVATE_DATA: u16 = 0xC634;

/// The built raw files: a Z 9's, its MakerNote in the file's byte order and in the
/// other, and a Sony's, whose MakerNote's offsets count from the start of the file.
fn originals() -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for order in ORDERS {
        for makernote in ORDERS {
            let bytes = z9_file_with(order, 1, makernote).0.bytes;
            files.push((format!("Z 9 {order:?} {makernote:?}"), bytes));
        }
        files.push((format!("Sony {order:?}"), arw4_file(order, 1).0.bytes));
    }
    files
}

/// The committed Nikon files, by name: a Z 9's in two crop modes and in none, and a
/// D600's, whose points its body's table places.
fn fixtures() -> Vec<(String, Vec<u8>)> {
    [
        Z9_DX.to_owned(),
        Z9_1X1.to_owned(),
        Z9_PINPOINT.to_owned(),
        d600_frame(1),
        D600_FRAME_4.to_owned(),
        d600_frame(20),
    ]
    .map(|name| {
        let bytes = read_fixture(&name);
        (name, bytes)
    })
    .to_vec()
}

/// What only the MakerNote records, of what the reader gives. Left out are:
///
/// - the white balance's mode, since Exif's tag may give it;
/// - the compression, which is the DNG's own;
/// - the diffraction compensation, which is found by the firmware in Software. A
///   converter overwrites it. No file here has menu settings found that way.
fn of_the_makernote(metadata: &Metadata) -> String {
    let settings = metadata.camera_settings();
    format!(
        "{:?}",
        (
            metadata.focus_points(),
            metadata.placed_focus_layout(),
            metadata.camera_state(),
            metadata.lens().identifier(),
            metadata.lens().firmware(),
            metadata.menu_settings(),
            (
                settings.white_balance().color_temperature(),
                settings.white_balance().fine_tune(),
                settings.focus_mode(),
                settings.focus_area_mode(),
                settings.image_area(),
                settings.raw_image_size(),
                settings.jpeg_quality(),
                settings.jpeg_compression(),
                settings.high_iso_noise_reduction(),
                settings.stabilization(),
                settings.release_mode(),
            ),
        )
    )
}

#[test]
fn a_converted_file_gives_what_the_original_gave() {
    let mut with_points = 0;
    for (name, original) in originals().into_iter().chain(fixtures()) {
        let from = CameraFile::from_bytes(&original).unwrap();
        for order in ORDERS {
            let bytes = converted_file(order, &original, |builder, _, raw| {
                // The converter crops a D600's picture, whose NEF records no crop.
                if name.starts_with("nikon-d600") {
                    builder.remove(raw, 0xC620).long(raw, 0xC620, &[6016, 4016]);
                }
            });
            let file = CameraFile::from_bytes(&bytes).unwrap();
            assert_eq!(
                of_the_makernote(file.metadata()),
                of_the_makernote(from.metadata()),
                "{name} {order:?}"
            );
            assert!(file.metadata().camera_settings().focus_mode().is_some());
            with_points += usize::from(file.metadata().focus_points().is_some());
        }
    }
    // Every one of the twelve files gives its point, in both byte orders.
    assert_eq!(with_points, 24);
}

#[test]
fn a_converted_file_lists_the_makernotes_entries_with_their_values() {
    for (name, original) in originals().into_iter().chain(fixtures()) {
        let from = CameraFile::from_bytes(&original).unwrap();
        let bytes = converted_file(Order::Little, &original, |_, _, _| {});
        let file = CameraFile::from_bytes(&bytes).unwrap();
        for directory in [Directory::MakerNote, Directory::MakerNoteSub(0x0011)] {
            let given = file.entries().in_directory(directory).to_vec();
            let expected = from.entries().in_directory(directory).to_vec();
            assert_eq!(given.len(), expected.len(), "{name} {directory}");
            for (given, expected) in given.iter().zip(&expected) {
                assert_eq!(given.tag(), expected.tag(), "{name}");
                assert_eq!(
                    file.read_value(given).unwrap(),
                    from.read_value(expected).unwrap(),
                    "{name} {:#06x}",
                    given.tag()
                );
            }
        }
        assert!(!file.entries().in_directory(Directory::MakerNote).is_empty());
        assert!(file.entries().skipped_directories().is_empty(), "{name}");
    }
}

#[test]
fn the_size_and_the_compression_are_the_dngs_own() {
    let original = z9_file(Order::Little, 1).bytes;
    let from = CameraFile::from_bytes(&original).unwrap();
    let picture = from.metadata().image_size().unwrap();
    assert_ne!(from.metadata().raw_size(), Some(picture), "CropArea");
    // Without a crop of the DNG's own, the picture is the raw data, whatever
    // CropArea says.
    let bytes = converted_file(Order::Little, &original, |builder, _, raw| {
        builder.remove(raw, 0xC61F).remove(raw, 0xC620);
    });
    let file = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(file.metadata().image_size(), from.metadata().raw_size());
    let settings = file.metadata().camera_settings();
    assert_eq!(settings.raw_compression(), Some(RawCompression::Lossless));
    assert_eq!(settings.raw_bit_depth(), Some(16));
}

#[test]
fn a_focus_point_is_given_only_where_its_frame_fits_the_picture() {
    for original in [
        z9_file(Order::Little, 1).bytes,
        arw4_file(Order::Little, 1).0.bytes,
    ] {
        let whole = CameraFile::from_bytes(&original).unwrap();
        let Size { width, height } = whole.metadata().image_size().unwrap();
        for (size, fits) in [
            ([width, height], true),
            ([width / 2, height / 2], true),
            ([width, height / 2], false),
            ([height, width], false),
        ] {
            let bytes = converted_file(Order::Little, &original, |builder, _, raw| {
                builder.remove(raw, 0xC620).long(raw, 0xC620, &size);
                if !fits {
                    // Room for the tall crop, which else would not be read.
                    builder
                        .remove(raw, 0x0101)
                        .long(raw, 0x0101, &[width.max(height) + 100]);
                }
            });
            let file = CameraFile::from_bytes(&bytes).unwrap();
            assert_eq!(
                file.metadata().image_size(),
                Some(Size {
                    width: size[0],
                    height: size[1]
                })
            );
            assert_eq!(file.metadata().focus_points().is_some(), fits, "{size:?}");
            // The rest of the MakerNote is read all the same.
            assert!(file.metadata().camera_settings().focus_mode().is_some());
        }
    }
}

#[test]
fn private_data_of_no_use_costs_the_makernote_alone() {
    let original = z9_file(Order::Little, 1).bytes;
    let garbage = adobe_private_data(Order::Little, 0, b"Nikon\0\x02\x10\0\0II*\0");
    for (make, private) in [
        (None, &b"Adobe\0MakN\xFF\xFF\xFF\xFFII"[..]),
        (None, b"PENTAX \0"),
        (None, &garbage),
        // Another maker's camera: its MakerNote is not read.
        (Some("FUJIFILM"), &[]),
    ] {
        let bytes = converted_file(Order::Little, &original, |builder, ifd0, _| {
            match make {
                Some(make) => builder.remove(ifd0, 0x010F).ascii(ifd0, 0x010F, make),
                None => builder
                    .remove(ifd0, PRIVATE_DATA)
                    .byte(ifd0, PRIVATE_DATA, private),
            };
        });
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let settings = file.metadata().camera_settings();
        assert_eq!(settings.focus_mode(), None, "{private:?}");
        assert_eq!(settings.raw_compression(), Some(RawCompression::Lossless));
        assert!(file.entries().in_directory(Directory::MakerNote).is_empty());
        assert!(file.entries().skipped_directories().is_empty());
    }
}

#[test]
fn a_makernote_past_a_limit_is_listed_as_skipped_under_ifd0() {
    // IFD0 and the raw data's directory hold fewer entries than this MakerNote.
    let (_, nef) = fixtures().remove(0);
    let original = CameraFile::from_bytes(&nef).unwrap();
    let count = original.entries().in_directory(Directory::MakerNote).len();
    let limits = Limits::default().with_max_ifd_entries(u32::try_from(count).unwrap() - 1);
    let bytes = converted_file(Order::Little, &nef, |_, _, _| {});
    let file = Options::new()
        .with_limits(limits)
        .from_bytes(&bytes)
        .unwrap();
    let [skipped] = file.entries().skipped_directories() else {
        panic!("one directory left out");
    };
    assert_eq!(skipped.parent(), Directory::Ifd(0));
    assert_eq!(skipped.tag(), Some(PRIVATE_DATA));
    assert_eq!(skipped.kind(), ErrorKind::LimitExceeded);
    assert_eq!(file.metadata().camera_settings().focus_mode(), None);
}

#[test]
fn the_makernotes_preview_is_one_of_the_dngs() {
    let mut given = 0;
    for (name, original) in originals().into_iter().chain(fixtures()) {
        let from = CameraFile::from_bytes(&original).unwrap();
        let note = from.entries().entry(Directory::Exif, 0x927C).unwrap();
        let note = note.byte_range().unwrap();
        let inside: Vec<_> = from
            .previews()
            .iter()
            .filter(|preview| note.contains(&preview.byte_range().start))
            .collect();
        let bytes = converted_file(Order::Little, &original, |_, _, _| {});
        let file = CameraFile::from_bytes(&bytes).unwrap();
        // The built DNG declares no preview of its own.
        assert_eq!(file.previews().len(), inside.len(), "{name}");
        for (preview, expected) in file.previews().iter().zip(inside) {
            assert_eq!(preview.size(), expected.size(), "{name}");
            assert_eq!(
                file.read_preview(preview).unwrap(),
                from.read_preview(expected).unwrap(),
                "{name}"
            );
            given += 1;
        }
    }
    assert!(given >= 6, "{given}");
}

#[test]
fn my_converted_sony_file_gives_its_makernotes_values() {
    // The camera's own MakerNote, whose offsets count from the start of the ARW it
    // was in. The values are ExifTool's.
    let file = CameraFile::open(fixture(ILCE_7M2_CONVERTED)).unwrap();
    assert_eq!(file.format(), Format::Dng);
    let metadata = file.metadata();
    assert_eq!(metadata.camera().recorded_model(), Some("ILCE-7M2"));
    assert_eq!(metadata.camera().serial_number(), None);
    let settings = metadata.camera_settings();
    // From values that lie at an offset.
    assert_eq!(
        settings.picture_style().and_then(PictureStyle::name),
        Some("Vivid")
    );
    assert!(settings.white_balance().fine_tune().is_some());
    // From values that their entries hold.
    assert_eq!(settings.focus_mode(), Some(FocusMode::Single));
    assert_eq!(
        settings.long_exposure_noise_reduction(),
        Some(LongExposureNoiseReduction::On)
    );
    assert_eq!(settings.release_mode(), Some(ReleaseMode::Single));
    // This body records no place it focused on.
    assert!(metadata.focus_points().is_none());
    let entries = file.entries();
    assert_eq!(entries.in_directory(Directory::MakerNote).len(), 94);
    assert_eq!(entries.skipped_entries(Directory::MakerNote), 0);
    // A record that Sony enciphers is read back, as in the ARW.
    let record = entries.entry(Directory::MakerNote, 0x9050).unwrap();
    assert!(file.read_deciphered_value(&record).unwrap().is_some());
}

#[test]
fn a_layout_is_placed_only_where_its_frame_fits_the_picture() {
    let original = read_fixture(D600_FRAME_4);
    for (size, fits) in [([6016, 4016], true), ([4016, 4016], false)] {
        let bytes = converted_file(Order::Little, &original, |builder, _, raw| {
            builder.remove(raw, 0xC620).long(raw, 0xC620, &size);
        });
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let metadata = file.metadata();
        assert_eq!(metadata.placed_focus_layout().is_some(), fits, "{size:?}");
        assert_eq!(metadata.focus_points().is_some(), fits, "{size:?}");
        // The body's own layout needs no picture.
        assert!(metadata.focus_layout().is_some());
    }
}

#[test]
fn a_crops_point_does_not_need_the_border_the_converter_cut() {
    // CropArea lies in the NEF's raw data, whose border a converter may leave out:
    // here the DNG's raw data is the picture alone.
    for name in [Z9_DX, Z9_1X1] {
        let original = read_fixture(name);
        let from = CameraFile::from_bytes(&original).unwrap();
        let picture = from.metadata().image_size().unwrap();
        let bytes = converted_file(Order::Little, &original, |builder, _, raw| {
            builder
                .remove(raw, 0x0100)
                .long(raw, 0x0100, &[picture.width])
                .remove(raw, 0x0101)
                .long(raw, 0x0101, &[picture.height]);
        });
        let file = CameraFile::from_bytes(&bytes).unwrap();
        assert_eq!(file.metadata().raw_size(), Some(picture), "{name}");
        assert!(file.metadata().focus_points().is_some(), "{name}");
        assert_eq!(
            file.metadata().focus_points(),
            from.metadata().focus_points(),
            "{name}"
        );
    }
}

#[test]
fn a_file_without_a_picture_size_gives_no_point_and_no_placed_layout() {
    for name in [Z9_PINPOINT, D600_FRAME_4] {
        let bytes = converted_file(Order::Little, &read_fixture(name), |builder, _, raw| {
            builder.remove(raw, 0x0100);
        });
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let metadata = file.metadata();
        assert_eq!(metadata.image_size(), None, "{name}");
        assert!(metadata.focus_points().is_none(), "{name}");
        assert!(metadata.placed_focus_layout().is_none(), "{name}");
        // The rest of the MakerNote is read all the same.
        assert!(metadata.camera_settings().focus_mode().is_some(), "{name}");
    }
}
