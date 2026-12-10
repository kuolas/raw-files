// SPDX-License-Identifier: GPL-3.0-or-later

//! The menu block of a Z body's ShotInfo ([`SHOT_INFO`]): the settings
//! of the body's menus, read into the list of menu settings
//! ([`MenuSettings`]) through the file's key ([`cipher`](super::cipher)).
//!
//! ShotInfo's head holds offsets to its parts: their count at byte 36,
//! the offsets from byte 40, each 32-bit and little-endian. One of them
//! points at the menu block. The block runs to the next part, the
//! smallest larger offset the head counts, or to ShotInfo's end. Its
//! settings start where the 32-bit little-endian number at the block's
//! byte 16 says, on the Z 8 and Z 9, and at its first byte on the Z6III.
//! From there each setting lies at a place of its own, one or a few
//! bytes wide. Every number wider than a byte is little-endian.
//!
//! The block's layout changes with the firmware, inside one version of
//! ShotInfo: the Z 9's is 0805 at firmware 01.00 and at 05.30, and its
//! block grew from 1,896 bytes to 2,572 between them. A wrong layout gives
//! wrong values, never an error. So the block is read only where all of
//! these hold (ADR025):
//!
//! - the body and the firmware text of IFD0's Software are a pair whose
//!   files the notes measured, and ShotInfo carries the version those
//!   files carry ([`LAYOUTS`]);
//! - the block has the length the pair's files give it, which bytes a
//!   later firmware adds would change even behind the last field a file
//!   can check, and on the Z 8 and Z 9 its settings start where they do
//!   on those files;
//! - the file's own image area, auto ISO and time zone, where the layout
//!   holds them, agree with its plain tags: 0x001B's mode, bit 5 of
//!   0x0089 and 0x0024's zone. A plain value the file lacks checks
//!   nothing, nor does a mode with no documented area, nor a zone where
//!   neither the file's nor the block's is on the documented list; a
//!   file that leaves nothing to check gives no setting.
//!
//! Each of the three is a copy of a plain value, so none is a setting of
//! the list: it is the block's check. The other settings are read at
//! their places, each named where the notes name its value.
//!
//! The settings page (`docs/formats/nef/menu-settings.md`) gives each
//! setting's place per layout and each value's name, and the roles page
//! (`docs/formats/nef/button-roles.md`) the buttons' roles; the NEF notes
//! give the pairs, the places of the offset and of the three checks, and
//! the time zones (`docs/formats/nef/makernote-and-metadata.md`, section
//! 7). The tables below are written from those pages, and tests hold them
//! to the pages. Which byte holds which setting, and each code's meaning, the
//! pages take from ExifTool's tag documentation, read as documentation,
//! and from the files; each name is from Nikon's guides. No code or table
//! of another program is copied.
//!
//! Only ShotInfo's head and the block are read and decrypted. The
//! cipher's stream gives the byte for any position ([`Key::apply_at`]),
//! so the tens of kilobytes before the block are neither read nor
//! decrypted.

use std::io::{Read, Seek};

use super::SHOT_INFO;
use super::cipher::{Encryption, Key, encryption, version};
use super::shot_info::le_u32;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::metadata::camera_settings::lens_corrections::DiffractionCompensation;
use crate::metadata::menu_settings::{MenuItem, MenuSetting, MenuSettingOrigin, MenuSettings};

/// Where in ShotInfo's head the count of its offsets lies.
const COUNT_AT: usize = 36;

/// Where in ShotInfo's head the first of its offsets lies.
const OFFSETS_AT: usize = 40;

/// The most offsets a head is read with: more than any measured file
/// counts, and a bound on what a damaged count makes the reader read.
const MAX_OFFSETS: usize = 64;

/// Where in a Z 8's or Z 9's block the number lies that says where its
/// settings start.
const START_AT: usize = 16;

/// Each accepted layout, one bit, for the names that hold on some of them.
const Z9_0100: u8 = 1 << 0;
const Z9_0530: u8 = 1 << 1;
const Z8_0100: u8 = 1 << 2;
const Z6III_0100: u8 = 1 << 3;
const ALL_LAYOUTS: u8 = Z9_0100 | Z9_0530 | Z8_0100 | Z6III_0100;

/// Where a block's settings start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Start {
    /// Where the 32-bit number at the block's byte 16 says, counted from
    /// the block's first byte: the Z 8 and Z 9. The number must be the one
    /// every measured file of the pair holds.
    Pointed(usize),
    /// At the block's first byte: the Z6III.
    First,
}

/// How many bytes a setting takes, and how its number is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Width {
    /// One byte, unsigned.
    U8,
    /// One byte, signed: a fine-tuning below zero is negative.
    I8,
    /// Two bytes, unsigned, little-endian.
    U16,
    /// Four bytes, unsigned, little-endian; a fixed-point number gives its
    /// stored bits.
    U32,
}

impl Width {
    /// The bytes the setting takes.
    const fn len(self) -> usize {
        match self {
            Width::U8 | Width::I8 => 1,
            Width::U16 => 2,
            Width::U32 => 4,
        }
    }

    /// The number at byte `at` of `bytes`; `None` when they end before
    /// it does.
    fn read(self, bytes: &[u8], at: usize) -> Option<i64> {
        let field = bytes.get(at..at.checked_add(self.len())?)?;
        Some(match (self, field) {
            (Width::U8, &[b]) => i64::from(b),
            (Width::I8, &[b]) => i64::from(b.cast_signed()),
            (Width::U16, &[b0, b1]) => i64::from(u16::from_le_bytes([b0, b1])),
            (Width::U32, &[b0, b1, b2, b3]) => i64::from(u32::from_le_bytes([b0, b1, b2, b3])),
            _ => return None,
        })
    }
}

/// One setting of a layout: its place, counted from the settings' start,
/// its width, its item, and whether its value is a button's role.
#[derive(Clone, Copy, Debug)]
struct Field {
    place: u16,
    width: Width,
    item: MenuItem,
    role: bool,
}

impl Field {
    /// A setting whose values the settings page names.
    const fn new(place: u16, width: Width, item: MenuItem) -> Self {
        Field {
            place,
            width,
            item,
            role: false,
        }
    }

    /// A button whose value is a role the roles page names.
    const fn role(place: u16, width: Width, item: MenuItem) -> Self {
        Field {
            place,
            width,
            item,
            role: true,
        }
    }
}

/// A pair of body and firmware whose menu block the notes measured, and
/// how its block is laid out.
#[derive(Debug)]
struct Layout {
    /// The layout's bit, for the names.
    bit: u8,
    /// The Model the body's files record.
    model: &'static str,
    /// IFD0's Software, as the firmware writes it.
    firmware: &'static str,
    /// ShotInfo's version, as a number.
    version: u16,
    /// Where in ShotInfo's head the block's offset lies.
    offset_at: usize,
    /// The block's length on every measured file of the pair.
    len: usize,
    /// Where the settings start.
    start: Start,
    /// The places of the three checked copies, counted from the settings'
    /// start: the image area, where the layout holds it, auto ISO and the
    /// time zone.
    image_area: Option<usize>,
    auto_iso: usize,
    time_zone: usize,
    /// The settings, by place.
    fields: &'static [Field],
}

/// The four pairs the notes measured, each read only at its firmware
/// text, with ShotInfo at its version (NEF notes, section 7).
const LAYOUTS: &[Layout] = &[
    Layout {
        bit: Z9_0100,
        model: "NIKON Z 9",
        firmware: "Ver.01.00",
        version: 805,
        offset_at: 140,
        len: 1896,
        start: Start::Pointed(236),
        image_area: Some(308),
        auto_iso: 322,
        time_zone: 1428,
        fields: FIELDS_Z9_0100,
    },
    Layout {
        bit: Z9_0530,
        model: "NIKON Z 9",
        firmware: "Ver.05.30",
        version: 805,
        offset_at: 140,
        len: 2572,
        start: Start::Pointed(248),
        image_area: Some(332),
        auto_iso: 346,
        time_zone: 1504,
        fields: FIELDS_Z9_0530,
    },
    Layout {
        bit: Z8_0100,
        model: "NIKON Z 8",
        firmware: "Ver.01.00",
        version: 806,
        offset_at: 140,
        len: 2204,
        start: Start::Pointed(252),
        image_area: Some(324),
        auto_iso: 338,
        time_zone: 1684,
        fields: FIELDS_Z8_0100,
    },
    Layout {
        bit: Z6III_0100,
        model: "NIKON Z6_3",
        firmware: "Ver.01.00",
        version: 809,
        offset_at: 144,
        len: 2576,
        start: Start::First,
        image_area: None,
        auto_iso: 648,
        time_zone: 2302,
        fields: FIELDS_Z6III_0100,
    },
];

/// The block's code of each time zone, and the zone's minutes east of
/// UTC, as 0x0024 records them: the documented list (NEF notes, section
/// 7).
const TIME_ZONES: &[(u8, i16)] = &[
    (3, 600),
    (5, 540),
    (6, 480),
    (10, 345),
    (11, 330),
    (12, 300),
    (13, 270),
    (14, 240),
    (15, 210),
    (16, 180),
    (17, 120),
    (18, 60),
    (19, 0),
    (20, -60),
    (21, -120),
    (22, -180),
    (23, -210),
    (24, -240),
    (25, -300),
    (26, -360),
    (27, -420),
    (28, -480),
    (29, -540),
    (30, -600),
];

/// The block's code of the image area that 0x001B's `mode` names: FX for
/// 0, 4 and 11, DX for 2 and 12, 16:9 for 6 and 1:1 for 17 (NEF notes,
/// section 7). `None` for another mode, which checks nothing.
fn image_area_code(mode: u32) -> Option<u8> {
    match mode {
        0 | 4 | 11 => Some(0),
        2 | 12 => Some(1),
        6 => Some(4),
        17 => Some(8),
        _ => None,
    }
}

/// The plain values a block is checked against, as the file records
/// them; `None` where it records none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Plain {
    /// The mode of 0x001B, the image area.
    pub(super) crop_mode: Option<u32>,
    /// 0x0089, whose bit 5 is auto ISO.
    pub(super) shooting_mode: Option<u32>,
    /// The time zone of 0x0024, in minutes east of UTC, without its
    /// daylight-saving hour.
    pub(super) zone: Option<i16>,
}

/// Bit 5 of 0x0089: auto ISO.
const AUTO_ISO: u32 = 1 << 5;

/// The settings that the menu block of the ShotInfo of `ifd`, a Nikon
/// MakerNote IFD, holds, decrypted with `key`, in the file of the body
/// whose Model is `model` and whose IFD0's Software is `software`,
/// checked against the file's `plain` values.
///
/// `None`, and the caller reads the plain record 0x004E instead, when
/// the body and firmware are not a pair [`LAYOUTS`] lists, or the file
/// records no Model or Software; when the file gives no key; when there
/// is no ShotInfo of type UNDEFINED or BYTE, or it carries another
/// version than the pair's; when the head does not count the block's
/// offset, the offset points into the offsets the head counts or at or
/// past ShotInfo's end, or the block has another length than the pair's;
/// and when the check fails ([`settings`]).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: Option<&str>,
    software: Option<&str>,
    key: Option<Key>,
    plain: Plain,
) -> Result<Option<MenuSettings>> {
    let (Some(model), Some(software), Some(key)) = (model, software, key) else {
        return Ok(None);
    };
    let Some(layout) = LAYOUTS
        .iter()
        .find(|layout| layout.model == model && layout.firmware == software)
    else {
        return Ok(None);
    };
    let Some(shot_info_len) = ifd.entry(SHOT_INFO).map(|entry| entry.value_len()) else {
        return Ok(None);
    };
    // The head, through the most offsets it is read with.
    let Ok(head_len) = u32::try_from(OFFSETS_AT + 4 * MAX_OFFSETS) else {
        return Ok(None);
    };
    let Some(mut head) = ifd.head(src, SHOT_INFO, head_len)? else {
        return Ok(None);
    };
    if version(&head) != Some(layout.version) {
        return Ok(None);
    }
    let Some(Encryption::From(from)) = encryption(SHOT_INFO, &head) else {
        return Ok(None);
    };
    key.apply(&mut head, from);
    let Some((offset, len)) = block_place(&head, layout.offset_at, shot_info_len) else {
        return Ok(None);
    };
    if len != layout.len {
        return Ok(None);
    }
    let (Ok(at), Ok(len)) = (u32::try_from(offset), u32::try_from(len)) else {
        return Ok(None);
    };
    let Some(mut block) = ifd.part(src, SHOT_INFO, at, len)? else {
        return Ok(None);
    };
    key.apply_at(&mut block, from, offset);
    Ok(settings(&block, layout, plain).map(MenuSettings::from_sorted))
}

/// Nikon's diffraction compensation, from `settings`, the list a menu
/// block gave ([`read`]): the code of its
/// [`DiffractionCompensation`](MenuItem::DiffractionCompensation) item, 0
/// off and 1 on, as the settings page names them. The typed value reads
/// the list's own byte, so the two never disagree.
///
/// `None` when the list does not hold the item, or holds another code.
pub(super) fn diffraction_compensation(settings: &MenuSettings) -> Option<DiffractionCompensation> {
    match settings.setting(MenuItem::DiffractionCompensation)?.value() {
        0 => Some(DiffractionCompensation::Off),
        1 => Some(DiffractionCompensation::On),
        _ => None,
    }
}

/// The menu block's offset and length, from ShotInfo's decrypted `head`,
/// whose block offset lies at byte `offset_at`, in a ShotInfo of
/// `shot_info_len` bytes. The block runs to the smallest larger offset the
/// head counts, else to ShotInfo's end.
///
/// `None` when the head does not hold the offsets it counts, or counts
/// more than [`MAX_OFFSETS`]; when it does not count the block's offset;
/// and when the offset points into the offsets the head counts, where no
/// block lies, or at or past ShotInfo's end.
fn block_place(head: &[u8], offset_at: usize, shot_info_len: u32) -> Option<(usize, usize)> {
    let count = usize::try_from(le_u32(head, COUNT_AT)?).ok()?;
    if count > MAX_OFFSETS {
        return None;
    }
    let offsets_end = OFFSETS_AT.checked_add(count.checked_mul(4)?)?;
    let offsets = head.get(OFFSETS_AT..offsets_end)?;
    if offset_at < OFFSETS_AT || offset_at.checked_add(4)? > offsets_end {
        return None;
    }
    let offset = usize::try_from(le_u32(head, offset_at)?).ok()?;
    let shot_info_len = usize::try_from(shot_info_len).ok()?;
    if offset < offsets_end || offset >= shot_info_len {
        return None;
    }
    let (chunks, _) = offsets.as_chunks::<4>();
    let end = chunks
        .iter()
        .filter_map(|&chunk| usize::try_from(u32::from_le_bytes(chunk)).ok())
        .filter(|&other| other > offset)
        .fold(shot_info_len, usize::min);
    Some((offset, end - offset))
}

/// The settings that `block`, a menu block of `layout` decrypted, holds,
/// in the order of the items, where the file's `plain` values check it.
///
/// `None` when the settings' start is not the one the pair's files hold,
/// when a field of the layout or a checked copy does not lie inside the
/// block, and when the check fails: a copy disagrees with its plain value,
/// or the file records none of the plain values the layout holds a copy
/// of.
fn settings(block: &[u8], layout: &Layout, plain: Plain) -> Option<Vec<MenuSetting>> {
    let start = match layout.start {
        Start::Pointed(measured) => {
            let start = usize::try_from(le_u32(block, START_AT)?).ok()?;
            // Another start would move every setting and every copy.
            (start == measured).then_some(start)?
        }
        Start::First => 0,
    };
    let held = block.get(start..)?;
    if !agrees(held, layout, plain)? {
        return None;
    }
    // The documentation lists the bracketing programs and increments for
    // AE and flash bracketing alone: codes 0 to 2 of the bracketing set.
    let exposure_bracketing = layout
        .fields
        .iter()
        .find(|field| field.item == MenuItem::AutoBracketingSet)
        .and_then(|field| field.width.read(held, usize::from(field.place)))
        .is_some_and(|set| (0..=2).contains(&set));
    let mut settings = Vec::with_capacity(layout.fields.len());
    for field in layout.fields {
        let value = field.width.read(held, usize::from(field.place))?;
        let setting = MenuSetting::new(field.item, value, MenuSettingOrigin::MenuBlock);
        let bracketing = matches!(
            field.item,
            MenuItem::AutoBracketingNumberOfShots | MenuItem::AutoBracketingIncrement
        );
        let name = if field.role {
            role(value, layout.bit)
        } else if bracketing && !exposure_bracketing {
            None
        } else {
            name(field.item, value, layout.bit)
        };
        settings.push(match name {
            Some(name) => setting.with_value_name(name),
            None => setting,
        });
    }
    settings.sort_unstable_by_key(MenuSetting::item);
    Some(settings)
}

/// Whether the copies that `held`, a block's settings, keeps of the
/// file's `plain` values agree with them; `None` when a copy's place lies
/// past the settings' end. `false` when the file records none of the
/// values the layout holds a copy of.
fn agrees(held: &[u8], layout: &Layout, plain: Plain) -> Option<bool> {
    let mut checked = false;
    if let (Some(at), Some(mode)) = (layout.image_area, plain.crop_mode) {
        let copy = *held.get(at)?;
        // A mode the notes give no image area for checks nothing.
        if let Some(code) = image_area_code(mode) {
            if copy != code {
                return Some(false);
            }
            checked = true;
        }
    }
    if let Some(bits) = plain.shooting_mode {
        let copy = *held.get(layout.auto_iso)?;
        if copy != u8::from(bits & AUTO_ISO != 0) {
            return Some(false);
        }
        checked = true;
    }
    if let Some(zone) = plain.zone {
        let copy = *held.get(layout.time_zone)?;
        let code = TIME_ZONES.iter().find(|&&(_, minutes)| minutes == zone);
        let copy_listed = TIME_ZONES.iter().any(|&(listed, _)| listed == copy);
        match code {
            // A listed zone takes its own code.
            Some(&(code, _)) if copy != code => return Some(false),
            Some(_) => checked = true,
            // A listed code names another zone than the file's.
            None if copy_listed => return Some(false),
            // Neither is on the documented list: nothing to compare.
            None => {}
        }
    }
    Some(checked)
}

/// The name of `code` in the setting of `item` on the layout `bit`, if
/// the settings page gives one.
fn name(item: MenuItem, code: i64, bit: u8) -> Option<&'static str> {
    let start = NAMES.partition_point(|row| (row.item, row.code) < (item, code));
    NAMES
        .get(start..)?
        .iter()
        .take_while(|row| (row.item, row.code) == (item, code))
        .find(|row| row.layouts & bit != 0)
        .map(|row| row.name)
}

/// The role that `code` names on the layout `bit`, if the roles page
/// gives one.
fn role(code: i64, bit: u8) -> Option<&'static str> {
    let start = ROLES.partition_point(|row| row.code < code);
    ROLES
        .get(start..)?
        .iter()
        .take_while(|row| row.code == code)
        .find(|row| row.layouts & bit != 0)
        .map(|row| row.name)
}

/// The name of the code `code` of the setting of `item`, on the layouts
/// `layouts`, as the settings page gives it.
#[derive(Clone, Copy, Debug)]
struct Name {
    item: MenuItem,
    code: i64,
    layouts: u8,
    name: &'static str,
}

impl Name {
    const fn new(item: MenuItem, code: i64, layouts: u8, name: &'static str) -> Self {
        Name {
            item,
            code,
            layouts,
            name,
        }
    }
}

/// The role a button's code names, on the layouts `layouts`, as the roles
/// page gives it: ButtonsZ9 for the Z 8 and Z 9, ButtonsZ6III for the
/// Z6III.
#[derive(Clone, Copy, Debug)]
struct Role {
    code: i64,
    layouts: u8,
    name: &'static str,
}

impl Role {
    const fn new(code: i64, layouts: u8, name: &'static str) -> Self {
        Role {
            code,
            layouts,
            name,
        }
    }
}

/// The settings of the Z 9 01.00 layout, by place: the settings page's column "Z 9 01.00" (section 3).
const FIELDS_Z9_0100: &[Field] = &[
    Field::new(142, Width::U8, MenuItem::MultipleExposureNumberOfShots),
    Field::new(232, Width::U8, MenuItem::FocusShiftNumberOfShots),
    Field::new(236, Width::U8, MenuItem::FocusStepWidth),
    Field::new(240, Width::U8, MenuItem::FocusShiftIntervalUntilNextShot),
    Field::new(274, Width::U8, MenuItem::ShootingMenuBank),
    Field::new(276, Width::U8, MenuItem::ExtendedMenuBanks),
    Field::new(418, Width::U8, MenuItem::DiffractionCompensation),
    Field::new(420, Width::U8, MenuItem::PhotoFlickerReduction),
    Field::new(534, Width::U8, MenuItem::AutoBracketingSet),
    Field::new(536, Width::U8, MenuItem::AutoBracketingNumberOfShots),
    Field::new(538, Width::U8, MenuItem::AutoBracketingIncrement),
    Field::new(556, Width::U8, MenuItem::RolePlayedByCardInSlot2),
    Field::new(572, Width::U8, MenuItem::DxCropAlert),
    Field::new(574, Width::U8, MenuItem::AfSubjectDetectionOptions),
    Field::new(704, Width::U8, MenuItem::VideoFlickerReduction),
    Field::new(710, Width::U8, MenuItem::VideoAfAreaMode),
    Field::new(800, Width::U8, MenuItem::CustomSettingsBank),
    Field::new(802, Width::U8, MenuItem::AfCPrioritySelection),
    Field::new(804, Width::U8, MenuItem::AfSPrioritySelection),
    Field::new(806, Width::U8, MenuItem::BlockedShotAfResponse),
    Field::new(810, Width::U8, MenuItem::FocusPointsUsed),
    Field::new(812, Width::U8, MenuItem::StorePointsByOrientation),
    Field::new(814, Width::U8, MenuItem::AfActivation),
    Field::new(824, Width::U8, MenuItem::BuiltInAfAssistIlluminator),
    Field::new(825, Width::U8, MenuItem::ManualFocusRingInAfMode),
    Field::new(826, Width::U8, MenuItem::EvStepsForExposureCntrl),
    Field::new(828, Width::U8, MenuItem::EasyExposureCompensation),
    Field::new(830, Width::U8, MenuItem::CenterWeightedArea),
    Field::new(832, Width::I8, MenuItem::FineTuneMatrixMetering),
    Field::new(834, Width::I8, MenuItem::FineTuneCenterWeightedMetering),
    Field::new(836, Width::I8, MenuItem::FineTuneSpotMetering),
    Field::new(838, Width::I8, MenuItem::FineTuneHighlightWeightedMetering),
    Field::new(840, Width::U8, MenuItem::ShutterReleaseButtonAeL),
    Field::new(842, Width::U8, MenuItem::SelfTimerDelay),
    Field::new(844, Width::U8, MenuItem::SelfTimerNumberOfShots),
    Field::new(848, Width::U8, MenuItem::SelfTimerIntervalBetweenShots),
    Field::new(850, Width::U8, MenuItem::PowerOffDelayPlayback),
    Field::new(852, Width::U8, MenuItem::PowerOffDelayMenus),
    Field::new(858, Width::U8, MenuItem::ContinuousLowSpeed),
    Field::new(871, Width::U8, MenuItem::FileNumberSequence),
    Field::new(880, Width::U8, MenuItem::DisplayOnDuringBurst),
    Field::new(888, Width::U8, MenuItem::ExposureCompForFlash),
    Field::new(890, Width::U8, MenuItem::AutoFlashIsoSensitivityControl),
    Field::new(892, Width::U8, MenuItem::ModelingFlash),
    Field::new(894, Width::U8, MenuItem::AutoBracketingModeM),
    Field::new(896, Width::U8, MenuItem::BracketingOrder),
    Field::role(898, Width::U8, MenuItem::Fn1Button),
    Field::role(914, Width::U8, MenuItem::Fn2Button),
    Field::role(930, Width::U8, MenuItem::AfOnButton),
    Field::role(958, Width::U8, MenuItem::LensFnButton),
    Field::role(966, Width::U8, MenuItem::LensFn2Button),
    Field::new(972, Width::U8, MenuItem::LensControlRing),
    Field::role(974, Width::U8, MenuItem::OkButton),
    Field::role(978, Width::U8, MenuItem::PlaybackOkButton),
    Field::new(982, Width::U8, MenuItem::ShutterSpeedLock),
    Field::new(983, Width::U8, MenuItem::ApertureLock),
    Field::new(984, Width::U8, MenuItem::ReverseExposureCompensation),
    Field::new(985, Width::U8, MenuItem::ReverseShutterSpeedAperture),
    Field::role(994, Width::U8, MenuItem::VideoFn1Button),
    Field::role(998, Width::U8, MenuItem::VideoFn2Button),
    Field::role(1002, Width::U8, MenuItem::VideoAfOnButton),
    Field::new(1014, Width::U8, MenuItem::VideoLensControlRing),
    Field::new(1020, Width::U8, MenuItem::AfSpeed),
    Field::new(1022, Width::U8, MenuItem::AfSpeedWhenToApply),
    Field::new(1024, Width::U8, MenuItem::AfTrackingSensitivity),
    Field::new(1057, Width::U8, MenuItem::ExtendedShutterSpeedsM),
    Field::new(1058, Width::U8, MenuItem::SubjectMotion),
    Field::new(1060, Width::U8, MenuItem::FocusPointPersistence),
    Field::new(1066, Width::U8, MenuItem::ContinuousHighSpeed),
    Field::role(1076, Width::U8, MenuItem::VerticalFnButton),
    Field::role(1080, Width::U8, MenuItem::Fn3Button),
    Field::role(1084, Width::U8, MenuItem::VerticalAfOnButton),
    Field::role(1094, Width::U8, MenuItem::VideoFn3Button),
    Field::new(1148, Width::U8, MenuItem::IsoSensitivityStepValue),
    Field::new(1154, Width::U8, MenuItem::ReverseRingForFocus),
    Field::new(1268, Width::U8, MenuItem::ControlRingResponse),
    Field::new(1363, Width::U8, MenuItem::AfCInFocusDisplay),
    Field::new(1366, Width::U8, MenuItem::KeepExpWhenFChanges),
    Field::new(1552, Width::U8, MenuItem::HdmiOutputResolution),
];

/// The settings of the Z 9 05.30 layout, by place: the settings page's column "Z 9 05.30" (section 3).
const FIELDS_Z9_0530: &[Field] = &[
    Field::new(160, Width::U8, MenuItem::MultipleExposureNumberOfShots),
    Field::new(252, Width::U8, MenuItem::FocusShiftNumberOfShots),
    Field::new(256, Width::U8, MenuItem::FocusStepWidth),
    Field::new(260, Width::U8, MenuItem::FocusShiftIntervalUntilNextShot),
    Field::new(294, Width::U8, MenuItem::ShootingMenuBank),
    Field::new(296, Width::U8, MenuItem::ExtendedMenuBanks),
    Field::new(442, Width::U8, MenuItem::DiffractionCompensation),
    Field::new(444, Width::U8, MenuItem::PhotoFlickerReduction),
    Field::new(558, Width::U8, MenuItem::AutoBracketingSet),
    Field::new(560, Width::U8, MenuItem::AutoBracketingNumberOfShots),
    Field::new(562, Width::U8, MenuItem::AutoBracketingIncrement),
    Field::new(580, Width::U8, MenuItem::RolePlayedByCardInSlot2),
    Field::new(596, Width::U8, MenuItem::DxCropAlert),
    Field::new(598, Width::U8, MenuItem::AfSubjectDetectionOptions),
    Field::new(748, Width::U8, MenuItem::VideoFlickerReduction),
    Field::new(754, Width::U8, MenuItem::VideoAfAreaMode),
    Field::new(852, Width::U8, MenuItem::CustomSettingsBank),
    Field::new(854, Width::U8, MenuItem::AfCPrioritySelection),
    Field::new(856, Width::U8, MenuItem::AfSPrioritySelection),
    Field::new(858, Width::U8, MenuItem::BlockedShotAfResponse),
    Field::new(862, Width::U8, MenuItem::FocusPointsUsed),
    Field::new(864, Width::U8, MenuItem::StorePointsByOrientation),
    Field::new(866, Width::U8, MenuItem::AfActivation),
    Field::new(876, Width::U8, MenuItem::BuiltInAfAssistIlluminator),
    Field::new(877, Width::U8, MenuItem::ManualFocusRingInAfMode),
    Field::new(878, Width::U8, MenuItem::EvStepsForExposureCntrl),
    Field::new(880, Width::U8, MenuItem::EasyExposureCompensation),
    Field::new(882, Width::U8, MenuItem::CenterWeightedArea),
    Field::new(884, Width::I8, MenuItem::FineTuneMatrixMetering),
    Field::new(886, Width::I8, MenuItem::FineTuneCenterWeightedMetering),
    Field::new(888, Width::I8, MenuItem::FineTuneSpotMetering),
    Field::new(890, Width::I8, MenuItem::FineTuneHighlightWeightedMetering),
    Field::new(892, Width::U8, MenuItem::ShutterReleaseButtonAeL),
    Field::new(894, Width::U8, MenuItem::SelfTimerDelay),
    Field::new(896, Width::U8, MenuItem::SelfTimerNumberOfShots),
    Field::new(900, Width::U8, MenuItem::SelfTimerIntervalBetweenShots),
    Field::new(902, Width::U8, MenuItem::PowerOffDelayPlayback),
    Field::new(904, Width::U8, MenuItem::PowerOffDelayMenus),
    Field::new(910, Width::U8, MenuItem::ContinuousLowSpeed),
    Field::new(923, Width::U8, MenuItem::FileNumberSequence),
    Field::new(932, Width::U8, MenuItem::DisplayOnDuringBurst),
    Field::new(940, Width::U8, MenuItem::ExposureCompForFlash),
    Field::new(942, Width::U8, MenuItem::AutoFlashIsoSensitivityControl),
    Field::new(944, Width::U8, MenuItem::ModelingFlash),
    Field::new(946, Width::U8, MenuItem::AutoBracketingModeM),
    Field::new(948, Width::U8, MenuItem::BracketingOrder),
    Field::role(950, Width::U8, MenuItem::Fn1Button),
    Field::role(966, Width::U8, MenuItem::Fn2Button),
    Field::role(982, Width::U8, MenuItem::AfOnButton),
    Field::role(1010, Width::U8, MenuItem::LensFnButton),
    Field::role(1018, Width::U8, MenuItem::LensFn2Button),
    Field::new(1024, Width::U8, MenuItem::LensControlRing),
    Field::role(1026, Width::U8, MenuItem::OkButton),
    Field::role(1030, Width::U8, MenuItem::PlaybackOkButton),
    Field::new(1034, Width::U8, MenuItem::ShutterSpeedLock),
    Field::new(1035, Width::U8, MenuItem::ApertureLock),
    Field::new(1036, Width::U8, MenuItem::ReverseExposureCompensation),
    Field::new(1037, Width::U8, MenuItem::ReverseShutterSpeedAperture),
    Field::role(1046, Width::U8, MenuItem::VideoFn1Button),
    Field::role(1050, Width::U8, MenuItem::VideoFn2Button),
    Field::role(1054, Width::U8, MenuItem::VideoAfOnButton),
    Field::new(1066, Width::U8, MenuItem::VideoLensControlRing),
    Field::new(1072, Width::U8, MenuItem::AfSpeed),
    Field::new(1074, Width::U8, MenuItem::AfSpeedWhenToApply),
    Field::new(1076, Width::U8, MenuItem::AfTrackingSensitivity),
    Field::new(1131, Width::U8, MenuItem::ExtendedShutterSpeedsM),
    Field::new(1132, Width::U8, MenuItem::SubjectMotion),
    Field::new(1134, Width::U8, MenuItem::FocusPointPersistence),
    Field::new(1140, Width::U8, MenuItem::ContinuousHighSpeed),
    Field::role(1152, Width::U8, MenuItem::VerticalFnButton),
    Field::role(1156, Width::U8, MenuItem::Fn3Button),
    Field::role(1160, Width::U8, MenuItem::VerticalAfOnButton),
    Field::role(1170, Width::U8, MenuItem::VideoFn3Button),
    Field::new(1224, Width::U8, MenuItem::IsoSensitivityStepValue),
    Field::new(1230, Width::U8, MenuItem::ReverseRingForFocus),
    Field::new(1344, Width::U8, MenuItem::ControlRingResponse),
    Field::new(1439, Width::U8, MenuItem::AfCInFocusDisplay),
    Field::new(1442, Width::U8, MenuItem::KeepExpWhenFChanges),
    Field::new(1708, Width::U8, MenuItem::HdmiOutputResolution),
    Field::new(1866, Width::U8, MenuItem::SelectUserPreset),
    Field::new(1926, Width::U8, MenuItem::PreReleaseBurst),
    Field::new(1928, Width::U8, MenuItem::PostReleaseBurst),
    Field::role(1942, Width::U8, MenuItem::VerticalIsoSensitivityButton),
    Field::role(1944, Width::U8, MenuItem::ExposureCompensationButton),
    Field::role(1946, Width::U8, MenuItem::IsoSensitivityButton),
    Field::role(2008, Width::U8, MenuItem::DispButton),
    Field::new(2052, Width::U32, MenuItem::ExposureDelayMode),
    Field::role(2060, Width::U8, MenuItem::PlaybackButton),
    Field::role(2062, Width::U8, MenuItem::WbButton),
    Field::role(2064, Width::U8, MenuItem::BktButton),
    Field::role(2066, Width::U8, MenuItem::FlashModeButton),
    Field::role(2068, Width::U8, MenuItem::PlaybackLensFnButton),
    Field::role(2070, Width::U8, MenuItem::PlaybackLensFn2Button),
    Field::role(2072, Width::U8, MenuItem::PlaybackPlaybackButton),
    Field::role(2074, Width::U8, MenuItem::PlaybackBktButton),
    Field::role(2076, Width::U8, MenuItem::PlaybackFlashModeButton),
];

/// The settings of the Z 8 01.00 layout, by place: the settings page's column "Z 8 01.00" (section 3).
const FIELDS_Z8_0100: &[Field] = &[
    Field::new(154, Width::U8, MenuItem::MultipleExposureNumberOfShots),
    Field::new(208, Width::U8, MenuItem::ExposureSmoothing),
    Field::new(210, Width::U8, MenuItem::IntervalPriority),
    Field::new(244, Width::U8, MenuItem::FocusShiftNumberOfShots),
    Field::new(248, Width::U8, MenuItem::FocusStepWidth),
    Field::new(252, Width::U8, MenuItem::FocusShiftIntervalUntilNextShot),
    Field::new(286, Width::U8, MenuItem::ShootingMenuBank),
    Field::new(288, Width::U8, MenuItem::ExtendedMenuBanks),
    Field::new(434, Width::U8, MenuItem::DiffractionCompensation),
    Field::new(436, Width::U8, MenuItem::PhotoFlickerReduction),
    Field::new(554, Width::U8, MenuItem::AutoBracketingSet),
    Field::new(556, Width::U8, MenuItem::AutoBracketingNumberOfShots),
    Field::new(558, Width::U8, MenuItem::AutoBracketingIncrement),
    Field::new(576, Width::U8, MenuItem::RolePlayedByCardInSlot2),
    Field::new(592, Width::U8, MenuItem::DxCropAlert),
    Field::new(594, Width::U8, MenuItem::AfSubjectDetectionOptions),
    Field::new(622, Width::U8, MenuItem::PortraitImpressionBalance),
    Field::new(636, Width::U8, MenuItem::HighFrequencyFlickerReduction),
    Field::new(828, Width::U8, MenuItem::VideoFlickerReduction),
    Field::new(834, Width::U8, MenuItem::VideoAfAreaMode),
    Field::new(944, Width::U8, MenuItem::CustomSettingsBank),
    Field::new(946, Width::U8, MenuItem::AfCPrioritySelection),
    Field::new(948, Width::U8, MenuItem::AfSPrioritySelection),
    Field::new(950, Width::U8, MenuItem::BlockedShotAfResponse),
    Field::new(954, Width::U8, MenuItem::FocusPointsUsed),
    Field::new(956, Width::U8, MenuItem::StorePointsByOrientation),
    Field::new(958, Width::U8, MenuItem::AfActivation),
    Field::new(968, Width::U8, MenuItem::BuiltInAfAssistIlluminator),
    Field::new(969, Width::U8, MenuItem::ManualFocusRingInAfMode),
    Field::new(970, Width::U8, MenuItem::EvStepsForExposureCntrl),
    Field::new(972, Width::U8, MenuItem::EasyExposureCompensation),
    Field::new(974, Width::U8, MenuItem::CenterWeightedArea),
    Field::new(976, Width::I8, MenuItem::FineTuneMatrixMetering),
    Field::new(978, Width::I8, MenuItem::FineTuneCenterWeightedMetering),
    Field::new(980, Width::I8, MenuItem::FineTuneSpotMetering),
    Field::new(982, Width::I8, MenuItem::FineTuneHighlightWeightedMetering),
    Field::new(984, Width::U8, MenuItem::ShutterReleaseButtonAeL),
    Field::new(986, Width::U8, MenuItem::SelfTimerDelay),
    Field::new(988, Width::U8, MenuItem::SelfTimerNumberOfShots),
    Field::new(992, Width::U8, MenuItem::SelfTimerIntervalBetweenShots),
    Field::new(994, Width::U8, MenuItem::PowerOffDelayPlayback),
    Field::new(996, Width::U8, MenuItem::PowerOffDelayMenus),
    Field::new(1002, Width::U8, MenuItem::ContinuousLowSpeed),
    Field::new(1015, Width::U8, MenuItem::FileNumberSequence),
    Field::new(1024, Width::U8, MenuItem::DisplayOnDuringBurst),
    Field::new(1032, Width::U8, MenuItem::ExposureCompForFlash),
    Field::new(1034, Width::U8, MenuItem::AutoFlashIsoSensitivityControl),
    Field::new(1036, Width::U8, MenuItem::ModelingFlash),
    Field::new(1038, Width::U8, MenuItem::AutoBracketingModeM),
    Field::new(1040, Width::U8, MenuItem::BracketingOrder),
    Field::role(1042, Width::U8, MenuItem::Fn1Button),
    Field::role(1058, Width::U8, MenuItem::Fn2Button),
    Field::role(1074, Width::U8, MenuItem::AfOnButton),
    Field::role(1102, Width::U8, MenuItem::LensFnButton),
    Field::role(1110, Width::U8, MenuItem::LensFn2Button),
    Field::new(1116, Width::U8, MenuItem::LensControlRing),
    Field::role(1118, Width::U8, MenuItem::OkButton),
    Field::role(1122, Width::U8, MenuItem::PlaybackOkButton),
    Field::new(1126, Width::U8, MenuItem::ShutterSpeedLock),
    Field::new(1127, Width::U8, MenuItem::ApertureLock),
    Field::new(1128, Width::U8, MenuItem::ReverseExposureCompensation),
    Field::new(1129, Width::U8, MenuItem::ReverseShutterSpeedAperture),
    Field::role(1138, Width::U8, MenuItem::VideoFn1Button),
    Field::role(1142, Width::U8, MenuItem::VideoFn2Button),
    Field::role(1146, Width::U8, MenuItem::VideoAfOnButton),
    Field::new(1158, Width::U8, MenuItem::VideoLensControlRing),
    Field::new(1164, Width::U8, MenuItem::AfSpeed),
    Field::new(1166, Width::U8, MenuItem::AfSpeedWhenToApply),
    Field::new(1168, Width::U8, MenuItem::AfTrackingSensitivity),
    Field::new(1201, Width::U8, MenuItem::ExtendedShutterSpeedsM),
    Field::new(1202, Width::U8, MenuItem::SubjectMotion),
    Field::new(1204, Width::U8, MenuItem::FocusPointPersistence),
    Field::new(1210, Width::U8, MenuItem::ContinuousHighSpeed),
    Field::role(1224, Width::U8, MenuItem::ProtectFn4Button),
    Field::new(1292, Width::U8, MenuItem::IsoSensitivityStepValue),
    Field::new(1298, Width::U8, MenuItem::ReverseRingForFocus),
    Field::role(1396, Width::U8, MenuItem::PlaybackWbButton),
    Field::new(1412, Width::U8, MenuItem::ControlRingResponse),
    Field::new(1507, Width::U8, MenuItem::AfCInFocusDisplay),
    Field::new(1510, Width::U8, MenuItem::KeepExpWhenFChanges),
    Field::new(1590, Width::U8, MenuItem::PreReleaseBurst),
    Field::new(1592, Width::U8, MenuItem::PostReleaseBurst),
    Field::role(1626, Width::U8, MenuItem::DispButton),
    Field::new(1696, Width::U16, MenuItem::ExposureDelayMode),
    Field::new(1808, Width::U8, MenuItem::HdmiOutputResolution),
];

/// The settings of the Z6III 01.00 layout, by place: the settings page's column "Z6III 01.00" (section 3).
const FIELDS_Z6III_0100: &[Field] = &[
    Field::new(446, Width::U8, MenuItem::MultipleExposureNumberOfShots),
    Field::new(500, Width::U8, MenuItem::ExposureSmoothing),
    Field::new(502, Width::U8, MenuItem::IntervalPriority),
    Field::new(536, Width::U8, MenuItem::FocusShiftNumberOfShots),
    Field::new(540, Width::U8, MenuItem::FocusStepWidth),
    Field::new(544, Width::U8, MenuItem::FocusShiftIntervalUntilNextShot),
    Field::new(548, Width::U8, MenuItem::FirstFrameExposureLock),
    Field::new(718, Width::U8, MenuItem::DiffractionCompensation),
    Field::new(720, Width::U8, MenuItem::PhotoFlickerReduction),
    Field::new(838, Width::U8, MenuItem::AutoBracketingSet),
    Field::new(840, Width::U8, MenuItem::AutoBracketingNumberOfShots),
    Field::new(842, Width::U8, MenuItem::AutoBracketingIncrement),
    Field::new(858, Width::U8, MenuItem::RolePlayedByCardInSlot2),
    Field::new(878, Width::U8, MenuItem::AfSubjectDetectionOptions),
    Field::new(888, Width::U8, MenuItem::PortraitImpressionBalance),
    Field::new(904, Width::U8, MenuItem::PixelShiftShootingMode),
    Field::new(906, Width::U8, MenuItem::PixelShiftNumberOfShots),
    Field::new(908, Width::U8, MenuItem::PixelShiftDelay),
    Field::new(910, Width::U8, MenuItem::PixelShiftIntervalUntilNextShot),
    Field::new(1002, Width::U8, MenuItem::MfSubjectDetectionArea),
    Field::new(1050, Width::U8, MenuItem::VideoFileType),
    Field::new(1258, Width::U8, MenuItem::AfCPrioritySelection),
    Field::new(1260, Width::U8, MenuItem::AfSPrioritySelection),
    Field::new(1262, Width::U8, MenuItem::BlockedShotAfResponse),
    Field::new(1266, Width::U8, MenuItem::FocusPointsUsed),
    Field::new(1268, Width::U8, MenuItem::StorePointsByOrientation),
    Field::new(1270, Width::U8, MenuItem::AfActivation),
    Field::new(1281, Width::U8, MenuItem::BuiltInAfAssistIlluminator),
    Field::new(1282, Width::U8, MenuItem::ManualFocusRingInAfMode),
    Field::new(1284, Width::U8, MenuItem::EvStepsForExposureCntrl),
    Field::new(1286, Width::U8, MenuItem::EasyExposureCompensation),
    Field::new(1288, Width::U8, MenuItem::CenterWeightedArea),
    Field::new(1290, Width::I8, MenuItem::FineTuneMatrixMetering),
    Field::new(1292, Width::I8, MenuItem::FineTuneCenterWeightedMetering),
    Field::new(1294, Width::I8, MenuItem::FineTuneSpotMetering),
    Field::new(1296, Width::I8, MenuItem::FineTuneHighlightWeightedMetering),
    Field::new(1298, Width::U8, MenuItem::ShutterReleaseButtonAeL),
    Field::new(1300, Width::U8, MenuItem::SelfTimerDelay),
    Field::new(1304, Width::U8, MenuItem::SelfTimerNumberOfShots),
    Field::new(1308, Width::U8, MenuItem::SelfTimerIntervalBetweenShots),
    Field::new(1310, Width::U8, MenuItem::PowerOffDelayPlayback),
    Field::new(1312, Width::U8, MenuItem::PowerOffDelayMenus),
    Field::new(1314, Width::U8, MenuItem::PowerOffDelayPictureReview),
    Field::new(1318, Width::U8, MenuItem::ContinuousLowSpeed),
    Field::new(1333, Width::U8, MenuItem::FileNumberSequence),
    Field::new(1340, Width::U8, MenuItem::DisplayOnDuringBurst),
    Field::new(1348, Width::U8, MenuItem::ExposureCompForFlash),
    Field::new(1350, Width::U8, MenuItem::AutoFlashIsoSensitivityControl),
    Field::new(1352, Width::U8, MenuItem::ModelingFlash),
    Field::new(1354, Width::U8, MenuItem::AutoBracketingModeM),
    Field::new(1356, Width::U8, MenuItem::BracketingOrder),
    Field::role(1358, Width::U8, MenuItem::Fn1Button),
    Field::role(1374, Width::U8, MenuItem::Fn2Button),
    Field::role(1390, Width::U8, MenuItem::AfOnButton),
    Field::role(1418, Width::U8, MenuItem::LensFnButton),
    Field::role(1426, Width::U8, MenuItem::LensFn2Button),
    Field::new(1432, Width::U8, MenuItem::LensControlRing),
    Field::role(1434, Width::U8, MenuItem::OkButton),
    Field::role(1438, Width::U8, MenuItem::PlaybackOkButton),
    Field::new(1442, Width::U8, MenuItem::ShutterSpeedLock),
    Field::new(1443, Width::U8, MenuItem::ApertureLock),
    Field::new(1444, Width::U8, MenuItem::ReverseExposureCompensation),
    Field::new(1445, Width::U8, MenuItem::ReverseShutterSpeedAperture),
    Field::role(1454, Width::U8, MenuItem::VideoFn1Button),
    Field::role(1460, Width::U8, MenuItem::VideoFn2Button),
    Field::role(1466, Width::U8, MenuItem::VideoAfOnButton),
    Field::new(1478, Width::U8, MenuItem::VideoLensControlRing),
    Field::new(1484, Width::U8, MenuItem::AfSpeed),
    Field::new(1486, Width::U8, MenuItem::AfSpeedWhenToApply),
    Field::new(1488, Width::U8, MenuItem::AfTrackingSensitivity),
    Field::new(1497, Width::U8, MenuItem::ExtendedShutterSpeedsM),
    Field::new(1500, Width::U8, MenuItem::FocusPointPersistence),
    Field::new(1588, Width::U8, MenuItem::IsoSensitivityStepValue),
    Field::new(1718, Width::U8, MenuItem::ControlRingResponse),
];

/// The name of each code the settings page names for a menu block, by
/// item and code (section 4).
const NAMES: &[Name] = &[
    Name::new(MenuItem::ShootingMenuBank, 0, ALL_LAYOUTS, "A"),
    Name::new(MenuItem::ShootingMenuBank, 1, ALL_LAYOUTS, "B"),
    Name::new(MenuItem::ShootingMenuBank, 2, ALL_LAYOUTS, "C"),
    Name::new(MenuItem::ShootingMenuBank, 3, ALL_LAYOUTS, "D"),
    Name::new(MenuItem::ExtendedMenuBanks, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::ExtendedMenuBanks, 1, ALL_LAYOUTS, "ON"),
    Name::new(
        MenuItem::RolePlayedByCardInSlot2,
        0,
        ALL_LAYOUTS,
        "Overflow",
    ),
    Name::new(MenuItem::RolePlayedByCardInSlot2, 1, ALL_LAYOUTS, "Backup"),
    Name::new(
        MenuItem::RolePlayedByCardInSlot2,
        2,
        ALL_LAYOUTS,
        "RAW Slot 1 - JPEG Slot 2",
    ),
    Name::new(
        MenuItem::RolePlayedByCardInSlot2,
        3,
        ALL_LAYOUTS,
        "JPEG Slot 1 - JPEG Slot 2",
    ),
    Name::new(MenuItem::DxCropAlert, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::DxCropAlert, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::DiffractionCompensation, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::DiffractionCompensation, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::PortraitImpressionBalance, 0, ALL_LAYOUTS, "Off"),
    Name::new(
        MenuItem::PortraitImpressionBalance,
        1,
        ALL_LAYOUTS,
        "Mode 1",
    ),
    Name::new(
        MenuItem::PortraitImpressionBalance,
        2,
        ALL_LAYOUTS,
        "Mode 2",
    ),
    Name::new(
        MenuItem::PortraitImpressionBalance,
        3,
        ALL_LAYOUTS,
        "Mode 3",
    ),
    Name::new(MenuItem::PhotoFlickerReduction, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::PhotoFlickerReduction, 1, ALL_LAYOUTS, "ON"),
    Name::new(
        MenuItem::HighFrequencyFlickerReduction,
        0,
        ALL_LAYOUTS,
        "Off",
    ),
    Name::new(
        MenuItem::HighFrequencyFlickerReduction,
        1,
        ALL_LAYOUTS,
        "On (shutter speed fine-tuning)",
    ),
    Name::new(
        MenuItem::AfSubjectDetectionOptions,
        0,
        ALL_LAYOUTS,
        "Subject detection off",
    ),
    Name::new(MenuItem::AfSubjectDetectionOptions, 1, ALL_LAYOUTS, "Auto"),
    Name::new(
        MenuItem::AfSubjectDetectionOptions,
        2,
        ALL_LAYOUTS,
        "People",
    ),
    Name::new(
        MenuItem::AfSubjectDetectionOptions,
        3,
        ALL_LAYOUTS,
        "Animal",
    ),
    Name::new(
        MenuItem::AfSubjectDetectionOptions,
        4,
        ALL_LAYOUTS,
        "Vehicle",
    ),
    Name::new(MenuItem::AfSubjectDetectionOptions, 5, ALL_LAYOUTS, "Birds"),
    Name::new(
        MenuItem::AfSubjectDetectionOptions,
        6,
        ALL_LAYOUTS,
        "Airplanes",
    ),
    Name::new(
        MenuItem::MfSubjectDetectionArea,
        0,
        ALL_LAYOUTS,
        "MF subject detection off",
    ),
    Name::new(MenuItem::MfSubjectDetectionArea, 1, ALL_LAYOUTS, "All"),
    Name::new(MenuItem::MfSubjectDetectionArea, 2, ALL_LAYOUTS, "Wide (L)"),
    Name::new(MenuItem::MfSubjectDetectionArea, 3, ALL_LAYOUTS, "Wide (S)"),
    Name::new(
        MenuItem::AutoBracketingSet,
        0,
        ALL_LAYOUTS,
        "AE & flash bracketing",
    ),
    Name::new(MenuItem::AutoBracketingSet, 1, ALL_LAYOUTS, "AE bracketing"),
    Name::new(
        MenuItem::AutoBracketingSet,
        2,
        ALL_LAYOUTS,
        "Flash bracketing",
    ),
    Name::new(MenuItem::AutoBracketingSet, 3, ALL_LAYOUTS, "WB bracketing"),
    Name::new(
        MenuItem::AutoBracketingSet,
        4,
        ALL_LAYOUTS,
        "ADL bracketing",
    ),
    Name::new(MenuItem::AutoBracketingNumberOfShots, 0, ALL_LAYOUTS, "0F"),
    Name::new(MenuItem::AutoBracketingNumberOfShots, 3, ALL_LAYOUTS, "3F"),
    Name::new(MenuItem::AutoBracketingNumberOfShots, 5, ALL_LAYOUTS, "5F"),
    Name::new(MenuItem::AutoBracketingNumberOfShots, 7, ALL_LAYOUTS, "7F"),
    Name::new(MenuItem::AutoBracketingNumberOfShots, 9, ALL_LAYOUTS, "9F"),
    Name::new(MenuItem::AutoBracketingIncrement, 0, ALL_LAYOUTS, "0.3"),
    Name::new(MenuItem::AutoBracketingIncrement, 2, ALL_LAYOUTS, "0.7"),
    Name::new(MenuItem::AutoBracketingIncrement, 3, ALL_LAYOUTS, "1.0"),
    Name::new(MenuItem::AutoBracketingIncrement, 4, ALL_LAYOUTS, "2.0"),
    Name::new(MenuItem::AutoBracketingIncrement, 5, ALL_LAYOUTS, "3.0"),
    Name::new(MenuItem::AutoBracketingIncrement, 6, ALL_LAYOUTS, "1.3"),
    Name::new(MenuItem::AutoBracketingIncrement, 8, ALL_LAYOUTS, "1.7"),
    Name::new(MenuItem::AutoBracketingIncrement, 9, ALL_LAYOUTS, "2.3"),
    Name::new(MenuItem::AutoBracketingIncrement, 11, ALL_LAYOUTS, "2.7"),
    Name::new(MenuItem::ExposureSmoothing, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::ExposureSmoothing, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::IntervalPriority, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::IntervalPriority, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::FirstFrameExposureLock, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::FirstFrameExposureLock, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::PixelShiftShootingMode, 0, ALL_LAYOUTS, "Off"),
    Name::new(
        MenuItem::PixelShiftShootingMode,
        2,
        ALL_LAYOUTS,
        "On (series)",
    ),
    Name::new(MenuItem::PixelShiftNumberOfShots, 2, ALL_LAYOUTS, "16"),
    Name::new(MenuItem::SelectUserPreset, 0, ALL_LAYOUTS, "User preset 1"),
    Name::new(MenuItem::SelectUserPreset, 1, ALL_LAYOUTS, "User preset 2"),
    Name::new(MenuItem::SelectUserPreset, 2, ALL_LAYOUTS, "User preset 3"),
    Name::new(MenuItem::SelectUserPreset, 3, ALL_LAYOUTS, "User preset 4"),
    Name::new(MenuItem::SelectUserPreset, 4, ALL_LAYOUTS, "User preset 5"),
    Name::new(MenuItem::VideoFileType, 1, ALL_LAYOUTS, "H.264 8-bit (MP4)"),
    Name::new(MenuItem::VideoFileType, 2, ALL_LAYOUTS, "H.265 8-bit (MOV)"),
    Name::new(
        MenuItem::VideoFileType,
        3,
        ALL_LAYOUTS,
        "H.265 10-bit (MOV)",
    ),
    Name::new(
        MenuItem::VideoFileType,
        4,
        ALL_LAYOUTS,
        "ProRes 422 HQ 10-bit (MOV)",
    ),
    Name::new(
        MenuItem::VideoFileType,
        5,
        ALL_LAYOUTS,
        "ProRes RAW HQ 12-bit (MOV)",
    ),
    Name::new(
        MenuItem::VideoFileType,
        6,
        ALL_LAYOUTS,
        "N-RAW 12-bit (NEV)",
    ),
    Name::new(MenuItem::VideoFlickerReduction, 0, ALL_LAYOUTS, "Auto"),
    Name::new(MenuItem::VideoFlickerReduction, 1, ALL_LAYOUTS, "50 Hz"),
    Name::new(MenuItem::VideoFlickerReduction, 2, ALL_LAYOUTS, "60 Hz"),
    Name::new(MenuItem::VideoAfAreaMode, 0, ALL_LAYOUTS, "Pinpoint AF"),
    Name::new(MenuItem::VideoAfAreaMode, 1, ALL_LAYOUTS, "Single-point AF"),
    Name::new(
        MenuItem::VideoAfAreaMode,
        3,
        ALL_LAYOUTS,
        "Wide-area AF (S)",
    ),
    Name::new(
        MenuItem::VideoAfAreaMode,
        4,
        ALL_LAYOUTS,
        "Wide-area AF (L)",
    ),
    Name::new(MenuItem::VideoAfAreaMode, 5, ALL_LAYOUTS, "3D-tracking"),
    Name::new(MenuItem::VideoAfAreaMode, 6, ALL_LAYOUTS, "Auto-area AF"),
    Name::new(
        MenuItem::VideoAfAreaMode,
        11,
        ALL_LAYOUTS,
        "Subject-tracking AF",
    ),
    Name::new(
        MenuItem::VideoAfAreaMode,
        12,
        ALL_LAYOUTS,
        "Wide-area AF (C1)",
    ),
    Name::new(
        MenuItem::VideoAfAreaMode,
        13,
        ALL_LAYOUTS,
        "Wide-area AF (C2)",
    ),
    Name::new(MenuItem::CustomSettingsBank, 0, ALL_LAYOUTS, "A"),
    Name::new(MenuItem::CustomSettingsBank, 1, ALL_LAYOUTS, "B"),
    Name::new(MenuItem::CustomSettingsBank, 2, ALL_LAYOUTS, "C"),
    Name::new(MenuItem::CustomSettingsBank, 3, ALL_LAYOUTS, "D"),
    Name::new(MenuItem::AfCPrioritySelection, 0, ALL_LAYOUTS, "Release"),
    Name::new(MenuItem::AfCPrioritySelection, 1, Z6III_0100, "Focus"),
    Name::new(
        MenuItem::AfCPrioritySelection,
        3,
        Z9_0100 | Z9_0530 | Z8_0100,
        "Focus",
    ),
    Name::new(MenuItem::AfSPrioritySelection, 0, ALL_LAYOUTS, "Release"),
    Name::new(MenuItem::AfSPrioritySelection, 1, ALL_LAYOUTS, "Focus"),
    Name::new(MenuItem::BlockedShotAfResponse, 1, ALL_LAYOUTS, "1 (Quick)"),
    Name::new(MenuItem::BlockedShotAfResponse, 2, ALL_LAYOUTS, "2"),
    Name::new(MenuItem::BlockedShotAfResponse, 3, ALL_LAYOUTS, "3"),
    Name::new(MenuItem::BlockedShotAfResponse, 4, ALL_LAYOUTS, "4"),
    Name::new(
        MenuItem::BlockedShotAfResponse,
        5,
        ALL_LAYOUTS,
        "5 (Delayed)",
    ),
    Name::new(MenuItem::SubjectMotion, 0, ALL_LAYOUTS, "Erratic"),
    Name::new(MenuItem::SubjectMotion, 1, ALL_LAYOUTS, "Steady"),
    Name::new(MenuItem::FocusPointsUsed, 0, ALL_LAYOUTS, "All points"),
    Name::new(
        MenuItem::FocusPointsUsed,
        1,
        ALL_LAYOUTS,
        "Alternating points",
    ),
    Name::new(MenuItem::StorePointsByOrientation, 0, ALL_LAYOUTS, "Off"),
    Name::new(
        MenuItem::StorePointsByOrientation,
        1,
        ALL_LAYOUTS,
        "Focus point",
    ),
    Name::new(
        MenuItem::StorePointsByOrientation,
        2,
        ALL_LAYOUTS,
        "Focus point and AF-area mode",
    ),
    Name::new(MenuItem::AfActivation, 0, ALL_LAYOUTS, "AF-ON only"),
    Name::new(MenuItem::AfActivation, 1, ALL_LAYOUTS, "Shutter/AF-ON"),
    Name::new(MenuItem::FocusPointPersistence, 0, ALL_LAYOUTS, "Auto"),
    Name::new(MenuItem::FocusPointPersistence, 1, ALL_LAYOUTS, "Off"),
    Name::new(MenuItem::AfCInFocusDisplay, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::AfCInFocusDisplay, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::BuiltInAfAssistIlluminator, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::BuiltInAfAssistIlluminator, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::ManualFocusRingInAfMode, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::ManualFocusRingInAfMode, 1, ALL_LAYOUTS, "ON"),
    Name::new(
        MenuItem::IsoSensitivityStepValue,
        0,
        ALL_LAYOUTS,
        "1/3 step",
    ),
    Name::new(MenuItem::IsoSensitivityStepValue, 2, ALL_LAYOUTS, "1 EV"),
    Name::new(
        MenuItem::EvStepsForExposureCntrl,
        0,
        ALL_LAYOUTS,
        "1/3 EV steps (comp. 1/3 EV)",
    ),
    Name::new(
        MenuItem::EvStepsForExposureCntrl,
        2,
        ALL_LAYOUTS,
        "1 EV steps (comp. 1/3 EV)",
    ),
    Name::new(MenuItem::EasyExposureCompensation, 0, ALL_LAYOUTS, "Off"),
    Name::new(MenuItem::EasyExposureCompensation, 1, ALL_LAYOUTS, "On"),
    Name::new(
        MenuItem::EasyExposureCompensation,
        2,
        ALL_LAYOUTS,
        "On (Auto reset)",
    ),
    Name::new(MenuItem::CenterWeightedArea, 0, ALL_LAYOUTS, "Small"),
    Name::new(MenuItem::CenterWeightedArea, 1, ALL_LAYOUTS, "Standard"),
    Name::new(MenuItem::CenterWeightedArea, 4, ALL_LAYOUTS, "Average"),
    Name::new(
        MenuItem::KeepExpWhenFChanges,
        0,
        ALL_LAYOUTS,
        "Exposure maintenance off",
    ),
    Name::new(
        MenuItem::KeepExpWhenFChanges,
        1,
        ALL_LAYOUTS,
        "Shutter speed",
    ),
    Name::new(
        MenuItem::KeepExpWhenFChanges,
        2,
        ALL_LAYOUTS,
        "ISO sensitivity",
    ),
    Name::new(MenuItem::ShutterReleaseButtonAeL, 0, ALL_LAYOUTS, "Off"),
    Name::new(
        MenuItem::ShutterReleaseButtonAeL,
        1,
        ALL_LAYOUTS,
        "On (half press)",
    ),
    Name::new(
        MenuItem::ShutterReleaseButtonAeL,
        2,
        ALL_LAYOUTS,
        "On (burst mode)",
    ),
    Name::new(MenuItem::SelfTimerDelay, 2, ALL_LAYOUTS, "10 s"),
    Name::new(
        MenuItem::SelfTimerIntervalBetweenShots,
        0,
        Z9_0100 | Z9_0530,
        "0.5 s",
    ),
    Name::new(MenuItem::PowerOffDelayPlayback, 3, ALL_LAYOUTS, "10 s"),
    Name::new(MenuItem::PowerOffDelayMenus, 6, ALL_LAYOUTS, "1 min"),
    Name::new(MenuItem::PowerOffDelayPictureReview, 1, ALL_LAYOUTS, "4 s"),
    Name::new(MenuItem::PreReleaseBurst, 0, ALL_LAYOUTS, "None"),
    Name::new(MenuItem::PostReleaseBurst, 0, ALL_LAYOUTS, "1 s"),
    Name::new(MenuItem::PostReleaseBurst, 1, ALL_LAYOUTS, "2 s"),
    Name::new(MenuItem::PostReleaseBurst, 2, ALL_LAYOUTS, "3 s"),
    Name::new(MenuItem::PostReleaseBurst, 3, ALL_LAYOUTS, "Max."),
    Name::new(MenuItem::ExtendedShutterSpeedsM, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::ExtendedShutterSpeedsM, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::FileNumberSequence, 0, ALL_LAYOUTS, "Off"),
    Name::new(MenuItem::FileNumberSequence, 1, ALL_LAYOUTS, "On"),
    Name::new(MenuItem::DisplayOnDuringBurst, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::DisplayOnDuringBurst, 1, ALL_LAYOUTS, "ON"),
    Name::new(
        MenuItem::ExposureCompForFlash,
        0,
        ALL_LAYOUTS,
        "Entire frame",
    ),
    Name::new(
        MenuItem::ExposureCompForFlash,
        1,
        ALL_LAYOUTS,
        "Background only",
    ),
    Name::new(
        MenuItem::AutoFlashIsoSensitivityControl,
        0,
        ALL_LAYOUTS,
        "Subject and background",
    ),
    Name::new(
        MenuItem::AutoFlashIsoSensitivityControl,
        1,
        ALL_LAYOUTS,
        "Subject only",
    ),
    Name::new(MenuItem::ModelingFlash, 0, ALL_LAYOUTS, "Off"),
    Name::new(MenuItem::ModelingFlash, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::AutoBracketingModeM, 0, ALL_LAYOUTS, "Flash/speed"),
    Name::new(
        MenuItem::AutoBracketingModeM,
        1,
        ALL_LAYOUTS,
        "Flash/speed/aperture",
    ),
    Name::new(
        MenuItem::AutoBracketingModeM,
        2,
        ALL_LAYOUTS,
        "Flash/aperture",
    ),
    Name::new(MenuItem::AutoBracketingModeM, 3, ALL_LAYOUTS, "Flash only"),
    Name::new(
        MenuItem::AutoBracketingModeM,
        4,
        ALL_LAYOUTS,
        "Flash/ISO sensitivity",
    ),
    Name::new(
        MenuItem::BracketingOrder,
        0,
        ALL_LAYOUTS,
        "MTR > under > over",
    ),
    Name::new(
        MenuItem::BracketingOrder,
        1,
        ALL_LAYOUTS,
        "Under > MTR > over",
    ),
    Name::new(MenuItem::LensControlRing, 0, ALL_LAYOUTS, "None"),
    Name::new(MenuItem::LensControlRing, 1, ALL_LAYOUTS, "Focus (M/A)"),
    Name::new(MenuItem::LensControlRing, 2, ALL_LAYOUTS, "ISO sensitivity"),
    Name::new(
        MenuItem::LensControlRing,
        3,
        ALL_LAYOUTS,
        "Exposure compensation",
    ),
    Name::new(MenuItem::LensControlRing, 4, ALL_LAYOUTS, "Aperture"),
    Name::new(MenuItem::ShutterSpeedLock, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::ShutterSpeedLock, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::ApertureLock, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::ApertureLock, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::ReverseRingForFocus, 0, ALL_LAYOUTS, "OFF"),
    Name::new(MenuItem::ReverseRingForFocus, 1, ALL_LAYOUTS, "ON"),
    Name::new(MenuItem::ControlRingResponse, 0, ALL_LAYOUTS, "High"),
    Name::new(MenuItem::VideoLensControlRing, 0, ALL_LAYOUTS, "None"),
    Name::new(
        MenuItem::VideoLensControlRing,
        2,
        ALL_LAYOUTS,
        "ISO sensitivity",
    ),
    Name::new(
        MenuItem::VideoLensControlRing,
        3,
        ALL_LAYOUTS,
        "Exposure compensation",
    ),
    Name::new(
        MenuItem::VideoLensControlRing,
        4,
        ALL_LAYOUTS,
        "Power aperture",
    ),
    Name::new(
        MenuItem::VideoLensControlRing,
        5,
        ALL_LAYOUTS,
        "Hi-Res Zoom",
    ),
    Name::new(MenuItem::AfSpeedWhenToApply, 0, ALL_LAYOUTS, "Always"),
    Name::new(
        MenuItem::AfSpeedWhenToApply,
        1,
        ALL_LAYOUTS,
        "Only while recording",
    ),
    Name::new(MenuItem::AfTrackingSensitivity, 0, ALL_LAYOUTS, "1 (High)"),
    Name::new(MenuItem::AfTrackingSensitivity, 1, ALL_LAYOUTS, "2"),
    Name::new(MenuItem::AfTrackingSensitivity, 2, ALL_LAYOUTS, "3"),
    Name::new(MenuItem::AfTrackingSensitivity, 3, ALL_LAYOUTS, "4"),
    Name::new(MenuItem::AfTrackingSensitivity, 4, ALL_LAYOUTS, "5"),
    Name::new(MenuItem::AfTrackingSensitivity, 5, ALL_LAYOUTS, "6"),
    Name::new(MenuItem::AfTrackingSensitivity, 6, ALL_LAYOUTS, "7 (Low)"),
    Name::new(MenuItem::HdmiOutputResolution, 0, ALL_LAYOUTS, "Auto"),
    Name::new(
        MenuItem::HdmiOutputResolution,
        1,
        ALL_LAYOUTS,
        "4320p (progressive)",
    ),
    Name::new(
        MenuItem::HdmiOutputResolution,
        2,
        ALL_LAYOUTS,
        "2160p (progressive)",
    ),
    Name::new(
        MenuItem::HdmiOutputResolution,
        3,
        ALL_LAYOUTS,
        "1080p (progressive)",
    ),
    Name::new(
        MenuItem::HdmiOutputResolution,
        4,
        ALL_LAYOUTS,
        "1080i (interlaced)",
    ),
    Name::new(
        MenuItem::HdmiOutputResolution,
        5,
        ALL_LAYOUTS,
        "720p (progressive)",
    ),
];

/// Each role the roles page names for a menu block's buttons, by code:
/// its lists ButtonsZ9 and ButtonsZ6III (section 3).
const ROLES: &[Role] = &[
    Role::new(0, ALL_LAYOUTS, "None"),
    Role::new(1, ALL_LAYOUTS, "Preview"),
    Role::new(3, ALL_LAYOUTS, "FV lock"),
    Role::new(4, ALL_LAYOUTS, "AE/AF lock"),
    Role::new(5, ALL_LAYOUTS, "AE lock only"),
    Role::new(6, ALL_LAYOUTS, "AE lock (Reset on release)"),
    Role::new(7, ALL_LAYOUTS, "AE lock (hold)"),
    Role::new(8, ALL_LAYOUTS, "AF lock only"),
    Role::new(9, ALL_LAYOUTS, "AF-ON"),
    Role::new(10, ALL_LAYOUTS, "Flash disable/enable"),
    Role::new(11, ALL_LAYOUTS, "Bracketing burst"),
    Role::new(12, ALL_LAYOUTS, "+ RAW"),
    Role::new(18, ALL_LAYOUTS, "Virtual horizon"),
    Role::new(19, ALL_LAYOUTS, "Sync. release selection"),
    Role::new(20, ALL_LAYOUTS, "MY MENU"),
    Role::new(21, ALL_LAYOUTS, "Access top item in MY MENU"),
    Role::new(22, ALL_LAYOUTS, "Playback"),
    Role::new(23, ALL_LAYOUTS, "Rating"),
    Role::new(24, ALL_LAYOUTS, "Protect"),
    Role::new(25, ALL_LAYOUTS, "Zoom on/off"),
    Role::new(26, ALL_LAYOUTS, "Focus peaking display"),
    Role::new(27, ALL_LAYOUTS, "Flash mode/compensation"),
    Role::new(28, ALL_LAYOUTS, "Choose image area"),
    Role::new(30, ALL_LAYOUTS, "Choose non-CPU lens number"),
    Role::new(31, ALL_LAYOUTS, "Active D-Lighting"),
    Role::new(32, Z8_0100 | Z6III_0100, "Exposure delay mode"),
    Role::new(33, ALL_LAYOUTS, "1 step spd/aperture"),
    Role::new(34, ALL_LAYOUTS, "White balance"),
    Role::new(35, ALL_LAYOUTS, "Metering"),
    Role::new(36, ALL_LAYOUTS, "Auto bracketing"),
    Role::new(37, ALL_LAYOUTS, "Multiple exposure"),
    Role::new(38, ALL_LAYOUTS, "HDR overlay"),
    Role::new(39, ALL_LAYOUTS, "Set Picture Control"),
    Role::new(40, ALL_LAYOUTS, "Image quality/size"),
    Role::new(41, ALL_LAYOUTS, "Focus mode/AF-area mode"),
    Role::new(42, ALL_LAYOUTS, "Select center focus point"),
    Role::new(44, ALL_LAYOUTS, "Record videos"),
    Role::new(45, ALL_LAYOUTS, "Thumbnail on/off"),
    Role::new(46, ALL_LAYOUTS, "View histograms"),
    Role::new(47, ALL_LAYOUTS, "Choose slot and folder"),
    Role::new(48, ALL_LAYOUTS, "Power aperture (open)"),
    Role::new(49, ALL_LAYOUTS, "Power aperture (close)"),
    Role::new(52, ALL_LAYOUTS, "Microphone sensitivity"),
    Role::new(53, ALL_LAYOUTS, "Release mode"),
    Role::new(57, Z9_0100 | Z9_0530 | Z8_0100, "Preset focus point"),
    Role::new(58, ALL_LAYOUTS, "AE/AWB lock (hold)"),
    Role::new(59, ALL_LAYOUTS, "AF-area mode"),
    Role::new(60, ALL_LAYOUTS, "AF-area mode + AF-ON"),
    Role::new(61, ALL_LAYOUTS, "Recall shooting functions"),
    Role::new(64, ALL_LAYOUTS, "Filtered playback"),
    Role::new(65, ALL_LAYOUTS, "Same as AF-ON button"),
    Role::new(66, ALL_LAYOUTS, "Voice memo"),
    Role::new(70, Z9_0100 | Z9_0530 | Z8_0100, "Shooting menu bank"),
    Role::new(71, ALL_LAYOUTS, "ISO sensitivity"),
    Role::new(72, Z9_0100 | Z9_0530 | Z8_0100, "Shooting mode"),
    Role::new(73, ALL_LAYOUTS, "Exposure compensation"),
    Role::new(76, ALL_LAYOUTS, "Silent mode"),
    Role::new(78, ALL_LAYOUTS, "Live view info display off"),
    Role::new(79, ALL_LAYOUTS, "AWB lock (hold)"),
    Role::new(80, ALL_LAYOUTS, "Framing grid"),
    Role::new(81, ALL_LAYOUTS, "Starlight view (photo Lv)"),
    Role::new(82, ALL_LAYOUTS, "Select for upload to computer"),
    Role::new(83, ALL_LAYOUTS, "Select for upload (FTP)"),
    Role::new(84, ALL_LAYOUTS, "Pattern tone range"),
    Role::new(85, ALL_LAYOUTS, "Control lock"),
    Role::new(86, ALL_LAYOUTS, "Save focus position"),
    Role::new(87, ALL_LAYOUTS, "Recall focus position"),
    Role::new(88, ALL_LAYOUTS, "Recall shooting functions (hold)"),
    Role::new(89, Z8_0100 | Z6III_0100, "Set Picture Control (HLG)"),
    Role::new(90, ALL_LAYOUTS, "Skin softening"),
    Role::new(91, ALL_LAYOUTS, "Portrait impression balance"),
    Role::new(92, Z9_0100 | Z9_0530 | Z8_0100, "Fast AF-ON"),
    Role::new(97, ALL_LAYOUTS, "High-frequency flicker reduction"),
    Role::new(98, ALL_LAYOUTS, "Switch FX/DX"),
    Role::new(99, ALL_LAYOUTS, "View mode (photo Lv)"),
    Role::new(100, ALL_LAYOUTS, "Photo flicker reduction"),
    Role::new(101, ALL_LAYOUTS, "Filtered playback (select criteria)"),
    Role::new(103, ALL_LAYOUTS, "Start series playback"),
    Role::new(104, ALL_LAYOUTS, "View assist"),
    Role::new(105, ALL_LAYOUTS, "Hi-Res Zoom +"),
    Role::new(106, ALL_LAYOUTS, "Hi-Res Zoom −"),
    Role::new(108, ALL_LAYOUTS, "Override other cameras"),
    Role::new(109, ALL_LAYOUTS, "Cycle live view info display"),
    Role::new(110, ALL_LAYOUTS, "Cycle info display"),
    Role::new(111, ALL_LAYOUTS, "Resume shooting"),
    Role::new(112, ALL_LAYOUTS, "Switch eyes"),
    Role::new(113, ALL_LAYOUTS, "Power zoom +"),
    Role::new(114, ALL_LAYOUTS, "Power zoom −"),
    Role::new(115, ALL_LAYOUTS, "Delete"),
    Role::new(
        116,
        Z9_0100 | Z9_0530 | Z8_0100,
        "Save and load power zoom position",
    ),
    Role::new(117, ALL_LAYOUTS, "Cycle AF-area mode"),
    Role::new(
        118,
        Z9_0100 | Z9_0530 | Z8_0100,
        "RAW processing (current picture)",
    ),
    Role::new(
        119,
        Z9_0100 | Z9_0530 | Z8_0100,
        "RAW processing (multiple pictures)",
    ),
    Role::new(120, Z9_0100 | Z9_0530 | Z8_0100, "Trim"),
    Role::new(121, Z9_0100 | Z9_0530 | Z8_0100, "Resize (current picture)"),
    Role::new(
        122,
        Z9_0100 | Z9_0530 | Z8_0100,
        "Resize (multiple pictures)",
    ),
    Role::new(123, Z9_0100 | Z9_0530 | Z8_0100, "D-Lighting"),
    Role::new(124, Z9_0100 | Z9_0530 | Z8_0100, "Straighten"),
    Role::new(125, Z9_0100 | Z9_0530 | Z8_0100, "Distortion control"),
    Role::new(126, Z9_0100 | Z9_0530 | Z8_0100, "Perspective control"),
    Role::new(127, Z9_0100 | Z9_0530 | Z8_0100, "Monochrome"),
    Role::new(128, Z9_0100 | Z9_0530 | Z8_0100, "Overlay (add)"),
    Role::new(129, Z9_0100 | Z9_0530 | Z8_0100, "Lighten"),
    Role::new(130, Z9_0100 | Z9_0530 | Z8_0100, "Darken"),
    Role::new(131, Z9_0100 | Z9_0530 | Z8_0100, "Motion blend"),
    Role::new(133, Z8_0100, "Focus limiter"),
    Role::new(135, Z8_0100, "Jump to the source image"),
];

/// Reads `data` as the fuzz target of the menu block does. Its first byte
/// picks the layout, its low two bits indexing [`LAYOUTS`], and which of
/// the three plain values the file records, bits 2 to 4; the next seven
/// bytes give them: 0x001B's mode, 0x0089's low byte, and the zone as a
/// little-endian 16-bit number with three bytes left over. The rest is the
/// block, decrypted. The whole input is also read as ShotInfo's decrypted
/// head, to find the block's place.
///
/// Whatever `data` holds, this must return, never panic, and give at most
/// one setting per item, in the order of the items, each value within its
/// field's width, and a block's place that lies inside ShotInfo.
#[cfg(any(test, fuzzing))]
pub(in crate::formats) fn fuzz(data: &[u8]) {
    let shot_info_len = u32::try_from(data.len()).unwrap_or(u32::MAX);
    for layout in LAYOUTS {
        if let Some((offset, len)) = block_place(data, layout.offset_at, shot_info_len) {
            let end = offset.checked_add(len).expect("an end that fits");
            assert!(len > 0 && end <= data.len(), "{offset} {len}");
        }
    }
    let Some((head, block)) = data.split_at_checked(8) else {
        return;
    };
    let &[first, crop, shooting, zone0, zone1, ..] = head else {
        return;
    };
    let Some(layout) = LAYOUTS.get(usize::from(first & 0x03)) else {
        return;
    };
    let plain = Plain {
        crop_mode: (first & 0x04 != 0).then_some(u32::from(crop)),
        shooting_mode: (first & 0x08 != 0).then_some(u32::from(shooting)),
        zone: (first & 0x10 != 0).then_some(i16::from_le_bytes([zone0, zone1])),
    };
    let Some(settings) = settings(block, layout, plain) else {
        return;
    };
    let items: Vec<MenuItem> = settings.iter().map(MenuSetting::item).collect();
    assert!(items.windows(2).all(|pair| pair[0] < pair[1]), "{items:?}");
    for setting in &settings {
        let field = layout
            .fields
            .iter()
            .find(|field| field.item == setting.item())
            .expect("a field of the layout");
        let (low, high) = match field.width {
            Width::U8 => (0, 255),
            Width::I8 => (-128, 127),
            Width::U16 => (0, 65_535),
            Width::U32 => (0, 4_294_967_295),
        };
        assert!((low..=high).contains(&setting.value()), "{setting:?}");
        assert_eq!(
            setting.origin(),
            MenuSettingOrigin::MenuBlock,
            "{setting:?}"
        );
        let _ = (setting.value_name(), setting.name(), setting.item().under());
    }
}

#[cfg(test)]
mod tests {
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
            block[START_AT..START_AT + 4]
                .copy_from_slice(&u32::try_from(start).unwrap().to_le_bytes());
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
                for (byte, expected) in [
                    (0, Some(DiffractionCompensation::Off)),
                    (1, Some(DiffractionCompensation::On)),
                    (2, None),
                    (0xFF, None),
                ] {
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
                Some(DiffractionCompensation::On)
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
                        "Z 9", "Z 8", "Z6III", "Z 30", "Z fc", "Z 7II", "Z 6II", "Z 5", "D780",
                        "Z 50", "D6", "Z 7", "Z 6", "D850", "D7500",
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
        let fuzz_manifest =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/Cargo.toml");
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
}
