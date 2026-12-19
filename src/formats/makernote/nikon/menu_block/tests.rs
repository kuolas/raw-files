// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{AT, ORDERS, TAIL, entry_at, nikon_file_with, read_file};
use super::super::testing::{RULE_FREE_ROWS, tags_block, whole};
use super::super::{CROP_HI_SPEED, NIKON_SETTINGS, SHOOTING_MODE, WORLD_TIME};
use super::*;
use crate::containers::tiff::tags::{MAKER_NOTE, MODEL, SOFTWARE};
use crate::formats::makernote::Picture;
use crate::metadata::menu_settings::ALL_ITEMS;
use crate::testing::format_notes;
use crate::tiff_builder::{Order, UNDEFINED};
use std::collections::{BTreeMap, BTreeSet};

/// A key the tests encrypt with, as a camera would.
const KEY: Key = Key::new(0x1B, 0x4E);

/// Where the tests' ShotInfo holds its menu block.
const BLOCK_AT: usize = 3000;

/// The settings' start each layout's measured files hold, counted
/// from the block: 236, 248, 252, and the Z6III's first byte.
fn start_of(layout: &Layout) -> usize {
    match layout.start {
        Start::Pointed(start) => start,
        Start::First => 0,
    }
}

/// The plain values the tests' blocks agree with: FX, auto ISO on,
/// and UTC-03:00, the block's code 22.
const PLAIN: Plain = Plain {
    crop_mode: Some(0),
    shooting_mode: Some(AUTO_ISO),
    zone: Some(-180),
};

/// A decrypted block of `layout`, of its measured length, whose
/// copies agree with [`PLAIN`], every setting 0 but `values`: each a
/// place counted from the settings' start and the bytes there.
fn block(layout: &Layout, values: &[(usize, &[u8])]) -> Vec<u8> {
    let mut block = vec![0; layout.len];
    let start = start_of(layout);
    if layout.start != Start::First {
        block[START_AT..START_AT + 4].copy_from_slice(&u32::try_from(start).unwrap().to_le_bytes());
    }
    if let Some(at) = layout.image_area {
        block[start + at] = 0;
    }
    block[start + layout.auto_iso] = 1;
    block[start + layout.time_zone] = 22;
    for &(place, bytes) in values {
        block[start + place..start + place + bytes.len()].copy_from_slice(bytes);
    }
    block
}

/// The layout of `bit`.
fn layout(bit: u8) -> &'static Layout {
    LAYOUTS.iter().find(|layout| layout.bit == bit).unwrap()
}

/// The place of `item` in `layout`.
fn place(layout: &Layout, item: MenuItem) -> usize {
    let field = layout
        .fields
        .iter()
        .find(|field| field.item == item)
        .unwrap();
    usize::from(field.place)
}

/// The value and name of `item` in `settings`.
fn get(settings: &[MenuSetting], item: MenuItem) -> Option<(i64, Option<&str>)> {
    settings
        .iter()
        .find(|setting| setting.item() == item)
        .map(|setting| (setting.value(), setting.value_name()))
}

#[test]
fn a_block_that_passes_reads_back_setting_by_setting_in_the_items_order() {
    for layout in LAYOUTS {
        let diffraction = place(layout, MenuItem::DiffractionCompensation);
        let matrix = place(layout, MenuItem::FineTuneMatrixMetering);
        let fn1 = place(layout, MenuItem::Fn1Button);
        let bytes = block(
            layout,
            &[(diffraction, &[1]), (matrix, &[0xFA]), (fn1, &[4])],
        );
        let settings = settings(&bytes, layout, PLAIN).expect("a passing block");
        assert_eq!(
            settings.len(),
            layout.fields.len(),
            "layout {:#x}",
            layout.bit
        );
        let items: Vec<MenuItem> = settings.iter().map(MenuSetting::item).collect();
        assert!(items.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(
            settings
                .iter()
                .all(|setting| setting.origin() == MenuSettingOrigin::MenuBlock)
        );
        // Each name is the table's own text, not a copy.
        assert!(
            settings
                .iter()
                .all(|setting| setting.value_name().is_none() || setting.borrows_value_name())
        );
        // A named code, a signed byte below zero, and a role.
        assert_eq!(
            get(&settings, MenuItem::DiffractionCompensation),
            Some((1, Some("ON")))
        );
        assert_eq!(
            get(&settings, MenuItem::FineTuneMatrixMetering),
            Some((-6, None))
        );
        assert_eq!(
            get(&settings, MenuItem::Fn1Button),
            Some((4, Some("AE/AF lock")))
        );
        // A code no list names keeps its value.
        assert_eq!(
            get(&settings, MenuItem::ShootingMenuBank).map(|(value, _)| value),
            layout
                .fields
                .iter()
                .any(|f| f.item == MenuItem::ShootingMenuBank)
                .then_some(0)
        );
    }
}

#[test]
fn a_bracketing_increment_is_named_where_the_guides_print_it_for_exposure_bracketing() {
    // Codes 1, 7 and 10 are 0.5, 1.5 and 2.5, which no guide prints;
    // 12 is on no list.
    let increments = [
        (0, Some("0.3")),
        (3, Some("1.0")),
        (6, Some("1.3")),
        (11, Some("2.7")),
        (1, None),
        (7, None),
        (10, None),
        (12, None),
    ];
    for layout in LAYOUTS {
        let set = place(layout, MenuItem::AutoBracketingSet);
        let shots = place(layout, MenuItem::AutoBracketingNumberOfShots);
        let increment = place(layout, MenuItem::AutoBracketingIncrement);
        // AE and flash, AE, or flash bracketing: the documentation's
        // lists of programs and increments are for these sets alone.
        for (code, name) in increments {
            for bracketing in [0, 1, 2] {
                let bytes = block(layout, &[(set, &[bracketing]), (increment, &[code])]);
                let settings = settings(&bytes, layout, PLAIN).expect("a passing block");
                assert_eq!(
                    get(&settings, MenuItem::AutoBracketingIncrement),
                    Some((i64::from(code), name)),
                    "layout {:#x}, set {bracketing}, code {code}",
                    layout.bit
                );
            }
        }
        // White balance and ADL bracketing: neither is named.
        for bracketing in [3, 4] {
            let bytes = block(
                layout,
                &[(set, &[bracketing]), (shots, &[3]), (increment, &[3])],
            );
            let settings = settings(&bytes, layout, PLAIN).expect("a passing block");
            assert_eq!(
                get(&settings, MenuItem::AutoBracketingNumberOfShots),
                Some((3, None))
            );
            assert_eq!(
                get(&settings, MenuItem::AutoBracketingIncrement),
                Some((3, None))
            );
        }
    }
}

#[test]
fn a_wide_field_is_read_little_endian_and_unscaled() {
    // The exposure delay: 16 bits on the Z 8, 32-bit fixed point on
    // the Z 9 at 05.30.
    let z8 = layout(Z8_0100);
    let at = place(z8, MenuItem::ExposureDelayMode);
    let z8_settings = settings(&block(z8, &[(at, &[0x02, 0x01])]), z8, PLAIN).unwrap();
    assert_eq!(
        get(&z8_settings, MenuItem::ExposureDelayMode),
        Some((0x0102, None))
    );
    let z9 = layout(Z9_0530);
    let at = place(z9, MenuItem::ExposureDelayMode);
    let bytes = block(z9, &[(at, &[0x00, 0x80, 0x01, 0xF0])]);
    let settings = settings(&bytes, z9, PLAIN).unwrap();
    assert_eq!(
        get(&settings, MenuItem::ExposureDelayMode),
        Some((0xF001_8000, None))
    );
}

#[test]
fn each_check_failing_alone_gives_no_setting() {
    for layout in LAYOUTS {
        let start = start_of(layout);
        let good = block(layout, &[]);
        assert!(settings(&good, layout, PLAIN).is_some());
        // The image area DX where the file says FX.
        if let Some(at) = layout.image_area {
            let mut bad = good.clone();
            bad[start + at] = 1;
            assert_eq!(
                settings(&bad, layout, PLAIN),
                None,
                "layout {:#x}",
                layout.bit
            );
        }
        // Auto ISO off where the file says on.
        let mut bad = good.clone();
        bad[start + layout.auto_iso] = 0;
        assert_eq!(
            settings(&bad, layout, PLAIN),
            None,
            "layout {:#x}",
            layout.bit
        );
        // UTC-04:00 where the file says UTC-03:00.
        let mut bad = good.clone();
        bad[start + layout.time_zone] = 24;
        assert_eq!(
            settings(&bad, layout, PLAIN),
            None,
            "layout {:#x}",
            layout.bit
        );
    }
}

#[test]
fn a_start_other_than_the_pairs_gives_no_setting_even_where_its_copies_agree() {
    for layout in LAYOUTS.iter().filter(|layout| layout.start != Start::First) {
        let measured = start_of(layout);
        for other in [measured - 4, measured + 4] {
            let mut bytes = block(layout, &[]);
            let number = u32::try_from(other).unwrap().to_le_bytes();
            bytes[START_AT..START_AT + 4].copy_from_slice(&number);
            // The copies agree at the other start too.
            if let Some(at) = layout.image_area {
                bytes[other + at] = 0;
            }
            bytes[other + layout.auto_iso] = 1;
            bytes[other + layout.time_zone] = 22;
            assert_eq!(settings(&bytes, layout, PLAIN), None, "{other}");
        }
    }
}

#[test]
fn a_zone_off_the_documented_list_checks_nothing_where_both_sides_are_off_it() {
    for layout in LAYOUTS {
        let start = start_of(layout);
        // UTC+07:00, which the list does not give, beside a code the
        // list does not give either: nothing to compare.
        let bangkok = Plain {
            zone: Some(420),
            ..PLAIN
        };
        let mut bytes = block(layout, &[]);
        bytes[start + layout.time_zone] = 7;
        assert!(
            settings(&bytes, layout, bangkok).is_some(),
            "layout {:#x}",
            layout.bit
        );
        // The zone alone, off the list: nothing is checked at all.
        let zone_alone = Plain {
            zone: Some(420),
            ..Plain::default()
        };
        assert_eq!(
            settings(&bytes, layout, zone_alone),
            None,
            "layout {:#x}",
            layout.bit
        );
        // A listed code, UTC's, where the file's zone is off the list.
        bytes[start + layout.time_zone] = 19;
        assert_eq!(
            settings(&bytes, layout, bangkok),
            None,
            "layout {:#x}",
            layout.bit
        );
        // A listed zone, where the block's code is off the list.
        bytes[start + layout.time_zone] = 7;
        assert_eq!(
            settings(&bytes, layout, PLAIN),
            None,
            "layout {:#x}",
            layout.bit
        );
    }
}

#[test]
fn a_plain_value_the_file_lacks_checks_nothing_and_none_gives_no_setting() {
    for layout in LAYOUTS {
        let start = start_of(layout);
        let mut bytes = block(layout, &[]);
        // Copies that disagree with values the file does not record.
        if let Some(at) = layout.image_area {
            bytes[start + at] = 8;
        }
        bytes[start + layout.time_zone] = 3;
        let auto_iso_alone = Plain {
            crop_mode: None,
            zone: None,
            ..PLAIN
        };
        assert!(
            settings(&bytes, layout, auto_iso_alone).is_some(),
            "layout {:#x}",
            layout.bit
        );
        assert_eq!(
            settings(&bytes, layout, Plain::default()),
            None,
            "layout {:#x}",
            layout.bit
        );
        // A mode of 0x001B the notes give no area for checks nothing:
        // with it alone, nothing is checked.
        let unnamed_mode = Plain {
            crop_mode: Some(1),
            ..Plain::default()
        };
        assert_eq!(
            settings(&bytes, layout, unnamed_mode),
            None,
            "layout {:#x}",
            layout.bit
        );
    }
    // The Z6III's layout holds no image area: a file whose image area
    // alone is recorded gives no setting.
    let z6iii = layout(Z6III_0100);
    let area_alone = Plain {
        crop_mode: Some(0),
        ..Plain::default()
    };
    assert_eq!(settings(&block(z6iii, &[]), z6iii, area_alone), None);
}

#[test]
fn each_image_area_and_zone_takes_its_own_code() {
    let z9 = layout(Z9_0100);
    let areas = [(0, 0), (4, 0), (11, 0), (2, 1), (12, 1), (6, 4), (17, 8)];
    for mode in 0..=u32::from(u8::MAX) {
        let code = areas
            .iter()
            .find(|&&(named, _)| named == mode)
            .map(|&(_, code)| code);
        assert_eq!(image_area_code(mode), code, "{mode}");
    }
    for (mode, code) in areas {
        // The image area alone is checked: its code passes, the
        // others fail.
        let plain = Plain {
            crop_mode: Some(mode),
            ..Plain::default()
        };
        for copy in [0, 1, 4, 8] {
            let mut bytes = block(z9, &[]);
            bytes[236 + 308] = copy;
            assert_eq!(
                settings(&bytes, z9, plain).is_some(),
                copy == code,
                "{mode} {copy}"
            );
        }
    }
    for &(code, zone) in TIME_ZONES {
        let mut bytes = block(z9, &[]);
        bytes[236 + 1428] = code;
        let plain = Plain {
            zone: Some(zone),
            ..PLAIN
        };
        assert!(settings(&bytes, z9, plain).is_some(), "{code}");
    }
}

#[test]
fn a_start_or_a_field_past_the_blocks_end_gives_no_setting() {
    for layout in LAYOUTS {
        let good = block(layout, &[]);
        // A block cut inside its last setting, or just before it.
        let last = layout
            .fields
            .iter()
            .map(|field| usize::from(field.place) + field.width.len())
            .max()
            .unwrap();
        let checks = [
            layout.image_area,
            Some(layout.auto_iso),
            Some(layout.time_zone),
        ];
        let last = checks
            .into_iter()
            .flatten()
            .map(|at| at + 1)
            .fold(last, usize::max);
        let end = start_of(layout) + last;
        assert!(
            settings(&good[..end], layout, PLAIN).is_some(),
            "layout {:#x}",
            layout.bit
        );
        assert_eq!(
            settings(&good[..end - 1], layout, PLAIN),
            None,
            "layout {:#x}",
            layout.bit
        );
        if layout.start != Start::First {
            // A start 4 bytes off, as a later firmware's might be;
            // and at, then past, the block's end.
            let measured = start_of(layout);
            for start in [
                measured - 4,
                measured + 4,
                layout.len,
                layout.len + 1,
                usize::MAX,
            ] {
                let mut bad = good.clone();
                let start = u32::try_from(start).unwrap_or(u32::MAX);
                bad[START_AT..START_AT + 4].copy_from_slice(&start.to_le_bytes());
                assert_eq!(
                    settings(&bad, layout, PLAIN),
                    None,
                    "layout {:#x}",
                    layout.bit
                );
            }
            assert_eq!(settings(&good[..START_AT + 3], layout, PLAIN), None);
        }
        assert_eq!(settings(&[], layout, PLAIN), None);
    }
}

/// A ShotInfo of `layout`'s version holding the block `block` at
/// [`BLOCK_AT`], its head counting `count` offsets, the block's at its
/// place and `others` beside it, encrypted with [`KEY`].
fn shot_info(layout: &Layout, count: u32, others: &[(usize, u32)], block: &[u8]) -> Vec<u8> {
    let mut record = vec![0; BLOCK_AT];
    record[..4].copy_from_slice(format!("{:04}", layout.version).as_bytes());
    record[COUNT_AT..COUNT_AT + 4].copy_from_slice(&count.to_le_bytes());
    let offset = u32::try_from(BLOCK_AT).unwrap();
    record[layout.offset_at..layout.offset_at + 4].copy_from_slice(&offset.to_le_bytes());
    for &(at, other) in others {
        record[at..at + 4].copy_from_slice(&other.to_le_bytes());
    }
    record.extend_from_slice(block);
    KEY.apply(&mut record, 4);
    record
}

/// The count of offsets each layout's measured files hold: 27, and
/// 29 on the Z6III.
fn count_of(layout: &Layout) -> u32 {
    if layout.bit == Z6III_0100 { 29 } else { 27 }
}

/// The settings [`read`] gives for a file in byte order `order` of the
/// body `model` with Software `software`, whose MakerNote holds
/// `record` as its ShotInfo, read with `key`.
fn read_of(
    order: Order,
    model: &str,
    software: &str,
    record: &[u8],
    key: Option<Key>,
) -> Option<MenuSettings> {
    let block = tags_block(order, |inner, ifd| {
        inner.undefined(ifd, SHOT_INFO, record);
    })
    .0;
    let count = whole(&block);
    let file = nikon_file_with(order, AT, &block, TAIL, |builder, _, exif| {
        entry_at(builder, exif, MAKER_NOTE, UNDEFINED, AT, count);
    });
    let (mut src, makernote, _) = read_file(file);
    let ifd = makernote.tagged().expect("a tagged MakerNote");
    read(&mut src, ifd, Some(model), Some(software), key, PLAIN).unwrap()
}

#[test]
fn a_file_whose_block_passes_gives_its_settings_whatever_its_byte_order() {
    for order in ORDERS {
        for layout in LAYOUTS {
            let diffraction = place(layout, MenuItem::DiffractionCompensation);
            let bytes = block(layout, &[(diffraction, &[1])]);
            let record = shot_info(layout, count_of(layout), &[], &bytes);
            let settings = read_of(order, layout.model, layout.firmware, &record, Some(KEY))
                .expect("settings");
            assert_eq!(settings.len(), layout.fields.len());
            let read = settings.setting(MenuItem::DiffractionCompensation).unwrap();
            assert_eq!(
                (read.value(), read.value_name()),
                (1, Some("ON")),
                "{order:?}"
            );
        }
    }
}

#[test]
fn a_firmware_or_a_body_the_table_lacks_gives_no_setting() {
    let z9 = layout(Z9_0530);
    let record = shot_info(z9, 27, &[], &block(z9, &[]));
    assert!(read_of(Order::Little, "NIKON Z 9", "Ver.05.30", &record, Some(KEY)).is_some());
    for software in ["Ver.05.20", "Ver.05.31", "Ver.5.30", "Ver.05.30 ", ""] {
        assert_eq!(
            read_of(Order::Little, "NIKON Z 9", software, &record, Some(KEY)),
            None,
            "{software:?}"
        );
    }
    for model in ["NIKON Z 8", "NIKON Z6_3", "NIKON Z 7_2", "NIKON Z 9 "] {
        assert_eq!(
            read_of(Order::Little, model, "Ver.05.30", &record, Some(KEY)),
            None
        );
    }
    // No key, and another key.
    assert_eq!(
        read_of(Order::Little, "NIKON Z 9", "Ver.05.30", &record, None),
        None
    );
    let other = Some(Key::new(0x1B, 0x4F));
    assert_eq!(
        read_of(Order::Little, "NIKON Z 9", "Ver.05.30", &record, other),
        None
    );
}

#[test]
fn a_shot_info_of_another_version_gives_no_setting() {
    let z8 = layout(Z8_0100);
    for version in [805, 807, 809, 899] {
        let other = Layout {
            version,
            fields: &[],
            ..*z8
        };
        let record = shot_info(&other, 27, &[], &block(z8, &[]));
        assert_eq!(
            read_of(Order::Little, "NIKON Z 8", "Ver.01.00", &record, Some(KEY)),
            None,
            "{version}"
        );
    }
}

#[test]
fn a_block_of_another_length_gives_no_setting() {
    let z9 = layout(Z9_0100);
    let bytes = block(z9, &[]);
    // Longer, as a later firmware's would be, and shorter.
    let mut longer = bytes.clone();
    longer.push(0);
    for other in [&longer[..], &bytes[..bytes.len() - 1]] {
        let record = shot_info(z9, 27, &[], other);
        assert_eq!(
            read_of(Order::Little, "NIKON Z 9", "Ver.01.00", &record, Some(KEY)),
            None
        );
    }
    // Ended by a larger offset the head counts: one byte short.
    let end = u32::try_from(BLOCK_AT + bytes.len() - 1).unwrap();
    let record = shot_info(z9, 27, &[(44, end)], &longer);
    assert_eq!(
        read_of(Order::Little, "NIKON Z 9", "Ver.01.00", &record, Some(KEY)),
        None
    );
    // Ended there at its length, with ShotInfo going on behind it.
    let end = u32::try_from(BLOCK_AT + bytes.len()).unwrap();
    let mut behind = bytes.clone();
    behind.extend_from_slice(&[0xEE; 100]);
    let record = shot_info(z9, 27, &[(44, end), (48, 10)], &behind);
    assert!(read_of(Order::Little, "NIKON Z 9", "Ver.01.00", &record, Some(KEY)).is_some());
}

#[test]
fn an_offset_the_head_does_not_count_or_that_points_outside_gives_no_setting() {
    let z9 = layout(Z9_0100);
    let bytes = block(z9, &[]);
    // The head counts 25 offsets, which end before the block's place;
    // more than 64; and the head cut before the offsets it counts.
    for count in [25, 65, u32::MAX] {
        let record = shot_info(z9, count, &[], &bytes);
        assert_eq!(
            read_of(Order::Little, "NIKON Z 9", "Ver.01.00", &record, Some(KEY)),
            None
        );
    }
    assert_eq!(block_place(&[0; 100], 140, 5000), None);
    // An offset inside the offsets the head counts, with a counted
    // offset at the pair's length behind it: no block lies there.
    let mut head = vec![0; 148];
    head[COUNT_AT..COUNT_AT + 4].copy_from_slice(&27u32.to_le_bytes());
    for (offset, at) in [(100u32, 140), (1996, 44)] {
        head[at..at + 4].copy_from_slice(&offset.to_le_bytes());
    }
    assert_eq!(block_place(&head, 140, 5000), None);
    head[140..144].copy_from_slice(&148u32.to_le_bytes());
    head[44..48].copy_from_slice(&2044u32.to_le_bytes());
    assert_eq!(block_place(&head, 140, 5000), Some((148, 1896)));
    // An offset into the head, at ShotInfo's end, and past it.
    let len = u32::try_from(BLOCK_AT + bytes.len()).unwrap();
    for offset in [0, 100, 147, len, len + 1, u32::MAX] {
        let mut record = shot_info(z9, 27, &[], &bytes);
        KEY.apply(&mut record, 4);
        record[140..144].copy_from_slice(&offset.to_le_bytes());
        KEY.apply(&mut record, 4);
        assert_eq!(
            read_of(Order::Little, "NIKON Z 9", "Ver.01.00", &record, Some(KEY)),
            None,
            "{offset}"
        );
    }
}

/// The metadata a file of `layout`'s body and firmware gives, in byte
/// order `order`, whose MakerNote holds `shot_info` and, where given,
/// `nikon_settings` as 0x004E, with the plain values of [`PLAIN`]:
/// read with [`KEY`].
fn metadata_with(
    order: Order,
    layout: &Layout,
    shot_info: &[u8],
    nikon_settings: Option<&[u8]>,
) -> crate::metadata::Metadata {
    let zone = match order {
        Order::Little => (-180i16).to_le_bytes(),
        Order::Big => (-180i16).to_be_bytes(),
    };
    let block = tags_block(order, |inner, ifd| {
        inner.short(ifd, CROP_HI_SPEED, &[0, 8256, 5504, 8256, 5504, 0, 0]);
        inner.undefined(ifd, WORLD_TIME, &[zone[0], zone[1], 0, 0]);
        if let Some(record) = nikon_settings {
            inner.undefined(ifd, NIKON_SETTINGS, record);
        }
        inner.short(ifd, SHOOTING_MODE, &[0x20]);
        inner.undefined(ifd, SHOT_INFO, shot_info);
    })
    .0;
    let count = whole(&block);
    let file = nikon_file_with(order, AT, &block, TAIL, |builder, ifd0, exif| {
        builder.ascii(ifd0, MODEL, layout.model);
        builder.ascii(ifd0, SOFTWARE, layout.firmware);
        entry_at(builder, exif, MAKER_NOTE, UNDEFINED, AT, count);
    });
    let (mut src, makernote, standard) = read_file(file);
    super::super::metadata(&mut src, &makernote, standard, Picture::Raw, Some(KEY)).unwrap()
}

/// A plain record 0x004E holding Photo flicker reduction off, code 2,
/// in byte order `order`, as the MakerNote's.
fn nikon_settings(order: Order) -> Vec<u8> {
    let u16_in = |value: u16| match order {
        Order::Little => value.to_le_bytes(),
        Order::Big => value.to_be_bytes(),
    };
    let u32_in = |value: u32| match order {
        Order::Little => value.to_le_bytes(),
        Order::Big => value.to_be_bytes(),
    };
    let mut record = b"0100".to_vec();
    record.extend_from_slice(&u32_in(2));
    record.extend_from_slice(b"0100");
    record.extend_from_slice(&u32_in(1));
    record.extend_from_slice(b"0100");
    record.extend_from_slice(&u32_in(1));
    record.extend_from_slice(&u16_in(0x000B));
    record.extend_from_slice(&u16_in(0x0400));
    record.extend_from_slice(&u32_in(2));
    record
}

#[test]
fn a_file_takes_its_list_from_the_block_where_it_passes_and_else_from_0x004e() {
    let z9 = layout(Z9_0100);
    let flicker = place(z9, MenuItem::PhotoFlickerReduction);
    let passing = shot_info(z9, 27, &[], &block(z9, &[(flicker, &[1])]));
    let mut failing_block = block(z9, &[(flicker, &[1])]);
    failing_block[236 + 322] = 0;
    let failing = shot_info(z9, 27, &[], &failing_block);
    for order in ORDERS {
        let record = nikon_settings(order);
        // The plain values reach the check: the block passes alone.
        let metadata = metadata_with(order, z9, &passing, None);
        assert_eq!(metadata.menu_settings().len(), z9.fields.len(), "{order:?}");
        // Both: the block's list alone, in the block's codes.
        let metadata = metadata_with(order, z9, &passing, Some(&record));
        let settings = metadata.menu_settings();
        assert_eq!(settings.len(), z9.fields.len());
        let setting = settings.setting(MenuItem::PhotoFlickerReduction).unwrap();
        assert_eq!((setting.value(), setting.value_name()), (1, Some("ON")));
        assert!(
            settings
                .iter()
                .all(|setting| setting.origin() == MenuSettingOrigin::MenuBlock)
        );
        // A block that fails: 0x004E's list.
        let metadata = metadata_with(order, z9, &failing, Some(&record));
        let settings = metadata.menu_settings();
        assert_eq!(settings.len(), 1, "{order:?}");
        let setting = settings.setting(MenuItem::PhotoFlickerReduction).unwrap();
        assert_eq!((setting.value(), setting.value_name()), (2, Some("OFF")));
        assert_eq!(setting.origin(), MenuSettingOrigin::SettingsRecord);
    }
}

#[test]
fn diffraction_compensation_is_the_lists_byte_off_on_or_none() {
    for order in ORDERS {
        for layout in LAYOUTS {
            let at = place(layout, MenuItem::DiffractionCompensation);
            for (byte, expected) in [(0, Some(false)), (1, Some(true)), (2, None), (0xFF, None)] {
                let record = shot_info(
                    layout,
                    count_of(layout),
                    &[],
                    &block(layout, &[(at, &[byte])]),
                );
                let metadata = metadata_with(order, layout, &record, None);
                assert_eq!(
                    metadata.camera_settings().diffraction_compensation(),
                    expected,
                    "{order:?}, layout {:#x}, {byte}",
                    layout.bit
                );
                // The list holds the byte whatever it is: the two agree.
                let item = metadata
                    .menu_settings()
                    .setting(MenuItem::DiffractionCompensation)
                    .map(MenuSetting::value);
                assert_eq!(item, Some(i64::from(byte)));
            }
        }
    }
}

#[test]
fn a_file_whose_block_is_not_read_gives_no_diffraction_compensation() {
    let z9 = layout(Z9_0100);
    let at = place(z9, MenuItem::DiffractionCompensation);
    let mut failing = block(z9, &[(at, &[1])]);
    // The block's auto ISO copy says off, the plain tag on.
    failing[start_of(z9) + z9.auto_iso] = 0;
    let failing = shot_info(z9, 27, &[], &failing);
    let passing = shot_info(z9, 27, &[], &block(z9, &[(at, &[1])]));
    let later = Layout {
        firmware: "Ver.01.10",
        ..*z9
    };
    for order in ORDERS {
        let record = nikon_settings(order);
        // The check fails: 0x004E's list, and no value, never "off".
        let metadata = metadata_with(order, z9, &failing, Some(&record));
        assert_eq!(metadata.menu_settings().len(), 1);
        assert_eq!(metadata.camera_settings().diffraction_compensation(), None);
        // A firmware the table lacks: the gate leaves the block out.
        let metadata = metadata_with(order, &later, &passing, Some(&record));
        assert_eq!(metadata.menu_settings().len(), 1);
        assert_eq!(metadata.camera_settings().diffraction_compensation(), None);
        // The same block at a measured firmware gives it.
        let metadata = metadata_with(order, z9, &passing, Some(&record));
        assert_eq!(
            metadata.camera_settings().diffraction_compensation(),
            Some(true)
        );
    }
}

#[test]
fn each_layout_holds_each_item_once_inside_its_length_and_apart_from_its_checks() {
    let mut models = BTreeSet::new();
    for layout in LAYOUTS {
        assert!(
            models.insert((layout.model, layout.firmware)),
            "layout {:#x}",
            layout.bit
        );
        let items: BTreeSet<MenuItem> = layout.fields.iter().map(|f| f.item).collect();
        assert_eq!(items.len(), layout.fields.len(), "layout {:#x}", layout.bit);
        let places: Vec<u16> = layout.fields.iter().map(|f| f.place).collect();
        assert!(
            places.windows(2).all(|pair| pair[0] < pair[1]),
            "layout {:#x}",
            layout.bit
        );
        let start = start_of(layout);
        let checks = [
            layout.image_area,
            Some(layout.auto_iso),
            Some(layout.time_zone),
        ];
        for field in layout.fields {
            let place = usize::from(field.place);
            let end = place + field.width.len();
            assert!(start + end <= layout.len, "{field:?}");
            // No setting is one of the checked copies.
            assert!(
                checks.iter().flatten().all(|&at| at < place || at >= end),
                "{field:?}"
            );
        }
        for at in checks.into_iter().flatten() {
            assert!(start + at < layout.len);
        }
        assert!(layout.offset_at >= OFFSETS_AT);
        assert!(layout.offset_at + 4 <= OFFSETS_AT + 4 * MAX_OFFSETS);
    }
    assert_eq!(
        LAYOUTS.iter().fold(0, |bits, layout| bits | layout.bit),
        ALL_LAYOUTS
    );
}

#[test]
fn the_tables_are_sorted_for_their_lookups() {
    assert!(
        NAMES
            .windows(2)
            .all(|pair| (pair[0].item, pair[0].code) <= (pair[1].item, pair[1].code))
    );
    assert!(ROLES.windows(2).all(|pair| pair[0].code <= pair[1].code));
    assert!(TIME_ZONES.windows(2).all(|pair| pair[0].0 < pair[1].0));
    for name in NAMES {
        assert!(
            name.layouts != 0 && name.layouts & !ALL_LAYOUTS == 0,
            "{name:?}"
        );
    }
    for role in ROLES {
        assert!(
            role.layouts != 0 && role.layouts & !ALL_LAYOUTS == 0,
            "{role:?}"
        );
    }
}

/// The cells of a row of a Markdown table, trimmed.
fn cells(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

/// The text of the section of `notes` that starts with `start`, up to
/// the next heading that starts with `end`.
fn section<'a>(notes: &'a str, start: &str, end: &str) -> &'a str {
    let from = notes.find(start).unwrap();
    let to = from + notes[from..].find(end).unwrap();
    &notes[from..to]
}

/// The layouts, by the settings page's columns, in their order.
const COLUMNS: [u8; 4] = [Z9_0100, Z9_0530, Z8_0100, Z6III_0100];

/// A name with the guide mark that follows it, "Off (D850)", left
/// out: the mark is no part of the name.
fn unmarked(name: &str) -> &str {
    match name.rsplit_once(" (") {
        Some((rest, mark))
            if mark.trim_end_matches(')').split('/').all(|guide| {
                [
                    "Z 9", "Z 8", "Z6III", "Z 30", "Z fc", "Z 7II", "Z 6II", "Z 5", "D780", "Z 50",
                    "D6", "Z 7", "Z 6", "D850", "D7500",
                ]
                .contains(&guide)
            }) =>
        {
            rest
        }
        _ => name,
    }
}

#[test]
fn the_tables_give_each_setting_and_name_the_pages_give_on_each_layout() {
    let (Some(notes), Some(roles)) = (
        format_notes("nef/menu-settings.md"),
        format_notes("nef/button-roles.md"),
    ) else {
        return;
    };
    let item_of = |row: u32| {
        ALL_ITEMS
            .iter()
            .find(|&&(number, _)| number == row)
            .map(|&(_, item)| item)
    };
    // Section 4: the rows the block does not give, and each code's
    // name by layout.
    let mut unread = BTreeSet::new();
    let mut names: BTreeMap<(MenuItem, i64, u8), String> = BTreeMap::new();
    let mut row = 0;
    for line in section(&notes, "\n## 4. The values", "\n## 5. ").lines() {
        let cells = cells(line);
        if cells.len() < 6 || cells[0] == "#" || cells[0].starts_with("---") {
            continue;
        }
        if let Ok(number) = cells[0].parse() {
            row = number;
        }
        // These rows give every code its name or its reason (#273).
        assert!(
            !(RULE_FREE_ROWS.contains(&row) && cells[4] == "by the rule below"),
            "row {row} names a code by a rule"
        );
        let layouts = match cells[2] {
            "menu block" => ALL_LAYOUTS,
            "menu block, Z 9" => Z9_0100 | Z9_0530,
            "menu block, Z 9 and Z 8" => Z9_0100 | Z9_0530 | Z8_0100,
            "menu block, Z 8 and Z6III" => Z8_0100 | Z6III_0100,
            "menu block, Z6III" => Z6III_0100,
            _ => continue,
        };
        let (code, name) = (cells[3], cells[4]);
        if code == "—" && name.starts_with("not read") {
            unread.insert(row);
        }
        let (Ok(code), Some(item)) = (code.parse::<i64>(), item_of(row)) else {
            continue;
        };
        if ["no name", "by the rule below"].contains(&name) {
            continue;
        }
        for bit in COLUMNS.into_iter().filter(|bit| layouts & bit != 0) {
            names.insert((item, code, bit), unmarked(name).to_owned());
        }
    }
    // The roles page: which rows take a list, and its roles.
    let lists = [
        ("ButtonsZ9", Z9_0100 | Z9_0530 | Z8_0100),
        ("ButtonsZ6III", Z6III_0100),
    ];
    let mut role_rows: BTreeMap<u8, BTreeSet<u32>> = BTreeMap::new();
    let mut role_names: BTreeMap<(i64, u8), String> = BTreeMap::new();
    let index = section(&roles, "\n## 3. The lists", "\n### ");
    for (list, layouts) in lists {
        let line = index
            .lines()
            .find(|line| line.starts_with(&format!("| [{list}]")))
            .unwrap();
        let rows: BTreeSet<u32> = cells(line)[1]
            .split(", ")
            .map(|r| r.parse().unwrap())
            .collect();
        for bit in COLUMNS.into_iter().filter(|bit| layouts & bit != 0) {
            role_rows.entry(bit).or_default().extend(&rows);
        }
        let table = section(&roles, &format!("\n### {list}"), "\n## 4. ");
        let table = table.split("\n### ").nth(1).unwrap();
        for line in table.lines().filter(|line| line.starts_with("| ")) {
            let cells = cells(line);
            let Ok(code) = cells[0].parse::<i64>() else {
                continue;
            };
            let mut role = cells[1];
            let mut bits = layouts;
            if let Some(rest) = role.strip_suffix(" (Z 8 only)") {
                role = rest;
                bits &= Z8_0100;
            }
            if let Some(rest) = role.strip_suffix(" > no name") {
                role = rest;
            }
            if role == "no name" || role == "—" {
                continue;
            }
            for bit in COLUMNS.into_iter().filter(|bit| bits & bit != 0) {
                role_names.insert((code, bit), role.to_owned());
            }
        }
    }
    // Section 3: each layout's fields.
    let mut fields: BTreeMap<u8, Vec<(u16, Width, MenuItem, bool)>> = BTreeMap::new();
    for line in section(&notes, "\n## 3. The settings", "\n## 4. The values").lines() {
        let row = cells(line);
        let Some(number) = row.first().and_then(|first| first.parse::<u32>().ok()) else {
            continue;
        };
        if unread.contains(&number) {
            continue;
        }
        for (bit, cell) in COLUMNS.into_iter().zip(&row[row.len() - 4..]) {
            if *cell == "—" {
                continue;
            }
            let item = item_of(number).expect("a held row");
            let mut parts = cell.split(", ");
            let place: u16 = parts.next().unwrap().parse().unwrap();
            let width = match parts.next() {
                None => Width::U8,
                Some("signed") => Width::I8,
                Some("16-bit") => Width::U16,
                Some("32-bit fixed point") => Width::U32,
                Some(other) => panic!("row {number}: {other}"),
            };
            assert_eq!(parts.next(), None, "row {number}");
            let role = role_rows[&bit].contains(&number);
            fields
                .entry(bit)
                .or_default()
                .push((place, width, item, role));
        }
    }
    for layout in LAYOUTS {
        let mut expected = fields.remove(&layout.bit).unwrap();
        expected.sort_by_key(|&(place, ..)| place);
        let table: Vec<(u16, Width, MenuItem, bool)> = layout
            .fields
            .iter()
            .map(|field| (field.place, field.width, field.item, field.role))
            .collect();
        assert_eq!(table, expected, "layout {:#x}", layout.bit);
    }
    // Each code takes, on each layout, the name the pages give it.
    for layout in LAYOUTS {
        for field in layout.fields.iter().filter(|field| !field.role) {
            let codes: BTreeSet<i64> = names
                .keys()
                .filter(|&&(item, _, _)| item == field.item)
                .map(|&(_, code, _)| code)
                .chain(
                    NAMES
                        .iter()
                        .filter(|n| n.item == field.item)
                        .map(|n| n.code),
                )
                .collect();
            for code in codes {
                let expected = names
                    .get(&(field.item, code, layout.bit))
                    .map(String::as_str);
                assert_eq!(
                    name(field.item, code, layout.bit),
                    expected,
                    "{field:?} {code}"
                );
            }
        }
        for code in 0..=255 {
            let expected = role_names.get(&(code, layout.bit)).map(String::as_str);
            assert_eq!(
                role(code, layout.bit),
                expected,
                "{code} on {:#x}",
                layout.bit
            );
        }
    }
    // Every name belongs to an item a layout reads.
    for row in NAMES {
        assert!(
            LAYOUTS
                .iter()
                .any(|layout| layout.fields.iter().any(|f| f.item == row.item)),
            "{row:?}"
        );
    }
}

#[test]
fn the_pairs_places_and_zones_are_the_nef_notes() {
    let Some(notes) = format_notes("nef/makernote-and-metadata.md") else {
        return;
    };
    let text = section(&notes, "**The menu block of a Z body.**", "\n## 8. ");
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|line| line.starts_with("| "))
        .map(cells)
        .collect();
    let number = |cell: &str| cell.replace(',', "").parse::<usize>().unwrap();
    for layout in LAYOUTS {
        let body = layout
            .model
            .trim_start_matches("NIKON ")
            .replace("Z6_3", "Z6III");
        let firmware = &layout.firmware["Ver.".len()..];
        // The offset's place by body.
        let offset = rows
            .iter()
            .find(|row| row[0].split(", ").any(|named| named == body))
            .expect("a row of the offsets");
        assert_eq!(offset[1], format!("at byte {}", layout.offset_at), "{body}");
        // The pair: its version, its block's length and its start.
        let pair = rows
            .iter()
            .find(|row| row[0] == body && row[1] == firmware)
            .expect("a row of the pairs");
        assert_eq!(
            pair[2][..4].parse::<u16>().unwrap(),
            layout.version,
            "{body}"
        );
        assert_eq!(number(pair[4]), layout.len, "{body}");
        assert_eq!(number(pair[5]), start_of(layout), "{body}");
        // The checked copies' places.
        let places = rows
            .iter()
            .find(|row| row[0] == format!("{body} {firmware}"))
            .expect("a row of the places");
        let area = (places[1] != "none in the layout").then(|| number(places[1]));
        assert_eq!(area, layout.image_area, "{body}");
        assert_eq!(number(places[2]), layout.auto_iso, "{body}");
        assert_eq!(number(places[3]), layout.time_zone, "{body}");
    }
    // The time zones, two pairs of columns per row.
    let header = rows
        .iter()
        .position(|row| row[0] == "Code" && row[1] == "Zone")
        .unwrap();
    let mut zones: Vec<(u8, i16)> = Vec::new();
    for row in rows[header + 1..].iter().take_while(|row| row.len() == 4) {
        for pair in row.chunks(2) {
            let (sign, hours_minutes) = pair[1].split_at(1);
            let (hours, minutes) = hours_minutes.split_once(':').unwrap();
            let minutes = hours.parse::<i16>().unwrap() * 60 + minutes.parse::<i16>().unwrap();
            let minutes = if sign == "-" { -minutes } else { minutes };
            zones.push((pair[0].parse().unwrap(), minutes));
        }
    }
    zones.sort_unstable();
    assert_eq!(zones, TIME_ZONES);
}

/// The seeds of the fuzz target: a block of each layout that passes,
/// after the byte that picks its layout and the plain values, and the
/// seven bytes that give them.
fn seeds() -> Vec<(String, Vec<u8>)> {
    LAYOUTS
        .iter()
        .enumerate()
        .map(|(index, layout)| {
            let first = u8::try_from(index).unwrap() | 0x1C;
            let zone = (-180i16).to_le_bytes();
            let mut bytes = vec![first, 0, 0x20, zone[0], zone[1], 0, 0, 0];
            let diffraction = place(layout, MenuItem::DiffractionCompensation);
            bytes.extend(block(layout, &[(diffraction, &[1])]));
            let name = format!(
                "{}.bin",
                layout.model.trim_start_matches("NIKON ").replace(' ', "")
                    + "-"
                    + &layout.firmware[4..].replace('.', "")
            );
            (name.to_lowercase(), bytes)
        })
        .collect()
}

fn seeds_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/menu_block")
}

#[test]
fn the_fuzz_entry_holds_on_its_seeds() {
    for (name, seed) in seeds() {
        crate::formats::fuzz_menu_block(&seed);
        // The seed's block passes.
        let layout = &LAYOUTS[usize::from(seed[0] & 0x03)];
        let plain = Plain {
            crop_mode: Some(0),
            shooting_mode: Some(0x20),
            zone: Some(-180),
        };
        assert!(settings(&seed[8..], layout, plain).is_some(), "{name}");
        // Each seed cut short anywhere, with its first byte changed, and
        // with each byte of its head changed, holds too.
        for len in (0..seed.len()).step_by(7) {
            crate::formats::fuzz_menu_block(&seed[..len]);
        }
        for first in 0..=u8::MAX {
            let mut other = seed.clone();
            other[0] = first;
            crate::formats::fuzz_menu_block(&other);
        }
        for at in 1..8 {
            for byte in [0, 1, 0x7F, 0xFF] {
                let mut other = seed.clone();
                other[at] = byte;
                crate::formats::fuzz_menu_block(&other);
            }
        }
    }
}

#[test]
#[ignore = "writes the seed files; run it to regenerate them"]
fn write_fuzz_seeds() {
    let dir = seeds_dir();
    std::fs::create_dir_all(&dir).unwrap();
    for (name, bytes) in seeds() {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
}

#[test]
fn the_menu_block_fuzz_seeds_match_the_blocks() {
    let fuzz_manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/Cargo.toml");
    if !fuzz_manifest.is_file() {
        eprintln!(
            "skipped: {} does not exist, as in the packaged crate",
            fuzz_manifest.display()
        );
        return;
    }
    let dir = seeds_dir();
    for (name, bytes) in seeds() {
        let committed = std::fs::read(dir.join(&name)).ok();
        assert!(
            committed.as_deref() == Some(&bytes[..]),
            "fuzz/seeds/menu_block/{name} is missing or differs from its blocks: \
                 regenerate it with `cargo test write_fuzz_seeds -- --ignored`"
        );
    }
}
