// SPDX-License-Identifier: GPL-3.0-or-later

//! The black level and the white balance's gains of a Nikon file's raw data,
//! read by `CameraFile::read_raw_image` from tiny files built in code
//! ([`support::built_raw`]).
//!
//! The black level is given as recorded and on the samples' scale, at 12
//! and at 14 bits. The gains come from WB_RBLevels, or from ColorBalance in
//! a file that has none, encrypted or not, or from a compact camera's own record,
//! which can hold a black level too. A tag that is missing, damaged
//! or out of range costs its own value and nothing else of the image.
//!
//! A file that records no level gives the one raw-files measured on files of
//! its body, and one of a body it did not measure gives none.

mod support;

use raw_files::{
    BlackLevels, CameraFile, CfaColor, Limits, Mosaic, Options, RawImage, Size, WhiteBalanceGains,
};
use support::built_raw::{CFA_PATTERN, MadeBy, RawFile, words};
use support::nef::{IN_TABLE, TABLE_KEY, nikon_apply};
use support::nikon_codes::{LOSSLESS_12, LOSSLESS_14, encode, lossless_block};
use support::tiff_builder::{IfdId, ORDERS, Order, TiffBuilder};

/// The MakerNote's tags the tests write.
const ISO: u16 = 0x0002;
const WB_RB_LEVELS: u16 = 0x000C;
/// The record of a compact camera.
const COMPACT_COLOR: u16 = 0x0014;
const SERIAL_NUMBER: u16 = 0x001D;
const BLACK_LEVEL: u16 = 0x003D;
const NEF_COMPRESSION: u16 = 0x0093;
const COLOR_BALANCE: u16 = 0x0097;
const SHUTTER_COUNT: u16 = 0x00A7;

/// The D600's white level, as `docs/formats/measured-levels.md` lists it.
const WHITE_OF_THE_D600: f32 = 15406.0;

/// The gains 2.5 and 1.25 as WB_RBLevels records them: red, blue and two
/// greens, in 1/256 steps.
const LEVELS: [(u32, u32); 4] = [(640, 256), (320, 256), (256, 256), (256, 256)];

/// The mosaic of the file `bytes`.
fn any_mosaic(bytes: &[u8]) -> Mosaic {
    let image = CameraFile::from_bytes(bytes).unwrap().read_raw_image();
    match image {
        Ok(Some(RawImage::Mosaic(mosaic))) => {
            assert_eq!(mosaic.damage(), None);
            mosaic
        }
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The mosaic of the file `bytes`, which gives no white level.
fn mosaic(bytes: &[u8]) -> Mosaic {
    let mosaic = any_mosaic(bytes);
    let white = (mosaic.white_level(), mosaic.recorded_white_level());
    assert_eq!(white, (None, None));
    mosaic
}

/// The mosaic of a file of `model`: 14-bit samples, compressed without loss,
/// taken at `iso`, whose MakerNote `change` changes.
fn lossless_mosaic(
    model: &'static str,
    iso: u16,
    change: impl FnOnce(&mut TiffBuilder, IfdId),
) -> Mosaic {
    let order = Order::Big;
    let strip = encode(&[300; 8], 4, LOSSLESS_14, None).bytes();
    let file = RawFile {
        model,
        ..RawFile::nikon_compressed(order, (4, 2), 14, strip, lossless_block(order))
    };
    let bytes = file.build_with_makernote(|builder, makernote| {
        builder
            .short(makernote, ISO, &[0, iso])
            .short(makernote, NEF_COMPRESSION, &[3]);
        change(builder, makernote);
    });
    any_mosaic(&bytes)
}

/// A file of eight 14-bit samples in 16-bit words.
fn words_file(order: Order) -> RawFile {
    RawFile::nikon(order, (4, 2), vec![words(order, &[1000; 8])])
}

/// A file of eight 12-bit samples, compressed, as no layout decoded holds
/// 12-bit samples otherwise.
fn file_of_12_bits(order: Order) -> RawFile {
    let strip = encode(&[300; 8], 4, LOSSLESS_12, None).bytes();
    RawFile::nikon_compressed(order, (4, 2), 12, strip, lossless_block(order))
}

/// The mosaic of a file of 14-bit samples whose MakerNote `change` changes.
fn with_makernote(order: Order, change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Mosaic {
    mosaic(&words_file(order).build_with_makernote(change))
}

/// Four black levels, in rows from the top.
fn black(levels: [f32; 4]) -> Option<BlackLevels> {
    let tile = Size {
        width: 2,
        height: 2,
    };
    Some(BlackLevels::new(tile, &levels).unwrap())
}

/// Gains of `red` and `blue`, green's 1.
fn gains(red: f32, blue: f32) -> Option<WhiteBalanceGains> {
    let gains = WhiteBalanceGains::default()
        .with_gain(CfaColor::Red, red)
        .and_then(|gains| gains.with_gain(CfaColor::Green, 1.0))
        .and_then(|gains| gains.with_gain(CfaColor::Blue, blue));
    Some(gains.unwrap())
}

#[test]
fn a_recorded_black_level_is_scaled_to_samples_of_12_bits() {
    for order in ORDERS {
        let write = |builder: &mut TiffBuilder, makernote| {
            builder.short(makernote, BLACK_LEVEL, &[1008, 1010, 1012, 1014]);
        };
        let recorded = black([1008.0, 1010.0, 1012.0, 1014.0]);

        let at_14 = with_makernote(order, write);
        assert_eq!(at_14.bit_depth(), 14);
        assert_eq!(
            at_14.recorded_black_levels().cloned(),
            recorded,
            "{order:?}"
        );
        assert_eq!(at_14.black_levels().cloned(), recorded, "{order:?}");

        let at_12 = mosaic(&file_of_12_bits(order).build_with_makernote(write));
        assert_eq!(at_12.bit_depth(), 12);
        assert_eq!(
            at_12.recorded_black_levels().cloned(),
            recorded,
            "{order:?}"
        );
        assert_eq!(
            at_12.black_levels().cloned(),
            black([252.0, 252.5, 253.0, 253.5])
        );
    }
}

#[test]
fn a_black_level_above_every_sample_is_only_a_recorded_one() {
    let order = Order::Little;
    let highest = with_makernote(order, |builder, makernote| {
        builder.short(makernote, BLACK_LEVEL, &[16383; 4]);
    });
    assert_eq!(highest.black_levels().cloned(), black([16383.0; 4]));
    // The highest sample of 12 bits is 4095, a quarter of 16380.
    for (recorded, expected) in [(16380, black([4095.0; 4])), (16381, None)] {
        let bytes = file_of_12_bits(order).build_with_makernote(|builder, makernote| {
            builder.short(makernote, BLACK_LEVEL, &[recorded; 4]);
        });
        let at_12 = mosaic(&bytes);
        assert_eq!(at_12.black_levels().cloned(), expected, "{recorded}");
        assert_eq!(
            at_12.recorded_black_levels().cloned(),
            black([f32::from(recorded); 4])
        );
    }
    let above = with_makernote(order, |builder, makernote| {
        builder
            .short(makernote, BLACK_LEVEL, &[1008, 1008, 1008, 16384])
            .rational(makernote, WB_RB_LEVELS, &LEVELS);
    });
    assert_eq!(
        above.recorded_black_levels().cloned(),
        black([1008.0, 1008.0, 1008.0, 16384.0])
    );
    assert_eq!(above.black_levels(), None);
    assert_eq!(above.white_balance_gains(), gains(2.5, 1.25));
}

#[test]
fn a_black_level_that_breaks_its_rule_is_none() {
    type Change = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Change); 4] = [
        ("none", |_, _| {}),
        ("three", |builder, makernote| {
            builder.short(makernote, BLACK_LEVEL, &[1008; 3]);
        }),
        ("five", |builder, makernote| {
            builder.short(makernote, BLACK_LEVEL, &[1008; 5]);
        }),
        ("of type LONG", |builder, makernote| {
            builder.long(makernote, BLACK_LEVEL, &[1008; 4]);
        }),
    ];
    for (what, change) in cases {
        let mosaic = with_makernote(Order::Big, |builder, makernote| {
            change(builder, makernote);
            builder.rational(makernote, WB_RB_LEVELS, &LEVELS);
        });
        assert_eq!(mosaic.recorded_black_levels(), None, "{what}");
        assert_eq!(mosaic.black_levels(), None, "{what}");
        assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25), "{what}");
    }
}

#[test]
fn the_gains_are_the_recorded_levels_over_the_first_green() {
    let as_recorded = |levels: [(u32, u32); 4]| {
        ORDERS.map(|order| {
            with_makernote(order, |builder, makernote| {
                builder.rational(makernote, WB_RB_LEVELS, &levels);
            })
            .white_balance_gains()
        })
    };
    assert_eq!(as_recorded(LEVELS), [gains(2.5, 1.25); 2]);
    // The Coolpix B700's greens.
    let [red, blue, green, _] = LEVELS;
    let unequal = [red, blue, green, (257, 256)];
    assert_eq!(as_recorded(unequal), [gains(2.5, 1.25); 2]);
    let green_of_two = [red, blue, (512, 256), (512, 256)];
    assert_eq!(as_recorded(green_of_two), [gains(1.25, 0.625); 2]);
}

#[test]
fn levels_that_give_no_gain_cost_the_gains_alone() {
    for (what, place, level) in [
        ("no red", 0, (0, 256)),
        ("red over zero", 0, (640, 0)),
        ("no blue", 1, (0, 256)),
        ("no green", 2, (0, 256)),
        ("green over zero", 2, (256, 0)),
        ("nothing over nothing", 2, (0, 0)),
    ] {
        let mut levels = LEVELS;
        levels[place] = level;
        let mosaic = with_makernote(Order::Little, |builder, makernote| {
            builder.rational(makernote, WB_RB_LEVELS, &levels).short(
                makernote,
                BLACK_LEVEL,
                &[600; 4],
            );
        });
        assert_eq!(mosaic.white_balance_gains(), None, "{what}");
        assert_eq!(mosaic.black_levels().cloned(), black([600.0; 4]), "{what}");
    }
    let three = with_makernote(Order::Little, |builder, makernote| {
        builder.rational(makernote, WB_RB_LEVELS, &LEVELS[..3]);
    });
    assert_eq!(three.white_balance_gains(), None);
}

/// ColorBalance at `version`, with `levels` from byte `at`, longer than
/// what is read of it. They are big-endian whatever the file's order, as an
/// editor that turns the MakerNote's around leaves them.
fn color_balance(version: &[u8; 4], at: usize, levels: [u16; 4]) -> Vec<u8> {
    let mut record = version.to_vec();
    record.resize(at, 0);
    record.extend(levels.iter().flat_map(|&level| Order::Big.u16(level)));
    record.resize(140, 0);
    record
}

/// The mosaic of a file whose MakerNote holds `record` as ColorBalance, and
/// the serial number and shutter count of [`TABLE_KEY`].
fn with_color_balance(order: Order, record: &[u8]) -> Mosaic {
    with_makernote(order, |builder, makernote| {
        builder
            .ascii(makernote, SERIAL_NUMBER, IN_TABLE)
            .undefined(makernote, COLOR_BALANCE, record)
            .long(makernote, SHUTTER_COUNT, &[0]);
    })
}

#[test]
fn a_file_with_no_wb_rb_levels_gives_color_balances_gains() {
    for order in ORDERS {
        // The D100's, the D2H's and the D70's. The two greens differ, as in no
        // file measured, to show that the first is taken.
        let d100 = color_balance(b"0100", 72, [640, 320, 256, 250]);
        let d2h = color_balance(b"0102", 10, [640, 256, 250, 320]);
        let d70 = color_balance(b"0103", 20, [640, 256, 320, 250]);
        for record in [&d100, &d2h, &d70] {
            let mosaic = with_color_balance(order, record);
            assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25), "{order:?}");
        }
        // The D50's, whose greens are not 256.
        let mut d50 = color_balance(b"0205", 18, [660, 264, 260, 330]);
        nikon_apply(TABLE_KEY, &mut d50, 4);
        let mosaic = with_color_balance(order, &d50);
        assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25), "{order:?}");
    }
}

#[test]
fn color_balance_gives_no_gains_where_they_cannot_be_told() {
    let order = Order::Big;
    let d100 = color_balance(b"0100", 72, [640, 320, 256, 256]);
    // One of a body that writes WB_RBLevels too.
    let mut d200 = color_balance(b"0207", 290, [640, 256, 256, 320]);
    d200.resize(300, 0);
    nikon_apply(TABLE_KEY, &mut d200, 284);
    let whole = color_balance(b"0103", 20, [640, 256, 320, 256]);
    let no_red = color_balance(b"0103", 20, [0, 256, 320, 256]);
    for (what, record) in [
        ("a version beside WB_RBLevels", &d200[..]),
        ("the D100's, cut before green ends", &d100[..77]),
        ("cut before blue ends", &whole[..25]),
        ("no red", &no_red),
        ("no version", &[0; 140]),
        ("shorter than a version", b"01"),
    ] {
        let mosaic = with_color_balance(order, record);
        assert_eq!(mosaic.white_balance_gains(), None, "{what}");
    }
    let to_blues_end = with_color_balance(order, &whole[..26]);
    assert_eq!(to_blues_end.white_balance_gains(), gains(2.5, 1.25));

    // An encrypted one in a file that gives no key.
    let mut d50 = color_balance(b"0205", 18, [660, 264, 264, 330]);
    nikon_apply(TABLE_KEY, &mut d50, 4);
    let no_key = with_makernote(order, |builder, makernote| {
        builder.undefined(makernote, COLOR_BALANCE, &d50);
    });
    assert_eq!(no_key.white_balance_gains(), None);
}

/// A record of `len` bytes that starts with `mark` and holds `fields`, each some
/// bytes and where they are. The rest is not zero, so that a field read from
/// another place shows.
fn compact_record(len: usize, mark: &[u8], fields: &[(usize, Vec<u8>)]) -> Vec<u8> {
    let mut record = vec![0x11; len];
    record[..mark.len()].copy_from_slice(mark);
    for (at, field) in fields {
        record[*at..at + field.len()].copy_from_slice(field);
    }
    record
}

/// Red, two greens and blue as the NRW forms hold them.
fn nrw_levels(levels: [u32; 4]) -> Vec<u8> {
    levels
        .iter()
        .flat_map(|level| level.to_le_bytes())
        .collect()
}

/// The mosaic of a file of 12-bit samples whose MakerNote holds `record` in
/// [`COMPACT_COLOR`], once `change` has changed it.
fn with_compact_record(record: &[u8], change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Mosaic {
    let file = file_of_12_bits(Order::Little);
    mosaic(&file.build_with_makernote(|builder, makernote| {
        builder.undefined(makernote, COMPACT_COLOR, record);
        change(builder, makernote);
    }))
}

/// A black level of one number for the whole grid.
fn one_black(level: f32) -> Option<BlackLevels> {
    let one = Size {
        width: 1,
        height: 1,
    };
    Some(BlackLevels::new(one, &[level]).unwrap())
}

#[test]
fn a_compact_cameras_record_gives_its_gains() {
    // Red and blue are over 256, and the greens over 512. The two greens differ
    // a little, as in the files.
    let levels = nrw_levels([640, 512, 513, 320]);
    // Big-endian in a little-endian file.
    let unmarked = [640_u16, 320].map(u16::to_be_bytes).concat();
    for (what, record) in [
        ("E8400", compact_record(2560, &[], &[(1248, unmarked)])),
        (
            "P6000",
            compact_record(5_200, b"NRW 0100", &[(5096, levels.clone())]),
        ),
        (
            "P7000",
            compact_record(384, b"NRW 0101", &[(56, levels.clone())]),
        ),
        ("P7100", compact_record(404, b"NRW 0102", &[(56, levels)])),
    ] {
        let mosaic = with_compact_record(&record, |_, _| {});
        assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25), "{what}");
        // WB_RBLevels come first.
        let mosaic = with_compact_record(&record, |builder, makernote| {
            let levels = [(512, 256), (768, 256), (256, 256), (256, 256)];
            builder.rational(makernote, WB_RB_LEVELS, &levels);
        });
        assert_eq!(mosaic.white_balance_gains(), gains(2.0, 3.0), "{what}");
    }
}

#[test]
fn a_compact_cameras_record_of_another_form_gives_no_gains() {
    let levels = nrw_levels([640, 512, 512, 320]);
    let cut = |len: usize, version: &[u8], at: usize| {
        let mut record = compact_record(at + 16, version, &[(at, levels.clone())]);
        record.truncate(len);
        record
    };
    for (what, record) in [
        ("the E5700's, of 1280 bytes", vec![0x11; 1280]),
        ("one byte more than the E8400's", vec![0x11; 2561]),
        ("another version", cut(72, b"NRW 0103", 56)),
        ("another mark", cut(72, b"NRX 0101", 56)),
        ("a version cut short", b"NRW 010".to_vec()),
        ("cut before blue ends", cut(71, b"NRW 0101", 56)),
        ("the P6000's, cut", cut(5111, b"NRW 0100", 5096)),
        (
            "no green",
            compact_record(384, b"NRW 0101", &[(56, nrw_levels([640, 0, 512, 320]))]),
        ),
    ] {
        let mosaic = with_compact_record(&record, |_, _| {});
        assert_eq!(mosaic.white_balance_gains(), None, "{what}");
    }
}

#[test]
fn a_compact_cameras_record_gives_its_black_level_in_units_of_12_bits() {
    let record = |version: &[u8], level: u16| {
        compact_record(404, version, &[(32, level.to_le_bytes().to_vec())])
    };
    // The P7000's, the P7100's and the P950's.
    for version in [b"NRW 0101", b"NRW 0102", b"NRW 0104"] {
        for level in [0, 200, 4095] {
            let mosaic = with_compact_record(&record(version, level), |_, _| {});
            let expected = one_black(f32::from(level));
            assert_eq!(mosaic.recorded_black_levels().cloned(), expected);
            assert_eq!(mosaic.black_levels().cloned(), expected);
        }
    }
    let above = with_compact_record(&record(b"NRW 0104", 4096), |_, _| {});
    assert_eq!(above.recorded_black_levels().cloned(), one_black(4096.0));
    assert_eq!(above.black_levels(), None);
    // The P6000's version is not known to hold one, nor are other forms.
    let cut = record(b"NRW 0104", 200)[..33].to_vec();
    for other in [record(b"NRW 0100", 200), vec![0x11; 2560], cut] {
        let mosaic = with_compact_record(&other, |_, _| {});
        assert_eq!(mosaic.recorded_black_levels(), None);
        assert_eq!(mosaic.black_levels(), None);
    }
    // In samples of another depth its unit is not known.
    let of_14_bits = with_makernote(Order::Little, |builder, makernote| {
        builder.undefined(makernote, COMPACT_COLOR, &record(b"NRW 0104", 200));
    });
    assert_eq!(
        of_14_bits.recorded_black_levels().cloned(),
        one_black(200.0)
    );
    assert_eq!(of_14_bits.black_levels(), None);
}

#[test]
fn wb_rb_levels_come_before_a_color_balance_that_disagrees() {
    let order = Order::Big;
    let record = color_balance(b"0102", 10, [512, 256, 256, 512]);
    let mosaic = with_makernote(order, |builder, makernote| {
        builder
            .rational(makernote, WB_RB_LEVELS, &LEVELS)
            .undefined(makernote, COLOR_BALANCE, &record);
    });
    assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25));
}

#[test]
fn a_d1_gives_no_gains_and_its_successors_do() {
    for (model, expected) in [
        ("NIKON D1", None),
        ("NIKON D1H", gains(2.5, 1.25)),
        ("NIKON D1X", gains(2.5, 1.25)),
    ] {
        let file = RawFile {
            model,
            ..words_file(Order::Big)
        };
        let bytes = file.build_with_makernote(|builder, makernote| {
            builder.rational(makernote, WB_RB_LEVELS, &LEVELS);
        });
        assert_eq!(mosaic(&bytes).white_balance_gains(), expected, "{model}");
    }
}

#[test]
fn a_pattern_of_other_colors_keeps_its_image_and_takes_no_gains() {
    let bytes = words_file(Order::Little).build_with_both(
        |builder, raw| {
            // Yellow, cyan, green, magenta: the Coolpix E5700's.
            builder
                .remove(raw, CFA_PATTERN)
                .byte(raw, CFA_PATTERN, &[5, 3, 1, 4]);
        },
        |builder, makernote| {
            builder.rational(makernote, WB_RB_LEVELS, &LEVELS).short(
                makernote,
                BLACK_LEVEL,
                &[600; 4],
            );
        },
    );
    let mosaic = mosaic(&bytes);
    assert_eq!(mosaic.white_balance_gains(), None);
    assert_eq!(mosaic.black_levels().cloned(), black([600.0; 4]));
}

#[test]
fn the_levels_are_given_with_a_crop_as_without_one() {
    let file = RawFile {
        made_by: MadeBy::Nikon {
            crop_area: Some([1, 0, 2, 2]),
        },
        ..words_file(Order::Little)
    };
    let mosaic = mosaic(&file.build_with_makernote(|builder, makernote| {
        builder
            .short(makernote, BLACK_LEVEL, &[600; 4])
            .rational(makernote, WB_RB_LEVELS, &LEVELS);
    }));
    assert!(mosaic.default_crop().is_some());
    assert_eq!(mosaic.black_levels().cloned(), black([600.0; 4]));
    assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25));
}

#[test]
fn a_makernote_left_out_costs_the_levels_and_not_the_image() {
    let bytes = words_file(Order::Little).build_with_makernote(|builder, makernote| {
        builder
            .short(makernote, BLACK_LEVEL, &[600; 4])
            .rational(makernote, WB_RB_LEVELS, &LEVELS);
        // More entries than the raw data's directory has.
        for tag in 0x0100..0x0114 {
            builder.short(makernote, tag, &[0]);
        }
    });
    assert_eq!(mosaic(&bytes).black_levels().cloned(), black([600.0; 4]));
    let capped = Options::new()
        .with_limits(Limits::default().with_max_ifd_entries(20))
        .from_bytes(&bytes)
        .unwrap();
    assert_eq!(capped.entries().skipped_directories().len(), 1);
    let Ok(Some(RawImage::Mosaic(without))) = capped.read_raw_image() else {
        panic!("no mosaic");
    };
    assert_eq!(without.samples(), mosaic(&bytes).samples());
    assert_eq!(without.black_levels(), None);
    assert_eq!(without.white_balance_gains(), None);
}

#[test]
fn a_file_that_records_no_levels_gives_those_measured_for_its_body() {
    let d600 = lossless_mosaic("NIKON D600", 400, |_, _| {});
    let black = d600.black_levels().expect("a measured black level");
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        assert_eq!(black.level_at(x, y), 0.0);
    }
    assert_eq!(d600.white_level(), Some(WHITE_OF_THE_D600));
    // Neither is a level the file records.
    assert_eq!(d600.recorded_black_levels(), None);
    assert_eq!(d600.recorded_white_level(), None);
}

#[test]
fn a_file_no_measured_row_covers_gives_no_level() {
    for (model, iso) in [
        ("NIKON D610", 400),
        ("NIKON D600", 99),
        ("NIKON D600", 6401),
    ] {
        let mosaic = lossless_mosaic(model, iso, |_, _| {});
        assert_eq!(mosaic.black_levels(), None, "{model}, ISO {iso}");
        assert_eq!(mosaic.white_level(), None, "{model}, ISO {iso}");
    }
    // The D600's other form, of samples in 16-bit words.
    let file = RawFile {
        model: "NIKON D600",
        ..words_file(Order::Big)
    };
    let words = any_mosaic(&file.build_with_makernote(|builder, makernote| {
        builder.short(makernote, ISO, &[0, 400]);
    }));
    assert_eq!(words.black_levels(), None);
    assert_eq!(words.white_level(), None);
}

#[test]
fn a_recorded_black_level_comes_before_a_measured_one() {
    let record = |level: u16| {
        lossless_mosaic("NIKON D600", 400, move |builder, makernote| {
            builder.short(makernote, BLACK_LEVEL, &[level; 4]);
        })
    };
    let mosaic = record(600);
    assert_eq!(mosaic.black_levels().cloned(), black([600.0; 4]));
    assert_eq!(mosaic.recorded_black_levels().cloned(), black([600.0; 4]));
    assert_eq!(mosaic.white_level(), Some(WHITE_OF_THE_D600));
    // One above every sample gives none, and no measured one in its place.
    let above = record(16384);
    assert_eq!(above.black_levels(), None);
    assert_eq!(above.recorded_black_levels().cloned(), black([16384.0; 4]));
}
