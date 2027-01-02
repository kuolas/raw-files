// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera settings that Canon's MakerNote records.
//!
//! The CR3 notes say where each setting lies, which codes files hold and how some
//! numbers count (`docs/formats/cr3/makernote-and-metadata.md`, section 10). The
//! codes and their names are ExifTool's, read in its published tag documentation.
//!
//! A list of codes is read whole where files hold part of it. The white balance and
//! the shutter are read by the codes that files hold (ADR011).

use std::io::{Read, Seek};

use super::record::Record;
use super::{FOCUS_BRACKETING_INFO, rules};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::Picture;
use crate::formats::makernote::checked_color_temperature;
use crate::io::Source;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::flash::{Flash, FlashControl, FlashSource, FlashSync};
use crate::metadata::camera_settings::focusing::{AfFineTune, FocusMode};
use crate::metadata::camera_settings::image_quality::{ColorSpace, JpegQuality, RawImageSize};
use crate::metadata::camera_settings::shutter_release::{Bracketing, ReleaseMode, Shutter};
use crate::metadata::camera_settings::stabilization::Stabilization;
use crate::metadata::camera_settings::white_balance::{
    WhiteBalance, WhiteBalanceFineTune, WhiteBalanceMode,
};
use crate::rational::SignedRational;

/// The places in CameraSettings that this file reads.
mod camera_settings_places {
    /// The self-timer, in tenths of a second, with a bit of its own for a time that
    /// the photographer set.
    pub(super) const SELF_TIMER: usize = 2;
    /// The JPEG quality. In a raw file it says RAW or C-RAW.
    pub(super) const QUALITY: usize = 3;
    /// The drive mode.
    pub(super) const DRIVE_MODE: usize = 5;
    /// The focus mode.
    pub(super) const FOCUS_MODE: usize = 7;
    /// The ISO that the camera was set to, or a code for auto.
    pub(super) const ISO: usize = 16;
    /// What the flash did, one bit for each fact.
    pub(super) const FLASH_BITS: usize = 29;
    /// The image stabilization.
    pub(super) const STABILIZATION: usize = 34;
    /// The size of a small raw.
    pub(super) const RAW_SIZE: usize = 46;
}

/// The places in ShotInfo that this file reads.
mod shot_info_places {
    /// The white balance.
    pub(super) const WHITE_BALANCE: usize = 7;
    /// The flash exposure compensation, in steps of 1/32 EV.
    pub(super) const FLASH_COMPENSATION: usize = 15;
    /// The exposure bracketing.
    pub(super) const EXPOSURE_BRACKETING: usize = 16;
}

/// The places in FileInfo that this file reads.
mod file_info_places {
    /// A second record of the bracketing, of several kinds.
    pub(super) const BRACKETING: usize = 3;
    /// The white balance bracketing.
    pub(super) const WHITE_BALANCE_BRACKETING: usize = 9;
    /// The shutter.
    pub(super) const SHUTTER: usize = 23;
}

/// The places in ProcessingInfo that this file reads.
mod processing_info_places {
    /// The color temperature, in kelvin.
    pub(super) const COLOR_TEMPERATURE: usize = 9;
    /// The white balance correction from blue to amber.
    pub(super) const AMBER: usize = 12;
    /// The white balance correction from magenta to green.
    pub(super) const GREEN: usize = 13;
}

/// The place in FocusBracketingInfo that says whether focus bracketing was on.
const FOCUS_BRACKETING: usize = 1;

/// The place in TimeInfo of daylight saving time, in minutes.
const DAYLIGHT_SAVING: usize = 3;

/// The white balance code for a color temperature that the photographer chose.
const CHOSEN_COLOR_TEMPERATURE: u32 = 9;

/// The code of 0x00B4 for Adobe RGB.
const ADOBE_RGB: u32 = 2;

/// How the camera was set for the picture: `settings`, what the standard tags gave,
/// with what the MakerNote's directory `ifd` records. `camera_settings`, `shot_info` and
/// `file_info` are its records CameraSettings, ShotInfo and FileInfo, which its caller
/// has read.
/// Each value is read by its own rule, so that a damaged one costs only itself:
///
/// - **the white balance** is ShotInfo's and ProcessingInfo's ([`white_balance`]);
/// - **the shutter used** is FileInfo's ([`shutter`]);
/// - **the color space** is 0x00B4's, only where `unnamed_color_space` says that the
///   standard tags leave it unnamed. Only Adobe RGB is read so: it is what the public
///   files hold there;
/// - **the focus mode** ([`focus_mode`]), **auto ISO** ([`auto_iso`]), **the release
///   mode** ([`release_mode`]) and **the stabilization** ([`stabilization`]) are
///   CameraSettings';
/// - **AF fine-tune** is AFMicroAdj's ([`af_fine_tune`]);
/// - **the bracketing** takes the place of the Exif tags' where the MakerNote gives
///   one ([`bracketing`]);
/// - **daylight saving time** is TimeInfo's ([`daylight_saving_time`]);
/// - **the flash** that the Exif tags gave gains the parts that the MakerNote records
///   ([`flash`]). A file whose Exif tags give no flash gets none.
///
/// The AF-area mode is not read here. It is the focus record's
/// ([`focus::FocusRecord::area_mode`](super::focus::FocusRecord::area_mode)). Nor are the
/// raw size ([`raw_image_size`]) and the JPEG quality ([`jpeg_quality`]), which go by the
/// kind of file, nor the raw compression. Canon's Quality names it, and a DNG made from
/// a CR3 keeps that number whatever its own raw data is.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn camera_settings<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    mut settings: CameraSettings,
    camera_settings: &Record,
    shot_info: Option<&Record>,
    file_info: Option<&Record>,
    unnamed_color_space: bool,
) -> Result<CameraSettings> {
    let processing_info = Record::read(src, ifd, rules::PROCESSING_INFO)?;
    settings.white_balance = white_balance(
        settings.white_balance,
        shot_info.and_then(|info| info.number(shot_info_places::WHITE_BALANCE)),
        processing_info.as_ref(),
    );
    settings.shutter = file_info
        .and_then(|info| info.number(file_info_places::SHUTTER))
        .and_then(shutter);
    if unnamed_color_space && ifd.held(rules::COLOR_SPACE) == Some([ADOBE_RGB]) {
        settings.color_space = Some(ColorSpace::AdobeRgb);
    }
    settings.focus_mode = camera_settings
        .number(camera_settings_places::FOCUS_MODE)
        .and_then(focus_mode);
    settings.auto_iso = camera_settings
        .number(camera_settings_places::ISO)
        .and_then(auto_iso);
    settings.af_fine_tune =
        Record::read(src, ifd, rules::AF_MICRO_ADJ)?.and_then(|record| af_fine_tune(&record));
    settings.stabilization = camera_settings
        .number(camera_settings_places::STABILIZATION)
        .and_then(stabilization);
    settings.release_mode = release_mode(camera_settings);
    let focus_bracketing = if ifd.records(FOCUS_BRACKETING_INFO) {
        Record::read(src, ifd, rules::FOCUS_BRACKETING_INFO)?
            .and_then(|record| record.number(FOCUS_BRACKETING))
    } else {
        // A body without the record offers no focus bracketing. One that is there and
        // cannot be read may say that it was on.
        Some(0)
    };
    if let Some(bracketing) =
        shot_info.and_then(|info| bracketing(info, file_info, focus_bracketing))
    {
        settings.bracketing = Some(bracketing);
    }
    settings.daylight_saving_time = Record::read(src, ifd, rules::TIME_INFO)?
        .and_then(|record| record.number(DAYLIGHT_SAVING))
        .and_then(daylight_saving_time);
    settings.flash = settings
        .flash
        .map(|exif_flash| flash(exif_flash, camera_settings, shot_info));
    Ok(settings)
}

/// The white balance: `exif`, what the standard tags gave, with what the white balance
/// `code` of ShotInfo and ProcessingInfo, `processing_info`, record.
///
/// - **The mode** is the one that `code` names ([`white_balance_mode`]). Where it names
///   none, Exif's stays. A lamp that Exif gave goes with any mode but fluorescent.
/// - **The preset slot** is that of the custom white balances 1 and 2 of a PowerShot,
///   the codes 15 and 16. Plain custom, 6, has no slot.
/// - **The color temperature** is ProcessingInfo's, only under
///   [`CHOSEN_COLOR_TEMPERATURE`]. Under every other code the number is there too,
///   mostly 5200, and it does not say what the light was.
/// - **The fine-tuning** is ProcessingInfo's ([`fine_tune`]).
fn white_balance(
    exif: WhiteBalance,
    code: Option<u32>,
    processing_info: Option<&Record>,
) -> WhiteBalance {
    let mut white_balance = exif;
    if let Some(mode) = code.and_then(white_balance_mode) {
        white_balance.mode = Some(mode);
        if mode != WhiteBalanceMode::Fluorescent {
            white_balance.fluorescent_lamp = None;
        }
    }
    white_balance.preset_slot = match code {
        Some(15) => Some(1),
        Some(16) => Some(2),
        _ => None,
    };
    white_balance.color_temperature = processing_info
        .filter(|_| code == Some(CHOSEN_COLOR_TEMPERATURE))
        .and_then(|info| info.number(processing_info_places::COLOR_TEMPERATURE))
        .and_then(checked_color_temperature);
    white_balance.fine_tune = processing_info.and_then(fine_tune);
    white_balance
}

/// The white balance mode that a `code` of ShotInfo names, of the codes that files
/// hold:
///
/// - 1 [`Daylight`](WhiteBalanceMode::Daylight), 2
///   [`Cloudy`](WhiteBalanceMode::Cloudy), 3 [`Tungsten`](WhiteBalanceMode::Tungsten),
///   4 [`Fluorescent`](WhiteBalanceMode::Fluorescent) and 5
///   [`Flash`](WhiteBalanceMode::Flash);
/// - 6, and 15 and 16 on a PowerShot, [`Custom`](WhiteBalanceMode::Custom);
/// - 9 [`ColorTemperature`](WhiteBalanceMode::ColorTemperature);
/// - 23, auto with ambience priority, [`Auto`](WhiteBalanceMode::Auto).
///
/// `None` for 0, which is documented as auto. Exif says auto too on every public file
/// that holds it. But 55 JPEGs of my compacts hold it in scene modes such as beach and
/// sunset, where Exif says manual. So Exif's word stands.
///
/// `None` for every code that no file holds, such as 8, shade.
fn white_balance_mode(code: u32) -> Option<WhiteBalanceMode> {
    Some(match code {
        1 => WhiteBalanceMode::Daylight,
        2 => WhiteBalanceMode::Cloudy,
        3 => WhiteBalanceMode::Tungsten,
        4 => WhiteBalanceMode::Fluorescent,
        5 => WhiteBalanceMode::Flash,
        6 | 15 | 16 => WhiteBalanceMode::Custom,
        CHOSEN_COLOR_TEMPERATURE => WhiteBalanceMode::ColorTemperature,
        23 => WhiteBalanceMode::Auto,
        _ => return None,
    })
}

/// The white balance correction that ProcessingInfo records, in whole steps.
///
/// Canon stores a correction toward amber and one toward green as positive.
/// [`WhiteBalanceFineTune`] signs each value as its axis is named, toward blue and
/// toward magenta, so both are turned around (ADR011). The levels that the camera
/// records for the picture agree with both signs (the CR3 notes, section 10).
///
/// `None` where the record ends before the two.
fn fine_tune(processing_info: &Record) -> Option<WhiteBalanceFineTune> {
    let turned = |place| {
        Some(SignedRational {
            numerator: -processing_info.signed_short(place)?,
            denominator: 1,
        })
    };
    Some(WhiteBalanceFineTune::new(
        turned(processing_info_places::AMBER)?,
        turned(processing_info_places::GREEN)?,
    ))
}

/// The shutter that a `code` of FileInfo names: 0 [`Mechanical`](Shutter::Mechanical),
/// 1 [`ElectronicFrontCurtain`](Shutter::ElectronicFrontCurtain) and 2
/// [`Electronic`](Shutter::Electronic), each on files.
///
/// `None` for 3, on every PowerShot with a CR3, and 22, on the EOS 7D, which nothing
/// names, and for every other code.
fn shutter(code: u32) -> Option<Shutter> {
    Some(match code {
        0 => Shutter::Mechanical,
        1 => Shutter::ElectronicFrontCurtain,
        2 => Shutter::Electronic,
        _ => return None,
    })
}

/// The focus mode that a `code` of CameraSettings names:
///
/// - 0, One-Shot AF, 4, a compact's single AF, and 256, One-Shot AF in live view,
///   [`Single`](FocusMode::Single);
/// - 1, AI Servo AF, 5, continuous AF, and 257, AI Servo AF in live view,
///   [`Continuous`](FocusMode::Continuous);
/// - 2, AI Focus AF, and 258, the same in live view,
///   [`Automatic`](FocusMode::Automatic);
/// - 3 and 6, manual focus, [`Manual`](FocusMode::Manual);
/// - 519, Movie Servo AF, which focuses without the shutter button pressed,
///   [`FullTime`](FocusMode::FullTime).
///
/// 5, 6 and 519 are documented only. `None` for 16, pan focus, and 512, movie snap
/// focus, which no neutral word fits, and for every code the list lacks.
fn focus_mode(code: u32) -> Option<FocusMode> {
    Some(match code {
        0 | 4 | 256 => FocusMode::Single,
        1 | 5 | 257 => FocusMode::Continuous,
        2 | 258 => FocusMode::Automatic,
        3 | 6 => FocusMode::Manual,
        519 => FocusMode::FullTime,
        _ => return None,
    })
}

/// Whether auto ISO was on, from the ISO `code` of CameraSettings:
///
/// - 14, auto high, and 15, auto, `true`;
/// - an ISO with 0x4000 added, `false`: the photographer set it. It equals Exif's ISO on
///   every file measured.
///
/// `None` for 32767, which many EOS bodies write. It may mean that the photographer set
/// the ISO, but no file shows what most of them write under auto ISO (the CR3 notes,
/// section 10). `None` for -1 and every other code too.
fn auto_iso(code: u32) -> Option<bool> {
    match code {
        14 | 15 => Some(true),
        0x4001..=0x7FFE => Some(false),
        _ => None,
    }
}

/// The raw size that CameraSettings, `camera_settings`, names: 0
/// [`Large`](RawImageSize::Large), 1 [`Medium`](RawImageSize::Medium), Canon's mRAW or
/// sRAW1, and 2 [`Small`](RawImageSize::Small), its sRAW or sRAW2. The raw data of every
/// public CR2 agrees.
///
/// ExifTool's documentation calls 0 "n/a". The bodies with small raws write it in their
/// full ones, and a CR3, which has one size, holds it too.
///
/// `None` in a [`Rendered`](Picture::Rendered) picture, which holds no raw data, for
/// every other code, and where the record ends before the number, as on the bodies from
/// before small raws.
pub(super) fn raw_image_size(camera_settings: &Record, picture: Picture) -> Option<RawImageSize> {
    match picture {
        Picture::Raw | Picture::Converted => {}
        Picture::Rendered => return None,
    }
    Some(
        match camera_settings.number(camera_settings_places::RAW_SIZE)? {
            0 => RawImageSize::Large,
            1 => RawImageSize::Medium,
            2 => RawImageSize::Small,
            _ => return None,
        },
    )
}

/// The quality of a JPEG that CameraSettings, `camera_settings`, names: 1
/// [`Economy`](JpegQuality::Economy), documented only, 2
/// [`Normal`](JpegQuality::Normal), 3 [`Fine`](JpegQuality::Fine) and 5
/// [`SuperFine`](JpegQuality::SuperFine).
///
/// `None` for every other code, and in a raw file and a DNG, where the number says RAW or
/// C-RAW. FileInfo has a number for the JPEG beside a raw file, but it is 0, which
/// nothing names, on most files shot with one.
pub(super) fn jpeg_quality(camera_settings: &Record, picture: Picture) -> Option<JpegQuality> {
    match picture {
        Picture::Rendered => {}
        Picture::Raw | Picture::Converted => return None,
    }
    Some(
        match camera_settings.number(camera_settings_places::QUALITY)? {
            1 => JpegQuality::Economy,
            2 => JpegQuality::Normal,
            3 => JpegQuality::Fine,
            5 => JpegQuality::SuperFine,
            _ => return None,
        },
    )
}

/// AF Microadjustment, from its record: off for 0. On for 1, one amount for all
/// lenses, documented only, and 2, an amount for each lens.
///
/// The amount in effect is a fraction of two LONGs, such as -150/10, and is given when
/// it is a whole number of steps. `None` for 3, which the EOS 7D writes and nothing
/// names, and for every other code.
fn af_fine_tune(record: &Record) -> Option<AfFineTune> {
    match record.number(1)? {
        0 => Some(AfFineTune::off()),
        1 | 2 => {
            let on = AfFineTune::on();
            let value = record.number(2).zip(record.number(3));
            let value = value.and_then(|(amount, divisor)| {
                let (amount, divisor) = (amount.cast_signed(), divisor.cast_signed());
                // Each is `None` for a divisor of 0.
                let whole = amount.checked_rem(divisor) == Some(0);
                amount.checked_div(divisor).filter(|_| whole)
            });
            Some(value.map_or(on, |value| on.with_value(value)))
        }
        _ => None,
    }
}

/// The stabilization that a `code` of CameraSettings names: 0 and 256
/// [`off`](Stabilization::off). 1 to 4 and 257 to 260 [`on`](Stabilization::on), for
/// on, only while shooting, panning and dynamic, with no mode: none of
/// [`StabilizationMode`]'s is one of these.
///
/// 0, 3, 4, 259 and 260 are documented only. `None` for every other code, the 65535 of
/// a body that records none among them.
///
/// [`StabilizationMode`]: crate::metadata::camera_settings::stabilization::StabilizationMode
fn stabilization(code: u32) -> Option<Stabilization> {
    match code {
        0 | 256 => Some(Stabilization::off()),
        1..=4 | 257..=260 => Some(Stabilization::on()),
        _ => None,
    }
}

/// The release mode, from the drive mode and the self-timer of CameraSettings:
///
/// - with no self-timer, 0, 6 and 9, one frame, the last two silent,
///   [`Single`](ReleaseMode::Single). 1, 3, 4, 5, 8 and 10, continuous at several
///   speeds, [`Continuous`](ReleaseMode::Continuous);
/// - with one, [`SelfTimer`](ReleaseMode::SelfTimer), where the drive mode is 0, as it
///   is on every file with a self-timer.
///
/// 6 and 9 are documented only. `None` for 2, a movie, for 11, which many JPEGs of
/// compacts hold and nothing names, and for every other code.
fn release_mode(camera_settings: &Record) -> Option<ReleaseMode> {
    let self_timer = camera_settings.signed_short(camera_settings_places::SELF_TIMER)?;
    let drive_mode = camera_settings.number(camera_settings_places::DRIVE_MODE)?;
    match (self_timer, drive_mode) {
        (0, 0 | 6 | 9) => Some(ReleaseMode::Single),
        (0, 1 | 3 | 4 | 5 | 8 | 10) => Some(ReleaseMode::Continuous),
        (1.., 0) => Some(ReleaseMode::SelfTimer),
        _ => None,
    }
}

/// The bracketing, from ShotInfo, `shot_info`, FileInfo and `focus_bracketing`, the
/// code that says whether focus bracketing was on:
///
/// - [`Exposure`](Bracketing::Exposure) where ShotInfo says so, as -1, or 1 to 3 for a
///   shot of the series. The last three are documented only;
/// - [`WhiteBalance`](Bracketing::WhiteBalance) where FileInfo says so, as 1 or 2 for
///   its two axes, documented only;
/// - [`Off`](Bracketing::Off) where every place that records a kind of bracketing says
///   that it was off. A body with no FileInfo may bracket the white balance and not
///   record it, so it gives none.
///
/// `None` otherwise: for two kinds at once, and for focus bracketing, which
/// [`Bracketing`] does not name.
fn bracketing(
    shot_info: &Record,
    file_info: Option<&Record>,
    focus_bracketing: Option<u32>,
) -> Option<Bracketing> {
    let exposure = shot_info.signed_short(shot_info_places::EXPOSURE_BRACKETING)?;
    let recorded = |place| file_info.and_then(|info| info.number(place));
    let white_balance = recorded(file_info_places::WHITE_BALANCE_BRACKETING);
    // This place is 0 on a file whose exposure bracketing was on, so it can deny `Off`
    // and names no kind.
    let second = recorded(file_info_places::BRACKETING);
    match (exposure, white_balance) {
        (-1 | 1..=3, None | Some(0)) => Some(Bracketing::Exposure),
        (0, Some(1 | 2)) => Some(Bracketing::WhiteBalance),
        (0, Some(0)) if second == Some(0) && focus_bracketing == Some(0) => Some(Bracketing::Off),
        _ => None,
    }
}

/// Whether daylight saving time was on, from the `minutes` that TimeInfo records for
/// it: 0 off and 60 on. `None` for any other number.
fn daylight_saving_time(minutes: u32) -> Option<bool> {
    match minutes {
        0 => Some(false),
        60 => Some(true),
        _ => None,
    }
}

/// `exif`, the flash that Exif's tag gave, with what the MakerNote adds:
///
/// - **its source**, bit 13 of the flash bits for the camera's own and bit 14 for a
///   flash unit;
/// - **its control**, only with a source, since many bodies set bit 3 where no flash
///   is: bit 0 manual, and bits 1 to 3, Canon's TTL, A-TTL and E-TTL, all
///   [`Ttl`](FlashControl::Ttl). Both kinds at once give none;
/// - **its sync**, only with a source: bit 7, the second curtain,
///   [`RearCurtain`](FlashSync::RearCurtain);
/// - **its compensation**, ShotInfo's, whether or not it fired
///   ([`flash_compensation`]).
///
/// Bits 0 to 2 and 7 are documented only. Bits 4 and 11, for high-speed sync, are not
/// read: [`FlashSync`] has no word for it.
fn flash(exif: Flash, camera_settings: &Record, shot_info: Option<&Record>) -> Flash {
    let mut flash = exif;
    let bits = camera_settings
        .number(camera_settings_places::FLASH_BITS)
        .unwrap_or(0);
    let set = |bit: u32| bits & (1 << bit) != 0;
    flash.source = match (set(13), set(14)) {
        (true, false) => Some(FlashSource::BuiltIn),
        (false, true) => Some(FlashSource::External),
        _ => None,
    };
    if flash.source.is_some() {
        flash.control = match (set(0), set(1) || set(2) || set(3)) {
            (true, false) => Some(FlashControl::Manual),
            (false, true) => Some(FlashControl::Ttl),
            _ => None,
        };
        flash.sync = set(7).then_some(FlashSync::RearCurtain);
    }
    flash.compensation = shot_info
        .and_then(|info| info.signed_short(shot_info_places::FLASH_COMPENSATION))
        .map(flash_compensation);
    flash
}

/// The flash compensation of `steps`, in EV.
///
/// Canon counts in steps of 1/32 EV and rounds thirds: 12 is 1/3 and 20 is 2/3. Those
/// and whole numbers of EV are given over 3, as Canon's Exif tags give the exposure
/// compensation, which the MakerNote counts in the same way. Every other number is
/// given over 32.
fn flash_compensation(steps: i32) -> SignedRational {
    let thirds = match steps % 32 {
        0 => 0,
        12 => 1,
        20 => 2,
        -12 => -1,
        -20 => -2,
        _ => {
            return SignedRational {
                numerator: steps,
                denominator: 32,
            };
        }
    };
    SignedRational {
        numerator: steps / 32 * 3 + thirds,
        denominator: 3,
    }
}

#[cfg(test)]
mod tests;
