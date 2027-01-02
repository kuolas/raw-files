// SPDX-License-Identifier: GPL-3.0-or-later

use super::testing::{directory, written};
use super::*;
use crate::canon_builder::{
    EF_NUMBER, Note, RF_NUMBER, SERIAL, color_data, compact, long_record, older, record, rf,
    sensor_info, settings, structure, wb_info,
};
use crate::error::ErrorKind;
use crate::metadata::camera_settings::image_area::ImageArea;
use crate::metadata::camera_settings::image_quality::ColorSpace;
use crate::metadata::camera_state::CameraState;
use crate::metadata::lens::LensIdentifier;
use crate::testing::{FAR, FailsFar, fraction};
use crate::tiff_builder::{IfdId, Order, RawValue, TiffBuilder};
use std::io::Cursor;

/// What the MakerNote that `note` writes adds to `standard`.
fn added_to(standard: Metadata, note: impl FnOnce(&mut TiffBuilder, IfdId)) -> Metadata {
    let (mut src, ifd) = written(note);
    let standard = Standard {
        metadata: standard,
        ..Standard::default()
    };
    metadata(&mut src, &ifd, standard, Picture::Raw).unwrap()
}

/// What it gives in a file whose standard tags record nothing.
fn alone(note: impl FnOnce(&mut TiffBuilder, IfdId)) -> Metadata {
    added_to(Metadata::default(), note)
}

#[test]
fn an_early_bodys_makernote_gives_the_camera_and_the_lens() {
    let metadata = alone(older);
    let camera = metadata.camera();
    assert_eq!(camera.serial_number(), Some(SERIAL.to_string().as_str()));
    assert_eq!(camera.owner_name(), Some("Claude Monet"));
    let lens = metadata.lens();
    assert_eq!(lens.recorded_model(), Some("EF24-105mm f/4L IS USM"));
    assert_eq!(lens.identifier(), Some(LensIdentifier::CanonEf(EF_NUMBER)));
    assert_eq!(lens.min_focal_length(), Some(fraction(24, 1)));
    assert_eq!(lens.max_focal_length(), Some(fraction(105, 1)));
    assert_eq!(lens.f_number_at_min_focal_length(), None);
    assert_eq!(lens.f_number_at_max_focal_length(), None);
}

#[test]
fn an_rf_bodys_makernote_gives_the_lens() {
    let metadata = alone(rf);
    // The owner's name is there, with no text in it.
    assert_eq!(metadata.camera().owner_name(), None);
    assert_eq!(metadata.camera().serial_number(), None);
    let lens = metadata.lens();
    assert_eq!(lens.recorded_model(), Some("RF24-105mm F4 L IS USM"));
    assert_eq!(lens.identifier(), Some(LensIdentifier::CanonRf(RF_NUMBER)));
}

#[test]
fn what_the_standard_tags_give_stays() {
    let mut standard = Metadata::default();
    standard.camera.serial_number = Some("0330113864".to_owned());
    standard.camera.owner_name = Some("Berthe Morisot".to_owned());
    standard.lens.recorded_model = Some("Exif's lens".to_owned());
    // One value of the range is enough: the four belong together.
    standard.lens.max_focal_length = Some(fraction(70, 1));
    let mut expected = standard.lens.clone();
    expected.identifier = Some(LensIdentifier::CanonEf(EF_NUMBER));
    let added = added_to(standard.clone(), older);
    assert_eq!(added.camera(), standard.camera());
    assert_eq!(added.lens(), &expected);
}

/// The CameraSettings of [`older`] is taken out, or put out of place, and every
/// value goes with it.
#[test]
fn a_makernote_without_a_sound_camera_settings_gives_nothing() {
    let sound = settings(46, EF_NUMBER, 1);
    let with = |numbers: Option<&[u16]>| {
        alone(|tiff, ifd| {
            older(tiff, ifd);
            tiff.short(ifd, FILE_INFO, &record(91, &[(61, RF_NUMBER)]));
            tiff.remove(ifd, CAMERA_SETTINGS);
            if let Some(numbers) = numbers {
                tiff.short(ifd, CAMERA_SETTINGS, numbers);
            }
        })
    };
    assert_ne!(with(Some(&sound)), Metadata::default());
    assert_eq!(with(None), Metadata::default());
    // Its numbers from the second on, and zeros, as in my JPEG of an EOS 300D.
    assert_eq!(with(Some(&sound[1..])), Metadata::default());
    assert_eq!(with(Some(&[0; 46])), Metadata::default());
    // What the standard tags gave stays.
    let mut standard = Metadata::default();
    standard.camera.recorded_model = Some("Canon EOS 300D DIGITAL".to_owned());
    let kept = added_to(standard.clone(), |tiff, ifd| {
        tiff.long(ifd, SERIAL_NUMBER, &[SERIAL]);
    });
    assert_eq!(kept, standard);
}

#[test]
fn a_file_info_that_is_not_sound_costs_the_rf_lens_alone() {
    let metadata = alone(|tiff, ifd| {
        rf(tiff, ifd);
        tiff.remove(ifd, FILE_INFO);
        tiff.short(ifd, FILE_INFO, &record(91, &[(61, RF_NUMBER)])[1..]);
    });
    assert_eq!(metadata.lens().identifier(), None);
    assert_eq!(metadata.lens().min_focal_length(), Some(fraction(24, 1)));
    assert!(metadata.lens().recorded_model().is_some());
}

#[test]
fn the_serial_number_is_given_where_its_form_is_decimal() {
    let with = |number: u32, form: Option<u32>| {
        let metadata = alone(|tiff, ifd| {
            tiff.short(ifd, CAMERA_SETTINGS, &settings(46, 1, 1)).long(
                ifd,
                SERIAL_NUMBER,
                &[number],
            );
            if let Some(form) = form {
                tiff.long(ifd, SERIAL_NUMBER_FORMAT, &[form]);
            }
        });
        metadata.camera().serial_number().map(str::to_owned)
    };
    let decimal = Some(0xA000_0000);
    assert_eq!(with(123_456, decimal).as_deref(), Some("123456"));
    assert_eq!(with(u32::MAX, decimal).as_deref(), Some("4294967295"));
    assert_eq!(with(0, decimal), None);
    for form in [None, Some(0x9000_0000), Some(0)] {
        assert_eq!(with(123_456, form), None, "{form:x?}");
    }
    // Nor does a form of another type say it.
    let metadata = alone(|tiff, ifd| {
        older(tiff, ifd);
        tiff.remove(ifd, SERIAL_NUMBER_FORMAT)
            .short(ifd, SERIAL_NUMBER_FORMAT, &[0xA000]);
    });
    assert_eq!(metadata.camera().serial_number(), None);
    assert!(metadata.camera().owner_name().is_some());
}

#[test]
fn an_owner_the_camera_does_not_know_is_none() {
    let named = |name: &str| {
        let metadata = alone(|tiff, ifd| {
            older(tiff, ifd);
            tiff.remove(ifd, OWNER_NAME).ascii(ifd, OWNER_NAME, name);
        });
        metadata.camera().owner_name().map(str::to_owned)
    };
    assert_eq!(named("unknown"), None);
    // Only the camera's own word, whole.
    for name in ["Unknown", "unknown painter"] {
        assert_eq!(named(name).as_deref(), Some(name));
    }
}

#[test]
fn a_lens_model_made_of_an_unknown_range_names_no_lens() {
    let named = |name: &str| {
        let metadata = alone(|tiff, ifd| {
            older(tiff, ifd);
            tiff.remove(ifd, LENS_MODEL).ascii(ifd, LENS_MODEL, name);
        });
        metadata.lens().recorded_model().map(str::to_owned)
    };
    assert_eq!(named("1-65535mm"), None);
    // Only the camera's own text, whole. A name can be a true range alone.
    for name in ["24-70mm", "1-65535mm f/1.4"] {
        assert_eq!(named(name).as_deref(), Some(name));
    }
}

#[test]
fn a_lens_model_of_dashes_alone_names_no_lens() {
    let metadata = alone(|tiff, ifd| {
        older(tiff, ifd);
        tiff.remove(ifd, LENS_MODEL).ascii(ifd, LENS_MODEL, "----");
    });
    assert_eq!(metadata.lens().recorded_model(), None);
}

#[test]
fn a_value_of_another_type_costs_itself_alone() {
    let metadata = alone(|tiff, ifd| {
        tiff.short(ifd, CAMERA_SETTINGS, &settings(46, EF_NUMBER, 1))
            .undefined(ifd, OWNER_NAME, b"Claude Monet")
            .short(ifd, SERIAL_NUMBER, &[7])
            .undefined(ifd, LENS_MODEL, b"EF50mm f/1.8 STM");
    });
    assert_eq!(metadata.camera(), Metadata::default().camera());
    assert_eq!(metadata.lens().recorded_model(), None);
    assert_eq!(
        metadata.lens().identifier(),
        Some(LensIdentifier::CanonEf(EF_NUMBER))
    );
}

#[test]
fn a_makernote_gives_the_cameras_state() {
    let state = |note: Note| alone(note).camera_state().clone();
    let expected = CameraState::default()
        .with_camera_temperature(25)
        .with_sequence_number(2)
        .with_roll(fraction(3565, 10))
        .with_pitch(fraction(21, 10));
    assert_eq!(state(rf), expected);
    // Its ShotInfo has a 0 in both places.
    assert_eq!(state(older), CameraState::default());
}

/// CameraSettings lies near the directory, and each record that is read after it far
/// away.
#[test]
fn a_reader_that_fails_at_a_record_is_an_error() {
    for tag in [FILE_INFO, SHOT_INFO, TIME_INFO, LEVEL_INFO] {
        let mut tiff = TiffBuilder::new(Order::Little);
        let ifd = tiff.ifd();
        tiff.unsorted(ifd)
            .short(ifd, CAMERA_SETTINGS, &settings(46, EF_NUMBER, 1))
            .undefined(ifd, 0x4001, &vec![0; usize::try_from(FAR).unwrap()]);
        match tag {
            TIME_INFO => tiff.long(ifd, tag, &[16, 0, 0, 0]),
            LEVEL_INFO => tiff.long(ifd, tag, &long_record(10, &[])),
            _ => tiff.short(ifd, tag, &record(34, &[])),
        };
        let bytes = tiff.build().bytes;
        let (_, ifd) = directory(bytes.clone());
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let given = metadata(&mut src, &ifd, Standard::default(), Picture::Raw);
        assert_eq!(given.unwrap_err().kind(), ErrorKind::Io, "{tag:#06x}");
    }
}

/// What `note` gives in a file whose picture has 6000 by 4000 pixels, of the kind
/// `picture`, and whose Exif tags leave the color space unnamed.
fn in_a(picture: Picture, note: Note) -> Metadata {
    let (mut src, ifd) = written(note);
    let mut standard = Standard {
        exif_is_uncalibrated: true,
        ..Standard::default()
    };
    standard.metadata = Metadata::default().with_image_size(Size {
        width: 6000,
        height: 4000,
    });
    metadata(&mut src, &ifd, standard, picture).unwrap()
}

#[test]
fn a_crop_and_an_unnamed_color_space_depend_on_the_picture() {
    let of = |picture| {
        let metadata = in_a(picture, rf);
        let crop = metadata.aspect_crop().map(|crop| crop.to_string());
        (crop, metadata.camera_settings().color_space())
    };
    let crop = Some("4000x4000 at (1000, 0)".to_owned());
    assert_eq!(of(Picture::Raw), (crop, Some(ColorSpace::AdobeRgb)));
    assert_eq!(of(Picture::Converted), (None, Some(ColorSpace::AdobeRgb)));
    assert_eq!(of(Picture::Rendered), (None, None));
}

#[test]
fn a_color_space_that_exif_names_stays() {
    let of = |uncalibrated, named: Option<ColorSpace>| {
        let (mut src, ifd) = written(rf);
        let mut standard = Standard {
            exif_is_uncalibrated: uncalibrated,
            ..Standard::default()
        };
        standard.metadata.camera_settings.color_space = named;
        let metadata = metadata(&mut src, &ifd, standard, Picture::Raw).unwrap();
        metadata.camera_settings().color_space()
    };
    assert_eq!(of(true, None), Some(ColorSpace::AdobeRgb));
    assert_eq!(of(true, Some(ColorSpace::Srgb)), Some(ColorSpace::Srgb));
    // A ColorSpace of another code, or none.
    assert_eq!(of(false, None), None);
}

#[test]
fn a_crop_to_aps_c_names_the_image_area_whatever_the_picture() {
    let cropped: Note = |tiff, ifd| {
        older(tiff, ifd);
        tiff.long(ifd, ASPECT_INFO, &[13, 6000, 4000, 0, 0]);
    };
    for picture in [Picture::Raw, Picture::Rendered, Picture::Converted] {
        let metadata = in_a(picture, cropped);
        let area = metadata.camera_settings().image_area();
        assert_eq!(area, Some(ImageArea::ApsC), "{picture:?}");
        assert_eq!(metadata.aspect_crop(), None, "{picture:?}");
    }
    // A body that the table of bodies does not hold: its sensor is not known.
    let ratio = in_a(Picture::Raw, rf);
    assert_eq!(ratio.camera_settings().image_area(), None);
}

/// The image area of a raw file of the body whose Model text is `model`, from the
/// MakerNote that `note` writes.
fn image_area_of(model: &str, note: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<ImageArea> {
    let mut standard = Metadata::default();
    standard.camera.recorded_make = Some("Canon".to_owned());
    standard.camera.recorded_model = Some(model.to_owned());
    added_to(standard, note).camera_settings().image_area()
}

#[test]
fn the_table_of_bodies_gives_the_sensor_that_the_image_area_names() {
    let uncropped = |tiff: &mut TiffBuilder, ifd| {
        older(tiff, ifd);
        tiff.long(ifd, ASPECT_INFO, &[0, 6000, 4000, 0, 0]);
    };
    let of = |model| image_area_of(model, uncropped);
    assert_eq!(of("Canon EOS R6m2"), Some(ImageArea::FullFrame));
    assert_eq!(of("Canon EOS R7"), Some(ImageArea::ApsC));
    // APS-H, a compact, and a body with no row.
    assert_eq!(of("Canon EOS-1D Mark IV"), None);
    assert_eq!(of("Canon PowerShot SX70 HS"), None);
    assert_eq!(of("Canon EOS 4000D"), None);
}

#[test]
fn a_makernote_with_no_aspect_info_is_of_the_whole_sensor() {
    let of = |note: Note| image_area_of("Canon EOS 5D", note);
    assert_eq!(of(older), Some(ImageArea::FullFrame));
    // One of four numbers may have named a crop. So may one that the walk skipped.
    let short: Note = |tiff, ifd| {
        older(tiff, ifd);
        tiff.long(ifd, ASPECT_INFO, &[0, 6000, 4000, 0]);
    };
    assert_eq!(of(short), None);
    let damaged: Note = |tiff, ifd| {
        older(tiff, ifd);
        tiff.raw(ifd, ASPECT_INFO, 99, 5, RawValue::Offset(8));
    };
    assert_eq!(of(damaged), None);
    // And one with no sound CameraSettings gives nothing.
    let unsound: Note = |tiff, ifd| {
        older(tiff, ifd);
        tiff.remove(ifd, CAMERA_SETTINGS);
    };
    assert_eq!(of(unsound), None);
}

#[test]
fn an_aspect_info_that_breaks_its_rule_gives_no_crop() {
    let of = |write: fn(&mut TiffBuilder, IfdId)| {
        let (mut src, ifd) = written(|tiff, ifd| {
            older(tiff, ifd);
            write(tiff, ifd);
        });
        let mut standard = Standard::default();
        standard.metadata.image_size = Some(Size {
            width: 6000,
            height: 4000,
        });
        let metadata = metadata(&mut src, &ifd, standard, Picture::Raw).unwrap();
        metadata.aspect_crop()
    };
    let info = |tiff: &mut TiffBuilder, ifd| {
        tiff.long(ifd, ASPECT_INFO, &[1, 4000, 4000, 1000, 0]);
    };
    assert!(of(info).is_some());
    assert_eq!(
        of(|tiff, ifd| _ = tiff.short(ifd, ASPECT_INFO, &[1, 4000, 4000, 1000, 0])),
        None
    );
    assert_eq!(
        of(|tiff, ifd| _ = tiff.long(ifd, ASPECT_INFO, &[1, 4000, 4000, 1000])),
        None
    );
    // Without the picture's size, the rectangle has no frame.
    assert_eq!(alone(rf).aspect_crop(), None);
}

/// [`compact`] with a SensorInfo and a ColorData of version 5, whose levels count in units
/// of 14 bits.
fn with_color_data(tiff: &mut TiffBuilder, ifd: IfdId) {
    let numbers = [
        (63, 2503),
        (64, 1024),
        (65, 1024),
        (66, 1407),
        (231, 1022),
        (697, 16383),
    ];
    compact(tiff, ifd);
    tiff.short(ifd, SENSOR_INFO, &sensor_info((24, 16), [4, 2, 21, 13]))
        .short(ifd, COLOR_DATA, &color_data(5, 1227, &numbers));
}

/// [`compact`] with a ColorData of version -3, which is stored as bytes.
fn with_color_data_bytes(tiff: &mut TiffBuilder, ifd: IfdId) {
    let numbers = [(71, 1709), (72, 1024), (73, 1024), (74, 2215), (662, 11202)];
    let record = color_data(-3, 2560, &numbers);
    let bytes: Vec<u8> = record.iter().flat_map(|n| n.to_le_bytes()).collect();
    compact(tiff, ifd);
    tiff.undefined(ifd, COLOR_DATA, &bytes);
}

/// [`compact`] with the white balances of a PowerShot G9, of which ShotInfo names the
/// first custom one.
fn with_wb_info(tiff: &mut TiffBuilder, ifd: IfdId) {
    compact(tiff, ifd);
    tiff.remove(ifd, SHOT_INFO)
        .short(ifd, SHOT_INFO, &record(34, &[(7, 15)]))
        .byte(ifd, WB_INFO, &wb_info(66, [820, 1901, 1584, 820]));
}

/// The seeds of the `canon_makernote` fuzz target: each note as a CR3 holds it,
/// after the header.
///
/// The last three are a compact's with what develops a CR2's raw data: a ColorData of
/// SHORTs beside a SensorInfo, one of bytes, and the record of the PowerShot G9.
fn seeds() -> [(&'static str, Vec<u8>); 6] {
    let seed = |note: Note| structure(note)[8..].to_vec();
    [
        ("rf.bin", seed(rf)),
        ("older.bin", seed(older)),
        ("compact.bin", seed(compact)),
        ("color-data.bin", seed(with_color_data)),
        ("color-data-bytes.bin", seed(with_color_data_bytes)),
        ("wb-info.bin", seed(with_wb_info)),
    ]
}

/// Where the seeds of the `canon_makernote` fuzz target are committed.
fn seeds_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/canon_makernote")
}

#[test]
fn the_fuzz_entry_holds_on_its_seeds() {
    for (name, seed) in seeds() {
        let metadata = crate::formats::fuzz_canon_makernote(&seed).expect(name);
        assert!(metadata.camera_settings().focus_mode().is_some(), "{name}");
        // Each seed cut short anywhere, and with any byte turned over, holds too.
        for at in 0..seed.len() {
            let _ = crate::formats::fuzz_canon_makernote(&seed[..at]);
            let mut other = seed.clone();
            other[at] ^= 0xFF;
            let _ = crate::formats::fuzz_canon_makernote(&other);
        }
    }
    assert!(crate::formats::fuzz_canon_makernote(b"").is_none());
}

/// Writes the seeds to `fuzz/seeds/canon_makernote`. Run it by hand after changing a
/// note: `cargo test write_fuzz_seeds -- --ignored`, which writes the other targets'
/// seeds too.
#[test]
#[ignore = "writes the seed files; run it to regenerate them"]
fn write_fuzz_seeds() {
    let dir = seeds_dir();
    std::fs::create_dir_all(&dir).unwrap();
    for (name, bytes) in seeds() {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
}

/// The committed seed files hold the seeds' bytes. Skipped where `fuzz/Cargo.toml`
/// is missing, as in the packaged crate; with it, every seed file must exist and
/// match.
#[test]
fn the_canon_makernote_fuzz_seeds_match_the_notes() {
    let fuzz_manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/Cargo.toml");
    if !fuzz_manifest.is_file() {
        eprintln!(
            "skipped: {} does not exist, as in the packaged crate",
            fuzz_manifest.display()
        );
        return;
    }
    for (name, bytes) in seeds() {
        let committed = std::fs::read(seeds_dir().join(name)).ok();
        assert!(
            committed.as_deref() == Some(&bytes[..]),
            "fuzz/seeds/canon_makernote/{name} is missing or differs from its note: \
             run `cargo test write_fuzz_seeds -- --ignored`"
        );
    }
}

/// 10:20:30 on 1 May 2024, with the offset from UTC `offset`, if any.
fn time(offset: Option<i16>) -> DateTime {
    let time = DateTime::new(2024, 5, 1, 10, 20, 30).unwrap();
    offset.map_or(time, |minutes| time.with_offset_minutes(minutes).unwrap())
}

/// The capture time and the digitized time in a file whose standard tags gave `taken`
/// and `digitized`, and whose MakerNote has TimeInfo with the time zone `zone` and
/// daylight saving time on.
fn times(taken: Option<DateTime>, digitized: Option<DateTime>, zone: i32) -> [Option<DateTime>; 2] {
    let standard = Metadata {
        capture_time: taken,
        digitized_time: digitized,
        ..Metadata::default()
    };
    let metadata = added_to(standard, |tiff, ifd| {
        tiff.short(ifd, CAMERA_SETTINGS, &settings(46, EF_NUMBER, 1))
            .long(ifd, TIME_INFO, &[16, zone.cast_unsigned(), 20, 60]);
    });
    assert_eq!(
        metadata.camera_settings().daylight_saving_time(),
        Some(true)
    );
    [metadata.capture_time(), metadata.digitized_time()]
}

#[test]
fn the_clocks_time_zone_is_the_offset_of_a_time_without_one() {
    let (bare, exif) = (Some(time(None)), Some(time(Some(-300))));
    let clock = Some(time(Some(60)));
    // The hour of daylight saving time is in the zone already.
    assert_eq!(times(bare, bare, 60), [clock, clock]);
    // Exif's offset stays, and each time is filled on its own.
    assert_eq!(times(exif, exif, 60), [exif, exif]);
    assert_eq!(times(exif, bare, 60), [exif, clock]);
    assert_eq!(times(bare, exif, 60), [clock, exif]);
    // A time that is not there gets nothing.
    assert_eq!(times(None, bare, 60), [None, clock]);
    assert_eq!(times(None, None, 60), [None, None]);
}

#[test]
fn a_time_zone_of_more_than_14_hours_is_no_offset() {
    let bare = Some(time(None));
    for zone in [-840, 840] {
        let expected = Some(time(Some(i16::try_from(zone).unwrap())));
        assert_eq!(times(bare, bare, zone), [expected, expected], "{zone}");
    }
    // The last is an offset of 60 minutes in the other byte order.
    for zone in [-841, 841, 0x3C00_0000] {
        assert_eq!(times(bare, bare, zone), [bare, bare], "{zone}");
    }
}

#[test]
fn a_time_info_that_is_no_sound_record_gives_nothing() {
    let given = |note: fn(&mut TiffBuilder, IfdId)| {
        let standard = Metadata::default().with_capture_time(time(None));
        let metadata = added_to(standard, |tiff, ifd| {
            tiff.short(ifd, CAMERA_SETTINGS, &settings(46, EF_NUMBER, 1));
            note(tiff, ifd);
        });
        let offset = metadata.capture_time().unwrap().offset_minutes();
        (offset, metadata.camera_settings().daylight_saving_time())
    };
    let sound = given(|tiff, ifd| _ = tiff.long(ifd, TIME_INFO, &[16, 60, 20, 60]));
    assert_eq!(sound, (Some(60), Some(true)));
    // Another type, another length, and none.
    assert_eq!(
        given(|tiff, ifd| _ = tiff.short(ifd, TIME_INFO, &[8, 60, 20, 60])),
        (None, None)
    );
    assert_eq!(
        given(|tiff, ifd| _ = tiff.long(ifd, TIME_INFO, &[12, 60, 20, 60])),
        (None, None)
    );
    assert_eq!(given(|_, _| ()), (None, None));
}
