// SPDX-License-Identifier: GPL-3.0-or-later

//! What a DNG records that develops its raw data, read by
//! `CameraFile::read_raw_image` from tiny files built in code
//! ([`support::raw_dng`]): the levels, the active area, the layout of the
//! places and the gains.
//!
//! No measured file has an active area whose corner is at an odd row or column,
//! a black level that differs by row or column, or a staggered layout. So these
//! are checked here alone.

mod support;

use raw_files::{
    BlackLevels, CameraFile, CfaColor, CfaLayout, ErrorKind, Limits, Mosaic, Point, RawImage,
    Rectangle, Size, WhiteBalanceGains,
};
use support::lossless_jpeg::LosslessJpeg;
use support::raw_dng::{Cut, RawDng};
use support::tiff_builder::{IfdId, ORDERS, Order, RawValue, TiffBuilder};

const ACTIVE_AREA: u16 = 0xC68D;
const CFA_PLANE_COLOR: u16 = 0xC616;
const CFA_LAYOUT: u16 = 0xC617;
const BLACK_LEVEL_REPEAT_DIM: u16 = 0xC619;
const BLACK_LEVEL: u16 = 0xC61A;
const BLACK_LEVEL_DELTA_H: u16 = 0xC61B;
const BLACK_LEVEL_DELTA_V: u16 = 0xC61C;
const WHITE_LEVEL: u16 = 0xC61D;
const DEFAULT_CROP_ORIGIN: u16 = 0xC61F;
const DEFAULT_CROP_SIZE: u16 = 0xC620;
const AS_SHOT_NEUTRAL: u16 = 0xC628;
const AS_SHOT_WHITE_XY: u16 = 0xC629;

/// The places of the grid's first tile, in rows from the top.
const FIRST_PLACES: [(u32, u32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];

/// A DNG of 20 by 10 samples of 14 bits, whose value is 100 times their row plus
/// their column.
fn dng(order: Order) -> RawDng {
    let samples: Vec<u16> = (0..200).map(|at| at / 20 * 100 + at % 20).collect();
    let jpeg = LosslessJpeg {
        width: 4,
        sampling: vec![0x11; 2],
        ..LosslessJpeg::sony_tile()
    };
    RawDng::new(order, &samples, 20, Cut::Tiles(8, 6), &jpeg, 0)
}

fn mosaic_of(bytes: &[u8]) -> Mosaic {
    match CameraFile::from_bytes(bytes).unwrap().read_raw_image() {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The mosaic of the file with the tags that `add` adds.
fn with(add: impl FnOnce(&mut TiffBuilder, IfdId)) -> Mosaic {
    mosaic_of(&dng(Order::Little).build_with(add))
}

/// The same, with an active area of so many columns and rows from `left` and
/// `top`.
fn with_area(
    [left, top, width, height]: [u32; 4],
    add: impl FnOnce(&mut TiffBuilder, IfdId),
) -> Mosaic {
    with(|builder, ifd| {
        builder.long(ifd, ACTIVE_AREA, &[top, left, top + height, left + width]);
        add(builder, ifd);
    })
}

/// Adds `tag` with a value past the end of the file.
fn unreadable(builder: &mut TiffBuilder, ifd: IfdId, tag: u16, field_type: u16) {
    builder.raw(ifd, tag, field_type, 100, RawValue::Offset(0xFFFF_0000));
}

fn levels_at(levels: &BlackLevels, places: [(u32, u32); 4]) -> [f32; 4] {
    places.map(|(x, y)| levels.level_at(x, y))
}

/// The level of the whole grid, when it has one.
fn one_level(levels: Option<&BlackLevels>) -> Option<f32> {
    levels.map(|levels| {
        assert_eq!(levels.levels().len(), 1);
        levels.levels()[0]
    })
}

#[test]
fn a_black_level_is_read_in_each_type_it_may_have() {
    for order in ORDERS {
        let read = |add: &dyn Fn(&mut TiffBuilder, IfdId)| {
            let mosaic = mosaic_of(&dng(order).build_with(|builder, ifd| {
                builder.short(ifd, BLACK_LEVEL_REPEAT_DIM, &[2, 2]);
                add(builder, ifd);
            }));
            let levels = mosaic.black_levels().cloned();
            assert_eq!(levels.as_ref(), mosaic.recorded_black_levels());
            levels_at(&levels.unwrap(), FIRST_PLACES)
        };
        let shorts = read(&|builder, ifd| {
            builder.short(ifd, BLACK_LEVEL, &[1, 2, 3, 4]);
        });
        assert_eq!(shorts, [1.0, 2.0, 3.0, 4.0]);
        let longs = read(&|builder, ifd| {
            builder.long(ifd, BLACK_LEVEL, &[1, 70_000, 3, 4]);
        });
        assert_eq!(longs, [1.0, 70_000.0, 3.0, 4.0]);
        let fractions = read(&|builder, ifd| {
            builder.rational(ifd, BLACK_LEVEL, &[(1, 2), (6381, 100), (3, 1), (0, 9)]);
        });
        assert_eq!(fractions, [0.5, 63.81, 3.0, 0.0]);
    }
}

#[test]
fn a_black_levels_tile_has_the_rows_first() {
    let mosaic = with(|builder, ifd| {
        builder.short(ifd, BLACK_LEVEL_REPEAT_DIM, &[2, 3]).short(
            ifd,
            BLACK_LEVEL,
            &[1, 2, 3, 4, 5, 6],
        );
    });
    let levels = mosaic.black_levels().unwrap();
    let three_wide = Size {
        width: 3,
        height: 2,
    };
    assert_eq!(levels.size(), three_wide);
    assert_eq!(
        levels_at(levels, [(2, 0), (0, 1), (3, 0), (4, 3)]),
        [3.0, 4.0, 1.0, 5.0]
    );
}

#[test]
fn a_black_levels_tile_starts_at_the_corner_of_the_active_area() {
    for (left, top) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 4), (5, 3)] {
        let mosaic = with_area([left, top, 12, 6], |builder, ifd| {
            builder.short(ifd, BLACK_LEVEL_REPEAT_DIM, &[2, 3]).short(
                ifd,
                BLACK_LEVEL,
                &[1, 2, 3, 4, 5, 6],
            );
        });
        let levels = mosaic.black_levels().unwrap();
        for (y, x) in (0..6).flat_map(|y| (0..12).map(move |x| (y, x))) {
            let expected = (1 + x % 3 + y % 2 * 3) as f32;
            let given = levels.level_at(left + x, top + y);
            assert_eq!(given, expected, "{x}, {y} from {left}, {top}");
        }
    }
}

#[test]
fn a_black_level_with_no_tile_size_is_one_level() {
    let alone = with(|builder, ifd| {
        builder.short(ifd, BLACK_LEVEL, &[64]);
    });
    assert_eq!(one_level(alone.black_levels()), Some(64.0));
    // The tile's rows without its columns, as file 7081 has them.
    let cut_short = |rows: u16, levels: &'static [u16]| {
        let mosaic = with(|builder, ifd| {
            builder
                .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[rows])
                .short(ifd, BLACK_LEVEL, levels);
        });
        one_level(mosaic.black_levels())
    };
    assert_eq!(cut_short(1, &[64]), Some(64.0));
    assert_eq!(cut_short(1, &[64, 65]), None);
    assert_eq!(cut_short(2, &[64]), None);
}

#[test]
fn a_file_with_no_levels_has_those_of_the_specification_to_develop_with() {
    let mosaic = with(|_, _| {});
    assert_eq!(one_level(mosaic.black_levels()), Some(0.0));
    assert_eq!(mosaic.white_level(), Some(16_383.0));
    assert_eq!(mosaic.recorded_black_levels(), None);
    assert_eq!(mosaic.recorded_white_level(), None);
    // BitsPerSample says it, also where the JPEG codes fewer bits.
    let mut wider = dng(Order::Big);
    wider.bits = 16;
    let mosaic = mosaic_of(&wider.build());
    assert_eq!(mosaic.bit_depth(), 14);
    assert_eq!(mosaic.white_level(), Some(65_535.0));
    // A level of zero that the file records is told from the default.
    let zero = with(|builder, ifd| {
        builder.short(ifd, BLACK_LEVEL, &[0]);
    });
    assert_eq!(one_level(zero.recorded_black_levels()), Some(0.0));
}

#[test]
fn a_level_that_cannot_be_used_is_not_the_default() {
    type Add = fn(&mut TiffBuilder, IfdId);
    let no_black: [(&str, Add); 11] = [
        ("past the end", |builder, ifd| {
            unreadable(builder, ifd, BLACK_LEVEL, 4);
        }),
        ("text", |builder, ifd| {
            builder.ascii(ifd, BLACK_LEVEL, "64");
        }),
        ("over zero", |builder, ifd| {
            builder.rational(ifd, BLACK_LEVEL, &[(64, 0)]);
        }),
        ("four with no size", |builder, ifd| {
            builder.short(ifd, BLACK_LEVEL, &[1, 2, 3, 4]);
        }),
        ("one for four places", |builder, ifd| {
            builder
                .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[2, 2])
                .short(ifd, BLACK_LEVEL, &[64]);
        }),
        ("no rows", |builder, ifd| {
            builder
                .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[0, 2])
                .short(ifd, BLACK_LEVEL, &[]);
        }),
        ("a size that cannot be read", |builder, ifd| {
            unreadable(builder, ifd, BLACK_LEVEL_REPEAT_DIM, 3);
            builder.short(ifd, BLACK_LEVEL, &[64]);
        }),
        ("a larger tile than the type holds", |builder, ifd| {
            builder
                .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[1, 7])
                .short(ifd, BLACK_LEVEL, &[64; 7]);
        }),
        ("differences past the end", |builder, ifd| {
            unreadable(builder, ifd, BLACK_LEVEL_DELTA_H, 10);
            builder.short(ifd, BLACK_LEVEL, &[64]);
        }),
        ("a difference too few", |builder, ifd| {
            builder.short(ifd, BLACK_LEVEL, &[64]).srational(
                ifd,
                BLACK_LEVEL_DELTA_V,
                &[(1, 1); 9],
            );
        }),
        ("a difference over zero", |builder, ifd| {
            let mut deltas = [(1, 1); 20];
            deltas[7].1 = 0;
            builder
                .short(ifd, BLACK_LEVEL, &[64])
                .srational(ifd, BLACK_LEVEL_DELTA_H, &deltas);
        }),
    ];
    for (what, add) in no_black {
        let mosaic = with(add);
        assert_eq!(mosaic.black_levels(), None, "{what}");
        assert_eq!(mosaic.recorded_black_levels(), None, "{what}");
        assert_eq!(mosaic.white_level(), Some(16_383.0), "{what}");
    }
    let no_white: [(&str, Add); 4] = [
        ("past the end", |builder, ifd| {
            unreadable(builder, ifd, WHITE_LEVEL, 4);
        }),
        ("a fraction", |builder, ifd| {
            builder.rational(ifd, WHITE_LEVEL, &[(16_000, 1)]);
        }),
        ("two", |builder, ifd| {
            builder.short(ifd, WHITE_LEVEL, &[16_000, 16_000]);
        }),
        ("zero", |builder, ifd| {
            builder.short(ifd, WHITE_LEVEL, &[0]);
        }),
    ];
    for (what, add) in no_white {
        let mosaic = with(add);
        assert_eq!(mosaic.white_level(), None, "{what}");
        assert_eq!(mosaic.recorded_white_level(), None, "{what}");
        assert_eq!(one_level(mosaic.black_levels()), Some(0.0), "{what}");
    }
}

#[test]
fn a_white_level_with_no_table_is_the_recorded_one() {
    let short = with(|builder, ifd| {
        builder.short(ifd, WHITE_LEVEL, &[15_000]);
    });
    let levels = (short.white_level(), short.recorded_white_level());
    assert_eq!(levels, (Some(15_000.0), Some(15_000.0)));
    // Also one above every sample: the JPEG may have been given the bits of the
    // largest sample of the shot.
    let long = with(|builder, ifd| {
        builder.long(ifd, WHITE_LEVEL, &[65_535]);
    });
    let levels = (long.white_level(), long.recorded_white_level());
    assert_eq!(levels, (Some(65_535.0), Some(65_535.0)));
}

#[test]
fn a_white_level_is_the_largest_entry_of_the_table_not_above_it() {
    let jpeg = LosslessJpeg {
        width: 10,
        sampling: vec![0x11; 2],
        precision: 8,
        ..LosslessJpeg::sony_tile()
    };
    let numbers: Vec<u16> = (0..200).collect();
    let mut stored = RawDng::new(Order::Little, &numbers, 20, Cut::Strips(10), &jpeg, 0);
    // 256 entries that a stored number reaches, and one that none does.
    let mut table: Vec<u16> = (0..256).map(|entry| entry * 200).collect();
    table.push(60_000);
    stored.table = Some(table);
    let white = |recorded: Option<u16>| {
        let mosaic = mosaic_of(&stored.build_with(|builder, ifd| {
            if let Some(recorded) = recorded {
                builder.short(ifd, WHITE_LEVEL, &[recorded]);
            }
        }));
        let expected = recorded.map(f32::from);
        assert_eq!(mosaic.recorded_white_level(), expected);
        mosaic.white_level()
    };
    assert_eq!(white(Some(48_000)), Some(48_000.0));
    assert_eq!(white(Some(48_199)), Some(48_000.0));
    // Above every sample, whose largest is 51,000.
    assert_eq!(white(Some(65_535)), Some(51_000.0));
    assert_eq!(
        white(Some(199)),
        None,
        "the entry is zero, which is no level"
    );
    // The default counts the numbers as stored, on another scale.
    assert_eq!(white(None), None);
}

/// `count` fractions over 4, whose numerators `of` gives.
fn quarters(count: i32, of: impl Fn(i32) -> i32) -> Vec<(i32, i32)> {
    (0..count).map(|at| (of(at), 4)).collect()
}

#[test]
fn the_differences_of_a_black_level_count_from_the_active_area() {
    let mosaic = with_area([3, 1, 14, 7], |builder, ifd| {
        builder
            .short(ifd, BLACK_LEVEL, &[100])
            .srational(ifd, BLACK_LEVEL_DELTA_H, &quarters(14, |x| x - 5))
            .srational(ifd, BLACK_LEVEL_DELTA_V, &quarters(7, |y| 8 * y));
    });
    let levels = mosaic.black_levels().unwrap();
    for (y, x) in (0..7).flat_map(|y| (0..14).map(move |x| (y, x))) {
        let expected = 100.0 + (x as f32 - 5.0) / 4.0 + 2.0 * y as f32;
        assert_eq!(levels.level_at(3 + x, 1 + y), expected, "{x}, {y}");
    }
    assert_eq!(mosaic.recorded_black_levels(), Some(levels));
    // Each side of the border has the smallest difference.
    assert_eq!(levels.column_deltas().len(), 20);
    assert_eq!(levels.row_deltas().len(), 10);
    for (x, y) in [(0, 1), (2, 1), (17, 1), (19, 1), (3, 0), (3, 8), (19, 9)] {
        assert_eq!(levels.level_at(x, y), 98.75, "{x}, {y}");
    }
}

#[test]
fn differences_with_no_black_level_count_from_zero() {
    let mosaic = with(|builder, ifd| {
        builder.srational(ifd, BLACK_LEVEL_DELTA_V, &quarters(10, |y| -y));
    });
    let levels = mosaic.black_levels().unwrap();
    assert_eq!(levels.level_at(7, 0), 0.0);
    assert_eq!(levels.level_at(7, 9), -2.25);
    assert_eq!(mosaic.recorded_black_levels(), None);
}

#[test]
fn a_balanced_mosaic_has_the_scale_of_the_active_area() {
    // Differences below zero alone, then of both signs beside a tile: a border
    // without any would have the largest level of the grid.
    let below_zero = with_area([2, 2, 16, 6], |builder, ifd| {
        builder
            .short(ifd, BLACK_LEVEL, &[1100])
            .short(ifd, WHITE_LEVEL, &[2000])
            .srational(ifd, BLACK_LEVEL_DELTA_H, &[(-100, 1); 16]);
    });
    let both_signs = with_area([2, 2, 16, 6], |builder, ifd| {
        builder
            .short(ifd, BLACK_LEVEL_REPEAT_DIM, &[1, 2])
            .short(ifd, BLACK_LEVEL, &[1010, 900])
            .short(ifd, WHITE_LEVEL, &[2000])
            .srational(ifd, BLACK_LEVEL_DELTA_H, &[(-10, 1), (10, 1)].repeat(8));
    });
    for mosaic in [below_zero, both_signs] {
        let area = mosaic.active_area().unwrap();
        let levels = mosaic.black_levels().unwrap();
        assert_eq!(levels.largest_level_in(area), Some(1000.0));
        let mut white = WhiteBalanceGains::default();
        for color in RGB {
            white = white.with_gain(color, 1.0).unwrap();
        }
        let balanced = mosaic.balanced(&white, &Limits::default()).unwrap();
        // The sample at column 2 and row 2 is 202, and its level 1000.
        assert_eq!(balanced.samples()[42], (202.0 - 1000.0) / 1000.0);
        assert_eq!(balanced.active_area(), Some(area));
    }
}

#[test]
fn the_active_area_and_the_crop_count_from_the_corner_of_the_grid() {
    let rectangle = |x, y, width, height| Rectangle {
        top_left: Point { x, y },
        size: Size { width, height },
    };
    let mosaic = with_area([3, 1, 14, 7], |builder, ifd| {
        builder
            .long(ifd, DEFAULT_CROP_ORIGIN, &[2, 1])
            .long(ifd, DEFAULT_CROP_SIZE, &[10, 5]);
    });
    assert_eq!(mosaic.active_area(), Some(rectangle(3, 1, 14, 7)));
    assert_eq!(mosaic.default_crop(), Some(rectangle(5, 2, 10, 5)));
    // The whole image, where the file says so, and none where it does not.
    let whole = with_area([0, 0, 20, 10], |_, _| {});
    assert_eq!(whole.active_area(), Some(rectangle(0, 0, 20, 10)));
    assert_eq!(with(|_, _| {}).active_area(), None);
}

#[test]
fn a_layout_counts_from_the_corner_of_the_grid() {
    use CfaLayout::{
        Rectangular, StaggeredA, StaggeredB, StaggeredC, StaggeredD, StaggeredE, StaggeredF,
        StaggeredG, StaggeredH,
    };
    let layouts = |left, top| {
        [1, 2, 3, 4, 5, 6, 7, 8, 9].map(|number| {
            with_area([left, top, 12, 6], |builder, ifd| {
                builder.short(ifd, CFA_LAYOUT, &[number]);
            })
            .layout()
        })
    };
    let as_named = [
        Rectangular,
        StaggeredA,
        StaggeredB,
        StaggeredC,
        StaggeredD,
        StaggeredE,
        StaggeredF,
        StaggeredG,
        StaggeredH,
    ];
    assert_eq!(layouts(0, 0), as_named);
    assert_eq!(layouts(4, 2), as_named);
    // The even columns, those from the area's second, are the grid's odd ones.
    // What is down from the others leaves those up.
    let columns = [
        Rectangular,
        StaggeredB,
        StaggeredA,
        StaggeredC,
        StaggeredD,
        StaggeredF,
        StaggeredE,
        StaggeredH,
        StaggeredG,
    ];
    assert_eq!(layouts(1, 0), columns);
    let rows = [
        Rectangular,
        StaggeredA,
        StaggeredB,
        StaggeredD,
        StaggeredC,
        StaggeredG,
        StaggeredH,
        StaggeredE,
        StaggeredF,
    ];
    assert_eq!(layouts(2, 3), rows);
    let both = [
        Rectangular,
        StaggeredB,
        StaggeredA,
        StaggeredD,
        StaggeredC,
        StaggeredH,
        StaggeredG,
        StaggeredF,
        StaggeredE,
    ];
    assert_eq!(layouts(5, 1), both);
    assert_eq!(with(|_, _| {}).layout(), Rectangular);
}

#[test]
fn a_layout_of_no_name_is_refused() {
    type Add = fn(&mut TiffBuilder, IfdId);
    let adds: [Add; 4] = [
        |builder, ifd| {
            builder.short(ifd, CFA_LAYOUT, &[0]);
        },
        |builder, ifd| {
            builder.short(ifd, CFA_LAYOUT, &[10]);
        },
        |builder, ifd| {
            builder.short(ifd, CFA_LAYOUT, &[1, 1]);
        },
        |builder, ifd| unreadable(builder, ifd, CFA_LAYOUT, 3),
    ];
    for add in adds {
        let bytes = dng(Order::Little).build_with(add);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let error = file.read_raw_image().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        let text = error.to_string();
        assert!(text.contains("a layout raw-files does not know"), "{text}");
    }
}

/// The gains of `mosaic` for `colors`.
fn gains<const N: usize>(mosaic: &Mosaic, colors: [CfaColor; N]) -> Option<[f32; N]> {
    let gains = mosaic.white_balance_gains()?;
    Some(colors.map(|color| gains.gain(color).unwrap()))
}

const RGB: [CfaColor; 3] = [CfaColor::Red, CfaColor::Green, CfaColor::Blue];

#[test]
fn the_gains_are_one_over_the_neutral_color() {
    let fractions = with(|builder, ifd| {
        builder.rational(ifd, AS_SHOT_NEUTRAL, &[(1, 2), (1, 1), (4, 5)]);
    });
    assert_eq!(gains(&fractions, RGB), Some([2.0, 1.0, 1.25]));
    // Green is 1.0 also where the file has another number for it.
    let scaled = with(|builder, ifd| {
        builder.rational(ifd, AS_SHOT_NEUTRAL, &[(1, 4), (1, 2), (2, 1)]);
    });
    assert_eq!(gains(&scaled, RGB), Some([2.0, 1.0, 0.25]));
    let whole = with(|builder, ifd| {
        builder.short(ifd, AS_SHOT_NEUTRAL, &[2, 4, 1]);
    });
    assert_eq!(gains(&whole, RGB), Some([2.0, 1.0, 4.0]));
}

#[test]
fn the_neutral_color_is_in_the_order_of_the_planes() {
    let neutral = [(1, 2), (1, 1), (1, 4)];
    let in_order = |planes: &'static [u8]| {
        with(|builder, ifd| {
            builder
                .rational(ifd, AS_SHOT_NEUTRAL, &neutral)
                .byte(ifd, CFA_PLANE_COLOR, planes);
        })
    };
    assert_eq!(gains(&in_order(&[0, 1, 2]), RGB), Some([2.0, 1.0, 4.0]));
    assert_eq!(gains(&in_order(&[2, 1, 0]), RGB), Some([4.0, 1.0, 2.0]));
    // Too few, too many, one twice, a white filter, and one the pattern has not.
    for planes in [
        &[0, 1][..],
        &[0, 1, 2, 3],
        &[1, 1, 2],
        &[0, 1, 6],
        &[0, 1, 5],
    ] {
        assert_eq!(in_order(planes).white_balance_gains(), None, "{planes:?}");
    }
    // Four numbers for three colors: green would have two.
    let twice = with(|builder, ifd| {
        builder
            .rational(ifd, AS_SHOT_NEUTRAL, &[(1, 2), (1, 1), (1, 3), (1, 4)])
            .byte(ifd, CFA_PLANE_COLOR, &[0, 1, 1, 2]);
    });
    assert_eq!(twice.white_balance_gains(), None);
    // Four colors.
    let mut four = dng(Order::Little);
    four.pattern = ([2, 2], vec![3, 4, 5, 1]);
    let mosaic = mosaic_of(&four.build_with(|builder, ifd| {
        builder
            .rational(ifd, AS_SHOT_NEUTRAL, &[(1, 2), (1, 1), (1, 4), (1, 8)])
            .byte(ifd, CFA_PLANE_COLOR, &[3, 1, 4, 5]);
    }));
    let colors = [
        CfaColor::Cyan,
        CfaColor::Green,
        CfaColor::Magenta,
        CfaColor::Yellow,
    ];
    assert_eq!(gains(&mosaic, colors), Some([2.0, 1.0, 4.0, 8.0]));
}

#[test]
fn a_neutral_color_that_cannot_be_used_gives_no_gains() {
    type Add = fn(&mut TiffBuilder, IfdId);
    let adds: [(&str, Add); 7] = [
        ("none", |_, _| {}),
        ("zero", |builder, ifd| {
            builder.rational(ifd, AS_SHOT_NEUTRAL, &[(0, 1), (1, 1), (1, 1)]);
        }),
        ("no green", |builder, ifd| {
            builder.rational(ifd, AS_SHOT_NEUTRAL, &[(1, 1), (0, 1), (1, 1)]);
        }),
        ("over zero", |builder, ifd| {
            builder.rational(ifd, AS_SHOT_NEUTRAL, &[(1, 1), (1, 1), (1, 0)]);
        }),
        ("two", |builder, ifd| {
            builder.rational(ifd, AS_SHOT_NEUTRAL, &[(1, 1), (1, 1)]);
        }),
        ("planes past the end", |builder, ifd| {
            builder.rational(ifd, AS_SHOT_NEUTRAL, &[(1, 1); 3]);
            unreadable(builder, ifd, CFA_PLANE_COLOR, 1);
        }),
        ("a chromaticity", |builder, ifd| {
            builder.rational(ifd, AS_SHOT_WHITE_XY, &[(3457, 10_000), (3585, 10_000)]);
        }),
    ];
    for (what, add) in adds {
        assert_eq!(with(add).white_balance_gains(), None, "{what}");
    }
}

#[test]
fn every_raw_frame_has_its_own_levels_and_the_files_white_balance() {
    let first = dng(Order::Little);
    let bytes = first.build_with(|builder, ifd| {
        builder
            .short(ifd, BLACK_LEVEL, &[64])
            .short(ifd, WHITE_LEVEL, &[15_000])
            .rational(ifd, AS_SHOT_NEUTRAL, &[(1, 2), (1, 1), (4, 5)]);
        // The same pieces, described anew.
        let second = builder.ifd();
        let pieces = first.pieces.iter().enumerate();
        let (offsets, lengths): (Vec<u32>, Vec<u32>) = pieces
            .map(|(at, piece)| (first.offset_of(at) as u32, piece.len() as u32))
            .unzip();
        builder
            .long(second, 0x00FE, &[0])
            .long(second, 0x0100, &[20])
            .long(second, 0x0101, &[10])
            .short(second, 0x0102, &[14])
            .short(second, 0x0103, &[7])
            .short(second, 0x0106, &[32803])
            .long(second, 0x0142, &[8])
            .long(second, 0x0143, &[6])
            .long(second, 0x0144, &offsets)
            .long(second, 0x0145, &lengths)
            .short(second, 0x828D, &[2, 2])
            .byte(second, 0x828E, &[0, 1, 1, 2])
            .short(second, BLACK_LEVEL, &[65])
            .long(second, ACTIVE_AREA, &[1, 2, 9, 18]);
        builder.next(ifd, Some(second));
    });
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let mosaics: Vec<Mosaic> = file
        .raw_frames()
        .iter()
        .map(|frame| match file.read_raw_frame(frame).unwrap() {
            RawImage::Mosaic(mosaic) => mosaic,
            other => panic!("no mosaic: {other:?}"),
        })
        .collect();
    let [one, two] = &mosaics[..] else {
        panic!("{} frames", mosaics.len());
    };
    assert_eq!(one_level(one.black_levels()), Some(64.0));
    assert_eq!(one_level(two.black_levels()), Some(65.0));
    assert_eq!(one.white_level(), Some(15_000.0));
    assert_eq!(two.white_level(), Some(16_383.0));
    assert_eq!(one.active_area(), None);
    assert_eq!(two.active_area().unwrap().top_left, Point { x: 2, y: 1 });
    for mosaic in [one, two] {
        assert_eq!(gains(mosaic, RGB), Some([2.0, 1.0, 1.25]));
    }
}
