// SPDX-License-Identifier: GPL-3.0-or-later

use super::testing::{
    EXIF_EXPOSURE, EXIF_SETTINGS, EXIF_TEXT, IFD0_TEXT, In, Z9_LENS_SPECIFICATION, metadata_of,
    read_bytes, standard_of, too_long, too_long_of, with_text, z9_bytes_except, z9_camera,
    z9_except, z9_expected, z9_expected_with, z9_expected_with_lens, z9_exposure, z9_file,
    z9_lens_with, z9_time,
};
use super::*;
// The fixtures name each tag by its number, as a file stores it; the
// reader above names it by its rule.
use crate::containers::tiff::tags::*;
use crate::containers::tiff::{Block, walk};
use crate::error::ErrorKind;
use crate::formats::testing;
use crate::limits::Limits;
use crate::metadata::authorship::Authorship;
use crate::metadata::camera_settings::exposure_control::{ExposureProgram, MeteringMode};
use crate::metadata::camera_settings::flash::Flash;
use crate::metadata::camera_settings::white_balance::WhiteBalanceMode;
use crate::orientation::Orientation;
use crate::testing::{FAR, FailsFar, fraction, signed_fraction, size};
use crate::tiff_builder::{
    ASCII, IfdId, LONG, Order, RATIONAL, RawValue, SHORT, TiffBuilder, UNDEFINED, UTF8,
};
use std::io::Cursor;

/// The make read from a file whose IFD0's Make is `make`, as ASCII with
/// the NUL the builder adds.
fn make(make: &str) -> Option<String> {
    let (mut src, tree) = testing::file(|builder, ifd| {
        builder.ascii(ifd, MAKE, make);
    });
    read(&mut src, &tree).unwrap().metadata.camera.recorded_make
}

#[test]
fn the_z9_file_gives_every_value_it_records() {
    let metadata = z9_file();
    assert_eq!(metadata, z9_expected());
    assert_eq!(metadata.software(), Some("Ver.01.00"));
    let time = metadata.capture_time().unwrap();
    assert_eq!(time.to_string(), "2022-02-05T13:46:41.85-05:00");
    assert_eq!(time.offset_minutes(), Some(-300));
    assert_eq!(time.nanosecond(), 850_000_000);
    let exposure = metadata.exposure();
    assert_eq!(exposure.iso(), Some(64));
    assert_eq!(exposure.exposure_time(), Some(fraction(10, 3200)));
    assert_eq!(exposure.f_number(), Some(fraction(900, 100)));
    assert_eq!(exposure.focal_length(), Some(fraction(180, 10)));
    assert_eq!(exposure.focal_length_in_35mm_film(), Some(18));
    assert_eq!(exposure.exposure_bias(), Some(signed_fraction(0, 6)));
    let settings = metadata.camera_settings();
    assert_eq!(settings.exposure_program(), Some(ExposureProgram::Program));
    assert_eq!(settings.metering_mode(), Some(MeteringMode::CenterWeighted));
    assert_eq!(settings.flash(), Some(Flash::not_fired()));
    assert_eq!(
        settings.white_balance().mode(),
        Some(WhiteBalanceMode::Auto)
    );
    // No ColorSpace, and what only a MakerNote records is not read.
    assert_eq!(settings.color_space(), None);
    assert_eq!(settings.white_balance().color_temperature(), None);
    assert_eq!(settings.shutter(), None);
    let lens = metadata.lens();
    assert_eq!(lens.recorded_make(), Some("NIKON"));
    // Read whole, without the NULs that pad it, nor the spaces that pad
    // the serial number.
    assert_eq!(lens.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
    assert_eq!(lens.serial_number(), Some("12345678"));
    assert_eq!(lens.min_focal_length(), Some(fraction(140, 10)));
    assert_eq!(lens.max_focal_length(), Some(fraction(300, 10)));
    assert_eq!(
        lens.f_number_at_min_focal_length(),
        Some(fraction(400, 100))
    );
    assert_eq!(
        lens.f_number_at_max_focal_length(),
        Some(fraction(400, 100))
    );
    // This file holds no IFD of raw data, so it has no sizes; the
    // tests of the sizes build files that do.
    assert_eq!(metadata.raw_size(), None);
    assert_eq!(metadata.image_size(), None);
}

#[test]
fn a_make_padded_with_spaces_is_trimmed() {
    // The DSLR-A100's: `SONY` and eleven spaces.
    assert_eq!(make("SONY           ").as_deref(), Some("SONY"));
    assert_eq!(
        make("  NIKON CORPORATION ").as_deref(),
        Some("NIKON CORPORATION")
    );
}

#[test]
fn only_spaces_are_padding() {
    // A tab or a line break is not padding, at an end or inside.
    assert_eq!(make(" \tSONY\r\n ").as_deref(), Some("\tSONY\r\n"));
}

#[test]
fn spaces_inside_a_make_are_kept() {
    assert_eq!(
        make("NIKON  CORPORATION").as_deref(),
        Some("NIKON  CORPORATION")
    );
}

#[test]
fn a_make_is_cut_at_its_first_nul() {
    // A space, then a NUL, then bytes past it, then the builder's NUL.
    assert_eq!(make("SONY \0rest of the value").as_deref(), Some("SONY"));
}

#[test]
fn a_make_of_nul_bytes_or_spaces_only_is_none() {
    assert_eq!(make("\0\0\0"), None);
    assert_eq!(make("    "), None);
    assert_eq!(make(""), None);
}

/// The metadata of the Z 9 file with IFD0's Software `software`, as
/// ASCII with the NUL the builder adds, in place of its own.
fn z9_with_software(software: &str) -> Metadata {
    z9_except(SOFTWARE, |builder, ifd0, _| {
        builder.ascii(ifd0, SOFTWARE, software);
    })
}

#[test]
fn a_software_is_read_as_text_trimmed_of_its_padding() {
    // The Nikon DSLRs' trailing space, as the D300's `Ver.1.10 ` on the
    // public sample 928.
    assert_eq!(
        z9_with_software("Ver.1.10 "),
        Metadata {
            software: Some("Ver.1.10".to_owned()),
            ..z9_expected()
        }
    );
    // The two spaces inside the Coolpix P7800's are kept.
    assert_eq!(
        z9_with_software("COOLPIX P7800  V1.0").software(),
        Some("COOLPIX P7800  V1.0")
    );
}

#[test]
fn a_software_of_nul_bytes_or_spaces_only_is_none() {
    for software in ["\0\0\0", "    ", ""] {
        assert_eq!(
            z9_with_software(software),
            Metadata {
                software: None,
                ..z9_expected()
            },
            "{software:?}"
        );
    }
}

#[test]
fn the_software_is_read_from_ifd0_alone() {
    // A Software in the Exif IFD, where it does not belong, is not read.
    let metadata = z9_except(SOFTWARE, |builder, _, exif| {
        builder.ascii(exif, SOFTWARE, "Ver.01.00");
    });
    assert_eq!(
        metadata,
        Metadata {
            software: None,
            ..z9_expected()
        }
    );
}

#[test]
fn a_model_of_256_bytes_is_refused_and_one_of_255_kept() {
    let model = |len: usize| {
        z9_except(MODEL, |builder, ifd0, _| {
            builder.ascii(ifd0, MODEL, &"M".repeat(len));
        })
    };
    assert_eq!(model(255).camera.recorded_model, Some("M".repeat(255)));
    // Too long, and costs only the model.
    assert_eq!(
        model(256),
        Metadata {
            camera: Camera {
                recorded_model: None,
                ..z9_camera()
            },
            ..z9_expected()
        }
    );
}

#[test]
fn the_length_limit_counts_the_padding() {
    // 256 bytes, which trimming would make 4.
    let padded = format!("SONY{}", " ".repeat(252));
    assert_eq!(make(&padded), None);
}

/// The make of a little-endian file whose IFD0's Make is `bytes`, of
/// type ASCII, stored at offset 4096.
fn make_bytes(bytes: &[u8]) -> Option<String> {
    let (mut src, tree) = testing::file(|builder, ifd| {
        builder.blob_at(4096, bytes);
        let count = u32::try_from(bytes.len()).unwrap();
        builder.raw(ifd, MAKE, ASCII, count, RawValue::Offset(4096));
    });
    read(&mut src, &tree).unwrap().metadata.camera.recorded_make
}

/// Reads a text of the metadata, for the tests that check each text by
/// the same rule.
type GetText = fn(&Metadata) -> Option<&str>;

/// The texts that Exif 3.1 gives as "ASCII or UTF-8" and the reader
/// holds to 255 bytes, each with its tag, where it is read from and
/// what reads it back. The description, of either type too, is free
/// text, and is checked beside them where the rules agree.
const ASCII_OR_UTF8_TEXTS: [(u16, In, GetText); 11] = [
    (MAKE, In::Ifd0, |m| m.camera().recorded_make()),
    (MODEL, In::Ifd0, |m| m.camera().recorded_model()),
    (SOFTWARE, In::Ifd0, |m| m.software()),
    (LENS_MAKE, In::Exif, |m| m.lens().recorded_make()),
    (LENS_MODEL, In::Exif, |m| m.lens().recorded_model()),
    (ARTIST, In::Ifd0, |m| m.authorship().artist()),
    (COPYRIGHT, In::Ifd0, |m| m.authorship().copyright()),
    (PHOTOGRAPHER, In::Exif, |m| m.authorship().photographer()),
    (IMAGE_EDITOR, In::Exif, |m| m.authorship().editor()),
    (IMAGE_TITLE, In::Exif, |m| m.authorship().title()),
    (CAMERA_OWNER_NAME, In::Exif, |m| m.camera().owner_name()),
];

/// The description, with its tag, where it is read from and what
/// reads it back, as [`ASCII_OR_UTF8_TEXTS`] lists the others.
const DESCRIPTION: (u16, In, GetText) = (IMAGE_DESCRIPTION, In::Ifd0, |m| {
    m.authorship().description()
});

/// The texts Exif 3.1 gives as ASCII alone that the reader reads from
/// the standard tags, each with its tag and what reads it back: the
/// serial numbers. The capture time, ASCII alone too, is checked on its
/// own.
const ASCII_ONLY_TEXTS: [(u16, GetText); 2] = [
    (BODY_SERIAL_NUMBER, |m| m.camera().serial_number()),
    (LENS_SERIAL_NUMBER, |m| m.lens().serial_number()),
];

#[test]
fn a_text_exif_gives_as_ascii_or_utf8_is_read_from_either_type() {
    // A name with letters past ASCII, which only UTF-8 can hold, padded
    // as the cameras pad their ASCII texts.
    for (tag, at, get) in ASCII_OR_UTF8_TEXTS.into_iter().chain([DESCRIPTION]) {
        let ascii = with_text(at, |builder, ifd| {
            builder.ascii(ifd, tag, "  Zeiss Ikon ");
        });
        assert_eq!(get(&ascii), Some("Zeiss Ikon"), "{tag:#06X}");
        let utf8 = with_text(at, |builder, ifd| {
            builder.utf8(ifd, tag, "  Zeiß Ikon \0\0");
        });
        assert_eq!(get(&utf8), Some("Zeiß Ikon"), "{tag:#06X}");
    }
}

#[test]
fn a_text_of_another_type_is_none() {
    for (tag, at, get) in ASCII_OR_UTF8_TEXTS.into_iter().chain([DESCRIPTION]) {
        for metadata in [
            with_text(at, |builder, ifd| {
                builder.undefined(ifd, tag, b"Zeiss Ikon\0");
            }),
            with_text(at, |builder, ifd| {
                builder.byte(ifd, tag, b"Zeiss Ikon\0");
            }),
        ] {
            assert_eq!(get(&metadata), None, "{tag:#06X}");
        }
    }
}

#[test]
fn a_text_keeps_the_255_byte_limit_counted_as_stored() {
    for (tag, at, get) in ASCII_OR_UTF8_TEXTS {
        let ascii = |len| {
            with_text(at, |builder, ifd| {
                builder.ascii(ifd, tag, &"M".repeat(len));
            })
        };
        assert_eq!(
            get(&ascii(255)),
            Some("M".repeat(255).as_str()),
            "{tag:#06X}"
        );
        assert_eq!(get(&ascii(256)), None, "{tag:#06X}");
        // "é" is two bytes: 127 of them and one more byte are 255.
        let kept = format!("{}e", "é".repeat(127));
        let metadata = with_text(at, |builder, ifd| {
            builder.utf8(ifd, tag, &kept);
        });
        assert_eq!(get(&metadata), Some(kept.as_str()), "{tag:#06X}");
        let refused = "é".repeat(128);
        let metadata = with_text(at, |builder, ifd| {
            builder.utf8(ifd, tag, &refused);
        });
        assert_eq!(get(&metadata), None, "{tag:#06X}");
    }
}

#[test]
fn a_failure_of_the_reader_reading_an_authorship_text_or_the_owner_is_the_readers_error() {
    let far = u32::try_from(2 * FAR).unwrap();
    let texts = [
        (ARTIST, In::Ifd0, ASCII, &b"Claude Monet\0"[..]),
        (COPYRIGHT, In::Ifd0, ASCII, b"Copyright Claude Monet\0"),
        (
            IMAGE_DESCRIPTION,
            In::Ifd0,
            ASCII,
            b"The port of Le Havre\0",
        ),
        (PHOTOGRAPHER, In::Exif, UTF8, b"Camille Pissarro\0"),
        (IMAGE_EDITOR, In::Exif, UTF8, b"Alfred Sisley\0"),
        (IMAGE_TITLE, In::Exif, UTF8, b"Impression, soleil levant\0"),
        (
            USER_COMMENT,
            In::Exif,
            UNDEFINED,
            b"ASCII\0\0\0Painted at dawn",
        ),
        (CAMERA_OWNER_NAME, In::Exif, ASCII, b"Paul Cezanne\0"),
    ];
    for (tag, at, typ, value) in texts {
        // The value stored far away, longer than four bytes and so not
        // held in its entry.
        let count = u32::try_from(value.len()).unwrap();
        let bytes = z9_bytes_except(tag, |builder, ifd0, exif| {
            builder.blob_at(2 * FAR, value);
            let ifd = if matches!(at, In::Ifd0) { ifd0 } else { exif };
            builder.raw(ifd, tag, typ, count, RawValue::Offset(far));
        });
        // The file is sound, for a reader that does not fail.
        let sound = read_bytes(bytes.clone());
        assert!(
            sound.authorship != Authorship::default() || sound.camera.owner_name.is_some(),
            "{tag:#06X}"
        );

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = read(&mut src, &tree).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{tag:#06X}: {err:?}");
    }
}

#[test]
fn bytes_of_a_utf8_text_that_are_not_utf8_become_the_replacement_character() {
    let (mut src, tree) = testing::file(|builder, ifd| {
        builder.blob_at(4096, b"SO\xFFNY\0");
        builder.raw(ifd, MAKE, UTF8, 6, RawValue::Offset(4096));
    });
    let metadata = read(&mut src, &tree).unwrap().metadata;
    assert_eq!(metadata.camera().recorded_make(), Some("SO\u{FFFD}NY"));
}

#[test]
fn a_text_exif_gives_as_ascii_alone_is_none_in_utf8() {
    for (tag, get) in ASCII_ONLY_TEXTS {
        let ascii = with_text(In::Exif, |builder, exif| {
            builder.ascii(exif, tag, "1234567");
        });
        assert_eq!(get(&ascii), Some("1234567"), "{tag:#06X}");
        let utf8 = with_text(In::Exif, |builder, exif| {
            builder.utf8(exif, tag, "1234567");
        });
        assert_eq!(get(&utf8), None, "{tag:#06X}");
    }
    let utf8_time = with_text(In::Exif, |builder, exif| {
        builder.utf8(exif, DATE_TIME_ORIGINAL, "2022:02:05 13:46:41");
    });
    assert_eq!(utf8_time.capture_time(), None);
}

#[test]
fn bytes_that_are_not_utf8_become_the_replacement_character() {
    assert_eq!(make_bytes(b"SO\xFFNY\0").as_deref(), Some("SO\u{FFFD}NY"));
}

#[test]
fn the_length_limit_counts_the_bytes_stored_not_the_text_they_become() {
    // 200 bytes that are not UTF-8: 600 bytes of text once each is
    // replaced, yet within the limit as stored.
    let mut bytes = vec![0xFF; 200];
    bytes.push(0);
    assert_eq!(make_bytes(&bytes), Some("\u{FFFD}".repeat(200)));
}

#[test]
fn a_file_without_an_exif_ifd_has_only_its_camera_and_orientation() {
    // The Exif tags in IFD0, where they do not belong, are not read:
    // its camera settings are the empty record.
    let (mut src, tree) = testing::file(|builder, ifd| {
        builder
            .ascii(ifd, MAKE, "SONY")
            .ascii(ifd, MODEL, "DSC-F828")
            .short(ifd, ORIENTATION, &[6])
            .ascii(ifd, BODY_SERIAL_NUMBER, "1234567")
            .ascii(ifd, DATE_TIME_ORIGINAL, "2022:02:05 13:46:41");
        for (tag, add) in EXIF_EXPOSURE {
            add(builder, ifd, tag);
        }
        for (tag, code) in EXIF_SETTINGS {
            builder.short(ifd, tag, &[code]);
        }
        builder.short(ifd, COLOR_SPACE, &[1]);
        builder.ascii(ifd, LENS_MODEL, "FE 50mm F2.5 G").rational(
            ifd,
            LENS_SPECIFICATION,
            &Z9_LENS_SPECIFICATION,
        );
    });
    assert!(tree.exif().is_none());
    let metadata = read(&mut src, &tree).unwrap().metadata;
    assert_eq!(
        metadata,
        Metadata {
            camera: Camera::default()
                .with_recorded_make("SONY")
                .with_recorded_model("DSC-F828"),
            orientation: Orientation::Rotate90,
            ..Metadata::default()
        }
    );
}

#[test]
fn the_orientation_is_the_one_the_previews_take() {
    for (value, orientation) in [
        (8, Orientation::Rotate270),
        (6, Orientation::Rotate90),
        (1, Orientation::NoTransforms),
        // No Exif orientation: none.
        (9, Orientation::NoTransforms),
    ] {
        let (mut src, tree) = testing::file(|builder, ifd| {
            builder.short(ifd, ORIENTATION, &[value]);
        });
        let metadata = read(&mut src, &tree).unwrap().metadata;
        assert_eq!(metadata.orientation(), orientation, "{value}");
        assert_eq!(preview_finder::orientation(&tree), orientation, "{value}");
    }
}

#[test]
fn a_damaged_value_costs_only_itself() {
    type Change = fn(&mut TiffBuilder, IfdId, IfdId);
    /// The Z 9 file's metadata with `change` made to its settings.
    fn with_settings(change: fn(&mut CameraSettings)) -> Metadata {
        let mut expected = z9_expected();
        change(&mut expected.camera_settings);
        expected
    }
    let cases: [(&str, u16, Change, Metadata); 26] = [
        (
            "a Model that is not text",
            MODEL,
            |builder, ifd0, _| {
                builder.byte(ifd0, MODEL, b"NIKON Z 9\0");
            },
            Metadata {
                camera: Camera {
                    recorded_model: None,
                    ..z9_camera()
                },
                ..z9_expected()
            },
        ),
        (
            "a Software that is not text",
            SOFTWARE,
            |builder, ifd0, _| {
                builder.byte(ifd0, SOFTWARE, b"Ver.01.00\0");
            },
            Metadata {
                software: None,
                ..z9_expected()
            },
        ),
        (
            "a Software too long to read",
            SOFTWARE,
            |builder, ifd0, _| too_long(builder, ifd0, SOFTWARE),
            Metadata {
                software: None,
                ..z9_expected()
            },
        ),
        (
            "a Make too long to read",
            MAKE,
            |builder, ifd0, _| too_long(builder, ifd0, MAKE),
            Metadata {
                camera: Camera {
                    recorded_make: None,
                    ..z9_camera()
                },
                ..z9_expected()
            },
        ),
        (
            "an owner's name too long to read",
            CAMERA_OWNER_NAME,
            |builder, _, exif| too_long(builder, exif, CAMERA_OWNER_NAME),
            z9_expected(),
        ),
        (
            "a serial number of 256 bytes",
            BODY_SERIAL_NUMBER,
            |builder, _, exif| {
                builder.ascii(exif, BODY_SERIAL_NUMBER, &"1".repeat(256));
            },
            Metadata {
                camera: Camera {
                    serial_number: None,
                    ..z9_camera()
                },
                ..z9_expected()
            },
        ),
        (
            "a DateTimeOriginal too long to read",
            DATE_TIME_ORIGINAL,
            |builder, _, exif| too_long(builder, exif, DATE_TIME_ORIGINAL),
            Metadata {
                capture_time: None,
                ..z9_expected()
            },
        ),
        (
            "an impossible date",
            DATE_TIME_ORIGINAL,
            |builder, _, exif| {
                builder.ascii(exif, DATE_TIME_ORIGINAL, "2022:02:30 13:46:41");
            },
            Metadata {
                capture_time: None,
                ..z9_expected()
            },
        ),
        (
            "sub-seconds that are not text",
            SUB_SEC_TIME_ORIGINAL,
            |builder, _, exif| {
                builder.undefined(exif, SUB_SEC_TIME_ORIGINAL, b"85\0");
            },
            Metadata {
                capture_time: z9_time(None, Some(b"-05:00")),
                ..z9_expected()
            },
        ),
        (
            "an offset too long to read",
            OFFSET_TIME_ORIGINAL,
            |builder, _, exif| too_long(builder, exif, OFFSET_TIME_ORIGINAL),
            Metadata {
                capture_time: z9_time(Some(b"85"), None),
                ..z9_expected()
            },
        ),
        (
            "a DateTimeDigitized too long to read",
            DATE_TIME_DIGITIZED,
            |builder, _, exif| too_long(builder, exif, DATE_TIME_DIGITIZED),
            Metadata {
                digitized_time: None,
                ..z9_expected()
            },
        ),
        (
            "an impossible digitized date",
            DATE_TIME_DIGITIZED,
            |builder, _, exif| {
                builder.ascii(exif, DATE_TIME_DIGITIZED, "2022:02:30 13:46:41");
            },
            Metadata {
                digitized_time: None,
                ..z9_expected()
            },
        ),
        (
            "an unset clock's digitized time",
            DATE_TIME_DIGITIZED,
            |builder, _, exif| {
                builder.ascii(exif, DATE_TIME_DIGITIZED, "    :  :     :  :  ");
            },
            Metadata {
                digitized_time: None,
                ..z9_expected()
            },
        ),
        (
            "digitized sub-seconds that are not text",
            SUB_SEC_TIME_DIGITIZED,
            |builder, _, exif| {
                builder.undefined(exif, SUB_SEC_TIME_DIGITIZED, b"85\0");
            },
            Metadata {
                digitized_time: z9_time(None, Some(b"-05:00")),
                ..z9_expected()
            },
        ),
        (
            "a digitized offset too long to read",
            OFFSET_TIME_DIGITIZED,
            |builder, _, exif| too_long(builder, exif, OFFSET_TIME_DIGITIZED),
            Metadata {
                digitized_time: z9_time(Some(b"85"), None),
                ..z9_expected()
            },
        ),
        (
            "a FocalLengthIn35mmFilm too long to read",
            FOCAL_LENGTH_IN_35MM_FILM,
            |builder, _, exif| too_long_of(builder, exif, FOCAL_LENGTH_IN_35MM_FILM, SHORT, 2),
            z9_expected_with(Exposure {
                focal_length_in_35mm_film: None,
                ..z9_exposure()
            }),
        ),
        (
            // The RecommendedExposureIndex, 64 too, gives the ISO.
            "a PhotographicSensitivity too long to read",
            PHOTOGRAPHIC_SENSITIVITY,
            |builder, _, exif| too_long_of(builder, exif, PHOTOGRAPHIC_SENSITIVITY, SHORT, 2),
            z9_expected(),
        ),
        (
            "a LensMake too long to read",
            LENS_MAKE,
            |builder, _, exif| too_long(builder, exif, LENS_MAKE),
            z9_expected_with_lens(z9_lens_with(|lens| lens.recorded_make = None)),
        ),
        (
            "a LensModel that is not text",
            LENS_MODEL,
            |builder, _, exif| {
                builder.undefined(exif, LENS_MODEL, b"NIKKOR Z 14-30mm f/4 S\0");
            },
            z9_expected_with_lens(z9_lens_with(|lens| lens.recorded_model = None)),
        ),
        (
            "a LensSerialNumber of 256 bytes",
            LENS_SERIAL_NUMBER,
            |builder, _, exif| {
                builder.ascii(exif, LENS_SERIAL_NUMBER, &"1".repeat(256));
            },
            z9_expected_with_lens(z9_lens_with(|lens| lens.serial_number = None)),
        ),
        (
            "a LensSpecification of more values than the default cap allows",
            LENS_SPECIFICATION,
            |builder, _, exif| too_long_of(builder, exif, LENS_SPECIFICATION, RATIONAL, 8),
            z9_expected_with_lens(z9_lens_with(|lens| lens.range = [None; 4])),
        ),
        (
            "an ExposureProgram too long to read",
            EXPOSURE_PROGRAM,
            |builder, _, exif| too_long_of(builder, exif, EXPOSURE_PROGRAM, SHORT, 2),
            with_settings(|settings| settings.exposure_program = None),
        ),
        (
            "a MeteringMode too long to read",
            METERING_MODE,
            |builder, _, exif| too_long_of(builder, exif, METERING_MODE, SHORT, 2),
            with_settings(|settings| settings.metering_mode = None),
        ),
        (
            "a Flash too long to read",
            FLASH,
            |builder, _, exif| too_long_of(builder, exif, FLASH, SHORT, 2),
            with_settings(|settings| settings.flash = None),
        ),
        (
            "a WhiteBalance too long to read",
            WHITE_BALANCE,
            |builder, _, exif| too_long_of(builder, exif, WHITE_BALANCE, SHORT, 2),
            with_settings(|settings| settings.white_balance.mode = None),
        ),
        (
            // An auto white balance does not read the LightSource.
            "a LightSource too long to read",
            LIGHT_SOURCE,
            |builder, _, exif| too_long_of(builder, exif, LIGHT_SOURCE, SHORT, 2),
            z9_expected(),
        ),
    ];
    for (case, tag, change, expected) in cases {
        assert_eq!(z9_except(tag, change), expected, "{case}");
    }
}

#[test]
fn a_failure_of_the_reader_is_the_readers_error() {
    let far = u32::try_from(2 * FAR).unwrap();
    for (tag, text) in IFD0_TEXT.into_iter().chain(EXIF_TEXT) {
        // The value stored far away, padded with NULs so that it is
        // longer than four bytes and so not held in its entry.
        let mut value = text.as_bytes().to_vec();
        value.extend_from_slice(&[0; 8]);
        let count = u32::try_from(value.len()).unwrap();
        let in_ifd0 = IFD0_TEXT.iter().any(|&(t, _)| t == tag);
        let bytes = z9_bytes_except(tag, |builder, ifd0, exif| {
            builder.blob_at(2 * FAR, &value);
            let ifd = if in_ifd0 { ifd0 } else { exif };
            builder.raw(ifd, tag, ASCII, count, RawValue::Offset(far));
        });
        // The file is sound, for a reader that does not fail.
        assert_eq!(read_bytes(bytes.clone()), z9_expected(), "{tag:#06X}");

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = read(&mut src, &tree).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{tag:#06X}: {err:?}");
    }
}

#[test]
fn a_color_space_entry_in_the_exif_ifd_is_reported_whatever_it_holds() {
    // Whether the Exif IFD holds a ColorSpace, of a file whose Exif IFD
    // holds an ExposureTime and what `build` adds.
    let records = |build: fn(&mut TiffBuilder, IfdId)| {
        let (mut src, tree) = testing::file(|builder, ifd| {
            let exif = builder.ifd();
            builder
                .exif(ifd, exif)
                .rational(exif, EXPOSURE_TIME, &[(10, 3200)]);
            build(builder, exif);
        });
        read(&mut src, &tree).unwrap().exif_records_color_space
    };
    // sRGB, "uncalibrated" with no index, which gives no color space,
    // a code Exif does not define, a LONG and two SHORTs, which are
    // not read: each is the Exif IFD's word on the color space.
    assert!(records(|builder, exif| {
        builder.short(exif, COLOR_SPACE, &[1]);
    }));
    assert!(records(|builder, exif| {
        builder.short(exif, COLOR_SPACE, &[65535]);
    }));
    assert!(records(|builder, exif| {
        builder.short(exif, COLOR_SPACE, &[2]);
    }));
    assert!(records(|builder, exif| {
        builder.long(exif, COLOR_SPACE, &[1]);
    }));
    assert!(records(|builder, exif| {
        builder.short(exif, COLOR_SPACE, &[1, 1]);
    }));
    // No ColorSpace, as in every Nikon raw file checked.
    assert!(!records(|_, _| {}));
    // No Exif IFD at all.
    let (mut src, tree) = testing::file(|builder, ifd| {
        builder.short(ifd, COLOR_SPACE, &[1]);
    });
    assert!(!read(&mut src, &tree).unwrap().exif_records_color_space);
}

#[test]
fn a_color_space_entry_the_exif_ifd_skips_as_damaged_is_not_reported() {
    // A ColorSpace of a type TIFF does not define, and one of four
    // SHORTs whose value lies past the end of the file: the IFD's
    // reader skips each, as any damaged entry, so the Exif IFD keeps
    // no ColorSpace, and a MakerNote may stand in.
    type Damage = fn(&mut TiffBuilder, IfdId);
    let damaged: [(&str, Damage); 2] = [
        ("unknown type", |builder, exif| {
            builder.raw(exif, COLOR_SPACE, 99, 1, RawValue::Inline([1, 0, 0, 0]));
        }),
        ("past the file", |builder, exif| {
            builder.raw(exif, COLOR_SPACE, SHORT, 4, RawValue::Offset(4096));
        }),
    ];
    for (what, build) in damaged {
        let (mut src, tree) = testing::file(|builder, ifd| {
            let exif = builder.ifd();
            builder
                .exif(ifd, exif)
                .rational(exif, EXPOSURE_TIME, &[(10, 3200)]);
            build(builder, exif);
        });
        assert!(src.len() < 4096, "{what}");
        let exif = tree.exif().expect("an Exif IFD");
        assert_eq!(exif.invalid_entries(), 1, "{what}");
        let standard = read(&mut src, &tree).unwrap();
        assert!(!standard.exif_records_color_space, "{what}");
    }
}

/// The size of the raw data in the files of the size tests.
const RAW: Size = Size {
    width: 6000,
    height: 4000,
};

/// The PhotometricInterpretation of a color filter array: raw data,
/// as the preview finder takes it.
const CFA: u16 = 32803;

/// Gives `ifd` the tags of raw data: samples of a color filter array,
/// and the ImageWidth `width` and ImageLength `height`, as LONGs.
fn raw_tags(builder: &mut TiffBuilder, ifd: IfdId, width: u32, height: u32) {
    builder
        .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
        .long(ifd, IMAGE_WIDTH, &[width])
        .long(ifd, IMAGE_LENGTH, &[height]);
}

/// The size [`exif_pixel_dimensions`] reads from a file whose Exif
/// IFD holds what `build` gives it.
fn pixel_dimensions_of(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<Size> {
    let (_, tree) = testing::file(|builder, ifd0| {
        let exif = builder.ifd();
        builder.exif(ifd0, exif);
        // An entry of its own, for an Exif IFD `build` leaves empty.
        builder.undefined(exif, 0x9000, b"0300");
        build(builder, exif);
    });
    exif_pixel_dimensions(&tree)
}

#[test]
fn the_exif_pixel_dimensions_are_read_when_both_are_one_short_or_long() {
    for order in [[SHORT, LONG], [LONG, SHORT], [LONG, LONG], [SHORT, SHORT]] {
        let read = pixel_dimensions_of(|builder, exif| {
            for (tag, typ, value) in [
                (PIXEL_X_DIMENSION, order[0], 6000_u16),
                (PIXEL_Y_DIMENSION, order[1], 4000),
            ] {
                if typ == SHORT {
                    builder.short(exif, tag, &[value]);
                } else {
                    builder.long(exif, tag, &[u32::from(value)]);
                }
            }
        });
        assert_eq!(read, Some(size(6000, 4000)), "{order:?}");
    }
}

#[test]
fn the_exif_pixel_dimensions_need_both_tags_in_their_shape() {
    type Build = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Build); 6] = [
        ("neither", |_, _| {}),
        ("the width alone", |builder, exif| {
            builder.long(exif, PIXEL_X_DIMENSION, &[6000]);
        }),
        ("the height alone", |builder, exif| {
            builder.long(exif, PIXEL_Y_DIMENSION, &[4000]);
        }),
        ("a width of two values", |builder, exif| {
            builder.long(exif, PIXEL_X_DIMENSION, &[6000, 6000]).long(
                exif,
                PIXEL_Y_DIMENSION,
                &[4000],
            );
        }),
        ("a height as text", |builder, exif| {
            builder
                .long(exif, PIXEL_X_DIMENSION, &[6000])
                .ascii(exif, PIXEL_Y_DIMENSION, "4000");
        }),
        ("a width as a signed LONG", |builder, exif| {
            builder
                .slong(exif, PIXEL_X_DIMENSION, &[6000])
                .long(exif, PIXEL_Y_DIMENSION, &[4000]);
        }),
    ];
    for (what, build) in cases {
        assert_eq!(pixel_dimensions_of(build), None, "{what}");
    }
    // A file with the two tags in IFD0 and no Exif IFD.
    let (_, tree) = testing::file(|builder, ifd0| {
        builder
            .long(ifd0, PIXEL_X_DIMENSION, &[6000])
            .long(ifd0, PIXEL_Y_DIMENSION, &[4000]);
    });
    assert_eq!(exif_pixel_dimensions(&tree), None);
}

/// The image size of a file whose IFD0 holds raw data of size [`RAW`]
/// and what `crop` adds; the raw size must be read.
fn image_size(crop: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<Size> {
    let metadata = metadata_of(|builder, ifd| {
        raw_tags(builder, ifd, RAW.width, RAW.height);
        crop(builder, ifd);
    });
    assert_eq!(metadata.raw_size, Some(RAW));
    metadata.image_size
}

/// The image size of a file whose IFD0 holds raw data of size [`RAW`]
/// and the default crop `origin` and `size`, as LONGs.
fn cropped(origin: [u32; 2], size: [u32; 2]) -> Option<Size> {
    image_size(|builder, ifd| {
        builder
            .long(ifd, DEFAULT_CROP_ORIGIN, &origin)
            .long(ifd, DEFAULT_CROP_SIZE, &size);
    })
}

#[test]
fn a_crop_inside_the_raw_is_the_image_size() {
    assert_eq!(
        cropped([12, 8], [5976, 3984]),
        Some(Size {
            width: 5976,
            height: 3984
        })
    );
}

#[test]
fn a_crop_that_reaches_the_raws_edge_is_inside_it() {
    assert_eq!(
        cropped([24, 0], [5976, 4000]),
        Some(Size {
            width: 5976,
            height: 4000
        })
    );
    assert_eq!(
        cropped([0, 16], [6000, 3984]),
        Some(Size {
            width: 6000,
            height: 3984
        })
    );
    assert_eq!(cropped([0, 0], [6000, 4000]), Some(RAW));
}

#[test]
fn a_crop_outside_the_raw_gives_the_raw_size() {
    assert_eq!(cropped([12, 8], [5990, 3984]), Some(RAW));
    assert_eq!(cropped([12, 8], [5976, 3993]), Some(RAW));
    assert_eq!(cropped([0, 0], [6001, 4000]), Some(RAW));
    assert_eq!(cropped([6000, 0], [1, 4000]), Some(RAW));
}

#[test]
fn a_crop_whose_end_overflows_gives_the_raw_size() {
    // The sum would wrap round to 1, inside the raw.
    assert_eq!(cropped([u32::MAX, 0], [2, 4000]), Some(RAW));
    assert_eq!(cropped([0, u32::MAX], [6000, 2]), Some(RAW));
}

#[test]
fn a_crop_of_zero_size_gives_the_raw_size() {
    assert_eq!(cropped([12, 8], [0, 3984]), Some(RAW));
    assert_eq!(cropped([12, 8], [5976, 0]), Some(RAW));
}

#[test]
fn a_crop_of_shorts_or_of_whole_fractions_is_read() {
    let expected = Some(Size {
        width: 5976,
        height: 3984,
    });
    let shorts = image_size(|builder, ifd| {
        builder.short(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]).short(
            ifd,
            DEFAULT_CROP_SIZE,
            &[5976, 3984],
        );
    });
    assert_eq!(shorts, expected);
    let fractions = image_size(|builder, ifd| {
        builder
            .rational(ifd, DEFAULT_CROP_ORIGIN, &[(12, 1), (8, 1)])
            .rational(ifd, DEFAULT_CROP_SIZE, &[(5976, 1), (3984, 1)]);
    });
    assert_eq!(fractions, expected);
}

#[test]
fn a_crop_of_fractions_that_are_not_whole_gives_the_raw_size() {
    let origin = image_size(|builder, ifd| {
        builder
            .rational(ifd, DEFAULT_CROP_ORIGIN, &[(24, 2), (8, 1)])
            .long(ifd, DEFAULT_CROP_SIZE, &[5976, 3984]);
    });
    assert_eq!(origin, Some(RAW));
    let size = image_size(|builder, ifd| {
        builder.long(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]).rational(
            ifd,
            DEFAULT_CROP_SIZE,
            &[(5976, 1), (7968, 2)],
        );
    });
    assert_eq!(size, Some(RAW));
}

#[test]
fn a_crop_of_other_than_two_values_gives_the_raw_size() {
    assert_eq!(cropped_counts(&[12, 8, 0], &[5976, 3984]), Some(RAW));
    assert_eq!(cropped_counts(&[12, 8], &[5976, 3984, 1]), Some(RAW));
    assert_eq!(cropped_counts(&[12], &[5976, 3984]), Some(RAW));
    assert_eq!(cropped_counts(&[12, 8], &[5976]), Some(RAW));
    let fractions = image_size(|builder, ifd| {
        builder.long(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]).rational(
            ifd,
            DEFAULT_CROP_SIZE,
            &[(5976, 1), (3984, 1), (1, 1)],
        );
    });
    assert_eq!(fractions, Some(RAW));
}

/// The image size of a file whose IFD0 holds raw data of size [`RAW`]
/// and the crop tags with these values, as LONGs, of any count.
fn cropped_counts(origin: &[u32], size: &[u32]) -> Option<Size> {
    image_size(|builder, ifd| {
        builder
            .long(ifd, DEFAULT_CROP_ORIGIN, origin)
            .long(ifd, DEFAULT_CROP_SIZE, size);
    })
}

#[test]
fn half_a_crop_gives_the_raw_size() {
    let origin_only = image_size(|builder, ifd| {
        builder.long(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]);
    });
    assert_eq!(origin_only, Some(RAW));
    let size_only = image_size(|builder, ifd| {
        builder.long(ifd, DEFAULT_CROP_SIZE, &[5976, 3984]);
    });
    assert_eq!(size_only, Some(RAW));
}

#[test]
fn no_crop_gives_the_raw_size() {
    assert_eq!(image_size(|_, _| {}), Some(RAW));
}

#[test]
fn only_a_default_crop_is_reported_as_one() {
    let crop = |origin: [u32; 2], size: [u32; 2]| {
        move |builder: &mut TiffBuilder, ifd| {
            raw_tags(builder, ifd, RAW.width, RAW.height);
            builder
                .long(ifd, DEFAULT_CROP_ORIGIN, &origin)
                .long(ifd, DEFAULT_CROP_SIZE, &size);
        }
    };
    // A crop as large as the raw is a crop all the same, which the
    // image size alone could not tell from the raw size.
    for (origin, size) in [([12, 8], [5976, 3984]), ([0, 0], [6000, 4000])] {
        let standard = standard_of(crop(origin, size));
        assert!(standard.from_default_crop, "{origin:?}, {size:?}");
        assert_eq!(
            standard.metadata.image_size,
            Some(Size {
                width: size[0],
                height: size[1]
            })
        );
    }
    // A crop outside the raw, no crop, and no raw data.
    let outside = standard_of(crop([12, 8], [5990, 3984]));
    assert!(!outside.from_default_crop);
    assert_eq!(outside.metadata.image_size, Some(RAW));
    let none = standard_of(|builder, ifd| raw_tags(builder, ifd, RAW.width, RAW.height));
    assert!(!none.from_default_crop);
    assert_eq!(none.metadata.image_size, Some(RAW));
    let no_raw = standard_of(|_, _| {});
    assert!(!no_raw.from_default_crop);
    assert_eq!(no_raw.metadata.image_size, None);
}

#[test]
fn a_file_without_raw_data_has_no_sizes() {
    // A preview's IFD, which declares a size of its own.
    let metadata = metadata_of(|builder, ifd| {
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[1])
            .long(ifd, IMAGE_WIDTH, &[640])
            .long(ifd, IMAGE_LENGTH, &[480]);
    });
    assert_eq!(metadata.raw_size, None);
    assert_eq!(metadata.image_size, None);
}

#[test]
fn a_raw_ifd_without_a_size_is_passed_over_for_the_next() {
    type Size0 = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Size0); 4] = [
        ("a width of zero", |builder, ifd| {
            raw_tags(builder, ifd, 0, 4000);
        }),
        ("a height of zero", |builder, ifd| {
            raw_tags(builder, ifd, 6000, 0);
        }),
        ("no ImageLength", |builder, ifd| {
            builder
                .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
                .long(ifd, IMAGE_WIDTH, &[6000]);
        }),
        ("an ImageWidth too long to read", |builder, ifd| {
            builder
                .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
                .long(ifd, IMAGE_LENGTH, &[4000]);
            too_long_of(builder, ifd, IMAGE_WIDTH, LONG, 4);
        }),
    ];
    // A size with a zero side would lose to the next IFD's anyway, by
    // its pixel count; `a_wider_raw_ifd_of_no_height_is_not_the_largest`
    // shows the zero test itself. What each case shows here is that
    // the IFD gives nothing: neither its size nor its crop.
    for (case, first) in cases {
        // The first raw IFD, IFD0, also holds a crop, which is not
        // taken for the next one's.
        let metadata = metadata_of(|builder, ifd| {
            first(builder, ifd);
            builder.long(ifd, DEFAULT_CROP_ORIGIN, &[0, 0]).long(
                ifd,
                DEFAULT_CROP_SIZE,
                &[100, 100],
            );
            let sub = builder.ifd();
            builder.subifds(ifd, &[sub]);
            raw_tags(builder, sub, 3000, 2000);
        });
        let next = Size {
            width: 3000,
            height: 2000,
        };
        assert_eq!(metadata.raw_size, Some(next), "{case}");
        assert_eq!(metadata.image_size, Some(next), "{case}");
    }
}

/// The metadata of a file whose IFD0 is a preview's and whose two
/// SubIFDs hold full-resolution raw data of the sizes `first` and
/// `second`, as LONGs, in that order, each with the default crop at
/// 0, 0 of the size its `crops` entry gives, when it gives one.
fn two_raw_ifds(first: Size, second: Size, crops: [Option<[u32; 2]>; 2]) -> Metadata {
    metadata_of(|builder, ifd| {
        builder.long(ifd, NEW_SUBFILE_TYPE, &[1]);
        let subs = [builder.ifd(), builder.ifd()];
        builder.subifds(ifd, &subs);
        for ((sub, size), crop) in subs.into_iter().zip([first, second]).zip(crops) {
            builder.long(sub, NEW_SUBFILE_TYPE, &[0]);
            raw_tags(builder, sub, size.width, size.height);
            if let Some(crop) = crop {
                builder
                    .long(sub, DEFAULT_CROP_ORIGIN, &[0, 0])
                    .long(sub, DEFAULT_CROP_SIZE, &crop);
            }
        }
    })
}

#[test]
fn the_largest_raw_ifd_gives_the_sizes() {
    // The Coolpix E5700's layout (public sample 4456): a small
    // full-resolution raw image, then the real one.
    let (small, large) = (size(656, 484), size(2576, 1924));
    for (first, second) in [(small, large), (large, small)] {
        let metadata = two_raw_ifds(first, second, [None, None]);
        assert_eq!(metadata.raw_size, Some(large), "{first:?} then {second:?}");
        assert_eq!(
            metadata.image_size,
            Some(large),
            "{first:?} then {second:?}"
        );
    }
}

#[test]
fn the_crop_is_the_largest_raw_ifds() {
    let (small, large) = (size(656, 484), size(2576, 1924));
    let metadata = two_raw_ifds(small, large, [Some([600, 400]), Some([2560, 1920])]);
    assert_eq!(metadata.raw_size, Some(large));
    assert_eq!(metadata.image_size, Some(size(2560, 1920)));
    let metadata = two_raw_ifds(large, small, [None, Some([600, 400])]);
    assert_eq!(metadata.image_size, Some(large));
}

#[test]
fn the_first_of_two_raw_ifds_of_equal_size_gives_the_sizes() {
    // Told apart by their crops.
    let metadata = two_raw_ifds(RAW, RAW, [Some([100, 100]), Some([200, 200])]);
    assert_eq!(metadata.raw_size, Some(RAW));
    assert_eq!(metadata.image_size, Some(size(100, 100)));
    // The same pixel count in another shape is a tie too.
    let metadata = two_raw_ifds(size(4000, 6000), RAW, [Some([100, 100]), Some([200, 200])]);
    assert_eq!(metadata.raw_size, Some(size(4000, 6000)));
    assert_eq!(metadata.image_size, Some(size(100, 100)));
}

#[test]
fn a_wider_raw_ifd_of_no_height_is_not_the_largest() {
    let metadata = two_raw_ifds(RAW, size(60_000, 0), [None, None]);
    assert_eq!(metadata.raw_size, Some(RAW));
    let metadata = two_raw_ifds(size(0, 40_000), RAW, [None, None]);
    assert_eq!(metadata.raw_size, Some(RAW));
    // Alone, it gives no sizes: it has no pixels.
    for (width, height) in [(60_000, 0), (0, 40_000)] {
        let metadata = metadata_of(|builder, ifd| raw_tags(builder, ifd, width, height));
        assert_eq!(metadata.raw_size, None, "{width} by {height}");
        assert_eq!(metadata.image_size, None, "{width} by {height}");
    }
}

/// The raw bit depth of a file whose IFD0 holds raw data of size
/// [`RAW`] and what `bits` adds; the raw size must be read.
fn bit_depth(bits: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<u32> {
    let metadata = metadata_of(|builder, ifd| {
        raw_tags(builder, ifd, RAW.width, RAW.height);
        bits(builder, ifd);
    });
    assert_eq!(metadata.raw_size, Some(RAW));
    metadata.camera_settings.raw_bit_depth
}

#[test]
fn the_raw_bit_depth_is_the_raw_ifds_bits_per_sample() {
    // The file has no Exif IFD: the depth is the raw data's own.
    for bits in [8, 12, 14, 16] {
        let read = bit_depth(|builder, ifd| {
            builder.short(ifd, BITS_PER_SAMPLE, &[bits]);
        });
        assert_eq!(read, Some(u32::from(bits)), "{bits}");
    }
}

#[test]
fn a_bits_per_sample_of_another_shape_or_zero_gives_no_bit_depth() {
    type Bits = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Bits); 5] = [
        ("none", |_, _| {}),
        ("three values, as a YCbCr raw records", |builder, ifd| {
            builder.short(ifd, BITS_PER_SAMPLE, &[15, 15, 15]);
        }),
        ("zero", |builder, ifd| {
            builder.short(ifd, BITS_PER_SAMPLE, &[0]);
        }),
        ("a LONG", |builder, ifd| {
            builder.long(ifd, BITS_PER_SAMPLE, &[14]);
        }),
        ("no values", |builder, ifd| {
            builder.raw(ifd, BITS_PER_SAMPLE, SHORT, 0, RawValue::Inline([0; 4]));
        }),
    ];
    for (case, bits) in cases {
        assert_eq!(bit_depth(bits), None, "{case}");
    }
}

#[test]
fn the_bit_depth_is_the_largest_raw_ifds() {
    // A preview's IFD0, with the 8 bits a JPEG preview declares, then two
    // raw IFDs of different depths, the larger with 14 bits.
    let (small, large) = (size(656, 484), size(2576, 1924));
    for (first, second) in [(small, large), (large, small)] {
        let metadata = metadata_of(|builder, ifd| {
            builder
                .long(ifd, NEW_SUBFILE_TYPE, &[1])
                .short(ifd, BITS_PER_SAMPLE, &[8]);
            let subs = [builder.ifd(), builder.ifd()];
            builder.subifds(ifd, &subs);
            for (sub, size) in subs.into_iter().zip([first, second]) {
                let bits = if size == large { 14 } else { 12 };
                raw_tags(builder, sub, size.width, size.height);
                builder.short(sub, BITS_PER_SAMPLE, &[bits]);
            }
        });
        assert_eq!(metadata.raw_size, Some(large), "{first:?} then {second:?}");
        assert_eq!(
            metadata.camera_settings.raw_bit_depth,
            Some(14),
            "{first:?} then {second:?}"
        );
    }
}

/// What [`read`] gives of a file whose IFD0 holds raw data of size
/// [`RAW`] and what `tags` adds; the raw size must be read.
fn raw_standard(tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Standard {
    let standard = standard_of(|builder, ifd| {
        raw_tags(builder, ifd, RAW.width, RAW.height);
        tags(builder, ifd);
    });
    assert_eq!(standard.metadata.raw_size, Some(RAW));
    standard
}

#[test]
fn an_uncompressed_raw_is_uncompressed_whatever_the_maker() {
    // TIFF's 1 gives the compression; a maker's own code is left to its
    // MakerNote's reader, which gets it in the storage.
    for (code, expected) in [
        (1, Some(RawCompression::Uncompressed)),
        (7, None),
        (34713, None),
        (32767, None),
        (6, None),
    ] {
        let standard = raw_standard(|builder, ifd| {
            builder.short(ifd, COMPRESSION, &[code]);
        });
        assert_eq!(
            standard.metadata.camera_settings.raw_compression, expected,
            "{code}"
        );
        assert_eq!(
            standard.raw_storage.compression,
            Some(u32::from(code)),
            "{code}"
        );
    }
    // A Compression of another type or count is none.
    type Compression = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Compression); 3] = [
        ("a LONG", |builder, ifd| {
            builder.long(ifd, COMPRESSION, &[1]);
        }),
        ("two values", |builder, ifd| {
            builder.short(ifd, COMPRESSION, &[1, 1]);
        }),
        ("none", |_, _| {}),
    ];
    for (case, compression) in cases {
        let standard = raw_standard(compression);
        assert_eq!(
            standard.metadata.camera_settings.raw_compression, None,
            "{case}"
        );
        assert_eq!(standard.raw_storage.compression, None, "{case}");
    }
}

#[test]
fn the_raw_storage_holds_the_byte_count_of_one_strip_alone() {
    type Counts = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Counts, Option<u32>); 6] = [
        (
            "one strip, a LONG",
            |builder, ifd| {
                builder.long(ifd, STRIP_BYTE_COUNTS, &[24_000_000]);
            },
            Some(24_000_000),
        ),
        (
            "one strip, a SHORT",
            |builder, ifd| {
                builder.short(ifd, STRIP_BYTE_COUNTS, &[60_000]);
            },
            Some(60_000),
        ),
        (
            "two strips",
            |builder, ifd| {
                builder.short(ifd, STRIP_BYTE_COUNTS, &[60_000, 5]);
            },
            None,
        ),
        (
            "tiles",
            |builder, ifd| {
                builder.long(ifd, TILE_BYTE_COUNTS, &[7]);
            },
            None,
        ),
        (
            "a RATIONAL",
            |builder, ifd| {
                builder.rational(ifd, STRIP_BYTE_COUNTS, &[(9, 1)]);
            },
            None,
        ),
        ("none", |_, _| {}, None),
    ];
    for (case, counts, expected) in cases {
        let standard = raw_standard(counts);
        assert_eq!(standard.raw_storage.strip_bytes, expected, "{case}");
    }
}

#[test]
fn a_file_without_raw_data_has_no_raw_storage() {
    // A preview's IFD, with a Compression and a strip of its own.
    let standard = standard_of(|builder, ifd| {
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[1])
            .short(ifd, COMPRESSION, &[1])
            .long(ifd, STRIP_BYTE_COUNTS, &[640 * 480 * 3])
            .long(ifd, IMAGE_WIDTH, &[640])
            .long(ifd, IMAGE_LENGTH, &[480]);
    });
    assert_eq!(standard.raw_storage, RawStorage::default());
    assert_eq!(standard.metadata.camera_settings.raw_compression, None);
}

#[test]
fn a_file_without_raw_data_has_no_bit_depth() {
    // A preview's IFD, with a BitsPerSample of its own.
    let metadata = metadata_of(|builder, ifd| {
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[1])
            .short(ifd, BITS_PER_SAMPLE, &[8])
            .long(ifd, IMAGE_WIDTH, &[640])
            .long(ifd, IMAGE_LENGTH, &[480]);
    });
    assert_eq!(metadata.camera_settings.raw_bit_depth, None);
}

#[test]
fn pixel_counts_beyond_32_bits_are_compared_whole() {
    // 65536 by 65536 is 2^32 pixels, which in 32 bits would wrap to 0
    // and lose to the smaller one.
    let huge = size(65_536, 65_536);
    let metadata = two_raw_ifds(RAW, huge, [None, None]);
    assert_eq!(metadata.raw_size, Some(huge));
}

#[test]
fn the_exif_ifd_never_gives_the_sizes() {
    // Raw-looking tags in the Exif IFD, where no image is.
    let metadata = metadata_of(|builder, ifd| {
        let exif = builder.ifd();
        builder.exif(ifd, exif);
        raw_tags(builder, exif, RAW.width, RAW.height);
    });
    assert_eq!(metadata.raw_size, None);
    assert_eq!(metadata.image_size, None);
}

#[test]
fn the_interoperability_ifd_never_gives_the_sizes() {
    // Raw-looking tags in the Interoperability IFD, where no image is.
    let metadata = metadata_of(|builder, ifd| {
        let (exif, interop) = (builder.ifd(), builder.ifd());
        builder.exif(ifd, exif).interop(exif, interop);
        raw_tags(builder, interop, RAW.width, RAW.height);
    });
    assert_eq!(metadata.raw_size, None);
    assert_eq!(metadata.image_size, None);
}

#[test]
fn an_ifd_whose_role_cannot_be_read_is_passed_over() {
    // IFD0's BitsPerSample cannot be read, so whether it holds raw data
    // is unknown, as for the preview finder, though it says it is the
    // full-resolution image.
    let metadata = metadata_of(|builder, ifd| {
        too_long_of(builder, ifd, BITS_PER_SAMPLE, SHORT, 2);
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[0])
            .long(ifd, IMAGE_WIDTH, &[RAW.width])
            .long(ifd, IMAGE_LENGTH, &[RAW.height]);
        let sub = builder.ifd();
        builder.subifds(ifd, &[sub]);
        raw_tags(builder, sub, 3000, 2000);
    });
    let next = Size {
        width: 3000,
        height: 2000,
    };
    assert_eq!(metadata.raw_size, Some(next));
    assert_eq!(metadata.image_size, Some(next));
}

#[test]
fn damage_to_the_crop_costs_only_the_crop() {
    type Damage = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Damage); 2] = [
        ("a DefaultCropOrigin too long to read", |builder, ifd| {
            too_long_of(builder, ifd, DEFAULT_CROP_ORIGIN, LONG, 4);
            builder.long(ifd, DEFAULT_CROP_SIZE, &[5976, 3984]);
        }),
        ("a DefaultCropSize too long to read", |builder, ifd| {
            builder.long(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]);
            too_long_of(builder, ifd, DEFAULT_CROP_SIZE, RATIONAL, 8);
        }),
    ];
    for (case, damage) in cases {
        let metadata = metadata_of(|builder, ifd| {
            raw_tags(builder, ifd, RAW.width, RAW.height);
            builder.short(ifd, ORIENTATION, &[6]);
            damage(builder, ifd);
        });
        assert_eq!(
            metadata,
            Metadata {
                camera: Camera::default().with_recorded_make("SONY"),
                orientation: Orientation::Rotate90,
                raw_size: Some(RAW),
                image_size: Some(RAW),
                ..Metadata::default()
            },
            "{case}"
        );
    }
}

#[test]
fn a_failure_of_the_reader_reading_the_sizes_is_the_readers_error() {
    /// `values` as little-endian LONGs.
    fn longs(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    let crop = Size {
        width: 5976,
        height: 3984,
    };
    // Each value stored far away, so that it is read through the
    // failing part of the reader, with more than four bytes, so not
    // held in its entry; the other tags of the raw IFD are inline.
    let cases = [
        (IMAGE_WIDTH, LONG, 2, longs(&[6000, 0])),
        (IMAGE_LENGTH, LONG, 2, longs(&[4000, 0])),
        (DEFAULT_CROP_ORIGIN, LONG, 2, longs(&[12, 8])),
        (DEFAULT_CROP_SIZE, LONG, 2, longs(&[5976, 3984])),
        (DEFAULT_CROP_SIZE, RATIONAL, 2, longs(&[5976, 1, 3984, 1])),
    ];
    let far = u32::try_from(2 * FAR).unwrap();
    for (tag, typ, count, value) in cases {
        let label = format!("{tag:#06X}, type {typ}");
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd = builder.ifd();
        builder
            .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
            .blob_at(2 * FAR, &value);
        builder.raw(ifd, tag, typ, count, RawValue::Offset(far));
        let inline: [(u16, [u32; 2]); 4] = [
            (IMAGE_WIDTH, [6000, 0]),
            (IMAGE_LENGTH, [4000, 0]),
            (DEFAULT_CROP_ORIGIN, [12, 8]),
            (DEFAULT_CROP_SIZE, [5976, 3984]),
        ];
        for (other, values) in inline.into_iter().filter(|&(other, _)| other != tag) {
            if other == IMAGE_WIDTH || other == IMAGE_LENGTH {
                builder.long(ifd, other, &values[..1]);
            } else {
                builder.short(ifd, other, &values.map(|v| u16::try_from(v).unwrap()));
            }
        }
        let bytes = builder.build().bytes;
        // The file is sound, for a reader that does not fail.
        let metadata = read_bytes(bytes.clone());
        assert_eq!(metadata.raw_size, Some(RAW), "{label}");
        assert_eq!(metadata.image_size, Some(crop), "{label}");

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = read(&mut src, &tree).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{label}: {err:?}");
    }
}

#[test]
fn a_default_crop_of_another_count_than_two_is_not_read() {
    /// `values` as little-endian LONGs.
    fn longs(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    // Each of the default crop's tags of three values, as integers or
    // as fractions, stored far away, where every read fails. Its count
    // is checked before its values are read, so it gives no crop, and
    // reading the metadata succeeds, with the raw size as the image
    // size.
    let cases = [
        (DEFAULT_CROP_ORIGIN, LONG, longs(&[12, 8, 0])),
        (DEFAULT_CROP_SIZE, LONG, longs(&[5976, 3984, 0])),
        (DEFAULT_CROP_ORIGIN, RATIONAL, longs(&[12, 1, 8, 1, 0, 1])),
        (
            DEFAULT_CROP_SIZE,
            RATIONAL,
            longs(&[5976, 1, 3984, 1, 0, 1]),
        ),
    ];
    let far = u32::try_from(2 * FAR).unwrap();
    for (tag, typ, value) in cases {
        let label = format!("{tag:#06X}, type {typ}");
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd = builder.ifd();
        builder
            .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
            .long(ifd, IMAGE_WIDTH, &[RAW.width])
            .long(ifd, IMAGE_LENGTH, &[RAW.height])
            .blob_at(2 * FAR, &value);
        builder.raw(ifd, tag, typ, 3, RawValue::Offset(far));
        let other = if tag == DEFAULT_CROP_ORIGIN {
            (DEFAULT_CROP_SIZE, [5976, 3984])
        } else {
            (DEFAULT_CROP_ORIGIN, [12, 8])
        };
        builder.short(ifd, other.0, &other.1);
        let bytes = builder.build().bytes;
        // A reader that does not fail gives the same.
        let metadata = read_bytes(bytes.clone());
        assert_eq!(metadata.image_size, Some(RAW), "{label}");

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let read = read(&mut src, &tree).unwrap_or_else(|err| panic!("{label}: {err:?}"));
        assert_eq!(read.metadata.raw_size, Some(RAW), "{label}");
        assert_eq!(read.metadata.image_size, Some(RAW), "{label}");
    }
}
