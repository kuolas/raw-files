// SPDX-License-Identifier: GPL-3.0-or-later

use super::testing::{
    AREA_7M4, Tags, exif_settings, focus_7m4, focus_file, settings_tags, tags_7m4_with,
    with_settings_tags,
};
use super::*;
use crate::formats::makernote::Reader;
use crate::formats::testing::Src;
use crate::metadata::camera::Camera;
use crate::metadata::camera_settings::image_quality::RawCompression;
use crate::metadata::camera_settings::noise_reduction::HighIsoNoiseReduction;
use crate::metadata::focus::FocusOrigin;
use crate::tiff_builder::{IfdId, ORDERS, Order, TiffBuilder};

#[test]
fn metadata_gives_the_makernotes_settings_and_focus_point() {
    // The ILCE-7M4's focus tags beside the settings tags, read into
    // metadata whose other values stay as the standard tags gave them.
    // The settings tags hold the FocusMode, so the focus tags hold
    // none; the Model gives the family that names the AF-area mode.
    for order in ORDERS {
        let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
            tags_7m4_with(builder, ifd, order, None, AREA_7M4);
            settings_tags(builder, ifd);
        });
        let standard = Metadata::default()
            .with_camera(
                Camera::default()
                    .with_recorded_make("SONY")
                    .with_recorded_model("ILCE-7M4"),
            )
            .with_camera_settings(exif_settings());
        let read = |src: &mut Src, picture| {
            let standard = Standard {
                metadata: standard.clone(),
                ..Standard::default()
            };
            makernote
                .metadata(src, standard, picture, Cipher::Sony)
                .unwrap()
        };
        let found = read(&mut src, Picture::Raw);
        // The same for a JPEG's picture, but for the high ISO noise
        // reduction's 0, which a JPEG gives as off and a raw file as
        // none.
        let jpeg_settings = found
            .camera_settings()
            .clone()
            .with_high_iso_noise_reduction(HighIsoNoiseReduction::Off);
        assert_eq!(
            read(&mut src, Picture::Rendered),
            found.clone().with_camera_settings(jpeg_settings),
            "{order:?}"
        );
        let expected = standard
            .with_camera_settings(with_settings_tags(exif_settings()))
            .with_focus_points(FocusPoints::from(focus_7m4()));
        assert_eq!(found, expected, "{order:?}");
        // The point as a list of one, its primary, recorded.
        let points = found.focus_points().expect("a list");
        assert_eq!(points.points().len(), 1, "{order:?}");
        assert_eq!(
            points.primary(),
            points.points().first().copied(),
            "{order:?}"
        );
        assert_eq!(points.primary().unwrap().number(), None, "{order:?}");
        assert_eq!(points.origin(), FocusOrigin::Recorded, "{order:?}");
        assert_eq!(
            found.focus_points().and_then(FocusPoints::primary_focus),
            Some(focus_7m4()),
            "{order:?}"
        );
    }
}

/// The picture's place in a burst that [`MakerNote::metadata`] gives
/// for a Sony file in byte order `order` whose MakerNote holds what
/// `tags` adds.
fn sequence_number_of(order: Order, tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<u32> {
    let (mut src, makernote) = focus_file(order, b"", tags);
    makernote
        .metadata(&mut src, Standard::default(), Picture::Raw, Cipher::Sony)
        .unwrap()
        .camera_state()
        .sequence_number()
}

#[test]
fn the_sequence_number_gives_the_frame_and_none_for_a_picture_alone() {
    // A frame of a burst or bracket, as recorded; a picture taken
    // alone; "n/a".
    let cases = [
        (1, Some(1)),
        (3, Some(3)),
        (154, Some(154)),
        (65_534, Some(65_534)),
        (0, None),
        (65_535, None),
    ];
    for order in ORDERS {
        for (stored, expected) in cases {
            let number = sequence_number_of(order, |builder, ifd| {
                builder.short(ifd, SEQUENCE_NUMBER, &[stored]);
            });
            assert_eq!(number, expected, "{order:?}, {stored}");
        }
        // A file that records no SequenceNumber, in continuous
        // release.
        let number = sequence_number_of(order, |builder, ifd| {
            builder.short(ifd, RELEASE_MODE, &[2]);
        });
        assert_eq!(number, None, "{order:?}");
    }
}

#[test]
fn a_sequence_number_of_another_shape_gives_none() {
    for order in ORDERS {
        for (what, tags) in [
            (
                "a LONG",
                &(|builder: &mut TiffBuilder, ifd| {
                    builder.long(ifd, SEQUENCE_NUMBER, &[2]);
                }) as Tags,
            ),
            ("a BYTE", &|builder, ifd| {
                builder.byte(ifd, SEQUENCE_NUMBER, &[2]);
            }),
            ("two SHORTs", &|builder, ifd| {
                builder.short(ifd, SEQUENCE_NUMBER, &[2, 2]);
            }),
        ] {
            assert_eq!(sequence_number_of(order, tags), None, "{order:?}, {what}");
        }
    }
}

#[test]
fn a_converted_files_codes_mean_what_they_mean_in_a_raw_file() {
    for order in ORDERS {
        let read = |picture| {
            // Quality 2 is a JPEG's step, fine, and no raw file's. 0 is off as a
            // JPEG's noise reduction, and says nothing in a raw file.
            let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
                builder
                    .long(ifd, QUALITY, &[2])
                    .short(ifd, HIGH_ISO_NOISE_REDUCTION, &[0]);
            });
            // Lossy JPEG under 7, which in Sony's own files is lossless.
            let mut standard = Standard::default();
            standard.metadata.camera_settings.raw_compression = Some(RawCompression::Lossy);
            standard.raw_storage.compression = Some(7);
            let metadata = makernote.metadata(&mut src, standard, picture, Cipher::Sony);
            metadata.unwrap().camera_settings
        };
        let converted = read(Picture::Converted);
        assert_eq!(converted.jpeg_quality, None, "{order:?}");
        assert_eq!(converted.high_iso_noise_reduction, None, "{order:?}");
        assert_eq!(converted.raw_compression, Some(RawCompression::Lossy));
        // The controls: what the same tags give in the other two kinds of file.
        let raw = read(Picture::Raw);
        assert_eq!(raw.jpeg_quality, None, "{order:?}");
        assert_eq!(raw.raw_compression, Some(RawCompression::Lossless));
        let rendered = read(Picture::Rendered);
        assert!(rendered.jpeg_quality.is_some(), "{order:?}");
        assert!(rendered.high_iso_noise_reduction.is_some(), "{order:?}");
    }
}
