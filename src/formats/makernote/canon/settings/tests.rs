// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{check_codes, record_of, written};
use super::super::{AF_MICRO_ADJ, COLOR_SPACE, PROCESSING_INFO, SHOT_INFO, TIME_INFO};
use super::*;
use crate::canon_builder::{record, signed};
use crate::error::ErrorKind;
use crate::metadata::camera_settings::flash::FlashMode;
use crate::metadata::camera_settings::white_balance::FluorescentLamp;
use crate::testing::{FAR, FailsFar, signed_fraction};
use crate::tiff_builder::{IfdId, Order, RawValue, TiffBuilder};
use std::io::Cursor;

/// The numbers of a record that holds `numbers` at their places, as long as a newer
/// body writes it.
fn long(numbers: &[(usize, u16)]) -> Record {
    record_of(&record(73, numbers)).unwrap()
}

/// What the MakerNote that `note` writes adds to `exif`, with the CameraSettings of
/// `camera` and the FileInfo of `file_info`.
fn added(
    exif: CameraSettings,
    camera: &Record,
    file_info: Option<&Record>,
    unnamed_color_space: bool,
    note: impl FnOnce(&mut TiffBuilder, IfdId),
) -> CameraSettings {
    let (mut src, ifd) = written(note);
    let shot_info = Record::read(&mut src, &ifd, rules::SHOT_INFO).unwrap();
    camera_settings(
        &mut src,
        &ifd,
        exif,
        camera,
        shot_info.as_ref(),
        file_info,
        unnamed_color_space,
    )
    .unwrap()
}

/// What the directory that `note` writes gives alone.
fn alone(note: impl FnOnce(&mut TiffBuilder, IfdId)) -> CameraSettings {
    added(CameraSettings::default(), &long(&[]), None, false, note)
}

#[test]
fn the_white_balance_is_named_by_the_codes_that_files_hold() {
    check_codes(
        white_balance_mode,
        &[
            (&[1], WhiteBalanceMode::Daylight),
            (&[2], WhiteBalanceMode::Cloudy),
            (&[3], WhiteBalanceMode::Tungsten),
            (&[4], WhiteBalanceMode::Fluorescent),
            (&[5], WhiteBalanceMode::Flash),
            (&[6, 15, 16], WhiteBalanceMode::Custom),
            (&[9], WhiteBalanceMode::ColorTemperature),
            (&[23], WhiteBalanceMode::Auto),
        ],
    );
}

#[test]
fn the_shutter_the_focus_and_the_stabilization_are_named_by_their_codes() {
    check_codes(
        shutter,
        &[
            (&[0], Shutter::Mechanical),
            (&[1], Shutter::ElectronicFrontCurtain),
            (&[2], Shutter::Electronic),
        ],
    );
    check_codes(
        focus_mode,
        &[
            (&[0, 4, 256], FocusMode::Single),
            (&[1, 5, 257], FocusMode::Continuous),
            (&[2, 258], FocusMode::Automatic),
            (&[3, 6], FocusMode::Manual),
            (&[519], FocusMode::FullTime),
        ],
    );
    check_codes(
        stabilization,
        &[
            (&[0, 256], Stabilization::off()),
            (&[1, 2, 3, 4, 257, 258, 259, 260], Stabilization::on()),
        ],
    );
    check_codes(daylight_saving_time, &[(&[0], false), (&[60], true)]);
}

#[test]
fn auto_iso_is_off_where_the_photographer_set_an_iso() {
    for code in 0..=0xFFFF {
        let expected = match code {
            14 | 15 => Some(true),
            // What many EOS bodies write, whether or not auto ISO was on.
            0x7FFF => None,
            0x4001..=0x7FFF => Some(false),
            _ => None,
        };
        assert_eq!(auto_iso(code), expected, "{code}");
    }
    let of = |code: u16| {
        let camera = long(&[(16, code)]);
        let note = |tiff: &mut TiffBuilder, ifd| _ = tiff.short(ifd, COLOR_SPACE, &[1]);
        added(CameraSettings::default(), &camera, None, false, note).auto_iso()
    };
    assert_eq!(of(15), Some(true));
    assert_eq!(of(0x4000 + 200), Some(false));
}

#[test]
fn the_raw_size_is_given_only_where_the_file_has_raw_data() {
    let of = |code: u32, picture| {
        let code = u16::try_from(code).unwrap();
        raw_image_size(&long(&[(46, code)]), picture)
    };
    let named: [(&[u32], _); 3] = [
        (&[0], RawImageSize::Large),
        (&[1], RawImageSize::Medium),
        (&[2], RawImageSize::Small),
    ];
    check_codes(|code| of(code, Picture::Raw), &named);
    check_codes(|code| of(code, Picture::Converted), &named);
    check_codes(|code| of(code, Picture::Rendered), &[]);
    // A body from before small raws: its record ends one number before.
    let early = record_of(&record(46, &[])).unwrap();
    assert_eq!(raw_image_size(&early, Picture::Raw), None);
}

#[test]
fn the_jpeg_quality_is_given_only_in_a_picture_file() {
    let of = |code: u32, picture| {
        let code = u16::try_from(code).unwrap();
        jpeg_quality(&long(&[(3, code)]), picture)
    };
    let named: [(&[u32], _); 4] = [
        (&[1], JpegQuality::Economy),
        (&[2], JpegQuality::Normal),
        (&[3], JpegQuality::Fine),
        (&[5], JpegQuality::SuperFine),
    ];
    check_codes(|code| of(code, Picture::Rendered), &named);
    check_codes(|code| of(code, Picture::Raw), &[]);
    check_codes(|code| of(code, Picture::Converted), &[]);
}

#[test]
fn the_white_balance_puts_its_mode_in_place_of_exifs_where_it_names_one() {
    let exif = WhiteBalance::default()
        .with_mode(WhiteBalanceMode::Fluorescent)
        .with_fluorescent_lamp(FluorescentLamp::White);
    let of = |code| white_balance(exif.clone(), code, None);
    // A lamp belongs to a fluorescent white balance alone.
    let daylight = WhiteBalance::default().with_mode(WhiteBalanceMode::Daylight);
    assert_eq!(of(Some(1)), daylight);
    assert_eq!(of(Some(4)), exif);
    // Auto, whose code compacts write in scenes with a white balance of their own;
    // shade, which no file holds; and no ShotInfo.
    for code in [Some(0), Some(8), None] {
        assert_eq!(of(code), exif, "{code:?}");
    }
}

#[test]
fn a_powershots_two_custom_white_balances_are_its_preset_slots() {
    let slot = |code| white_balance(WhiteBalance::default(), Some(code), None).preset_slot();
    assert_eq!((slot(15), slot(16)), (Some(1), Some(2)));
    for code in [0, 1, 6, 9, 14, 17, 18] {
        assert_eq!(slot(code), None, "{code}");
    }
}

#[test]
fn a_color_temperature_is_given_only_where_the_photographer_chose_one() {
    let of = |code, kelvin| {
        let info = long(&[(9, kelvin)]);
        white_balance(WhiteBalance::default(), Some(code), Some(&info)).color_temperature()
    };
    assert_eq!(of(9, 3200), Some(3200));
    // Every file holds a number there, whatever its white balance.
    for code in [0, 1, 6, 15, 23] {
        assert_eq!(of(code, 5200), None, "{code}");
    }
    assert_eq!(of(9, 0), None);
    // A record that ends before it, and none.
    let short = record_of(&record(9, &[])).unwrap();
    for info in [Some(&short), None] {
        let white_balance = white_balance(WhiteBalance::default(), Some(9), info);
        assert_eq!(white_balance.color_temperature(), None);
    }
}

#[test]
fn the_correction_is_signed_as_its_axes_are_named() {
    let of = |amber, green| {
        let numbers = record(14, &[(12, signed(amber)), (13, signed(green))]);
        let fine_tune = fine_tune(&record_of(&numbers).unwrap()).unwrap();
        (fine_tune.amber_blue(), fine_tune.green_magenta())
    };
    let steps = |blue, magenta| (signed_fraction(blue, 1), signed_fraction(magenta, 1));
    // To blue and to green, to amber and to magenta, none, and the numbers' limits.
    assert_eq!(of(-9, 4), steps(9, -4));
    assert_eq!(of(2, -6), steps(-2, 6));
    assert_eq!(of(0, 0), steps(0, 0));
    assert_eq!(of(i16::MIN, i16::MAX), steps(32768, -32767));
    // A record that ends before the second.
    let short = record_of(&record(13, &[(12, 3)])).unwrap();
    assert_eq!(fine_tune(&short), None);
}

#[test]
fn the_color_space_is_the_makernotes_only_where_the_standard_tags_leave_it_unnamed() {
    let of = |code: u16, unnamed| {
        let note = |tiff: &mut TiffBuilder, ifd| _ = tiff.short(ifd, COLOR_SPACE, &[code]);
        added(CameraSettings::default(), &long(&[]), None, unnamed, note).color_space()
    };
    assert_eq!(of(2, true), Some(ColorSpace::AdobeRgb));
    assert_eq!(of(2, false), None);
    // What a file with HDR shooting on holds, and sRGB, which Exif names itself.
    for code in [0, 1, 3, 0xFFFF] {
        assert_eq!(of(code, true), None, "{code}");
    }
}

#[test]
fn the_release_mode_is_the_drive_mode_unless_a_self_timer_ran() {
    let of = |timer: u16, drive: u16| release_mode(&long(&[(2, timer), (5, drive)]));
    let single = |code| [0, 6, 9].contains(&code);
    let continuous = |code| [1, 3, 4, 5, 8, 10].contains(&code);
    for drive in 0..=0xFFFF {
        let expected = match drive {
            code if single(code) => Some(ReleaseMode::Single),
            code if continuous(code) => Some(ReleaseMode::Continuous),
            _ => None,
        };
        assert_eq!(of(0, drive), expected, "{drive}");
    }
    // Two seconds, ten, and ten that the photographer set.
    for timer in [20, 100, 16484] {
        assert_eq!(of(timer, 0), Some(ReleaseMode::SelfTimer), "{timer}");
        for drive in [1, 5, 6, 11] {
            assert_eq!(of(timer, drive), None, "{timer}, {drive}");
        }
    }
    assert_eq!(of(signed(-1), 0), None);
}

#[test]
fn the_bracketing_is_off_only_where_every_place_says_so() {
    let shot = |code: i16| long(&[(16, signed(code))]);
    let file = |second: u16, white_balance: u16| long(&[(3, second), (9, white_balance)]);
    let of =
        |exposure, file: Option<Record>, focus| bracketing(&shot(exposure), file.as_ref(), focus);
    assert_eq!(of(0, Some(file(0, 0)), Some(0)), Some(Bracketing::Off));
    // With no FileInfo, a white balance bracketing would not show.
    assert_eq!(of(0, None, Some(0)), None);
    // Nor with one that ends before its place.
    let short = record_of(&record(9, &[])).unwrap();
    assert_eq!(of(0, Some(short), Some(0)), None);
    // The second record names another kind, or focus bracketing was on or is damaged.
    assert_eq!(of(0, Some(file(3, 0)), Some(0)), None);
    assert_eq!(of(0, Some(file(0, 0)), Some(1)), None);
    assert_eq!(of(0, Some(file(0, 0)), None), None);
    // An early body has no FileInfo, and the second record is 0 on one file.
    for code in [-1, 1, 2, 3] {
        assert_eq!(
            of(code, None, Some(0)),
            Some(Bracketing::Exposure),
            "{code}"
        );
        let with_file_info = of(code, Some(file(0, 0)), Some(0));
        assert_eq!(with_file_info, Some(Bracketing::Exposure), "{code}");
    }
    for code in [1, 2] {
        let white_balance = of(0, Some(file(0, code)), Some(0));
        assert_eq!(white_balance, Some(Bracketing::WhiteBalance), "{code}");
        // Two kinds at once.
        assert_eq!(of(-1, Some(file(0, code)), Some(0)), None);
    }
    assert_eq!(of(0, Some(file(0, 3)), Some(0)), None);
    for code in [-2, 4, i16::MAX] {
        assert_eq!(of(code, Some(file(0, 0)), Some(0)), None, "{code}");
    }
}

#[test]
fn exifs_bracketing_stays_where_the_makernote_gives_none() {
    let exif = || CameraSettings::default().with_bracketing(Bracketing::Exposure);
    let of = |file_info: Option<&Record>, focus: Option<&[u32]>| {
        let settings = added(exif(), &long(&[]), file_info, false, |tiff, ifd| {
            tiff.short(ifd, SHOT_INFO, &record(34, &[]));
            if let Some(focus) = focus {
                tiff.long(ifd, FOCUS_BRACKETING_INFO, focus);
            }
        });
        settings.bracketing()
    };
    let file_info = long(&[]);
    assert_eq!(of(None, None), Some(Bracketing::Exposure));
    assert_eq!(of(Some(&file_info), None), Some(Bracketing::Off));
    assert_eq!(of(Some(&file_info), Some(&[8, 0])), Some(Bracketing::Off));
    // On, and a record that does not start with its length.
    for focus in [&[8, 1], &[9, 0]] {
        let given = of(Some(&file_info), Some(focus));
        assert_eq!(given, Some(Bracketing::Exposure), "{focus:?}");
    }
}

#[test]
fn a_skipped_record_of_focus_bracketing_denies_off() {
    let file_info = long(&[]);
    let of = |tag: u16, typ: u16, count: u32, at: u32| {
        let settings = added(
            CameraSettings::default(),
            &long(&[]),
            Some(&file_info),
            false,
            |tiff, ifd| {
                tiff.short(ifd, SHOT_INFO, &record(34, &[])).raw(
                    ifd,
                    tag,
                    typ,
                    count,
                    RawValue::Offset(at),
                );
            },
        );
        settings.bracketing()
    };
    // Its value lies past the end of the file, so the directory keeps no such entry.
    assert_eq!(of(FOCUS_BRACKETING_INFO, 4, 9, 1 << 20), None);
    // Another skipped entry is not it: the empty one that the EOS M, 100D and 700D
    // write, and one past the end of the file.
    assert_eq!(of(0, 0, 0, 0), Some(Bracketing::Off));
    assert_eq!(of(0x4059, 4, 10, 1 << 20), Some(Bracketing::Off));
}

#[test]
fn af_microadjustment_gives_a_whole_number_of_steps() {
    let of = |numbers: [i32; 3]| {
        let [mode, amount, divisor] = numbers.map(i32::cast_unsigned);
        let settings = alone(|tiff, ifd| {
            tiff.long(ifd, AF_MICRO_ADJ, &[20, mode, amount, divisor, 0]);
        });
        settings.af_fine_tune()
    };
    let on = AfFineTune::on();
    assert_eq!(of([0, 0, 10]), Some(AfFineTune::off()));
    // An amount that is not in effect is not given.
    assert_eq!(of([0, 20, 10]), Some(AfFineTune::off()));
    assert_eq!(of([2, 20, 10]), Some(on.with_value(2)));
    assert_eq!(of([2, -150, 10]), Some(on.with_value(-15)));
    assert_eq!(of([1, 0, 10]), Some(on.with_value(0)));
    // No fraction, none that is whole, and one whose result does not fit.
    for [amount, divisor] in [[0, 0], [15, 10], [i32::MIN, -1]] {
        assert_eq!(of([2, amount, divisor]), Some(on), "{amount}/{divisor}");
    }
    // What the EOS 7D writes.
    assert_eq!(of([3, 0, 0]), None);
    assert_eq!(of([-1, 10, 10]), None);
}

#[test]
fn the_flash_gains_its_source_control_and_sync_from_its_bits() {
    let parts = |bits: u16| {
        let flash = flash(Flash::fired(), &long(&[(29, bits)]), None);
        (flash.source(), flash.control(), flash.sync())
    };
    let (built_in, external) = (Some(FlashSource::BuiltIn), Some(FlashSource::External));
    let (ttl, manual) = (Some(FlashControl::Ttl), Some(FlashControl::Manual));
    // The built-in flash and a flash unit with E-TTL.
    assert_eq!(parts(0x2008), (built_in, ttl, None));
    assert_eq!(parts(0x4008), (external, ttl, None));
    // TTL, A-TTL, manual, and both.
    assert_eq!(parts(0x4002), (external, ttl, None));
    assert_eq!(parts(0x4004), (external, ttl, None));
    assert_eq!(parts(0x4001), (external, manual, None));
    assert_eq!(parts(0x4009), (external, None, None));
    // The second curtain, and high-speed sync, which has no word.
    let rear = Some(FlashSync::RearCurtain);
    assert_eq!(parts(0x4088), (external, ttl, rear));
    assert_eq!(parts(0x4818), (external, ttl, None));
    // The bits that a body without a flash writes, none, and two sources.
    for bits in [0x0008, 0x0088, 0, 0x6088] {
        assert_eq!(parts(bits), (None, None, None), "{bits:#06x}");
    }
}

#[test]
fn what_exif_says_of_the_flash_stays() {
    let exif = Flash::fired()
        .with_mode(FlashMode::Fill)
        .with_red_eye_reduction(true)
        .with_return_light(true);
    let shot_info = long(&[(15, 32)]);
    let expected = exif
        .with_source(FlashSource::BuiltIn)
        .with_control(FlashControl::Ttl)
        .with_compensation(signed_fraction(3, 3));
    let camera = long(&[(29, 0x2008)]);
    assert_eq!(flash(exif, &camera, Some(&shot_info)), expected);
    // Without a flash in the Exif tags, there is nothing for the parts to belong to.
    let note = |tiff: &mut TiffBuilder, ifd| {
        tiff.short(ifd, SHOT_INFO, &record(34, &[(15, 32)]));
    };
    let settings = added(CameraSettings::default(), &camera, None, false, note);
    assert_eq!(settings.flash(), None);
}

#[test]
fn the_flash_compensation_counts_thirds_as_the_camera_rounds_them() {
    for (steps, numerator, denominator) in [
        (0, 0, 3),
        (12, 1, 3),
        (20, 2, 3),
        (32, 3, 3),
        (52, 5, 3),
        (-12, -1, 3),
        (-52, -5, 3),
        (-64, -6, 3),
        // Half an EV, and a number that is neither.
        (16, 16, 32),
        (-48, -48, 32),
        (13, 13, 32),
    ] {
        let expected = signed_fraction(numerator, denominator);
        assert_eq!(flash_compensation(steps), expected, "{steps}");
    }
}

#[test]
fn a_record_of_another_type_costs_its_own_values_alone() {
    let settings = alone(|tiff, ifd| {
        tiff.long(ifd, SHOT_INFO, &[8, 1])
            .long(ifd, PROCESSING_INFO, &[8, 1])
            .short(ifd, AF_MICRO_ADJ, &[10, 0, 0, 10, 0])
            .short(ifd, TIME_INFO, &[8, 0, 0, 60]);
    });
    // CameraSettings, all of zeros here, gives the rest.
    let expected = CameraSettings::default()
        .with_focus_mode(FocusMode::Single)
        .with_release_mode(ReleaseMode::Single)
        .with_stabilization(Stabilization::off());
    assert_eq!(settings, expected);
}

#[test]
fn a_reader_that_fails_at_a_record_is_an_error() {
    // Each record that is read here, far from the directory.
    for tag in [
        PROCESSING_INFO,
        AF_MICRO_ADJ,
        FOCUS_BRACKETING_INFO,
        TIME_INFO,
    ] {
        let mut tiff = TiffBuilder::new(Order::Little);
        let ifd = tiff.ifd();
        tiff.unsorted(ifd)
            .undefined(ifd, 0x4001, &vec![0; usize::try_from(FAR).unwrap()]);
        match tag {
            AF_MICRO_ADJ | FOCUS_BRACKETING_INFO | TIME_INFO => {
                tiff.long(ifd, tag, &[16, 0, 0, 0]);
            }
            _ => _ = tiff.short(ifd, tag, &[8, 0, 0, 0]),
        }
        let bytes = tiff.build().bytes;
        let (_, ifd) = super::super::testing::directory(bytes.clone());
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let settings = CameraSettings::default();
        let given = camera_settings(&mut src, &ifd, settings, &long(&[]), None, None, false);
        assert_eq!(given.unwrap_err().kind(), ErrorKind::Io, "{tag:#06x}");
    }
}
