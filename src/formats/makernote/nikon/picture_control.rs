// SPDX-License-Identifier: GPL-3.0-or-later

//! The Nikon MakerNote's Picture Control record, read at each version's
//! layout.
//!
//! Nikon's picture style, the Picture Control, is a preset of sharpening,
//! contrast, brightness, saturation and hue, which the photographer picks
//! and may adjust. The MakerNote records it in PictureControlData
//! ([`PICTURE_CONTROL`](super::PICTURE_CONTROL)), and on the Coolpix
//! bodies in the same record under another tag
//! ([`COOLPIX_PICTURE_CONTROL`](super::COOLPIX_PICTURE_CONTROL)): UNDEFINED
//! bytes that start with a version, four ASCII digits.
//!
//! The record's layout changes with its version. ExifTool's published tag
//! documentation gives the layouts and does not say which version takes
//! which; the measured files do, since each version has one length and
//! each length fits one layout. [`picture_control`] reads a record only
//! at a version and length the files hold ([`layout`]), so a version no
//! file shows gives no Picture Control.
//!
//! Every field is one byte, and is read the same way in every layout
//! ([`value`]): a count of steps from 0x80, "auto" at 0x00 in the fields
//! that offer it, and "not available" at 0xFF. The name and the base are
//! texts of 20 bytes ([`name`]).
//!
//! The NEF notes give each version, its bodies and the offsets of its
//! fields (`docs/formats/nef/makernote-and-metadata.md`, section 8.11).

use std::borrow::Cow;

use crate::metadata::camera_settings::picture_style::{
    PictureControl, PictureControlAdjustment, PictureControlFilterEffect, PictureControlToning,
    PictureControlValue,
};
use crate::rational::SignedRational;
use crate::text::clean_lossy;

/// Where one of the record's layouts keeps each field, as offsets from
/// the record's first byte. A field the layout lacks is `None`.
struct Layout {
    /// The record's length at the versions that take this layout.
    len: usize,
    /// The name, 20 bytes; the base follows it.
    name: usize,
    /// The adjustment kind, a code.
    adjustment: usize,
    /// Quick adjust, a value.
    quick_adjust: Option<usize>,
    /// Quick sharp, a value.
    quick_sharp: Option<usize>,
    /// Sharpening, a value that may be auto.
    sharpening: usize,
    /// Mid-range sharpening, a value.
    mid_range_sharpening: Option<usize>,
    /// Clarity, a value that may be auto.
    clarity: Option<usize>,
    /// Contrast, a value that may be auto.
    contrast: usize,
    /// Brightness, a value.
    brightness: usize,
    /// Saturation, a value that may be auto.
    saturation: usize,
    /// Hue, a value.
    hue: usize,
    /// The filter effect, a code.
    filter_effect: usize,
    /// The toning, a code.
    toning: usize,
    /// The toning's saturation, a value.
    toning_saturation: usize,
    /// Whether the byte after each value is its divisor. Without one, a
    /// value counts whole steps.
    divided: bool,
    /// Which values take "auto" at 0x00, beside contrast and saturation,
    /// which take it in every layout.
    auto: Auto,
}

/// The values beside contrast and saturation that a layout reads as
/// "auto" at 0x00: those the manuals of the bodies that write it offer
/// "A" for. The D600's and the D7200's offer it for sharpening, and files
/// of the second layout hold it in clarity; the Z 9's offers it for
/// Quick sharp, and not for sharpening or clarity (NEF notes, section
/// 8.11).
struct Auto {
    quick_sharp: bool,
    sharpening: bool,
    clarity: bool,
}

/// The first layout, of 58 bytes, at version 0100: one byte per value and
/// no divisor, so every value counts whole steps.
const FIRST: Layout = Layout {
    len: 58,
    name: 4,
    adjustment: 48,
    quick_adjust: Some(49),
    quick_sharp: None,
    sharpening: 50,
    mid_range_sharpening: None,
    clarity: None,
    contrast: 51,
    brightness: 52,
    saturation: 53,
    hue: 54,
    filter_effect: 55,
    toning: 56,
    toning_saturation: 57,
    divided: false,
    auto: Auto {
        quick_sharp: false,
        sharpening: true,
        clarity: false,
    },
};

/// The second layout, of 68 bytes, at version 0200: each value is
/// followed by its divisor, 4 for a value counted in quarter steps and 1
/// for quick adjust, and clarity joins the values.
const SECOND: Layout = Layout {
    len: 68,
    name: 4,
    adjustment: 48,
    quick_adjust: Some(49),
    quick_sharp: None,
    sharpening: 51,
    mid_range_sharpening: None,
    clarity: Some(53),
    contrast: 55,
    brightness: 57,
    saturation: 59,
    hue: 61,
    filter_effect: 63,
    toning: 64,
    toning_saturation: 65,
    divided: true,
    auto: Auto {
        quick_sharp: false,
        sharpening: true,
        clarity: true,
    },
};

/// The third layout, of 108 bytes, at versions 0300, 0301, 0302 and
/// 0310: the version again at byte 4, so the name and the base four bytes
/// later; Quick sharp in quick adjust's place; mid-range sharpening among
/// the values, each followed by its divisor.
///
/// The adjustment kind and Quick sharp are at bytes 52 and 53, two bytes
/// before the places the documentation gives them. The files hold `01 FF`
/// at bytes 54 and 55 on every record, whatever the control, while bytes
/// 52 and 53 hold the documented codes and move the three sharpening
/// values with them; Nikon's NX Studio, run on a frame of mine as a reader
/// to compare with, shows Quick sharp at byte 53 (NEF notes, section
/// 8.11).
const THIRD: Layout = Layout {
    len: 108,
    name: 8,
    adjustment: 52,
    quick_adjust: None,
    quick_sharp: Some(53),
    sharpening: 57,
    mid_range_sharpening: Some(59),
    clarity: Some(61),
    contrast: 63,
    brightness: 65,
    saturation: 67,
    hue: 69,
    filter_effect: 71,
    toning: 72,
    toning_saturation: 73,
    divided: true,
    auto: Auto {
        quick_sharp: true,
        sharpening: false,
        clarity: false,
    },
};

/// The layout of a record whose first four bytes are `version`, among the
/// versions measured files hold: 0100, the first layout ([`FIRST`]); 0200,
/// the second ([`SECOND`]); 0300, 0301, 0302 and 0310, the third
/// ([`THIRD`]). `None` for every other version, such as 0320, whose
/// layout no file shows.
fn layout(version: &[u8]) -> Option<&'static Layout> {
    match version {
        b"0100" => Some(&FIRST),
        b"0200" => Some(&SECOND),
        b"0300" | b"0301" | b"0302" | b"0310" => Some(&THIRD),
        _ => None,
    }
}

/// The length of the name and of the base, each a text ended by a NUL.
const NAME_LEN: usize = 20;

/// The byte of a value or a code the camera marks not available, as quick
/// adjust under `NEUTRAL` and the filter effect outside a monochrome
/// control.
const NOT_AVAILABLE: u8 = 0xFF;

/// The byte of a value the camera chooses, "A (auto)" in Nikon's menus.
const AUTO: u8 = 0x00;

/// The byte of a value of zero steps, and of the first code of the filter
/// effect and the toning.
const ZERO: u8 = 0x80;

/// The Picture Control that `record`, PictureControlData's bytes, holds,
/// at a version whose layout the measured files show ([`layout`]) and at
/// that layout's length. Each field is read on its own, so that a byte a
/// field cannot hold costs that field alone:
///
/// - the name and the base by [`name`];
/// - the adjustment kind by [`adjustment`];
/// - each value by [`value`], over the divisor that follows it where the
///   layout records one, and over 1 where it does not. Contrast and
///   saturation take auto in every layout, and the values of the
///   layout's [`Auto`] in it; the others do not;
/// - the filter effect by [`filter_effect`] and the toning by
///   [`toning`].
///
/// `None` for a record of another version, or of another length than its
/// version's: no measured file shows which layout it takes. The four
/// bytes before the adjustment kind, a number for each preset that the
/// documentation does not name, are not read; neither are the second
/// layout's last byte and the third layout's bytes 55 and 56 and 75 on,
/// which it does not name either (NEF notes, section 8.11).
pub(super) fn picture_control(record: &[u8]) -> Option<PictureControl> {
    let layout = layout(record.get(..4)?)?;
    if record.len() != layout.len {
        return None;
    }
    let byte = |at: usize| record.get(at).copied();
    let read = |at: usize, takes_auto: bool| {
        let divisor = if layout.divided { byte(at + 1)? } else { 1 };
        value(byte(at)?, divisor, takes_auto)
    };
    let steps = |at: usize| read(at, false);
    let steps_or_auto = |at: usize| read(at, true);
    let auto = &layout.auto;
    Some(PictureControl {
        name: name(record, layout.name),
        base: name(record, layout.name + NAME_LEN),
        adjustment: byte(layout.adjustment).and_then(adjustment),
        quick_adjust: layout.quick_adjust.and_then(steps),
        quick_sharp: layout.quick_sharp.and_then(|at| read(at, auto.quick_sharp)),
        sharpening: read(layout.sharpening, auto.sharpening),
        mid_range_sharpening: layout.mid_range_sharpening.and_then(steps),
        clarity: layout.clarity.and_then(|at| read(at, auto.clarity)),
        contrast: steps_or_auto(layout.contrast),
        brightness: steps(layout.brightness),
        saturation: steps_or_auto(layout.saturation),
        hue: steps(layout.hue),
        filter_effect: byte(layout.filter_effect).and_then(filter_effect),
        toning: byte(layout.toning).and_then(toning),
        toning_saturation: steps(layout.toning_saturation),
    })
}

/// The text of the 20 bytes of `record` from `at`, the name or the base:
/// up to the first NUL, or all 20 bytes when there is none, cleaned as
/// every text ([`clean_lossy`]).
///
/// `None` when the text is blank, and when a byte before the NUL is not
/// ASCII: the documentation and every measured file hold ASCII there, so
/// such a byte is damage, and costs the text alone.
fn name(record: &[u8], at: usize) -> Option<String> {
    let field = record.get(at..at.checked_add(NAME_LEN)?)?;
    let text = field
        .iter()
        .position(|&b| b == 0)
        .map_or(field, |nul| field.get(..nul).unwrap_or_default());
    if !text.is_ascii() {
        return None;
    }
    clean_lossy(text).map(Cow::into_owned)
}

/// The value that `byte` records over `divisor`:
///
/// - 0xFF, not available, gives `None`;
/// - 0x00 gives [`Auto`](PictureControlValue::Auto) where the field
///   `takes_auto`, and `None` elsewhere, where it would be 128 steps
///   down;
/// - any other byte gives [`Steps`](PictureControlValue::Steps): the byte
///   less 0x80 over `divisor`, as recorded, so 0x8C over 4 is 12/4, three
///   steps, and 0x7F over 1 one step down. A divisor of zero gives `None`.
fn value(byte: u8, divisor: u8, takes_auto: bool) -> Option<PictureControlValue> {
    match byte {
        NOT_AVAILABLE => None,
        AUTO if takes_auto => Some(PictureControlValue::Auto),
        AUTO => None,
        _ => SignedRational::new(i32::from(byte) - i32::from(ZERO), i32::from(divisor))
            .ok()
            .map(PictureControlValue::Steps),
    }
}

/// The adjustment kind that `code` names, in the list the documentation
/// gives, read whole since files hold part of it: 0
/// [`Default`](PictureControlAdjustment::Default), 1
/// [`QuickAdjust`](PictureControlAdjustment::QuickAdjust) and 2
/// [`FullControl`](PictureControlAdjustment::FullControl). `None` for
/// every other code.
fn adjustment(code: u8) -> Option<PictureControlAdjustment> {
    Some(match code {
        0 => PictureControlAdjustment::Default,
        1 => PictureControlAdjustment::QuickAdjust,
        2 => PictureControlAdjustment::FullControl,
        _ => return None,
    })
}

/// The filter effect that `code` names, in the list the documentation
/// gives, read whole since a file holds part of it: 0x80
/// [`Off`](PictureControlFilterEffect::Off), 0x81
/// [`Yellow`](PictureControlFilterEffect::Yellow), 0x82
/// [`Orange`](PictureControlFilterEffect::Orange), 0x83
/// [`Red`](PictureControlFilterEffect::Red) and 0x84
/// [`Green`](PictureControlFilterEffect::Green). `None` for every other
/// code, 0xFF, not available, included.
fn filter_effect(code: u8) -> Option<PictureControlFilterEffect> {
    use PictureControlFilterEffect::{Green, Off, Orange, Red, Yellow};
    Some(match code {
        0x80 => Off,
        0x81 => Yellow,
        0x82 => Orange,
        0x83 => Red,
        0x84 => Green,
        _ => return None,
    })
}

/// The toning that `code` names, in the list the documentation gives,
/// read whole since a file holds part of it: 0x80
/// [`BlackAndWhite`](PictureControlToning::BlackAndWhite), 0x81
/// [`Sepia`](PictureControlToning::Sepia), 0x82
/// [`Cyanotype`](PictureControlToning::Cyanotype), and 0x83 to 0x89 the
/// tints red, yellow, green, blue green, blue, purple blue and red
/// purple. `None` for every other code, 0xFF, not available, included.
fn toning(code: u8) -> Option<PictureControlToning> {
    use PictureControlToning::{
        BlackAndWhite, Blue, BlueGreen, Cyanotype, Green, PurpleBlue, Red, RedPurple, Sepia, Yellow,
    };
    Some(match code {
        0x80 => BlackAndWhite,
        0x81 => Sepia,
        0x82 => Cyanotype,
        0x83 => Red,
        0x84 => Yellow,
        0x85 => Green,
        0x86 => BlueGreen,
        0x87 => Blue,
        0x88 => PurpleBlue,
        0x89 => RedPurple,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
