// SPDX-License-Identifier: GPL-3.0-or-later

//! NikonSettings, the plain record 0x004E ([`NIKON_SETTINGS`]): the
//! settings of the body's menus, read into the list of menu settings
//! ([`MenuSettings`]).
//!
//! The record is not encrypted. A head of 24 bytes comes first: three
//! groups of eight, each a four-digit version or number and a 32-bit
//! number. The third group's number is the count of records. Then come the
//! records, eight bytes each: a 16-bit tag, a 16-bit type and a 32-bit
//! value. Every number is in the MakerNote's byte order, which is
//! little-endian on every file that holds the record.
//!
//! A tag names one setting, and the value is the setting's code. The
//! settings page (`docs/formats/nef/menu-settings.md`) says which tag
//! holds which setting, and names each code; the roles page
//! (`docs/formats/nef/button-roles.md`) names the codes of the buttons'
//! roles. [`TAGS`] and [`NAMES`] are written from the two pages, and a
//! test holds them to the pages. Which tag holds which setting, and each
//! code's meaning, the pages take from ExifTool's tag documentation,
//! read as documentation; each name is from Nikon's guides. No code or
//! table of another program is copied.
//!
//! A tag holds its setting on every body, but where a setting is held by
//! two tags, or a tag holds two settings: each tag is read only on the
//! bodies whose files the settings page lists for it. The D6 records
//! Continuous low-speed under 0x0120 and the other bodies under 0x003E;
//! the Z bodies' video Fn1 button is the D6's video Preview button's
//! tag. So a body reads each setting from one tag. A button tag with one
//! list of roles names them for those bodies alone too: the roles page
//! gives such a list to the bodies that record the tag.
//!
//! Most names hold on every body. Some of the documentation's lists are
//! for a group of bodies: the D6's, or the Z bodies' up to November 2021.
//! A body neither group holds, such as the D850, takes a name only where
//! both lists give the code the same one. A button's role is named only
//! for the bodies whose own guide offers it on that kind of button, so a
//! body the pages do not name gets no role's name at all. The body is the
//! Model the file records, matched whole ([`BODIES`]).
//!
//! The record is read only where the head is the one every measured file
//! holds, version `0100` in its first and second groups, and only where
//! every record it counts lies inside it (ADR008). A record of another
//! type is left out. A tag the pages do not name, such as one of the 150
//! the documentation gives no meaning, stays in the raw view alone. A tag
//! the record holds twice gives its setting once where both values agree,
//! and not at all where they differ: each D780 file records the HDMI
//! output's bit depth as 5 and then 1, and nothing shows which is the
//! setting.
//!
//! The NEF notes give the record as the files hold it
//! (`docs/formats/nef/makernote-and-metadata.md`, section 8.12).
//!
//! [`NIKON_SETTINGS`]: super::NIKON_SETTINGS

use crate::io::ByteOrder;
use crate::metadata::menu_settings::{MenuItem, MenuSetting, MenuSettingOrigin, MenuSettings};

/// The version that starts the head's first and second groups, in ASCII,
/// on every file that holds the record.
const VERSION: &[u8; 4] = b"0100";

/// The bytes of the head, before the first record.
const HEAD_LEN: usize = 24;

/// Where in the head the count of records lies: the third group's number.
const COUNT_AT: usize = 20;

/// The bytes of one record: a tag, a type and a value.
const RECORD_LEN: usize = 8;

/// The type of every record on every file that holds the record.
const RECORD_TYPE: u16 = 0x0400;

/// The bodies, one bit each, by which a tag's setting or a code's name
/// depends on the body. [`OTHER`] is a body the pages do not name.
const D6: u16 = 1 << 0;
const D7500: u16 = 1 << 1;
const D780: u16 = 1 << 2;
const D850: u16 = 1 << 3;
const Z30: u16 = 1 << 4;
const Z5: u16 = 1 << 5;
const Z50: u16 = 1 << 6;
const Z6: u16 = 1 << 7;
const Z6II: u16 = 1 << 8;
const Z7: u16 = 1 << 9;
const Z7II: u16 = 1 << 10;
const ZFC: u16 = 1 << 11;
const OTHER: u16 = 1 << 12;

/// The twelve bodies the pages name: those whose files hold the record.
const NAMED: u16 = D6 | D7500 | D780 | D850 | Z30 | Z5 | Z50 | Z6 | Z6II | Z7 | Z7II | ZFC;

/// Every body, named or not.
const ALL: u16 = NAMED | OTHER;

/// The Z bodies up to November 2021, for which the documentation gives
/// lists of their own.
const Z_LIST: u16 = Z5 | Z50 | Z6 | Z6II | Z7 | Z7II | ZFC;

/// The Z 7 and Z 7II, for which the documentation gives the lists of
/// sensitivities of their own (the settings page's rows 6, 7 and 35).
const Z7_LIST: u16 = Z7 | Z7II;

/// Each body the pages name: the Model its files record, and its bit.
const BODIES: &[(&str, u16)] = &[
    ("NIKON D6", D6),
    ("NIKON D7500", D7500),
    ("NIKON D780", D780),
    ("NIKON D850", D850),
    ("NIKON Z 30", Z30),
    ("NIKON Z 5", Z5),
    ("NIKON Z 50", Z50),
    ("NIKON Z 6", Z6),
    ("NIKON Z 6_2", Z6II),
    ("NIKON Z 7", Z7),
    ("NIKON Z 7_2", Z7II),
    ("NIKON Z fc", ZFC),
];

/// A tag of the record and the setting it holds on the bodies `bodies`.
/// Two tags hold one setting on one body and another on others (the
/// settings page's rows 162 to 164), and some settings are held by two
/// tags, each on bodies of its own (rows 85, 115, 126, 156, 163 and
/// 164).
#[derive(Clone, Copy, Debug)]
struct Tag {
    tag: u16,
    item: MenuItem,
    bodies: u16,
}

impl Tag {
    const fn new(tag: u16, item: MenuItem, bodies: u16) -> Self {
        Tag { tag, item, bodies }
    }
}

/// The name of the code `code` of the tag `tag`, on the bodies `bodies`,
/// as the settings page or the roles page gives it.
#[derive(Clone, Copy, Debug)]
struct Name {
    tag: u16,
    code: u32,
    bodies: u16,
    name: &'static str,
}

impl Name {
    const fn new(tag: u16, code: u32, bodies: u16, name: &'static str) -> Self {
        Name {
            tag,
            code,
            bodies,
            name,
        }
    }
}

/// The settings `record`, the value of 0x004E in a MakerNote of byte
/// order `order`, holds, named for the body whose Model is `model`.
///
/// Empty when the head is not the one every measured file holds, or when
/// the records it counts do not lie inside `record`.
pub(super) fn read(record: &[u8], order: ByteOrder, model: Option<&str>) -> MenuSettings {
    let Some(records) = records(record, order) else {
        return MenuSettings::default();
    };
    let body = body(model);
    // Each item once, with its tag and its value; `None` once a second
    // value differs, which keeps it out whatever follows.
    let mut read: Vec<(MenuItem, u16, Option<u32>)> = Vec::new();
    let (chunks, _) = records.as_chunks::<RECORD_LEN>();
    for &[t0, t1, y0, y1, v0, v1, v2, v3] in chunks {
        // Read in the other byte order, the type would be 0x0004.
        if order.u16([y0, y1]) != RECORD_TYPE {
            continue;
        }
        let tag = order.u16([t0, t1]);
        let Some(item) = item(tag, body) else {
            continue;
        };
        let value = order.u32([v0, v1, v2, v3]);
        match read.iter_mut().find(|(seen, _, _)| *seen == item) {
            None => read.push((item, tag, Some(value))),
            Some((_, _, earlier)) if *earlier != Some(value) => *earlier = None,
            Some(_) => {}
        }
    }
    read.sort_unstable_by_key(|&(item, _, _)| item);
    // The documentation lists the bracketing increments for AE and flash
    // bracketing alone: codes 1 to 3 of the bracketing set.
    let exposure_bracketing = read.iter().any(|&(item, _, value)| {
        item == MenuItem::AutoBracketingSet && matches!(value, Some(1..=3))
    });
    let settings = read
        .into_iter()
        .filter_map(|(item, tag, value)| Some((item, tag, value?)))
        .map(|(item, tag, value)| {
            let setting =
                MenuSetting::new(item, i64::from(value), MenuSettingOrigin::SettingsRecord);
            let listed = item != MenuItem::AutoBracketingIncrement || exposure_bracketing;
            match name(tag, value, body).filter(|_| listed) {
                Some(name) => setting.with_value_name(name),
                None => setting,
            }
        })
        .collect();
    MenuSettings::from_sorted(settings)
}

/// The records of `record`, after its head: `None` when the head is not
/// the one every measured file holds, or when the count it gives runs past
/// `record`'s end.
fn records(record: &[u8], order: ByteOrder) -> Option<&[u8]> {
    let head = record.get(..HEAD_LEN)?;
    if head.get(0..4)? != VERSION || head.get(8..12)? != VERSION {
        return None;
    }
    let &[c0, c1, c2, c3] = head.get(COUNT_AT..COUNT_AT + 4)? else {
        return None;
    };
    let count = usize::try_from(order.u32([c0, c1, c2, c3])).ok()?;
    let end = count.checked_mul(RECORD_LEN)?.checked_add(HEAD_LEN)?;
    record.get(HEAD_LEN..end)
}

/// The bit of the body whose Model is `model`, or [`OTHER`].
fn body(model: Option<&str>) -> u16 {
    model
        .and_then(|model| BODIES.iter().find(|&&(named, _)| named == model))
        .map_or(OTHER, |&(_, bit)| bit)
}

/// The setting `tag` holds on `body`, if the pages name one.
fn item(tag: u16, body: u16) -> Option<MenuItem> {
    let start = TAGS.partition_point(|row| row.tag < tag);
    TAGS.get(start..)?
        .iter()
        .take_while(|row| row.tag == tag)
        .find(|row| row.bodies & body != 0)
        .map(|row| row.item)
}

/// The name of `code` in `tag` on `body`, if the pages give one.
fn name(tag: u16, code: u32, body: u16) -> Option<&'static str> {
    let start = NAMES.partition_point(|row| (row.tag, row.code) < (tag, code));
    NAMES
        .get(start..)?
        .iter()
        .take_while(|row| (row.tag, row.code) == (tag, code))
        .find(|row| row.bodies & body != 0)
        .map(|row| row.name)
}

/// The setting each tag holds, on the bodies it holds it on, sorted by
/// tag: the settings page's rows (section 3).
const TAGS: &[Tag] = &[
    Tag::new(0x0001, MenuItem::MaximumSensitivity, ALL),
    Tag::new(0x0002, MenuItem::MaximumSensitivityWithFlash, ALL),
    Tag::new(0x0003, MenuItem::MinimumShutterSpeed, ALL),
    Tag::new(0x000B, MenuItem::PhotoFlickerReduction, ALL),
    Tag::new(0x000C, MenuItem::FlickerReductionIndicator, ALL),
    Tag::new(0x000D, MenuItem::VideoMaximumSensitivity, ALL),
    Tag::new(0x000E, MenuItem::VideoAutoIsoControlModeM, ALL),
    Tag::new(0x001D, MenuItem::AfCPrioritySelection, ALL),
    Tag::new(0x001E, MenuItem::AfSPrioritySelection, ALL),
    Tag::new(0x0020, MenuItem::FocusPointsUsed, ALL),
    Tag::new(0x0022, MenuItem::AfActivation, ALL),
    Tag::new(0x0023, MenuItem::FocusPointWrapAround, ALL),
    Tag::new(0x0025, MenuItem::ManualFocusModePointDisplay, ALL),
    Tag::new(0x0026, MenuItem::BuiltInAfAssistIlluminator, ALL),
    Tag::new(0x0027, MenuItem::ManualFocusRingInAfMode, ALL),
    Tag::new(0x0029, MenuItem::IsoSensitivityStepValue, ALL),
    Tag::new(0x002A, MenuItem::EvStepsForExposureCntrl, ALL),
    Tag::new(0x002B, MenuItem::EasyExposureCompensation, ALL),
    Tag::new(0x002C, MenuItem::MatrixMeteringFaceDetection, ALL),
    Tag::new(0x002D, MenuItem::CenterWeightedArea, ALL),
    Tag::new(0x002F, MenuItem::FineTuneMatrixMetering, ALL),
    Tag::new(0x0030, MenuItem::FineTuneCenterWeightedMetering, ALL),
    Tag::new(0x0031, MenuItem::FineTuneSpotMetering, ALL),
    Tag::new(0x0032, MenuItem::FineTuneHighlightWeightedMetering, ALL),
    Tag::new(0x0033, MenuItem::ShutterReleaseButtonAeL, ALL),
    Tag::new(0x0034, MenuItem::StandbyTimer, ALL),
    Tag::new(0x0035, MenuItem::SelfTimerDelay, ALL),
    Tag::new(0x0036, MenuItem::SelfTimerNumberOfShots, ALL),
    Tag::new(0x0037, MenuItem::SelfTimerIntervalBetweenShots, ALL),
    Tag::new(0x0038, MenuItem::PowerOffDelayPlayback, ALL),
    Tag::new(0x0039, MenuItem::PowerOffDelayMenus, ALL),
    Tag::new(0x003A, MenuItem::MonitorOffDelayInformationDisplay, ALL),
    Tag::new(0x003B, MenuItem::PowerOffDelayPictureReview, ALL),
    Tag::new(0x003C, MenuItem::MonitorOffDelayLiveView, ALL),
    Tag::new(
        0x003E,
        MenuItem::ContinuousLowSpeed,
        D7500 | D780 | D850 | Z30 | Z5 | Z50 | Z6 | Z6II | Z7 | Z7II | ZFC,
    ),
    Tag::new(0x003F, MenuItem::MaximumShotsPerBurst, ALL),
    Tag::new(0x0040, MenuItem::ExposureDelayMode, ALL),
    Tag::new(0x0041, MenuItem::ElectronicFrontCurtainShutter, ALL),
    Tag::new(0x0042, MenuItem::FileNumberSequence, ALL),
    Tag::new(0x0043, MenuItem::FramingGridDisplay, ALL),
    Tag::new(0x0045, MenuItem::LcdIllumination, ALL),
    Tag::new(0x0046, MenuItem::OpticalVr, ALL),
    Tag::new(0x0047, MenuItem::FlashSyncSpeed, ALL),
    Tag::new(0x0048, MenuItem::FlashShutterSpeed, ALL),
    Tag::new(0x0049, MenuItem::ExposureCompForFlash, ALL),
    Tag::new(0x004A, MenuItem::AutoFlashIsoSensitivityControl, ALL),
    Tag::new(0x0051, MenuItem::BktButton, ALL),
    Tag::new(0x0052, MenuItem::VideoRecordButton, ALL),
    Tag::new(0x0053, MenuItem::OkButton, ALL),
    Tag::new(0x0054, MenuItem::PlaybackOkButton, ALL),
    Tag::new(0x0056, MenuItem::MultiSelectorCenterLiveView, ALL),
    Tag::new(0x005A, MenuItem::ChangeMainSubAutofocusSetting, ALL),
    Tag::new(0x005B, MenuItem::CommandDialsMenusAndPlayback, ALL),
    Tag::new(0x005C, MenuItem::FrameAdvance, ALL),
    Tag::new(0x005D, MenuItem::ReleaseButtonToUseDial, ALL),
    Tag::new(0x005E, MenuItem::ReverseIndicators, ALL),
    Tag::new(0x0062, MenuItem::VideoShutterReleaseButton, ALL),
    Tag::new(0x0063, MenuItem::Language, ALL),
    Tag::new(0x006C, MenuItem::InformationDisplay, ALL),
    Tag::new(0x0074, MenuItem::FlickAdvanceDirection, ALL),
    Tag::new(0x0075, MenuItem::HdmiOutputResolution, ALL),
    Tag::new(0x0077, MenuItem::HdmiOutputRange, ALL),
    Tag::new(0x0080, MenuItem::RemoteFnButton, ALL),
    Tag::new(0x008B, MenuItem::ReverseShutterSpeedAperture, ALL),
    Tag::new(0x008D, MenuItem::FocusPeakingHighlightColor, ALL),
    Tag::new(0x008E, MenuItem::DisplayOnDuringBurst, ALL),
    Tag::new(0x008F, MenuItem::ShutterSpeedLock, ALL),
    Tag::new(0x0090, MenuItem::ApertureLock, ALL),
    Tag::new(0x0091, MenuItem::HighlightDisplayThreshold, ALL),
    Tag::new(0x0092, MenuItem::ExternalRecCntrlHdmi, ALL),
    Tag::new(0x0093, MenuItem::BlockedShotAfResponse, ALL),
    Tag::new(0x0094, MenuItem::SubjectMotion, ALL),
    Tag::new(0x0095, MenuItem::ThreeDTrackingFaceDetection, ALL),
    Tag::new(0x0097, MenuItem::StorePointsByOrientation, ALL),
    Tag::new(0x0099, MenuItem::DynamicAreaAfAssist, ALL),
    Tag::new(0x009A, MenuItem::ExpFlashCompStepValue, ALL),
    Tag::new(0x009B, MenuItem::SyncReleaseModeOptions, ALL),
    Tag::new(0x009C, MenuItem::ModelingFlash, ALL),
    Tag::new(0x009D, MenuItem::AutoBracketingModeM, ALL),
    Tag::new(0x009E, MenuItem::PreviewButton, ALL),
    Tag::new(0x00A0, MenuItem::Fn1Button, ALL),
    Tag::new(0x00A2, MenuItem::Fn2Button, ALL),
    Tag::new(0x00A3, MenuItem::AfOnButton, ALL),
    Tag::new(0x00A4, MenuItem::SubSelector, ALL),
    Tag::new(0x00A5, MenuItem::SubSelectorCenter, ALL),
    Tag::new(0x00A7, MenuItem::LensFnButton, ALL),
    Tag::new(0x00A8, MenuItem::CommandDialsApertureSetting, ALL),
    Tag::new(0x00A9, MenuItem::MultiSelector, ALL),
    Tag::new(0x00AA, MenuItem::LiveViewButtonOptions, ALL),
    Tag::new(0x00B1, MenuItem::VideoPreviewButton, D6),
    Tag::new(0x00B1, MenuItem::VideoFn1Button, Z_LIST),
    Tag::new(0x00B3, MenuItem::VideoFn1Button, D6),
    Tag::new(0x00B3, MenuItem::VideoFn2Button, Z_LIST),
    Tag::new(0x00B5, MenuItem::VideoFn2Button, D6 | D850),
    Tag::new(0x00B6, MenuItem::VideoSubSelectorCenter, ALL),
    Tag::new(0x00D4, MenuItem::ShootingMenuBank, ALL),
    Tag::new(0x00D5, MenuItem::CustomSettingsBank, ALL),
    Tag::new(0x00DA, MenuItem::LowLightAf, ALL),
    Tag::new(0x00DF, MenuItem::ApplySettingsToLiveView, ALL),
    Tag::new(0x00E0, MenuItem::FocusPeakingSensitivity, ALL),
    Tag::new(0x00EA, MenuItem::LensControlRing, ALL),
    Tag::new(0x00ED, MenuItem::VideoOkButton, ALL),
    Tag::new(0x00EE, MenuItem::AfSpeed, ALL),
    Tag::new(0x00EF, MenuItem::AfSpeedWhenToApply, ALL),
    Tag::new(0x00F0, MenuItem::AfTrackingSensitivity, ALL),
    Tag::new(0x00F1, MenuItem::HighlightDisplayPattern, ALL),
    Tag::new(0x00F9, MenuItem::VideoAfOnButton, ALL),
    Tag::new(0x00FB, MenuItem::RolePlayedByCardInSlot2, ALL),
    Tag::new(0x00FD, MenuItem::ExtendedShutterSpeedsM, ALL),
    Tag::new(0x0102, MenuItem::HdmiOutputDataDepth, ALL),
    Tag::new(0x0103, MenuItem::HdmiNLogHdrOutputOptions, ALL),
    Tag::new(0x0104, MenuItem::HdmiViewAssist, ALL),
    Tag::new(0x0109, MenuItem::AutoBracketingSet, ALL),
    Tag::new(0x010A, MenuItem::AutoBracketingNumberOfShots, ALL),
    Tag::new(0x010B, MenuItem::AutoBracketingIncrement, ALL),
    Tag::new(0x010C, MenuItem::AutoBracketingAmount, ALL),
    Tag::new(0x010E, MenuItem::MonitorBrightness, ALL),
    Tag::new(0x0116, MenuItem::GroupAreaAfC1, ALL),
    Tag::new(0x0117, MenuItem::AutoAreaAfStartingPoint, ALL),
    Tag::new(0x0118, MenuItem::FocusPointPersistence, ALL),
    Tag::new(0x011D, MenuItem::FocusModeRestrictions, ALL),
    Tag::new(0x011E, MenuItem::FocusPointBrightness, ALL),
    Tag::new(0x011F, MenuItem::ContinuousHighSpeed, ALL),
    Tag::new(0x0120, MenuItem::ContinuousLowSpeed, D6),
    Tag::new(0x0121, MenuItem::QuietShutterRelease, ALL),
    Tag::new(0x0128, MenuItem::RearControlPanel, ALL),
    Tag::new(0x0129, MenuItem::FlashBurstPriority, ALL),
    Tag::new(0x0134, MenuItem::VerticalFnButton, D6),
    Tag::new(0x0135, MenuItem::Fn3Button, ALL),
    Tag::new(0x0136, MenuItem::VerticalAfOnButton, D6),
    Tag::new(0x0137, MenuItem::VerticalMultiSelector, D6),
    Tag::new(0x0138, MenuItem::MeteringButton, ALL),
    Tag::new(0x0139, MenuItem::FlickUp, ALL),
    Tag::new(0x013B, MenuItem::FlickDown, ALL),
    Tag::new(0x013D, MenuItem::VideoFn3Button, ALL),
    Tag::new(0x0150, MenuItem::ShutterType, ALL),
    Tag::new(0x0151, MenuItem::LensFn2Button, ALL),
    Tag::new(0x0158, MenuItem::UsbPowerDelivery, ALL),
    Tag::new(0x0159, MenuItem::EnergySavingPhotoMode, ALL),
    Tag::new(0x015C, MenuItem::BracketingBurstOptions, ALL),
    Tag::new(0x015E, MenuItem::PrimarySlotSelection, ALL),
    Tag::new(0x015F, MenuItem::ReverseRingForFocus, ALL),
    Tag::new(0x0160, MenuItem::VerticalFnButton, Z6II | Z7II),
    Tag::new(0x0161, MenuItem::VerticalAfOnButton, Z6II | Z7II),
    Tag::new(0x0162, MenuItem::VerticalMultiSelector, Z6II | Z7II),
    Tag::new(0x0164, MenuItem::VideoVerticalFnButton, ALL),
    Tag::new(0x0165, MenuItem::VideoVerticalAfOnButton, ALL),
    Tag::new(0x016D, MenuItem::SaveFocusPosition, ALL),
    Tag::new(0x016F, MenuItem::VideoAfAreaMode, ALL),
    Tag::new(0x0170, MenuItem::PreferSubSelectorCenter, ALL),
];

/// The name of each code the pages name, on the bodies it holds for,
/// sorted by tag and code: the settings page's values (section 4) and
/// the roles page's lists (section 3).
const NAMES: &[Name] = &[
    Name::new(0x0001, 1, D6, "200"),
    Name::new(0x0001, 1, Z7_LIST, "100"),
    Name::new(0x0001, 2, D6, "250"),
    Name::new(0x0001, 2, Z7_LIST, "125"),
    Name::new(0x0001, 3, D6, "280"),
    Name::new(0x0001, 4, D6, "320"),
    Name::new(0x0001, 4, Z7_LIST, "160"),
    Name::new(0x0001, 5, D6, "400"),
    Name::new(0x0001, 5, Z7_LIST, "200"),
    Name::new(0x0001, 6, D6, "500"),
    Name::new(0x0001, 6, Z7_LIST, "250"),
    Name::new(0x0001, 7, D6, "560"),
    Name::new(0x0001, 8, D6, "640"),
    Name::new(0x0001, 8, Z7_LIST, "320"),
    Name::new(0x0001, 9, D6, "800"),
    Name::new(0x0001, 9, Z7_LIST, "400"),
    Name::new(0x0001, 10, D6, "1000"),
    Name::new(0x0001, 10, Z7_LIST, "500"),
    Name::new(0x0001, 11, D6, "1100"),
    Name::new(0x0001, 12, D6, "1250"),
    Name::new(0x0001, 12, Z7_LIST, "640"),
    Name::new(0x0001, 13, D6, "1600"),
    Name::new(0x0001, 13, Z7_LIST, "800"),
    Name::new(0x0001, 14, D6, "2000"),
    Name::new(0x0001, 14, Z7_LIST, "1000"),
    Name::new(0x0001, 15, D6, "2200"),
    Name::new(0x0001, 16, D6, "2500"),
    Name::new(0x0001, 16, Z7_LIST, "1250"),
    Name::new(0x0001, 17, D6, "3200"),
    Name::new(0x0001, 17, Z7_LIST, "1600"),
    Name::new(0x0001, 18, D6, "4000"),
    Name::new(0x0001, 18, Z7_LIST, "2000"),
    Name::new(0x0001, 19, D6, "4500"),
    Name::new(0x0001, 20, D6, "5000"),
    Name::new(0x0001, 20, Z7_LIST, "2500"),
    Name::new(0x0001, 21, D6, "6400"),
    Name::new(0x0001, 21, Z7_LIST, "3200"),
    Name::new(0x0001, 22, D6, "8000"),
    Name::new(0x0001, 22, Z7_LIST, "4000"),
    Name::new(0x0001, 23, D6, "9000"),
    Name::new(0x0001, 24, D6, "10000"),
    Name::new(0x0001, 24, Z7_LIST, "5000"),
    Name::new(0x0001, 25, D6, "12800"),
    Name::new(0x0001, 25, Z7_LIST, "6400"),
    Name::new(0x0001, 26, D6, "16000"),
    Name::new(0x0001, 26, Z7_LIST, "8000"),
    Name::new(0x0001, 27, D6, "18000"),
    Name::new(0x0001, 28, D6, "20000"),
    Name::new(0x0001, 28, Z7_LIST, "10000"),
    Name::new(0x0001, 29, D6, "25600"),
    Name::new(0x0001, 29, Z7_LIST, "12800"),
    Name::new(0x0001, 30, D6, "32000"),
    Name::new(0x0001, 30, Z7_LIST, "16000"),
    Name::new(0x0001, 31, D6, "36000"),
    Name::new(0x0001, 32, D6, "40000"),
    Name::new(0x0001, 32, Z7_LIST, "20000"),
    Name::new(0x0001, 33, D6, "51200"),
    Name::new(0x0001, 33, Z7_LIST, "25600"),
    Name::new(0x0001, 34, D6, "64000"),
    Name::new(0x0001, 35, D6, "72000"),
    Name::new(0x0001, 37, D6, "102400"),
    Name::new(0x0001, 38, D6 | Z7_LIST, "Hi 0.3"),
    Name::new(0x0001, 39, D6 | Z7_LIST, "Hi 0.5"),
    Name::new(0x0001, 40, D6 | Z7_LIST, "Hi 0.7"),
    Name::new(0x0001, 41, D6 | Z7_LIST, "Hi 1.0"),
    Name::new(0x0001, 42, D6 | Z7_LIST, "Hi 2.0"),
    Name::new(0x0001, 43, D6, "Hi 3.0"),
    Name::new(0x0001, 44, D6, "Hi 4.0"),
    Name::new(0x0001, 45, D6, "Hi 5.0"),
    Name::new(0x0002, 1, ALL, "Same as without flash"),
    Name::new(0x0002, 2, D6, "200"),
    Name::new(0x0002, 2, Z7_LIST, "100"),
    Name::new(0x0002, 3, D6, "250"),
    Name::new(0x0002, 3, Z7_LIST, "125"),
    Name::new(0x0002, 5, D6, "320"),
    Name::new(0x0002, 5, Z7_LIST, "160"),
    Name::new(0x0002, 6, D6, "400"),
    Name::new(0x0002, 6, Z7_LIST, "200"),
    Name::new(0x0002, 7, D6, "500"),
    Name::new(0x0002, 7, Z7_LIST, "250"),
    Name::new(0x0002, 9, D6, "640"),
    Name::new(0x0002, 9, Z7_LIST, "320"),
    Name::new(0x0002, 10, D6, "800"),
    Name::new(0x0002, 10, Z7_LIST, "400"),
    Name::new(0x0002, 11, D6, "1000"),
    Name::new(0x0002, 11, Z7_LIST, "500"),
    Name::new(0x0002, 13, D6, "1250"),
    Name::new(0x0002, 13, Z7_LIST, "640"),
    Name::new(0x0002, 14, D6, "1600"),
    Name::new(0x0002, 14, Z7_LIST, "800"),
    Name::new(0x0002, 15, D6, "2000"),
    Name::new(0x0002, 15, Z7_LIST, "1000"),
    Name::new(0x0002, 17, D6, "2500"),
    Name::new(0x0002, 17, Z7_LIST, "1250"),
    Name::new(0x0002, 18, D6, "3200"),
    Name::new(0x0002, 18, Z7_LIST, "1600"),
    Name::new(0x0002, 19, D6, "4000"),
    Name::new(0x0002, 19, Z7_LIST, "2000"),
    Name::new(0x0002, 21, D6, "5000"),
    Name::new(0x0002, 21, Z7_LIST, "2500"),
    Name::new(0x0002, 22, D6, "6400"),
    Name::new(0x0002, 22, Z7_LIST, "3200"),
    Name::new(0x0002, 23, D6, "8000"),
    Name::new(0x0002, 23, Z7_LIST, "4000"),
    Name::new(0x0002, 25, D6, "10000"),
    Name::new(0x0002, 25, Z7_LIST, "5000"),
    Name::new(0x0002, 26, D6, "12800"),
    Name::new(0x0002, 26, Z7_LIST, "6400"),
    Name::new(0x0002, 27, D6, "16000"),
    Name::new(0x0002, 27, Z7_LIST, "8000"),
    Name::new(0x0002, 29, D6, "20000"),
    Name::new(0x0002, 29, Z7_LIST, "10000"),
    Name::new(0x0002, 30, D6, "25600"),
    Name::new(0x0002, 30, Z7_LIST, "12800"),
    Name::new(0x0002, 31, D6, "32000"),
    Name::new(0x0002, 31, Z7_LIST, "16000"),
    Name::new(0x0002, 33, D6, "40000"),
    Name::new(0x0002, 33, Z7_LIST, "20000"),
    Name::new(0x0002, 34, D6, "51200"),
    Name::new(0x0002, 34, Z7_LIST, "25600"),
    Name::new(0x0002, 35, D6, "64000"),
    Name::new(0x0002, 36, D6, "72000"),
    Name::new(0x0002, 38, D6, "102400"),
    Name::new(0x0002, 39, D6 | Z7_LIST, "Hi 0.3"),
    Name::new(0x0002, 40, D6 | Z7_LIST, "Hi 0.5"),
    Name::new(0x0002, 41, D6 | Z7_LIST, "Hi 0.7"),
    Name::new(0x0002, 42, D6 | Z7_LIST, "Hi 1.0"),
    Name::new(0x0002, 43, D6 | Z7_LIST, "Hi 2.0"),
    Name::new(0x0002, 44, D6, "Hi 3.0"),
    Name::new(0x0002, 45, D6, "Hi 4.0"),
    Name::new(0x0002, 46, D6, "Hi 5.0"),
    Name::new(0x0003, 3, ALL, "Auto"),
    Name::new(0x0003, 6, ALL, "1/4000 s"),
    Name::new(0x0003, 7, ALL, "1/3200 s"),
    Name::new(0x0003, 8, ALL, "1/2500 s"),
    Name::new(0x0003, 9, ALL, "1/2000 s"),
    Name::new(0x0003, 10, ALL, "1/1600 s"),
    Name::new(0x0003, 11, ALL, "1/1250 s"),
    Name::new(0x0003, 12, ALL, "1/1000 s"),
    Name::new(0x0003, 13, ALL, "1/800 s"),
    Name::new(0x0003, 14, ALL, "1/640 s"),
    Name::new(0x0003, 15, ALL, "1/500 s"),
    Name::new(0x0003, 16, ALL, "1/400 s"),
    Name::new(0x0003, 17, ALL, "1/320 s"),
    Name::new(0x0003, 18, ALL, "1/250 s"),
    Name::new(0x0003, 19, ALL, "1/200 s"),
    Name::new(0x0003, 20, ALL, "1/160 s"),
    Name::new(0x0003, 21, ALL, "1/125 s"),
    Name::new(0x0003, 22, ALL, "1/100 s"),
    Name::new(0x0003, 23, ALL, "1/80 s"),
    Name::new(0x0003, 24, ALL, "1/60 s"),
    Name::new(0x0003, 25, ALL, "1/50 s"),
    Name::new(0x0003, 26, ALL, "1/40 s"),
    Name::new(0x0003, 27, ALL, "1/30 s"),
    Name::new(0x0003, 28, ALL, "1/25 s"),
    Name::new(0x0003, 29, ALL, "1/20 s"),
    Name::new(0x0003, 30, ALL, "1/15 s"),
    Name::new(0x0003, 31, ALL, "1/13 s"),
    Name::new(0x0003, 32, ALL, "1/10 s"),
    Name::new(0x0003, 33, ALL, "1/8 s"),
    Name::new(0x0003, 34, ALL, "1/6 s"),
    Name::new(0x0003, 35, ALL, "1/5 s"),
    Name::new(0x0003, 36, ALL, "1/4 s"),
    Name::new(0x0003, 37, ALL, "1/3 s"),
    Name::new(0x0003, 38, ALL, "1/2.5 s"),
    Name::new(0x0003, 39, ALL, "1/2 s"),
    Name::new(0x0003, 40, ALL, "1/1.6 s"),
    Name::new(0x0003, 41, ALL, "1/1.3 s"),
    Name::new(0x0003, 42, ALL, "1 s"),
    Name::new(0x0003, 43, ALL, "1.3 s"),
    Name::new(0x0003, 44, ALL, "1.6 s"),
    Name::new(0x0003, 45, ALL, "2 s"),
    Name::new(0x0003, 46, ALL, "2.5 s"),
    Name::new(0x0003, 47, ALL, "3 s"),
    Name::new(0x0003, 48, ALL, "4 s"),
    Name::new(0x0003, 49, ALL, "5 s"),
    Name::new(0x0003, 50, ALL, "6 s"),
    Name::new(0x0003, 51, ALL, "8 s"),
    Name::new(0x0003, 52, ALL, "10 s"),
    Name::new(0x0003, 53, ALL, "13 s"),
    Name::new(0x0003, 54, ALL, "15 s"),
    Name::new(0x0003, 55, ALL, "20 s"),
    Name::new(0x0003, 56, ALL, "25 s"),
    Name::new(0x0003, 57, ALL, "30 s"),
    Name::new(0x000B, 1, ALL, "ON"),
    Name::new(0x000B, 2, ALL, "OFF"),
    Name::new(0x000C, 1, ALL, "On"),
    Name::new(0x000D, 1, ALL, "200"),
    Name::new(0x000D, 2, ALL, "250"),
    Name::new(0x000D, 3, D6, "280"),
    Name::new(0x000D, 4, ALL, "320"),
    Name::new(0x000D, 5, ALL, "400"),
    Name::new(0x000D, 6, ALL, "500"),
    Name::new(0x000D, 7, D6, "560"),
    Name::new(0x000D, 8, ALL, "640"),
    Name::new(0x000D, 9, ALL, "800"),
    Name::new(0x000D, 10, ALL, "1000"),
    Name::new(0x000D, 11, D6, "1100"),
    Name::new(0x000D, 12, ALL, "1250"),
    Name::new(0x000D, 13, ALL, "1600"),
    Name::new(0x000D, 14, ALL, "2000"),
    Name::new(0x000D, 15, D6, "2200"),
    Name::new(0x000D, 16, ALL, "2500"),
    Name::new(0x000D, 17, ALL, "3200"),
    Name::new(0x000D, 18, ALL, "4000"),
    Name::new(0x000D, 19, D6, "4500"),
    Name::new(0x000D, 20, ALL, "5000"),
    Name::new(0x000D, 21, ALL, "6400"),
    Name::new(0x000D, 22, ALL, "8000"),
    Name::new(0x000D, 23, D6, "9000"),
    Name::new(0x000D, 24, ALL, "10000"),
    Name::new(0x000D, 25, ALL, "12800"),
    Name::new(0x000D, 26, ALL, "16000"),
    Name::new(0x000D, 27, D6, "18000"),
    Name::new(0x000D, 28, ALL, "20000"),
    Name::new(0x000D, 29, ALL, "25600"),
    Name::new(0x000D, 30, D6, "32000"),
    Name::new(0x000D, 31, D6, "36000"),
    Name::new(0x000D, 32, D6, "40000"),
    Name::new(0x000D, 33, D6, "51200"),
    Name::new(0x000D, 34, D6, "64000"),
    Name::new(0x000D, 34, Z7_LIST, "Hi 0.3"),
    Name::new(0x000D, 35, D6, "72000"),
    Name::new(0x000D, 35, Z7_LIST, "Hi 0.5"),
    Name::new(0x000D, 36, Z7_LIST, "Hi 0.7"),
    Name::new(0x000D, 37, D6, "102400"),
    Name::new(0x000D, 37, Z7_LIST, "Hi 1.0"),
    Name::new(0x000D, 38, D6, "Hi 0.3"),
    Name::new(0x000D, 38, Z7_LIST, "Hi 2.0"),
    Name::new(0x000D, 39, D6, "Hi 0.5"),
    Name::new(0x000D, 40, D6, "Hi 0.7"),
    Name::new(0x000D, 41, D6, "Hi 1.0"),
    Name::new(0x000D, 42, D6, "Hi 2.0"),
    Name::new(0x000D, 43, D6, "Hi 3.0"),
    Name::new(0x000D, 44, D6, "Hi 4.0"),
    Name::new(0x000D, 45, D6, "Hi 5.0"),
    Name::new(0x000E, 1, ALL, "ON"),
    Name::new(0x000E, 2, ALL, "OFF"),
    Name::new(0x001D, 1, ALL, "Release"),
    Name::new(0x001D, 2, D6, "Release + focus"),
    Name::new(0x001D, 2, Z_LIST, "Focus"),
    Name::new(0x001D, 3, D6, "Focus + release"),
    Name::new(0x001D, 4, D6, "Focus"),
    Name::new(0x001E, 1, ALL, "Release"),
    Name::new(0x001E, 2, ALL, "Focus"),
    Name::new(0x0020, 1, D6, "105 points"),
    Name::new(0x0020, 1, Z_LIST, "All points"),
    Name::new(0x0020, 2, D6, "27 points"),
    Name::new(0x0020, 2, Z_LIST, "Alternating points"),
    Name::new(0x0020, 3, D6, "15 points"),
    Name::new(0x0022, 1, ALL, "Shutter/AF-ON"),
    Name::new(0x0022, 2, ALL, "AF-ON only"),
    Name::new(0x0023, 1, ALL, "ON"),
    Name::new(0x0023, 2, ALL, "OFF"),
    Name::new(0x0025, 1, ALL, "ON"),
    Name::new(0x0025, 2, ALL, "OFF"),
    Name::new(0x0026, 1, ALL, "ON"),
    Name::new(0x0026, 2, ALL, "OFF"),
    Name::new(0x0027, 1, ALL, "ON"),
    Name::new(0x0027, 2, ALL, "OFF"),
    Name::new(0x0029, 1, ALL, "1/3 step"),
    Name::new(0x0029, 3, ALL, "1 EV"),
    Name::new(0x002A, 1, ALL, "1/3 step"),
    Name::new(0x002B, 1, ALL, "On (Auto reset)"),
    Name::new(0x002B, 2, ALL, "On"),
    Name::new(0x002B, 3, ALL, "Off"),
    Name::new(0x002C, 1, ALL, "ON"),
    Name::new(0x002C, 2, ALL, "OFF"),
    Name::new(0x002D, 1, D6, "Small"),
    Name::new(0x002D, 1, Z_LIST, "Standard"),
    Name::new(0x002D, 2, D6, "Standard"),
    Name::new(0x002D, 2, Z_LIST, "Average"),
    Name::new(0x002D, 5, D6, "Average"),
    Name::new(0x0033, 1, ALL, "On (half press)"),
    Name::new(0x0033, 2, ALL, "On (burst mode)"),
    Name::new(0x0033, 3, ALL, "Off"),
    Name::new(0x0034, 1, Z_LIST, "10 s"),
    Name::new(0x0034, 2, D6, "6 s"),
    Name::new(0x0034, 3, D6, "10 s"),
    Name::new(0x0034, 3, Z_LIST, "30 s"),
    Name::new(0x0034, 4, D6, "30 s"),
    Name::new(0x0034, 9, D6, "No limit"),
    Name::new(0x0035, 3, ALL, "10 s"),
    Name::new(0x0037, 1, ALL, "0.5 s"),
    Name::new(0x0038, 2, ALL, "10 s"),
    Name::new(0x0039, 4, ALL, "1 min"),
    Name::new(0x003A, 1, ALL, "4 s"),
    Name::new(0x003A, 2, ALL, "10 s"),
    Name::new(0x003B, 2, ALL, "4 s"),
    Name::new(0x003C, 2, ALL, "10 min"),
    Name::new(0x0040, 1, ALL, "3 s"),
    Name::new(0x0040, 2, ALL, "2 s"),
    Name::new(0x0040, 3, ALL, "1 s"),
    Name::new(0x0040, 6, ALL, "Off"),
    Name::new(0x0041, 1, ALL, "Enable"),
    Name::new(0x0041, 2, ALL, "Disable"),
    Name::new(0x0042, 1, ALL, "On"),
    Name::new(0x0042, 2, ALL, "Off"),
    Name::new(0x0043, 1, ALL, "On"),
    Name::new(0x0043, 2, ALL, "Off"),
    Name::new(0x0045, 1, ALL, "ON"),
    Name::new(0x0045, 2, ALL, "OFF"),
    Name::new(0x0046, 1, ALL, "On"),
    Name::new(0x0046, 2, ALL, "Off"),
    Name::new(0x0047, 1, D6, "1/250 s (Auto FP)"),
    Name::new(0x0047, 1, Z_LIST, "1/200 s (Auto FP)"),
    Name::new(0x0047, 2, D6, "1/250 s"),
    Name::new(0x0047, 2, Z_LIST, "1/200 s"),
    Name::new(0x0047, 3, D6, "1/200 s"),
    Name::new(0x0047, 3, Z_LIST, "1/160 s"),
    Name::new(0x0047, 4, D6, "1/160 s"),
    Name::new(0x0047, 4, Z_LIST, "1/125 s"),
    Name::new(0x0047, 5, D6, "1/125 s"),
    Name::new(0x0047, 5, Z_LIST, "1/100 s"),
    Name::new(0x0047, 6, D6, "1/100 s"),
    Name::new(0x0047, 6, Z_LIST, "1/80 s"),
    Name::new(0x0047, 7, D6, "1/80 s"),
    Name::new(0x0047, 7, Z_LIST, "1/60 s"),
    Name::new(0x0047, 8, D6, "1/60 s"),
    Name::new(0x0048, 1, ALL, "1/60 s"),
    Name::new(0x0049, 1, ALL, "Entire frame"),
    Name::new(0x0049, 2, ALL, "Background only"),
    Name::new(0x004A, 1, ALL, "Subject and background"),
    Name::new(0x004A, 2, ALL, "Subject only"),
    Name::new(0x0051, 1, D6 | D7500 | D780 | D850, "Auto bracketing"),
    Name::new(0x0051, 2, D6 | D7500 | D780 | D850, "Multiple exposure"),
    Name::new(
        0x0051,
        3,
        D6 | D7500 | D780 | D850,
        "HDR (high dynamic range)",
    ),
    Name::new(0x0051, 4, D6 | D7500 | D780 | D850, "None"),
    Name::new(0x0052, 1, D6, "Voice memo"),
    Name::new(
        0x0052,
        1,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "AE lock (hold)",
    ),
    Name::new(0x0052, 2, D6, "Shooting menu bank"),
    Name::new(
        0x0052,
        2,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "AE lock (Reset on release)",
    ),
    Name::new(0x0052, 3, D6, "Shooting mode"),
    Name::new(0x0052, 3, Z5 | Z6 | Z6II | Z7 | Z7II | ZFC, "Preview"),
    Name::new(0x0052, 4, D6, "Focus mode/AF-area mode"),
    Name::new(0x0052, 4, Z5 | Z6 | Z6II | Z7 | Z7II | ZFC, "+ RAW"),
    Name::new(0x0052, 5, D6, "Choose image area"),
    Name::new(0x0052, 5, Z6II | Z7II | ZFC, "Live view info display off"),
    Name::new(0x0052, 6, D6, "Shutter spd & aperture lock"),
    Name::new(0x0052, 6, Z5 | Z6 | Z6II | Z7 | Z7II | ZFC, "Framing grid"),
    Name::new(0x0052, 7, D6, "None"),
    Name::new(0x0052, 10, Z5 | Z6 | Z6II | Z7 | Z7II | ZFC, "MY MENU"),
    Name::new(
        0x0052,
        11,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Access top item in MY MENU",
    ),
    Name::new(
        0x0052,
        12,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Choose image area",
    ),
    Name::new(
        0x0052,
        13,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Image quality/size",
    ),
    Name::new(
        0x0052,
        14,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "White balance",
    ),
    Name::new(
        0x0052,
        15,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Set Picture Control",
    ),
    Name::new(
        0x0052,
        16,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Active D-Lighting",
    ),
    Name::new(0x0052, 17, Z5 | Z6 | Z6II | Z7 | Z7II | ZFC, "Metering"),
    Name::new(
        0x0052,
        18,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Flash mode/compensation",
    ),
    Name::new(
        0x0052,
        19,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Focus mode/AF-area mode",
    ),
    Name::new(
        0x0052,
        20,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Auto bracketing",
    ),
    Name::new(
        0x0052,
        21,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Multiple exposure",
    ),
    Name::new(
        0x0052,
        22,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "HDR (high dynamic range)",
    ),
    Name::new(
        0x0052,
        23,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Exposure delay mode",
    ),
    Name::new(
        0x0052,
        24,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Shutter spd & aperture lock",
    ),
    Name::new(
        0x0052,
        25,
        Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Choose non-CPU lens number",
    ),
    Name::new(0x0052, 26, Z5 | Z6 | Z6II | Z7 | Z7II | ZFC, "None"),
    Name::new(0x0053, 1, NAMED, "Select center focus point"),
    Name::new(
        0x0053,
        2,
        D6,
        "Preset focus point > Press to recall focus point",
    ),
    Name::new(
        0x0053,
        3,
        D6,
        "Preset focus point > Hold to recall focus point",
    ),
    Name::new(0x0053, 4, D6, "None"),
    Name::new(0x0053, 5, Z_LIST, "None"),
    Name::new(0x0054, 1, D6, "Filtered playback"),
    Name::new(0x0054, 1, Z_LIST, "Thumbnail on/off"),
    Name::new(0x0054, 2, NAMED, "View histograms"),
    Name::new(
        0x0054,
        6,
        D6 | Z5 | Z50 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Choose slot and folder",
    ),
    Name::new(
        0x0056,
        1,
        D6 | D7500 | D780 | D850,
        "Select center focus point",
    ),
    Name::new(
        0x0056,
        2,
        D7500 | D850,
        "Zoom on/off > Low magnification (50%)",
    ),
    Name::new(0x0056, 3, D7500 | D850, "Zoom on/off > 1:1 (100%)"),
    Name::new(
        0x0056,
        4,
        D7500 | D850,
        "Zoom on/off > High magnification (200%)",
    ),
    Name::new(0x0056, 5, D6 | D7500 | D780 | D850, "None"),
    Name::new(0x005A, 1, ALL, "On"),
    Name::new(0x005A, 2, ALL, "Off"),
    Name::new(0x005B, 1, ALL, "On"),
    Name::new(0x005B, 2, ALL, "On (picture review excluded)"),
    Name::new(0x005B, 3, ALL, "Off"),
    Name::new(0x005C, 1, ALL, "10 frames"),
    Name::new(0x005C, 2, ALL, "50 frames"),
    Name::new(0x005C, 3, ALL, "Rating"),
    Name::new(0x005C, 4, ALL, "Protect"),
    Name::new(0x005C, 5, ALL, "Photos only"),
    Name::new(0x005C, 6, ALL, "Videos only"),
    Name::new(0x005C, 7, ALL, "Folder"),
    Name::new(0x005D, 1, ALL, "ON"),
    Name::new(0x005D, 2, ALL, "OFF"),
    Name::new(0x0062, 1, ALL, "Take photos"),
    Name::new(0x0062, 2, ALL, "Record videos"),
    Name::new(0x006C, 1, D6, "Auto"),
    Name::new(0x006C, 1, Z_LIST, "Dark on light"),
    Name::new(0x006C, 2, D6, "Manual > Dark on light"),
    Name::new(0x006C, 2, Z_LIST, "Light on dark"),
    Name::new(0x0074, 1, ALL, "Left←Right"),
    Name::new(0x0074, 2, ALL, "Left→Right"),
    Name::new(0x0075, 1, ALL, "Auto"),
    Name::new(0x0075, 2, ALL, "2160p (progressive)"),
    Name::new(0x0075, 3, ALL, "1080p (progressive)"),
    Name::new(0x0075, 4, ALL, "1080i (interlaced)"),
    Name::new(0x0075, 5, ALL, "720p (progressive)"),
    Name::new(0x0077, 1, ALL, "Auto"),
    Name::new(0x0077, 2, ALL, "Limited range"),
    Name::new(0x0077, 3, ALL, "Full range"),
    Name::new(0x0080, 1, D6 | Z5 | Z6II | Z7II, "AF-ON"),
    Name::new(0x0080, 2, D6 | Z5 | Z6II | Z7II, "AF lock only"),
    Name::new(
        0x0080,
        3,
        D6 | Z5 | Z6II | Z7II,
        "AE lock (Reset on release)",
    ),
    Name::new(0x0080, 4, D6 | Z5 | Z6II | Z7II, "AE lock only"),
    Name::new(0x0080, 5, D6 | Z5 | Z6II | Z7II, "AE/AF lock"),
    Name::new(0x0080, 6, D6 | Z5 | Z6II | Z7II, "FV lock"),
    Name::new(0x0080, 7, D6 | Z5 | Z6II | Z7II, "Flash disable/enable"),
    Name::new(0x0080, 8, D6 | Z5 | Z6II | Z7II, "Preview"),
    Name::new(0x0080, 9, D6 | Z5 | Z6II | Z7II, "+ RAW"),
    Name::new(0x0080, 10, Z5 | Z6II | Z7II, "None"),
    Name::new(0x0080, 11, D6, "Recall shooting functions"),
    Name::new(0x0080, 11, Z6II | Z7II, "Live view info display off"),
    Name::new(0x0080, 12, D6, "None"),
    Name::new(0x008D, 1, ALL, "Red"),
    Name::new(0x008D, 2, ALL, "Yellow"),
    Name::new(0x008D, 3, ALL, "Blue"),
    Name::new(0x008D, 4, ALL, "White"),
    Name::new(0x008E, 1, ALL, "ON"),
    Name::new(0x008E, 2, ALL, "OFF"),
    Name::new(0x008F, 1, ALL, "ON"),
    Name::new(0x008F, 2, ALL, "OFF"),
    Name::new(0x0090, 1, ALL, "ON"),
    Name::new(0x0090, 2, ALL, "OFF"),
    Name::new(0x0091, 1, ALL, "255"),
    Name::new(0x0091, 2, ALL, "248"),
    Name::new(0x0092, 1, ALL, "ON"),
    Name::new(0x0092, 2, ALL, "OFF"),
    Name::new(0x0093, 1, ALL, "1 (Quick)"),
    Name::new(0x0093, 2, ALL, "2"),
    Name::new(0x0093, 3, ALL, "3"),
    Name::new(0x0093, 4, ALL, "4"),
    Name::new(0x0093, 5, ALL, "5 (Delayed)"),
    Name::new(0x0094, 1, ALL, "Erratic"),
    Name::new(0x0094, 2, ALL, "Steady"),
    Name::new(0x0095, 1, ALL, "On"),
    Name::new(0x0095, 2, ALL, "Off"),
    Name::new(0x0097, 1, ALL, "Focus point"),
    Name::new(0x0097, 2, D6, "Focus point and AF-area mode"),
    Name::new(0x0097, 2, Z_LIST, "Off"),
    Name::new(0x0097, 3, D6, "Off"),
    Name::new(0x0099, 1, ALL, "ON"),
    Name::new(0x0099, 2, ALL, "OFF"),
    Name::new(0x009A, 1, ALL, "1/3 step"),
    Name::new(0x009B, 1, ALL, "Sync"),
    Name::new(0x009C, 1, ALL, "ON"),
    Name::new(0x009C, 2, ALL, "Off"),
    Name::new(0x009D, 1, ALL, "Flash/speed"),
    Name::new(0x009D, 2, ALL, "Flash/speed/aperture"),
    Name::new(0x009D, 3, ALL, "Flash/aperture"),
    Name::new(0x009D, 4, ALL, "Flash only"),
    Name::new(
        0x009E,
        1,
        D6,
        "Preset focus point > Press to recall focus point",
    ),
    Name::new(
        0x009E,
        2,
        D6,
        "Preset focus point > Hold to recall focus point",
    ),
    Name::new(0x009E, 3, D6, "AF-area mode > Single-point AF"),
    Name::new(0x009E, 4, D6, "AF-area mode > Dynamic-area AF (9 points)"),
    Name::new(0x009E, 5, D6, "AF-area mode > Dynamic-area AF (25 points)"),
    Name::new(0x009E, 6, D6, "AF-area mode > Dynamic-area AF (49 points)"),
    Name::new(0x009E, 7, D6, "AF-area mode > Dynamic-area AF (105 points)"),
    Name::new(0x009E, 8, D6, "AF-area mode > 3D-tracking"),
    Name::new(0x009E, 9, D6, "AF-area mode > Group-area AF"),
    Name::new(0x009E, 10, D6, "AF-area mode > Group-area AF (C1)"),
    Name::new(0x009E, 11, D6, "AF-area mode > Group-area AF (C2)"),
    Name::new(0x009E, 12, D6, "AF-area mode > Auto-area AF"),
    Name::new(0x009E, 13, D6, "AF-area mode + AF-ON > Single-point AF"),
    Name::new(
        0x009E,
        14,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (9 points)",
    ),
    Name::new(
        0x009E,
        15,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (25 points)",
    ),
    Name::new(
        0x009E,
        16,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (49 points)",
    ),
    Name::new(
        0x009E,
        17,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (105 points)",
    ),
    Name::new(0x009E, 18, D6, "AF-area mode + AF-ON > 3D-tracking"),
    Name::new(0x009E, 19, D6, "AF-area mode + AF-ON > Group-area AF"),
    Name::new(0x009E, 20, D6, "AF-area mode + AF-ON > Group-area AF (C1)"),
    Name::new(0x009E, 21, D6, "AF-area mode + AF-ON > Group-area AF (C2)"),
    Name::new(0x009E, 22, D6, "AF-area mode + AF-ON > Auto-area AF"),
    Name::new(0x009E, 23, D6, "AF-ON"),
    Name::new(0x009E, 24, D6, "AF lock only"),
    Name::new(0x009E, 25, D6, "AE lock (hold)"),
    Name::new(0x009E, 26, D6, "AE/AWB lock (hold)"),
    Name::new(0x009E, 27, D6, "AE lock (Reset on release)"),
    Name::new(0x009E, 28, D6, "AE lock only"),
    Name::new(0x009E, 29, D6, "AE/AF lock"),
    Name::new(0x009E, 30, D6, "FV lock"),
    Name::new(0x009E, 31, D6, "Flash disable/enable"),
    Name::new(0x009E, 32, D6, "Preview"),
    Name::new(0x009E, 33, D6, "Recall shooting functions"),
    Name::new(0x009E, 34, D6, "Bracketing burst"),
    Name::new(0x009E, 35, D6, "Sync. release selection"),
    Name::new(0x009E, 36, D6, "Sync. release selection"),
    Name::new(0x009E, 39, D6, "+ RAW"),
    Name::new(0x009E, 40, D6, "Framing grid"),
    Name::new(0x009E, 41, D6, "Virtual horizon"),
    Name::new(0x009E, 42, D6, "Voice memo"),
    Name::new(0x009E, 43, D6, "Wired LAN/WT"),
    Name::new(0x009E, 44, D6, "MY MENU"),
    Name::new(0x009E, 45, D6, "Access top item in MY MENU"),
    Name::new(0x009E, 46, D6, "Playback"),
    Name::new(0x009E, 47, D6, "Filtered playback"),
    Name::new(0x009E, 48, D6, "Shooting menu bank"),
    Name::new(0x009E, 49, D6, "Focus mode/AF-area mode"),
    Name::new(0x009E, 50, D6, "Choose image area"),
    Name::new(0x009E, 51, D6, "Active D-Lighting"),
    Name::new(0x009E, 52, D6, "Exposure delay mode"),
    Name::new(0x009E, 53, D6, "Shutter spd & aperture lock"),
    Name::new(0x009E, 54, D6, "1 step spd/aperture"),
    Name::new(0x009E, 55, D6, "Choose non-CPU lens number"),
    Name::new(0x009E, 56, D6, "None"),
    Name::new(
        0x00A0,
        1,
        D6,
        "Preset focus point > Press to recall focus point",
    ),
    Name::new(0x00A0, 1, Z5 | Z6II | Z7II, "AF-ON"),
    Name::new(
        0x00A0,
        2,
        D6,
        "Preset focus point > Hold to recall focus point",
    ),
    Name::new(0x00A0, 2, Z5 | Z6 | Z6II | Z7II, "AF lock only"),
    Name::new(0x00A0, 3, D6, "AF-area mode > Single-point AF"),
    Name::new(0x00A0, 3, Z5 | Z6 | Z6II | Z7II, "AE lock (hold)"),
    Name::new(0x00A0, 4, D6, "AF-area mode > Dynamic-area AF (9 points)"),
    Name::new(
        0x00A0,
        4,
        Z5 | Z6 | Z6II | Z7II,
        "AE lock (Reset on release)",
    ),
    Name::new(0x00A0, 5, D6, "AF-area mode > Dynamic-area AF (25 points)"),
    Name::new(0x00A0, 5, Z5 | Z6 | Z6II | Z7II, "AE lock only"),
    Name::new(0x00A0, 6, D6, "AF-area mode > Dynamic-area AF (49 points)"),
    Name::new(0x00A0, 6, Z5 | Z6 | Z6II | Z7II, "AE/AF lock"),
    Name::new(0x00A0, 7, D6, "AF-area mode > Dynamic-area AF (105 points)"),
    Name::new(0x00A0, 7, Z5 | Z6 | Z6II | Z7II, "FV lock"),
    Name::new(0x00A0, 8, D6, "AF-area mode > 3D-tracking"),
    Name::new(0x00A0, 8, Z5 | Z6 | Z6II | Z7II, "Flash disable/enable"),
    Name::new(0x00A0, 9, D6, "AF-area mode > Group-area AF"),
    Name::new(0x00A0, 9, Z5 | Z6 | Z6II | Z7II, "Preview"),
    Name::new(0x00A0, 10, D6, "AF-area mode > Group-area AF (C1)"),
    Name::new(0x00A0, 10, Z5 | Z6 | Z6II | Z7II, "Matrix metering"),
    Name::new(0x00A0, 11, D6, "AF-area mode > Group-area AF (C2)"),
    Name::new(
        0x00A0,
        11,
        Z5 | Z6 | Z6II | Z7II,
        "Center-weighted metering",
    ),
    Name::new(0x00A0, 12, D6, "AF-area mode > Auto-area AF"),
    Name::new(0x00A0, 12, Z5 | Z6 | Z6II | Z7II, "Spot metering"),
    Name::new(0x00A0, 13, D6, "AF-area mode + AF-ON > Single-point AF"),
    Name::new(
        0x00A0,
        13,
        Z5 | Z6 | Z6II | Z7II,
        "Highlight-weighted metering",
    ),
    Name::new(
        0x00A0,
        14,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (9 points)",
    ),
    Name::new(0x00A0, 14, Z5 | Z6 | Z6II | Z7II, "Bracketing burst"),
    Name::new(
        0x00A0,
        15,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (25 points)",
    ),
    Name::new(0x00A0, 15, Z6 | Z6II | Z7II, "Sync. release selection"),
    Name::new(
        0x00A0,
        16,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (49 points)",
    ),
    Name::new(0x00A0, 16, Z6 | Z6II | Z7II, "Sync. release selection"),
    Name::new(
        0x00A0,
        17,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (105 points)",
    ),
    Name::new(0x00A0, 18, D6, "AF-area mode + AF-ON > 3D-tracking"),
    Name::new(0x00A0, 19, D6, "AF-area mode + AF-ON > Group-area AF"),
    Name::new(0x00A0, 19, Z5 | Z6 | Z6II | Z7II, "+ RAW"),
    Name::new(0x00A0, 20, D6, "AF-area mode + AF-ON > Group-area AF (C1)"),
    Name::new(0x00A0, 20, Z6, "Framing grid"),
    Name::new(0x00A0, 20, Z5 | Z6II | Z7II, "Subject tracking"),
    Name::new(0x00A0, 21, D6, "AF-area mode + AF-ON > Group-area AF (C2)"),
    Name::new(0x00A0, 21, Z6II | Z7II, "Silent photography"),
    Name::new(0x00A0, 22, D6, "AF-area mode + AF-ON > Auto-area AF"),
    Name::new(0x00A0, 22, Z6, "Zoom on/off"),
    Name::new(0x00A0, 22, Z6II | Z7II, "Live view info display off"),
    Name::new(0x00A0, 23, D6, "AF-ON"),
    Name::new(0x00A0, 23, Z5 | Z6II | Z7II, "Framing grid"),
    Name::new(0x00A0, 24, D6, "AF lock only"),
    Name::new(0x00A0, 24, Z6, "MY MENU"),
    Name::new(0x00A0, 25, D6, "AE lock (hold)"),
    Name::new(0x00A0, 25, Z6, "Access top item in MY MENU"),
    Name::new(0x00A0, 26, D6, "AE/AWB lock (hold)"),
    Name::new(0x00A0, 26, Z6, "Playback"),
    Name::new(0x00A0, 27, D6, "AE lock (Reset on release)"),
    Name::new(0x00A0, 27, Z6, "Protect"),
    Name::new(0x00A0, 27, Z5 | Z6II | Z7II, "MY MENU"),
    Name::new(0x00A0, 28, D6, "AE lock only"),
    Name::new(0x00A0, 28, Z6, "Choose image area"),
    Name::new(0x00A0, 28, Z5 | Z6II | Z7II, "Access top item in MY MENU"),
    Name::new(0x00A0, 29, D6, "AE/AF lock"),
    Name::new(0x00A0, 29, Z6, "Image quality/size"),
    Name::new(0x00A0, 29, Z5 | Z6II | Z7II, "Playback"),
    Name::new(0x00A0, 30, D6, "FV lock"),
    Name::new(0x00A0, 30, Z6, "White balance"),
    Name::new(0x00A0, 30, Z5 | Z6II | Z7II, "Protect"),
    Name::new(0x00A0, 31, D6, "Flash disable/enable"),
    Name::new(0x00A0, 31, Z6, "Set Picture Control"),
    Name::new(0x00A0, 31, Z5 | Z6II | Z7II, "Choose image area"),
    Name::new(0x00A0, 32, D6, "Preview"),
    Name::new(0x00A0, 32, Z6, "Active D-Lighting"),
    Name::new(0x00A0, 32, Z5 | Z6II | Z7II, "Image quality/size"),
    Name::new(0x00A0, 33, D6, "Recall shooting functions"),
    Name::new(0x00A0, 33, Z6, "Metering"),
    Name::new(0x00A0, 33, Z5 | Z6II | Z7II, "White balance"),
    Name::new(0x00A0, 34, D6, "Bracketing burst"),
    Name::new(0x00A0, 34, Z6, "Flash mode/compensation"),
    Name::new(0x00A0, 34, Z5 | Z6II | Z7II, "Set Picture Control"),
    Name::new(0x00A0, 35, D6, "Sync. release selection"),
    Name::new(0x00A0, 35, Z6, "Focus mode/AF-area mode"),
    Name::new(0x00A0, 35, Z5 | Z6II | Z7II, "Active D-Lighting"),
    Name::new(0x00A0, 36, D6, "Sync. release selection"),
    Name::new(0x00A0, 36, Z6, "Auto bracketing"),
    Name::new(0x00A0, 36, Z5 | Z6II | Z7II, "Metering"),
    Name::new(0x00A0, 37, Z6, "Multiple exposure"),
    Name::new(0x00A0, 37, Z5 | Z6II | Z7II, "Flash mode/compensation"),
    Name::new(0x00A0, 38, Z6, "HDR (high dynamic range)"),
    Name::new(0x00A0, 38, Z5 | Z6II | Z7II, "Focus mode/AF-area mode"),
    Name::new(0x00A0, 39, D6, "+ RAW"),
    Name::new(0x00A0, 39, Z6, "Exposure delay mode"),
    Name::new(0x00A0, 39, Z5 | Z6II | Z7II, "Auto bracketing"),
    Name::new(0x00A0, 40, D6, "Framing grid"),
    Name::new(0x00A0, 40, Z6, "Shutter spd & aperture lock"),
    Name::new(0x00A0, 40, Z5 | Z6II | Z7II, "Multiple exposure"),
    Name::new(0x00A0, 41, D6, "Virtual horizon"),
    Name::new(0x00A0, 41, Z6, "Focus peaking"),
    Name::new(0x00A0, 41, Z5 | Z6II | Z7II, "HDR (high dynamic range)"),
    Name::new(0x00A0, 42, D6, "Voice memo"),
    Name::new(0x00A0, 42, Z6, "Rating"),
    Name::new(0x00A0, 42, Z5 | Z6II | Z7II, "Exposure delay mode"),
    Name::new(0x00A0, 43, D6, "Wired LAN/WT"),
    Name::new(0x00A0, 43, Z6, "Choose non-CPU lens number"),
    Name::new(0x00A0, 43, Z5 | Z6II | Z7II, "Shutter spd & aperture lock"),
    Name::new(0x00A0, 44, D6, "MY MENU"),
    Name::new(0x00A0, 44, Z6, "None"),
    Name::new(0x00A0, 44, Z5 | Z6II | Z7II, "Focus peaking"),
    Name::new(0x00A0, 45, D6, "Access top item in MY MENU"),
    Name::new(0x00A0, 45, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A0, 46, D6, "Playback"),
    Name::new(0x00A0, 46, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A0, 47, D6, "Filtered playback"),
    Name::new(0x00A0, 47, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A0, 48, D6, "Shooting menu bank"),
    Name::new(0x00A0, 48, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A0, 49, D6, "Focus mode/AF-area mode"),
    Name::new(0x00A0, 49, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A0, 50, D6, "Choose image area"),
    Name::new(0x00A0, 50, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A0, 51, D6, "Active D-Lighting"),
    Name::new(0x00A0, 52, D6, "Exposure delay mode"),
    Name::new(0x00A0, 52, Z5 | Z6II | Z7II, "None"),
    Name::new(0x00A0, 53, D6, "Shutter spd & aperture lock"),
    Name::new(0x00A0, 54, D6, "1 step spd/aperture"),
    Name::new(0x00A0, 55, D6, "Choose non-CPU lens number"),
    Name::new(0x00A0, 56, D6, "None"),
    Name::new(
        0x00A2,
        1,
        D6,
        "Preset focus point > Press to recall focus point",
    ),
    Name::new(0x00A2, 1, Z5 | Z50 | Z6II | Z7II, "AF-ON"),
    Name::new(
        0x00A2,
        2,
        D6,
        "Preset focus point > Hold to recall focus point",
    ),
    Name::new(0x00A2, 2, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AF lock only"),
    Name::new(0x00A2, 3, D6, "AF-area mode > Single-point AF"),
    Name::new(
        0x00A2,
        3,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "AE lock (hold)",
    ),
    Name::new(0x00A2, 4, D6, "AF-area mode > Dynamic-area AF (9 points)"),
    Name::new(
        0x00A2,
        4,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "AE lock (Reset on release)",
    ),
    Name::new(0x00A2, 5, D6, "AF-area mode > Dynamic-area AF (25 points)"),
    Name::new(0x00A2, 5, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AE lock only"),
    Name::new(0x00A2, 6, D6, "AF-area mode > Dynamic-area AF (49 points)"),
    Name::new(0x00A2, 6, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AE/AF lock"),
    Name::new(0x00A2, 7, D6, "AF-area mode > Dynamic-area AF (105 points)"),
    Name::new(0x00A2, 7, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "FV lock"),
    Name::new(0x00A2, 8, D6, "AF-area mode > 3D-tracking"),
    Name::new(
        0x00A2,
        8,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Flash disable/enable",
    ),
    Name::new(0x00A2, 9, D6, "AF-area mode > Group-area AF"),
    Name::new(0x00A2, 9, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "Preview"),
    Name::new(0x00A2, 10, D6, "AF-area mode > Group-area AF (C1)"),
    Name::new(0x00A2, 10, Z5 | Z6 | Z6II | Z7 | Z7II, "Matrix metering"),
    Name::new(0x00A2, 11, D6, "AF-area mode > Group-area AF (C2)"),
    Name::new(
        0x00A2,
        11,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Center-weighted metering",
    ),
    Name::new(0x00A2, 12, D6, "AF-area mode > Auto-area AF"),
    Name::new(0x00A2, 12, Z5 | Z6 | Z6II | Z7 | Z7II, "Spot metering"),
    Name::new(0x00A2, 13, D6, "AF-area mode + AF-ON > Single-point AF"),
    Name::new(
        0x00A2,
        13,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Highlight-weighted metering",
    ),
    Name::new(
        0x00A2,
        14,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (9 points)",
    ),
    Name::new(
        0x00A2,
        14,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "Bracketing burst",
    ),
    Name::new(
        0x00A2,
        15,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (25 points)",
    ),
    Name::new(0x00A2, 15, Z6 | Z6II | Z7 | Z7II, "Sync. release selection"),
    Name::new(
        0x00A2,
        16,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (49 points)",
    ),
    Name::new(0x00A2, 16, Z6 | Z6II | Z7 | Z7II, "Sync. release selection"),
    Name::new(
        0x00A2,
        17,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (105 points)",
    ),
    Name::new(0x00A2, 18, D6, "AF-area mode + AF-ON > 3D-tracking"),
    Name::new(0x00A2, 19, D6, "AF-area mode + AF-ON > Group-area AF"),
    Name::new(0x00A2, 19, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "+ RAW"),
    Name::new(0x00A2, 20, D6, "AF-area mode + AF-ON > Group-area AF (C1)"),
    Name::new(0x00A2, 20, Z6 | Z7, "Framing grid"),
    Name::new(0x00A2, 20, Z5 | Z50 | Z6II | Z7II, "Subject tracking"),
    Name::new(0x00A2, 21, D6, "AF-area mode + AF-ON > Group-area AF (C2)"),
    Name::new(0x00A2, 21, Z6II | Z7II, "Silent photography"),
    Name::new(0x00A2, 22, D6, "AF-area mode + AF-ON > Auto-area AF"),
    Name::new(0x00A2, 22, Z6 | Z7, "Zoom on/off"),
    Name::new(0x00A2, 22, Z6II | Z7II, "Live view info display off"),
    Name::new(0x00A2, 23, D6, "AF-ON"),
    Name::new(0x00A2, 23, Z5 | Z50 | Z6II | Z7II, "Framing grid"),
    Name::new(0x00A2, 24, D6, "AF lock only"),
    Name::new(0x00A2, 24, Z6 | Z7, "MY MENU"),
    Name::new(0x00A2, 25, D6, "AE lock (hold)"),
    Name::new(0x00A2, 25, Z6 | Z7, "Access top item in MY MENU"),
    Name::new(0x00A2, 26, D6, "AE/AWB lock (hold)"),
    Name::new(0x00A2, 26, Z6 | Z7, "Playback"),
    Name::new(0x00A2, 27, D6, "AE lock (Reset on release)"),
    Name::new(0x00A2, 27, Z6 | Z7, "Protect"),
    Name::new(0x00A2, 27, Z5 | Z50 | Z6II | Z7II, "MY MENU"),
    Name::new(0x00A2, 28, D6, "AE lock only"),
    Name::new(0x00A2, 28, Z6 | Z7, "Choose image area"),
    Name::new(
        0x00A2,
        28,
        Z5 | Z50 | Z6II | Z7II,
        "Access top item in MY MENU",
    ),
    Name::new(0x00A2, 29, D6, "AE/AF lock"),
    Name::new(0x00A2, 29, Z6 | Z7, "Image quality/size"),
    Name::new(0x00A2, 29, Z5 | Z50 | Z6II | Z7II, "Playback"),
    Name::new(0x00A2, 30, D6, "FV lock"),
    Name::new(0x00A2, 30, Z6 | Z7, "White balance"),
    Name::new(0x00A2, 30, Z5 | Z6II | Z7II, "Protect"),
    Name::new(0x00A2, 31, D6, "Flash disable/enable"),
    Name::new(0x00A2, 31, Z6 | Z7, "Set Picture Control"),
    Name::new(0x00A2, 31, Z5 | Z50 | Z6II | Z7II, "Choose image area"),
    Name::new(0x00A2, 32, D6, "Preview"),
    Name::new(0x00A2, 32, Z6 | Z7, "Active D-Lighting"),
    Name::new(0x00A2, 32, Z5 | Z50 | Z6II | Z7II, "Image quality/size"),
    Name::new(0x00A2, 33, D6, "Recall shooting functions"),
    Name::new(0x00A2, 33, Z6 | Z7, "Metering"),
    Name::new(0x00A2, 33, Z5 | Z50 | Z6II | Z7II, "White balance"),
    Name::new(0x00A2, 34, D6, "Bracketing burst"),
    Name::new(0x00A2, 34, Z6 | Z7, "Flash mode/compensation"),
    Name::new(0x00A2, 34, Z5 | Z50 | Z6II | Z7II, "Set Picture Control"),
    Name::new(0x00A2, 35, D6, "Sync. release selection"),
    Name::new(0x00A2, 35, Z6 | Z7, "Focus mode/AF-area mode"),
    Name::new(0x00A2, 35, Z5 | Z50 | Z6II | Z7II, "Active D-Lighting"),
    Name::new(0x00A2, 36, D6, "Sync. release selection"),
    Name::new(0x00A2, 36, Z6 | Z7, "Auto bracketing"),
    Name::new(0x00A2, 36, Z5 | Z50 | Z6II | Z7II, "Metering"),
    Name::new(0x00A2, 37, Z6 | Z7, "Multiple exposure"),
    Name::new(
        0x00A2,
        37,
        Z5 | Z50 | Z6II | Z7II,
        "Flash mode/compensation",
    ),
    Name::new(0x00A2, 38, Z6 | Z7, "HDR (high dynamic range)"),
    Name::new(
        0x00A2,
        38,
        Z5 | Z50 | Z6II | Z7II,
        "Focus mode/AF-area mode",
    ),
    Name::new(0x00A2, 39, D6, "+ RAW"),
    Name::new(0x00A2, 39, Z6 | Z7, "Exposure delay mode"),
    Name::new(0x00A2, 39, Z5 | Z50 | Z6II | Z7II, "Auto bracketing"),
    Name::new(0x00A2, 40, D6, "Framing grid"),
    Name::new(0x00A2, 40, Z6 | Z7, "Shutter spd & aperture lock"),
    Name::new(0x00A2, 40, Z5 | Z50 | Z6II | Z7II, "Multiple exposure"),
    Name::new(0x00A2, 41, D6, "Virtual horizon"),
    Name::new(0x00A2, 41, Z6 | Z7, "Focus peaking"),
    Name::new(
        0x00A2,
        41,
        Z5 | Z50 | Z6II | Z7II,
        "HDR (high dynamic range)",
    ),
    Name::new(0x00A2, 42, D6, "Voice memo"),
    Name::new(0x00A2, 42, Z6 | Z7, "Rating"),
    Name::new(0x00A2, 42, Z5 | Z50 | Z6II | Z7II, "Exposure delay mode"),
    Name::new(0x00A2, 43, D6, "Wired LAN/WT"),
    Name::new(0x00A2, 43, Z6 | Z7, "Choose non-CPU lens number"),
    Name::new(0x00A2, 43, Z5 | Z6II | Z7II, "Shutter spd & aperture lock"),
    Name::new(0x00A2, 44, D6, "MY MENU"),
    Name::new(0x00A2, 44, Z6 | Z7, "None"),
    Name::new(0x00A2, 44, Z5 | Z50 | Z6II | Z7II, "Focus peaking"),
    Name::new(0x00A2, 45, D6, "Access top item in MY MENU"),
    Name::new(0x00A2, 45, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A2, 46, D6, "Playback"),
    Name::new(0x00A2, 46, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A2, 47, D6, "Filtered playback"),
    Name::new(0x00A2, 47, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A2, 48, D6, "Shooting menu bank"),
    Name::new(0x00A2, 48, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A2, 49, D6, "Focus mode/AF-area mode"),
    Name::new(0x00A2, 49, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A2, 50, D6, "Choose image area"),
    Name::new(0x00A2, 50, Z5 | Z6II | Z7II, "Rating"),
    Name::new(0x00A2, 51, D6, "Active D-Lighting"),
    Name::new(0x00A2, 52, D6, "Exposure delay mode"),
    Name::new(0x00A2, 52, Z5 | Z50 | Z6II | Z7II, "None"),
    Name::new(0x00A2, 53, D6, "Shutter spd & aperture lock"),
    Name::new(0x00A2, 54, D6, "1 step spd/aperture"),
    Name::new(0x00A2, 55, D6, "Choose non-CPU lens number"),
    Name::new(0x00A2, 56, D6, "None"),
    Name::new(0x00A3, 1, D6, "AF-area mode > Single-point AF"),
    Name::new(
        0x00A3,
        1,
        Z50 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Select center focus point",
    ),
    Name::new(0x00A3, 2, D6, "AF-area mode > Dynamic-area AF (9 points)"),
    Name::new(0x00A3, 2, Z50 | Z6 | Z6II | Z7 | Z7II | ZFC, "AF-ON"),
    Name::new(0x00A3, 3, D6, "AF-area mode > Dynamic-area AF (25 points)"),
    Name::new(0x00A3, 3, Z50 | Z6 | Z6II | Z7 | Z7II | ZFC, "AF lock only"),
    Name::new(0x00A3, 4, D6, "AF-area mode > Dynamic-area AF (49 points)"),
    Name::new(
        0x00A3,
        4,
        Z50 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "AE lock (hold)",
    ),
    Name::new(0x00A3, 5, D6, "AF-area mode > Dynamic-area AF (105 points)"),
    Name::new(
        0x00A3,
        5,
        Z50 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "AE lock (Reset on release)",
    ),
    Name::new(0x00A3, 6, D6, "AF-area mode > 3D-tracking"),
    Name::new(0x00A3, 6, Z50 | Z6 | Z6II | Z7 | Z7II | ZFC, "AE lock only"),
    Name::new(0x00A3, 7, D6, "AF-area mode > Group-area AF"),
    Name::new(0x00A3, 7, Z50 | Z6 | Z6II | Z7 | Z7II | ZFC, "AE/AF lock"),
    Name::new(0x00A3, 8, D6, "AF-area mode > Group-area AF (C1)"),
    Name::new(0x00A3, 8, Z6II | Z7II | ZFC, "Live view info display off"),
    Name::new(0x00A3, 9, D6, "AF-area mode > Group-area AF (C2)"),
    Name::new(0x00A3, 10, D6, "AF-area mode > Auto-area AF"),
    Name::new(0x00A3, 11, D6, "AF-area mode + AF-ON > Single-point AF"),
    Name::new(
        0x00A3,
        12,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (9 points)",
    ),
    Name::new(0x00A3, 12, Z50 | Z6 | Z6II | Z7 | Z7II | ZFC, "None"),
    Name::new(
        0x00A3,
        13,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (25 points)",
    ),
    Name::new(
        0x00A3,
        14,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (49 points)",
    ),
    Name::new(
        0x00A3,
        15,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (105 points)",
    ),
    Name::new(0x00A3, 16, D6, "AF-area mode + AF-ON > 3D-tracking"),
    Name::new(0x00A3, 17, D6, "AF-area mode + AF-ON > Group-area AF"),
    Name::new(0x00A3, 18, D6, "AF-area mode + AF-ON > Group-area AF (C1)"),
    Name::new(0x00A3, 19, D6, "AF-area mode + AF-ON > Group-area AF (C2)"),
    Name::new(0x00A3, 20, D6, "AF-area mode + AF-ON > Auto-area AF"),
    Name::new(0x00A3, 21, D6, "AF-ON"),
    Name::new(0x00A3, 22, D6, "AF lock only"),
    Name::new(0x00A3, 23, D6, "AE lock (hold)"),
    Name::new(0x00A3, 24, D6, "AE/AWB lock (hold)"),
    Name::new(0x00A3, 25, D6, "AE lock (Reset on release)"),
    Name::new(0x00A3, 26, D6, "AE lock only"),
    Name::new(0x00A3, 27, D6, "AE/AF lock"),
    Name::new(0x00A3, 28, D6, "Recall shooting functions"),
    Name::new(0x00A3, 29, D6, "None"),
    Name::new(0x00A4, 1, ALL, "Same as multi selector"),
    Name::new(0x00A4, 2, ALL, "Focus point selection"),
    Name::new(
        0x00A5,
        1,
        D6,
        "Preset focus point > Press to recall focus point",
    ),
    Name::new(
        0x00A5,
        1,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "Select center focus point",
    ),
    Name::new(
        0x00A5,
        2,
        D6,
        "Preset focus point > Hold to recall focus point",
    ),
    Name::new(0x00A5, 2, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AF-ON"),
    Name::new(0x00A5, 3, D6, "Select center focus point"),
    Name::new(0x00A5, 3, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AF lock only"),
    Name::new(0x00A5, 4, D6, "AF-area mode > Single-point AF"),
    Name::new(
        0x00A5,
        4,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "AE lock (hold)",
    ),
    Name::new(0x00A5, 5, D6, "AF-area mode > Dynamic-area AF (9 points)"),
    Name::new(
        0x00A5,
        5,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "AE lock (Reset on release)",
    ),
    Name::new(0x00A5, 6, D6, "AF-area mode > Dynamic-area AF (25 points)"),
    Name::new(0x00A5, 6, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AE lock only"),
    Name::new(0x00A5, 7, D6, "AF-area mode > Dynamic-area AF (49 points)"),
    Name::new(0x00A5, 7, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AE/AF lock"),
    Name::new(0x00A5, 8, D6, "AF-area mode > Dynamic-area AF (105 points)"),
    Name::new(0x00A5, 8, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "FV lock"),
    Name::new(0x00A5, 9, D6, "AF-area mode > 3D-tracking"),
    Name::new(
        0x00A5,
        9,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Flash disable/enable",
    ),
    Name::new(0x00A5, 10, D6, "AF-area mode > Group-area AF"),
    Name::new(0x00A5, 10, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "Preview"),
    Name::new(0x00A5, 11, D6, "AF-area mode > Group-area AF (C1)"),
    Name::new(0x00A5, 11, Z5 | Z6 | Z6II | Z7 | Z7II, "Matrix metering"),
    Name::new(0x00A5, 12, D6, "AF-area mode > Group-area AF (C2)"),
    Name::new(
        0x00A5,
        12,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Center-weighted metering",
    ),
    Name::new(0x00A5, 13, D6, "AF-area mode > Auto-area AF"),
    Name::new(0x00A5, 13, Z5 | Z6 | Z6II | Z7 | Z7II, "Spot metering"),
    Name::new(0x00A5, 14, D6, "AF-area mode + AF-ON > Single-point AF"),
    Name::new(
        0x00A5,
        14,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Highlight-weighted metering",
    ),
    Name::new(
        0x00A5,
        15,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (9 points)",
    ),
    Name::new(
        0x00A5,
        15,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "Bracketing burst",
    ),
    Name::new(
        0x00A5,
        16,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (25 points)",
    ),
    Name::new(0x00A5, 16, Z6 | Z6II | Z7 | Z7II, "Sync. release selection"),
    Name::new(
        0x00A5,
        17,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (49 points)",
    ),
    Name::new(0x00A5, 17, Z6 | Z6II | Z7 | Z7II, "Sync. release selection"),
    Name::new(
        0x00A5,
        18,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (105 points)",
    ),
    Name::new(0x00A5, 19, D6, "AF-area mode + AF-ON > 3D-tracking"),
    Name::new(0x00A5, 20, D6, "AF-area mode + AF-ON > Group-area AF"),
    Name::new(0x00A5, 20, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "+ RAW"),
    Name::new(0x00A5, 21, D6, "AF-area mode + AF-ON > Group-area AF (C1)"),
    Name::new(0x00A5, 21, Z6II | Z7II, "Live view info display off"),
    Name::new(0x00A5, 22, D6, "AF-area mode + AF-ON > Group-area AF (C2)"),
    Name::new(0x00A5, 22, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "Framing grid"),
    Name::new(0x00A5, 23, D6, "AF-area mode + AF-ON > Auto-area AF"),
    Name::new(
        0x00A5,
        23,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "Choose image area",
    ),
    Name::new(0x00A5, 24, D6, "AF-ON"),
    Name::new(
        0x00A5,
        24,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Choose non-CPU lens number",
    ),
    Name::new(0x00A5, 25, D6, "AF lock only"),
    Name::new(0x00A5, 25, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "None"),
    Name::new(0x00A5, 26, D6, "AE lock (hold)"),
    Name::new(0x00A5, 27, D6, "AE/AWB lock (hold)"),
    Name::new(0x00A5, 28, D6, "AE lock (Reset on release)"),
    Name::new(0x00A5, 29, D6, "AE lock only"),
    Name::new(0x00A5, 30, D6, "AE/AF lock"),
    Name::new(0x00A5, 31, D6, "FV lock"),
    Name::new(0x00A5, 32, D6, "Flash disable/enable"),
    Name::new(0x00A5, 33, D6, "Preview"),
    Name::new(0x00A5, 34, D6, "Recall shooting functions"),
    Name::new(0x00A5, 35, D6, "Bracketing burst"),
    Name::new(0x00A5, 36, D6, "Sync. release selection"),
    Name::new(0x00A5, 37, D6, "Sync. release selection"),
    Name::new(0x00A5, 38, D6, "None"),
    Name::new(
        0x00A7,
        1,
        D6,
        "Preset focus point > Press to recall focus point",
    ),
    Name::new(0x00A7, 1, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "AF-ON"),
    Name::new(
        0x00A7,
        2,
        D6,
        "Preset focus point > Hold to recall focus point",
    ),
    Name::new(0x00A7, 2, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "AF lock only"),
    Name::new(0x00A7, 3, D6, "AF-area mode > Single-point AF"),
    Name::new(0x00A7, 3, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "AE lock (hold)"),
    Name::new(0x00A7, 4, D6, "AF-area mode > Dynamic-area AF (9 points)"),
    Name::new(
        0x00A7,
        4,
        Z5 | Z50 | Z6 | Z7 | Z7II | ZFC,
        "AE lock (Reset on release)",
    ),
    Name::new(0x00A7, 5, D6, "AF-area mode > Dynamic-area AF (25 points)"),
    Name::new(0x00A7, 5, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "AE lock only"),
    Name::new(0x00A7, 6, D6, "AF-area mode > Dynamic-area AF (49 points)"),
    Name::new(0x00A7, 6, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "AE/AF lock"),
    Name::new(0x00A7, 7, D6, "AF-area mode > Dynamic-area AF (105 points)"),
    Name::new(0x00A7, 7, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "FV lock"),
    Name::new(0x00A7, 8, D6, "AF-area mode > 3D-tracking"),
    Name::new(0x00A7, 8, Z5 | Z6 | Z7 | Z7II | ZFC, "Flash disable/enable"),
    Name::new(0x00A7, 9, D6, "AF-area mode > Group-area AF"),
    Name::new(0x00A7, 9, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "Preview"),
    Name::new(0x00A7, 10, D6, "AF-area mode > Group-area AF (C1)"),
    Name::new(0x00A7, 10, Z5 | Z6 | Z7 | Z7II | ZFC, "Matrix metering"),
    Name::new(0x00A7, 11, D6, "AF-area mode > Group-area AF (C2)"),
    Name::new(
        0x00A7,
        11,
        Z5 | Z6 | Z7 | Z7II | ZFC,
        "Center-weighted metering",
    ),
    Name::new(0x00A7, 12, D6, "AF-area mode > Auto-area AF"),
    Name::new(0x00A7, 12, Z5 | Z6 | Z7 | Z7II | ZFC, "Spot metering"),
    Name::new(0x00A7, 13, D6, "AF-area mode + AF-ON > Single-point AF"),
    Name::new(
        0x00A7,
        13,
        Z5 | Z6 | Z7 | Z7II | ZFC,
        "Highlight-weighted metering",
    ),
    Name::new(
        0x00A7,
        14,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (9 points)",
    ),
    Name::new(
        0x00A7,
        14,
        Z5 | Z50 | Z6 | Z7 | Z7II | ZFC,
        "Bracketing burst",
    ),
    Name::new(
        0x00A7,
        15,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (25 points)",
    ),
    Name::new(0x00A7, 15, Z6 | Z7 | Z7II, "Sync. release selection"),
    Name::new(
        0x00A7,
        16,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (49 points)",
    ),
    Name::new(0x00A7, 16, Z6 | Z7 | Z7II, "Sync. release selection"),
    Name::new(
        0x00A7,
        17,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (105 points)",
    ),
    Name::new(0x00A7, 18, D6, "AF-area mode + AF-ON > 3D-tracking"),
    Name::new(0x00A7, 19, D6, "AF-area mode + AF-ON > Group-area AF"),
    Name::new(0x00A7, 19, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "+ RAW"),
    Name::new(0x00A7, 20, D6, "AF-area mode + AF-ON > Group-area AF (C1)"),
    Name::new(
        0x00A7,
        20,
        Z5 | Z50 | Z6 | Z7 | Z7II | ZFC,
        "Subject tracking",
    ),
    Name::new(0x00A7, 21, D6, "AF-area mode + AF-ON > Group-area AF (C2)"),
    Name::new(0x00A7, 21, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "Framing grid"),
    Name::new(0x00A7, 22, D6, "AF-area mode + AF-ON > Auto-area AF"),
    Name::new(0x00A7, 23, D6, "AF-ON"),
    Name::new(0x00A7, 24, D6, "AF lock only"),
    Name::new(0x00A7, 25, D6, "AE lock only"),
    Name::new(0x00A7, 25, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "MY MENU"),
    Name::new(0x00A7, 26, D6, "AE/AF lock"),
    Name::new(
        0x00A7,
        26,
        Z5 | Z50 | Z6 | Z7 | Z7II | ZFC,
        "Access top item in MY MENU",
    ),
    Name::new(0x00A7, 27, D6, "Flash disable/enable"),
    Name::new(0x00A7, 27, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "Playback"),
    Name::new(0x00A7, 28, D6, "Recall shooting functions"),
    Name::new(0x00A7, 28, Z5 | Z50 | Z6 | Z7 | Z7II | ZFC, "None"),
    Name::new(0x00A7, 29, D6, "Sync. release selection"),
    Name::new(0x00A7, 30, D6, "Sync. release selection"),
    Name::new(0x00A8, 1, ALL, "Sub-command dial"),
    Name::new(0x00A8, 2, ALL, "Aperture ring"),
    Name::new(0x00A9, 1, ALL, "Restart standby timer"),
    Name::new(0x00A9, 2, ALL, "Do nothing"),
    Name::new(0x00AA, 1, ALL, "Enable"),
    Name::new(0x00AA, 2, ALL, "Enable (standby timer active)"),
    Name::new(0x00AA, 3, ALL, "Disable"),
    Name::new(
        0x00B1,
        1,
        D6 | Z5 | Z6 | Z6II | Z7 | Z7II,
        "Power aperture (open)",
    ),
    Name::new(0x00B1, 3, D6, "Framing grid"),
    Name::new(0x00B1, 3, Z5 | Z6 | Z6II | Z7 | Z7II, "Subject tracking"),
    Name::new(0x00B1, 4, Z6II | Z7II, "Live view info display off"),
    Name::new(0x00B1, 5, Z5 | Z6 | Z6II | Z7 | Z7II, "Framing grid"),
    Name::new(0x00B1, 7, D6, "Choose image area"),
    Name::new(0x00B1, 8, D6, "Microphone sensitivity"),
    Name::new(0x00B1, 9, D6, "None"),
    Name::new(0x00B1, 9, Z5 | Z6 | Z6II | Z7 | Z7II, "Protect"),
    Name::new(0x00B1, 10, Z5 | Z6 | Z6II | Z7 | Z7II, "Choose image area"),
    Name::new(0x00B1, 11, Z5 | Z6 | Z6II | Z7 | Z7II, "White balance"),
    Name::new(
        0x00B1,
        12,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Set Picture Control",
    ),
    Name::new(0x00B1, 13, Z5 | Z6 | Z6II | Z7 | Z7II, "Active D-Lighting"),
    Name::new(0x00B1, 14, Z5 | Z6 | Z6II | Z7 | Z7II, "Metering"),
    Name::new(
        0x00B1,
        15,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Focus mode/AF-area mode",
    ),
    Name::new(
        0x00B1,
        16,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Microphone sensitivity",
    ),
    Name::new(0x00B1, 17, Z5 | Z6 | Z6II | Z7 | Z7II, "Focus peaking"),
    Name::new(0x00B1, 18, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating > None"),
    Name::new(0x00B1, 19, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B1, 20, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B1, 21, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B1, 22, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B1, 23, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B1, 25, Z5 | Z6 | Z6II | Z7 | Z7II, "None"),
    Name::new(
        0x00B3,
        1,
        D6 | Z5 | Z6 | Z6II | Z7 | Z7II,
        "Power aperture (close)",
    ),
    Name::new(0x00B3, 3, D6, "Framing grid"),
    Name::new(0x00B3, 3, Z5 | Z6 | Z6II | Z7 | Z7II, "Subject tracking"),
    Name::new(0x00B3, 4, Z6II | Z7II, "Live view info display off"),
    Name::new(0x00B3, 5, Z5 | Z6 | Z6II | Z7 | Z7II, "Framing grid"),
    Name::new(0x00B3, 7, D6, "Choose image area"),
    Name::new(0x00B3, 8, D6, "Microphone sensitivity"),
    Name::new(0x00B3, 9, D6, "None"),
    Name::new(0x00B3, 9, Z5 | Z6 | Z6II | Z7 | Z7II, "Protect"),
    Name::new(0x00B3, 10, Z5 | Z6 | Z6II | Z7 | Z7II, "Choose image area"),
    Name::new(0x00B3, 11, Z5 | Z6 | Z6II | Z7 | Z7II, "White balance"),
    Name::new(
        0x00B3,
        12,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Set Picture Control",
    ),
    Name::new(0x00B3, 13, Z5 | Z6 | Z6II | Z7 | Z7II, "Active D-Lighting"),
    Name::new(0x00B3, 14, Z5 | Z6 | Z6II | Z7 | Z7II, "Metering"),
    Name::new(
        0x00B3,
        15,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Focus mode/AF-area mode",
    ),
    Name::new(
        0x00B3,
        16,
        Z5 | Z6 | Z6II | Z7 | Z7II,
        "Microphone sensitivity",
    ),
    Name::new(0x00B3, 17, Z5 | Z6 | Z6II | Z7 | Z7II, "Focus peaking"),
    Name::new(0x00B3, 18, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating > None"),
    Name::new(0x00B3, 19, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B3, 20, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B3, 21, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B3, 22, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B3, 23, Z5 | Z6 | Z6II | Z7 | Z7II, "Rating"),
    Name::new(0x00B3, 25, Z5 | Z6 | Z6II | Z7 | Z7II, "None"),
    Name::new(0x00B5, 1, D6, "Framing grid"),
    Name::new(0x00B5, 5, D6, "Choose image area"),
    Name::new(0x00B5, 6, D6, "Microphone sensitivity"),
    Name::new(0x00B5, 7, D6, "None"),
    Name::new(
        0x00B6,
        1,
        D6 | Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "Select center focus point",
    ),
    Name::new(
        0x00B6,
        2,
        D6 | Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "AF lock only",
    ),
    Name::new(
        0x00B6,
        3,
        D6 | Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "AE lock (hold)",
    ),
    Name::new(0x00B6, 4, D6, "AE/AWB lock (hold)"),
    Name::new(0x00B6, 4, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AE lock only"),
    Name::new(0x00B6, 5, D6, "AE lock only"),
    Name::new(0x00B6, 5, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "AE/AF lock"),
    Name::new(0x00B6, 6, D6, "AE/AF lock"),
    Name::new(0x00B6, 6, Z6II | Z7II, "Live view info display off"),
    Name::new(0x00B6, 7, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "Framing grid"),
    Name::new(0x00B6, 10, D6, "Record videos"),
    Name::new(0x00B6, 11, D6, "None"),
    Name::new(
        0x00B6,
        11,
        Z5 | Z50 | Z6 | Z6II | Z7 | Z7II,
        "Record videos",
    ),
    Name::new(0x00B6, 12, Z5 | Z6 | Z6II | Z7 | Z7II, "Choose image area"),
    Name::new(0x00B6, 13, Z5 | Z50 | Z6 | Z6II | Z7 | Z7II, "None"),
    Name::new(0x00D4, 1, ALL, "A"),
    Name::new(0x00D4, 2, ALL, "B"),
    Name::new(0x00D4, 3, ALL, "C"),
    Name::new(0x00D4, 4, ALL, "D"),
    Name::new(0x00D5, 1, ALL, "A"),
    Name::new(0x00D5, 2, ALL, "B"),
    Name::new(0x00D5, 3, ALL, "C"),
    Name::new(0x00D5, 4, ALL, "D"),
    Name::new(0x00DA, 1, ALL, "On"),
    Name::new(0x00DA, 2, ALL, "Off"),
    Name::new(0x00DF, 1, ALL, "On"),
    Name::new(0x00DF, 2, ALL, "Off"),
    Name::new(0x00E0, 1, ALL, "3 (high sensitivity)"),
    Name::new(0x00E0, 2, ALL, "2 (standard)"),
    Name::new(0x00E0, 3, ALL, "1 (low sensitivity)"),
    Name::new(0x00E0, 4, ALL, "Off"),
    Name::new(0x00EA, 1, ALL, "Aperture"),
    Name::new(0x00EA, 2, ALL, "Exposure compensation"),
    Name::new(0x00EA, 3, ALL, "ISO sensitivity"),
    Name::new(0x00EA, 4, ALL, "None"),
    Name::new(
        0x00ED,
        1,
        D6 | Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Select center focus point",
    ),
    Name::new(
        0x00ED,
        5,
        D6 | Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Record videos",
    ),
    Name::new(
        0x00ED,
        6,
        D6 | Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "None",
    ),
    Name::new(0x00EF, 1, ALL, "Always"),
    Name::new(0x00EF, 2, ALL, "Only while recording"),
    Name::new(0x00F0, 1, ALL, "1 (High)"),
    Name::new(0x00F0, 2, ALL, "2"),
    Name::new(0x00F0, 3, ALL, "3"),
    Name::new(0x00F0, 4, ALL, "4"),
    Name::new(0x00F0, 5, ALL, "5"),
    Name::new(0x00F0, 6, ALL, "6"),
    Name::new(0x00F0, 7, ALL, "7 (Low)"),
    Name::new(0x00F1, 1, ALL, "Pattern 1"),
    Name::new(0x00F1, 2, ALL, "Pattern 2"),
    Name::new(0x00F1, 3, ALL, "Off"),
    Name::new(
        0x00F9,
        1,
        Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Select center focus point",
    ),
    Name::new(0x00F9, 2, Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC, "AF-ON"),
    Name::new(
        0x00F9,
        3,
        Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "AF lock only",
    ),
    Name::new(
        0x00F9,
        4,
        Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "AE lock (hold)",
    ),
    Name::new(
        0x00F9,
        5,
        Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "AE lock only",
    ),
    Name::new(
        0x00F9,
        6,
        Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "AE/AF lock",
    ),
    Name::new(
        0x00F9,
        7,
        Z30 | Z6II | Z7II | ZFC,
        "Live view info display off",
    ),
    Name::new(
        0x00F9,
        11,
        Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC,
        "Record videos",
    ),
    Name::new(0x00F9, 12, Z30 | Z5 | Z6 | Z6II | Z7 | Z7II | ZFC, "None"),
    Name::new(0x00FB, 1, ALL, "Overflow"),
    Name::new(0x00FB, 2, ALL, "Backup"),
    Name::new(0x00FB, 3, ALL, "RAW Slot 1 - JPEG Slot 2"),
    Name::new(0x00FB, 4, ALL, "JPEG Slot 1 - JPEG Slot 2"),
    Name::new(0x00FD, 1, ALL, "ON"),
    Name::new(0x00FD, 2, ALL, "OFF"),
    Name::new(0x0102, 1, ALL, "8 bit"),
    Name::new(0x0102, 2, ALL, "10 bit"),
    Name::new(0x0103, 3, ALL, "Off"),
    Name::new(0x0104, 1, ALL, "On"),
    Name::new(0x0104, 2, ALL, "Off"),
    Name::new(0x0109, 1, ALL, "AE & flash bracketing"),
    Name::new(0x0109, 2, ALL, "AE bracketing"),
    Name::new(0x0109, 3, ALL, "Flash bracketing"),
    Name::new(0x0109, 4, ALL, "WB bracketing"),
    Name::new(0x0109, 5, ALL, "ADL bracketing"),
    Name::new(0x010A, 1, ALL, "B3F"),
    Name::new(0x010A, 2, ALL, "A3F"),
    Name::new(0x010A, 3, ALL, "B2F"),
    Name::new(0x010A, 4, ALL, "A2F"),
    Name::new(0x010A, 5, ALL, "0F"),
    Name::new(0x010A, 6, ALL, "3F"),
    Name::new(0x010A, 7, ALL, "5F"),
    Name::new(0x010A, 8, ALL, "7F"),
    Name::new(0x010A, 9, ALL, "9F"),
    Name::new(0x010A, 15, ALL, "+3F"),
    Name::new(0x010A, 16, ALL, "-3F"),
    Name::new(0x010A, 17, ALL, "+2F"),
    Name::new(0x010A, 18, ALL, "-2F"),
    Name::new(0x010A, 19, ALL, "0F"),
    Name::new(0x010A, 20, ALL, "3F"),
    Name::new(0x010A, 21, ALL, "5F"),
    Name::new(0x010A, 22, ALL, "7F"),
    Name::new(0x010A, 23, ALL, "9F"),
    Name::new(0x010B, 1, ALL, "0.3"),
    Name::new(0x010B, 4, ALL, "1.0"),
    Name::new(0x010B, 5, ALL, "2.0"),
    Name::new(0x010B, 6, ALL, "3.0"),
    Name::new(0x0117, 1, ALL, "Enable"),
    Name::new(0x0117, 2, ALL, "Disable"),
    Name::new(0x0118, 1, ALL, "Auto"),
    Name::new(0x0118, 2, ALL, "Off"),
    Name::new(0x011D, 1, ALL, "AF-S"),
    Name::new(0x011D, 2, ALL, "AF-C"),
    Name::new(0x011D, 3, ALL, "No restrictions"),
    Name::new(0x011E, 3, ALL, "Normal"),
    Name::new(0x0121, 1, ALL, "Single frame"),
    Name::new(0x0121, 2, ALL, "5 fps"),
    Name::new(0x0121, 6, ALL, "1 fps"),
    Name::new(0x0128, 1, ALL, "Release mode"),
    Name::new(0x0128, 2, ALL, "Frame count"),
    Name::new(0x0129, 1, ALL, "Prioritize frame advance rate"),
    Name::new(0x0129, 2, ALL, "Prioritize precise flash control"),
    Name::new(0x0134, 1, D6, "Preset focus point"),
    Name::new(0x0134, 2, D6, "AE lock (hold)"),
    Name::new(0x0134, 3, D6, "AE/AWB lock (hold)"),
    Name::new(0x0134, 4, D6, "AE lock (Reset on release)"),
    Name::new(0x0134, 5, D6, "FV lock"),
    Name::new(0x0134, 6, D6, "Preview"),
    Name::new(0x0134, 7, D6, "+ RAW"),
    Name::new(0x0134, 8, D6, "Framing grid"),
    Name::new(0x0134, 9, D6, "Virtual horizon"),
    Name::new(0x0134, 10, D6, "Voice memo"),
    Name::new(0x0134, 11, D6, "Playback"),
    Name::new(0x0134, 12, D6, "Filtered playback"),
    Name::new(0x0134, 13, D6, "Shooting menu bank"),
    Name::new(0x0134, 14, D6, "Shooting mode"),
    Name::new(0x0134, 15, D6, "Exposure compensation"),
    Name::new(0x0134, 16, D6, "Focus mode/AF-area mode"),
    Name::new(0x0134, 17, D6, "Choose image area"),
    Name::new(0x0134, 18, D6, "ISO sensitivity"),
    Name::new(0x0134, 19, D6, "Active D-Lighting"),
    Name::new(0x0134, 20, D6, "Metering"),
    Name::new(0x0134, 21, D6, "Exposure delay mode"),
    Name::new(0x0134, 22, D6, "Shutter spd & aperture lock"),
    Name::new(0x0134, 23, D6, "1 step spd/aperture"),
    Name::new(0x0134, 24, D6, "Rating"),
    Name::new(0x0134, 25, D6, "Rating"),
    Name::new(0x0134, 26, D6, "Rating"),
    Name::new(0x0134, 27, D6, "Rating"),
    Name::new(0x0134, 28, D6, "Rating"),
    Name::new(0x0134, 29, D6, "Rating"),
    Name::new(0x0134, 30, D6, "Rating"),
    Name::new(0x0134, 31, D6, "Choose non-CPU lens number"),
    Name::new(0x0134, 32, D6, "None"),
    Name::new(0x0135, 1, D6, "Voice memo"),
    Name::new(0x0135, 2, D6, "Select to send (wired LAN/WT)"),
    Name::new(0x0135, 3, D6, "Wired LAN/WT"),
    Name::new(0x0135, 4, D6, "MY MENU"),
    Name::new(0x0135, 5, D6, "Access top item in MY MENU"),
    Name::new(0x0135, 6, D6, "Filtered playback"),
    Name::new(0x0135, 7, D6, "Rating"),
    Name::new(0x0135, 8, D6, "Rating"),
    Name::new(0x0135, 9, D6, "Rating"),
    Name::new(0x0135, 10, D6, "Rating"),
    Name::new(0x0135, 11, D6, "Rating"),
    Name::new(0x0135, 12, D6, "Rating"),
    Name::new(0x0135, 13, D6, "Rating"),
    Name::new(0x0135, 14, D6, "None"),
    Name::new(0x0136, 1, D6, "AF-area mode > Single-point AF"),
    Name::new(0x0136, 2, D6, "AF-area mode > Dynamic-area AF (9 points)"),
    Name::new(0x0136, 3, D6, "AF-area mode > Dynamic-area AF (25 points)"),
    Name::new(0x0136, 4, D6, "AF-area mode > Dynamic-area AF (49 points)"),
    Name::new(0x0136, 5, D6, "AF-area mode > Dynamic-area AF (105 points)"),
    Name::new(0x0136, 6, D6, "AF-area mode > 3D-tracking"),
    Name::new(0x0136, 7, D6, "AF-area mode > Group-area AF"),
    Name::new(0x0136, 8, D6, "AF-area mode > Group-area AF (C1)"),
    Name::new(0x0136, 9, D6, "AF-area mode > Group-area AF (C2)"),
    Name::new(0x0136, 10, D6, "AF-area mode > Auto-area AF"),
    Name::new(0x0136, 11, D6, "AF-area mode + AF-ON > Single-point AF"),
    Name::new(
        0x0136,
        12,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (9 points)",
    ),
    Name::new(
        0x0136,
        13,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (25 points)",
    ),
    Name::new(
        0x0136,
        14,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (49 points)",
    ),
    Name::new(
        0x0136,
        15,
        D6,
        "AF-area mode + AF-ON > Dynamic-area AF (105 points)",
    ),
    Name::new(0x0136, 16, D6, "AF-area mode + AF-ON > 3D-tracking"),
    Name::new(0x0136, 17, D6, "AF-area mode + AF-ON > Group-area AF"),
    Name::new(0x0136, 18, D6, "AF-area mode + AF-ON > Group-area AF (C1)"),
    Name::new(0x0136, 19, D6, "AF-area mode + AF-ON > Group-area AF (C2)"),
    Name::new(0x0136, 20, D6, "AF-area mode + AF-ON > Auto-area AF"),
    Name::new(0x0136, 21, D6, "Same as AF-ON button"),
    Name::new(0x0136, 22, D6, "AF-ON"),
    Name::new(0x0136, 23, D6, "AF lock only"),
    Name::new(0x0136, 24, D6, "AE lock (hold)"),
    Name::new(0x0136, 25, D6, "AE/AWB lock (hold)"),
    Name::new(0x0136, 26, D6, "AE lock (Reset on release)"),
    Name::new(0x0136, 27, D6, "AE lock only"),
    Name::new(0x0136, 28, D6, "AE/AF lock"),
    Name::new(0x0136, 29, D6, "Recall shooting functions"),
    Name::new(0x0136, 30, D6, "None"),
    Name::new(0x0137, 1, D6, "Same as camera multi selector"),
    Name::new(0x0137, 2, D6, "Focus point selection"),
    Name::new(0x0138, 1, D6, "Shooting menu bank"),
    Name::new(0x0138, 2, D6, "Choose image area"),
    Name::new(0x0138, 3, D6, "Active D-Lighting"),
    Name::new(0x0138, 4, D6, "Metering"),
    Name::new(0x0138, 5, D6, "Exposure delay mode"),
    Name::new(0x0138, 6, D6, "Shutter spd & aperture lock"),
    Name::new(0x0138, 7, D6, "1 step spd/aperture"),
    Name::new(0x0138, 8, D6, "Choose non-CPU lens number"),
    Name::new(0x0138, 9, D6, "None"),
    Name::new(0x0139, 1, ALL, "Rating"),
    Name::new(0x0139, 2, ALL, "Select to send (wired LAN/WT)"),
    Name::new(0x0139, 3, ALL, "Protect"),
    Name::new(0x0139, 4, ALL, "Voice memo"),
    Name::new(0x0139, 5, ALL, "None"),
    Name::new(0x013B, 1, ALL, "Rating"),
    Name::new(0x013B, 2, ALL, "Select to send (wired LAN/WT)"),
    Name::new(0x013B, 3, ALL, "Protect"),
    Name::new(0x013B, 4, ALL, "Voice memo"),
    Name::new(0x013B, 5, ALL, "None"),
    Name::new(0x013D, 1, D6, "Record videos"),
    Name::new(0x013D, 2, D6, "MY MENU"),
    Name::new(0x013D, 3, D6, "Access top item in MY MENU"),
    Name::new(0x013D, 4, D6, "None"),
    Name::new(0x0150, 1, ALL, "Auto"),
    Name::new(0x0150, 2, ALL, "Mechanical shutter"),
    Name::new(0x0150, 3, ALL, "Electronic front-curtain shutter"),
    Name::new(0x0151, 1, Z30 | Z5 | Z7II | ZFC, "AF-ON"),
    Name::new(0x0151, 2, Z30 | Z5 | Z7II | ZFC, "AF lock only"),
    Name::new(0x0151, 3, Z30 | Z5 | Z7II | ZFC, "AE lock (hold)"),
    Name::new(
        0x0151,
        4,
        Z30 | Z5 | Z7II | ZFC,
        "AE lock (Reset on release)",
    ),
    Name::new(0x0151, 5, Z30 | Z5 | Z7II | ZFC, "AE lock only"),
    Name::new(0x0151, 6, Z30 | Z5 | Z7II | ZFC, "AE/AF lock"),
    Name::new(0x0151, 7, Z30 | Z5 | Z7II | ZFC, "FV lock"),
    Name::new(0x0151, 8, Z30 | Z5 | Z7II | ZFC, "Flash disable/enable"),
    Name::new(0x0151, 9, Z30 | Z5 | Z7II | ZFC, "Preview"),
    Name::new(0x0151, 10, Z30 | Z5 | Z7II | ZFC, "Matrix metering"),
    Name::new(
        0x0151,
        11,
        Z30 | Z5 | Z7II | ZFC,
        "Center-weighted metering",
    ),
    Name::new(0x0151, 12, Z30 | Z5 | Z7II | ZFC, "Spot metering"),
    Name::new(
        0x0151,
        13,
        Z30 | Z5 | Z7II | ZFC,
        "Highlight-weighted metering",
    ),
    Name::new(0x0151, 14, Z30 | Z5 | Z7II | ZFC, "Bracketing burst"),
    Name::new(0x0151, 15, Z7II, "Sync. release selection"),
    Name::new(0x0151, 16, Z7II, "Sync. release selection"),
    Name::new(0x0151, 19, Z30 | Z5 | Z7II | ZFC, "+ RAW"),
    Name::new(0x0151, 20, Z30 | Z5 | Z7II | ZFC, "Subject tracking"),
    Name::new(0x0151, 21, Z30 | Z5 | Z7II | ZFC, "Framing grid"),
    Name::new(0x0151, 25, Z30 | Z5 | Z7II | ZFC, "MY MENU"),
    Name::new(
        0x0151,
        26,
        Z30 | Z5 | Z7II | ZFC,
        "Access top item in MY MENU",
    ),
    Name::new(0x0151, 27, Z30 | Z5 | Z7II | ZFC, "Playback"),
    Name::new(0x0151, 28, Z30 | Z5 | Z7II | ZFC, "None"),
    Name::new(0x0158, 1, ALL, "ON"),
    Name::new(0x0158, 2, ALL, "OFF"),
    Name::new(0x0159, 1, ALL, "ON"),
    Name::new(0x0159, 2, ALL, "OFF"),
    Name::new(0x015C, 1, ALL, "Enable"),
    Name::new(0x015C, 2, ALL, "Disable"),
    Name::new(0x015E, 1, ALL, "CFexpress/XQD card slot"),
    Name::new(0x015E, 2, ALL, "SD card slot"),
    Name::new(0x015F, 1, ALL, "OFF"),
    Name::new(0x015F, 2, ALL, "ON"),
    Name::new(0x0160, 1, Z6II | Z7II, "AE lock (hold)"),
    Name::new(0x0160, 2, Z6II | Z7II, "AE lock (Reset on release)"),
    Name::new(0x0160, 3, Z6II | Z7II, "FV lock"),
    Name::new(0x0160, 4, Z6II | Z7II, "Preview"),
    Name::new(0x0160, 5, Z6II | Z7II, "+ RAW"),
    Name::new(0x0160, 6, Z6II | Z7II, "Subject tracking"),
    Name::new(0x0160, 7, Z6II | Z7II, "Silent photography"),
    Name::new(0x0160, 8, Z6II | Z7II, "Live view info display off"),
    Name::new(0x0160, 9, Z6II | Z7II, "Playback"),
    Name::new(0x0160, 10, Z6II | Z7II, "Choose image area"),
    Name::new(0x0160, 11, Z6II | Z7II, "Metering"),
    Name::new(0x0160, 12, Z6II | Z7II, "Flash mode/compensation"),
    Name::new(0x0160, 13, Z6II | Z7II, "Focus mode/AF-area mode"),
    Name::new(0x0160, 14, Z6II | Z7II, "Exposure delay mode"),
    Name::new(0x0160, 15, Z6II | Z7II, "Shutter spd & aperture lock"),
    Name::new(0x0160, 16, Z6II | Z7II, "Exposure compensation"),
    Name::new(0x0160, 17, Z6II | Z7II, "ISO sensitivity"),
    Name::new(0x0160, 18, Z6II | Z7II, "None"),
    Name::new(0x0161, 1, Z6II | Z7II, "Same as AF-ON button"),
    Name::new(0x0161, 2, Z6II | Z7II, "Select center focus point"),
    Name::new(0x0161, 3, Z6II | Z7II, "AF-ON"),
    Name::new(0x0161, 4, Z6II | Z7II, "AF lock only"),
    Name::new(0x0161, 5, Z6II | Z7II, "AE lock (hold)"),
    Name::new(0x0161, 6, Z6II | Z7II, "AE lock (Reset on release)"),
    Name::new(0x0161, 7, Z6II | Z7II, "AE lock only"),
    Name::new(0x0161, 8, Z6II | Z7II, "AE/AF lock"),
    Name::new(0x0161, 9, Z6II | Z7II, "Live view info display off"),
    Name::new(0x0161, 13, Z6II | Z7II, "None"),
    Name::new(0x0162, 1, Z6II | Z7II, "Same as camera multi selector"),
    Name::new(0x0162, 2, Z6II | Z7II, "Focus point selection"),
    Name::new(0x0164, 1, Z6II | Z7II, "Live view info display off"),
    Name::new(0x0164, 2, Z6II | Z7II, "Record videos"),
    Name::new(0x0164, 3, Z6II | Z7II, "Exposure compensation"),
    Name::new(0x0164, 4, Z6II | Z7II, "ISO sensitivity"),
    Name::new(0x0164, 5, Z6II | Z7II, "None"),
    Name::new(0x0165, 1, Z6II | Z7II, "Same as AF-ON button"),
    Name::new(0x0165, 2, Z6II | Z7II, "Select center focus point"),
    Name::new(0x0165, 3, Z6II | Z7II, "AF-ON"),
    Name::new(0x0165, 4, Z6II | Z7II, "AF lock only"),
    Name::new(0x0165, 5, Z6II | Z7II, "AE lock (hold)"),
    Name::new(0x0165, 6, Z6II | Z7II, "AE lock only"),
    Name::new(0x0165, 7, Z6II | Z7II, "AE/AF lock"),
    Name::new(0x0165, 8, Z6II | Z7II, "Live view info display off"),
    Name::new(0x0165, 12, Z6II | Z7II, "Record videos"),
    Name::new(0x0165, 13, Z6II | Z7II, "None"),
    Name::new(0x016D, 1, ALL, "ON"),
    Name::new(0x016D, 2, ALL, "OFF"),
    Name::new(0x016F, 1, ALL, "Single-point AF"),
    Name::new(0x016F, 2, ALL, "Wide-area AF (S)"),
    Name::new(0x016F, 3, ALL, "Wide-area AF (L)"),
    Name::new(0x016F, 4, ALL, "Wide-area AF (L-people)"),
    Name::new(0x016F, 5, ALL, "Wide-area AF (L-animals)"),
    Name::new(0x016F, 6, ALL, "Auto-area AF"),
    Name::new(0x016F, 7, ALL, "Auto-area AF (people)"),
    Name::new(0x016F, 8, ALL, "Auto-area AF (animals)"),
    Name::new(0x0170, 1, ALL, "OFF"),
    Name::new(0x0170, 2, ALL, "ON"),
];

/// Reads `data` as the fuzz target of the record does. Its first byte
/// picks the byte order, big-endian where its high bit is set, and the
/// body: its low four bits index [`BODIES`], and 12 to 15 give a file with
/// no Model. The rest is the record.
///
/// Whatever `data` holds, this must return, never panic, and give at most
/// one setting per item, in the order of the items.
#[cfg(any(test, fuzzing))]
pub(in crate::formats) fn fuzz(data: &[u8]) {
    let Some((&first, record)) = data.split_first() else {
        return;
    };
    let order = if first & 0x80 == 0 {
        ByteOrder::Little
    } else {
        ByteOrder::Big
    };
    let model = BODIES
        .get(usize::from(first & 0x0F))
        .map(|&(model, _)| model);
    let settings = read(record, order, model);
    let items: Vec<MenuItem> = settings.iter().map(MenuSetting::item).collect();
    assert!(items.windows(2).all(|pair| pair[0] < pair[1]), "{items:?}");
    for setting in &settings {
        assert_eq!(
            setting.origin(),
            MenuSettingOrigin::SettingsRecord,
            "{setting:?}"
        );
        let item = setting.item();
        let _ = (
            setting.value(),
            setting.value_name(),
            item.menu(),
            item.under(),
        );
        let _ = (item.to_string(), setting.name());
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::RULE_FREE_ROWS;
    use super::*;
    use crate::metadata::menu_settings::ALL_ITEMS;
    use crate::testing::format_notes;
    use std::collections::BTreeMap;

    /// Both byte orders: the record follows the MakerNote's.
    const ORDERS: [ByteOrder; 2] = [ByteOrder::Little, ByteOrder::Big];

    /// The bytes of `value` in `order`.
    fn u16_in(order: ByteOrder, value: u16) -> [u8; 2] {
        match order {
            ByteOrder::Little => value.to_le_bytes(),
            ByteOrder::Big => value.to_be_bytes(),
        }
    }

    /// The bytes of `value` in `order`.
    fn u32_in(order: ByteOrder, value: u32) -> [u8; 4] {
        match order {
            ByteOrder::Little => value.to_le_bytes(),
            ByteOrder::Big => value.to_be_bytes(),
        }
    }

    /// A record in `order` as a Z body writes it, whose head counts
    /// `count` records, followed by `records`, each a tag, a type and a
    /// value.
    fn record_counting(order: ByteOrder, count: u32, records: &[(u16, u16, u32)]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"0100");
        bytes.extend_from_slice(&u32_in(order, 2));
        bytes.extend_from_slice(b"0100");
        bytes.extend_from_slice(&u32_in(order, 1));
        bytes.extend_from_slice(b"0200");
        bytes.extend_from_slice(&u32_in(order, count));
        for &(tag, kind, value) in records {
            bytes.extend_from_slice(&u16_in(order, tag));
            bytes.extend_from_slice(&u16_in(order, kind));
            bytes.extend_from_slice(&u32_in(order, value));
        }
        bytes
    }

    /// A record in `order` holding `records`, each a tag and a value of
    /// the type every file writes.
    fn record(order: ByteOrder, records: &[(u16, u32)]) -> Vec<u8> {
        let typed: Vec<(u16, u16, u32)> = records
            .iter()
            .map(|&(tag, value)| (tag, RECORD_TYPE, value))
            .collect();
        record_counting(order, u32::try_from(typed.len()).unwrap(), &typed)
    }

    /// Each setting of `settings`: its item, its value and its value's
    /// name.
    fn listed(settings: &MenuSettings) -> Vec<(MenuItem, i64, Option<String>)> {
        settings
            .iter()
            .map(|setting| {
                let name = setting.value_name().map(str::to_owned);
                (setting.item(), setting.value(), name)
            })
            .collect()
    }

    /// `name` as a value's name, owned, as [`listed`] gives it.
    fn named(name: &str) -> Option<String> {
        Some(name.to_owned())
    }

    #[test]
    fn a_built_record_reads_back_setting_by_setting_in_the_items_order() {
        for order in ORDERS {
            // Out of the items' order, as 10 of the 12 bodies write it.
            let bytes = record(
                order,
                &[
                    (0x00A0, 12),  // Fn1 button: Spot metering on the Z 7II
                    (0x003F, 200), // Maximum shots per burst: a number
                    (0x000B, 2),   // Photo flicker reduction: OFF
                    (0x00D4, 1),   // Shooting menu bank: A
                ],
            );
            let settings = read(&bytes, order, Some("NIKON Z 7_2"));
            assert_eq!(
                listed(&settings),
                [
                    (MenuItem::ShootingMenuBank, 1, named("A")),
                    (MenuItem::PhotoFlickerReduction, 2, named("OFF")),
                    (MenuItem::MaximumShotsPerBurst, 200, None),
                    (MenuItem::Fn1Button, 12, named("Spot metering")),
                ],
                "{order:?}"
            );
            assert!(
                settings
                    .iter()
                    .all(|setting| setting.origin() == MenuSettingOrigin::SettingsRecord)
            );
        }
    }

    #[test]
    fn a_count_that_runs_past_the_record_gives_an_empty_list() {
        for order in ORDERS {
            let records = [(0x000B, RECORD_TYPE, 2), (0x00D4, RECORD_TYPE, 1)];
            assert_eq!(
                read(&record_counting(order, 2, &records), order, None).len(),
                2
            );
            for count in [3, 1_000, u32::MAX] {
                let bytes = record_counting(order, count, &records);
                assert!(read(&bytes, order, None).is_empty(), "{order:?}, {count}");
            }
        }
    }

    #[test]
    fn a_record_cut_inside_its_head_or_a_record_gives_an_empty_list() {
        for order in ORDERS {
            let whole = record(order, &[(0x000B, 2), (0x00D4, 1)]);
            assert_eq!(read(&whole, order, None).len(), 2);
            for len in 0..whole.len() {
                let cut = &whole[..len];
                assert!(read(cut, order, None).is_empty(), "{order:?}, {len} bytes");
            }
        }
    }

    #[test]
    fn a_head_of_another_version_gives_an_empty_list() {
        for order in ORDERS {
            let whole = record(order, &[(0x000B, 2)]);
            for at in [0, 8] {
                let mut other = whole.clone();
                other[at..at + 4].copy_from_slice(b"0101");
                assert!(read(&other, order, None).is_empty(), "{order:?}, {at}");
            }
            // The third group's digits are the firmware's, any of them.
            let mut firmware = whole.clone();
            firmware[16..20].copy_from_slice(b"0170");
            assert_eq!(read(&firmware, order, None).len(), 1, "{order:?}");
        }
    }

    #[test]
    fn a_record_of_another_type_is_left_out() {
        for order in ORDERS {
            let records = [(0x000B, 0x0004, 2), (0x00D4, RECORD_TYPE, 1)];
            let settings = read(&record_counting(order, 2, &records), order, None);
            assert_eq!(
                listed(&settings),
                [(MenuItem::ShootingMenuBank, 1, named("A"))]
            );
        }
        // A little-endian record read as big-endian: every type reads
        // 0x0004, so nothing is read.
        let little = record(ByteOrder::Little, &[(0x000B, 2), (0x00D4, 1)]);
        assert!(read(&little, ByteOrder::Big, None).is_empty());
    }

    #[test]
    fn a_setting_recorded_twice_is_given_once_where_its_values_agree_and_never_where_they_differ() {
        let order = ByteOrder::Little;
        let model = Some("NIKON D780");
        // The same value twice.
        let settings = read(&record(order, &[(0x000B, 2), (0x000B, 2)]), order, model);
        assert_eq!(
            listed(&settings),
            [(MenuItem::PhotoFlickerReduction, 2, named("OFF"))]
        );
        // As every D780 file records Output data depth: 5, then 1.
        let settings = read(
            &record(order, &[(0x0102, 5), (0x000B, 2), (0x0102, 1)]),
            order,
            model,
        );
        assert_eq!(
            listed(&settings),
            [(MenuItem::PhotoFlickerReduction, 2, named("OFF"))]
        );
        // A third value, equal to the first, does not bring it back.
        let settings = read(
            &record(order, &[(0x0102, 5), (0x0102, 1), (0x0102, 5)]),
            order,
            model,
        );
        assert!(settings.is_empty());
        // Two tags of one setting, as the D6's 0x0120 and the others'
        // 0x003E for Continuous low-speed: each body reads its own, so the
        // two codes, of two lists, are never compared.
        let both = record(order, &[(0x003E, 4), (0x0120, 6)]);
        let settings = read(&both, order, model);
        assert_eq!(listed(&settings), [(MenuItem::ContinuousLowSpeed, 4, None)]);
        let settings = read(&both, order, Some("NIKON D6"));
        assert_eq!(listed(&settings), [(MenuItem::ContinuousLowSpeed, 6, None)]);
        // A body the pages do not name reads neither.
        assert!(read(&both, order, None).is_empty());
    }

    #[test]
    fn a_code_off_its_list_keeps_its_value_and_has_no_name() {
        let order = ByteOrder::Little;
        let settings = read(
            &record(order, &[(0x000B, 9), (0x0063, 4)]),
            order,
            Some("NIKON D6"),
        );
        assert_eq!(
            listed(&settings),
            [
                (MenuItem::PhotoFlickerReduction, 9, None),
                (MenuItem::Language, 4, None),
            ]
        );
    }

    #[test]
    fn a_tag_the_pages_do_not_name_stays_out() {
        let order = ByteOrder::Little;
        // 0x00FE has no documented meaning; every D780 file holds it.
        let settings = read(
            &record(order, &[(0x00FE, 2), (0x00FE, 6)]),
            order,
            Some("NIKON D780"),
        );
        assert!(settings.is_empty());
    }

    #[test]
    fn a_tag_holds_its_setting_and_a_code_its_name_by_the_body() {
        let order = ByteOrder::Little;
        let bytes = record(order, &[(0x00B1, 1), (0x001D, 2)]);
        let settings = |model| listed(&read(&bytes, order, model));
        // The D6's video Preview button, and its list's name for code 2.
        assert_eq!(
            settings(Some("NIKON D6")),
            [
                (MenuItem::AfCPrioritySelection, 2, named("Release + focus")),
                (
                    MenuItem::VideoPreviewButton,
                    1,
                    named("Power aperture (open)")
                ),
            ]
        );
        // The Z bodies' video Fn1 button, and their list's name.
        assert_eq!(
            settings(Some("NIKON Z 6")),
            [
                (MenuItem::AfCPrioritySelection, 2, named("Focus")),
                (MenuItem::VideoFn1Button, 1, named("Power aperture (open)")),
            ]
        );
        // Neither list names the D850: no setting for 0x00B1, and code 2,
        // which the lists name otherwise, no name.
        let unnamed = [(MenuItem::AfCPrioritySelection, 2, None)];
        assert_eq!(settings(Some("NIKON D850")), unnamed);
        // Nor a body the pages do not name, or a file with no Model.
        assert_eq!(settings(Some("NIKON Z 9")), unnamed);
        assert_eq!(settings(None), unnamed);
    }

    #[test]
    fn a_sensitivity_is_named_by_its_bodys_list_or_where_the_lists_agree_up_to_it() {
        let order = ByteOrder::Little;
        let one = |tag, code, model| listed(&read(&record(order, &[(tag, code)]), order, model));
        let photo = |code: u32, name| [(MenuItem::MaximumSensitivity, i64::from(code), name)];
        let flash =
            |code: u32, name| [(MenuItem::MaximumSensitivityWithFlash, i64::from(code), name)];
        let video = |code: u32, name| [(MenuItem::VideoMaximumSensitivity, i64::from(code), name)];
        // Code 5 is ISO 400 in the D6's list, ISO 200 in the Z 7 and
        // Z 7II's; video code 34 is 64000 in one, Hi 0.3 in the other.
        assert_eq!(one(0x0001, 5, Some("NIKON D6")), photo(5, named("400")));
        assert_eq!(
            one(0x0001, 45, Some("NIKON D6")),
            photo(45, named("Hi 5.0"))
        );
        assert_eq!(one(0x000D, 34, Some("NIKON D6")), video(34, named("64000")));
        for model in [Some("NIKON Z 7"), Some("NIKON Z 7_2")] {
            assert_eq!(one(0x0001, 5, model), photo(5, named("200")), "{model:?}");
            assert_eq!(one(0x0002, 6, model), flash(6, named("200")), "{model:?}");
            assert_eq!(
                one(0x000D, 34, model),
                video(34, named("Hi 0.3")),
                "{model:?}"
            );
            // Code 3 is on the D6's lists alone.
            assert_eq!(one(0x000D, 3, model), video(3, None), "{model:?}");
        }
        // Every other body: the photo and flash lists differ from their
        // first step, so no step is named, Hi 0.3 at 38 in both included;
        // the video lists agree up to 29, ISO 25600, and no further.
        for model in [
            Some("NIKON D850"),
            Some("NIKON Z 6"),
            Some("NIKON Z 30"),
            None,
        ] {
            assert_eq!(one(0x0001, 5, model), photo(5, None), "{model:?}");
            assert_eq!(one(0x0001, 38, model), photo(38, None), "{model:?}");
            let same = named("Same as without flash");
            assert_eq!(one(0x0002, 1, model), flash(1, same), "{model:?}");
            assert_eq!(one(0x0002, 6, model), flash(6, None), "{model:?}");
            assert_eq!(one(0x000D, 1, model), video(1, named("200")), "{model:?}");
            assert_eq!(
                one(0x000D, 29, model),
                video(29, named("25600")),
                "{model:?}"
            );
            assert_eq!(one(0x000D, 33, model), video(33, None), "{model:?}");
            assert_eq!(one(0x000D, 34, model), video(34, None), "{model:?}");
        }
    }

    #[test]
    fn a_bracketing_program_is_named_but_for_adl_and_an_increment_for_exposure_bracketing_alone() {
        let order = ByteOrder::Little;
        let one = |tag, code, model| listed(&read(&record(order, &[(tag, code)]), order, model));
        let shots =
            |code: u32, name| [(MenuItem::AutoBracketingNumberOfShots, i64::from(code), name)];
        let increment =
            |code: u32, name| [(MenuItem::AutoBracketingIncrement, i64::from(code), name)];
        for model in [
            Some("NIKON D6"),
            Some("NIKON Z 30"),
            Some("NIKON Z 7"),
            None,
        ] {
            // AE and flash bracketing's codes, then white balance's; 19 is
            // disabled in one list and not applicable in the other.
            for (code, name) in [(19, "0F"), (15, "+3F"), (21, "5F"), (1, "B3F"), (5, "0F")] {
                assert_eq!(
                    one(0x010A, code, model),
                    shots(code, named(name)),
                    "{model:?}"
                );
            }
            // ADL bracketing's codes are documented by their low four bits
            // alone; 24 is on no list.
            for code in [10, 12, 14, 24] {
                assert_eq!(one(0x010A, code, model), shots(code, None), "{model:?}");
            }
            // The increments are listed for AE and flash bracketing alone:
            // codes 1 to 3 of the bracketing set, 0x0109.
            let with_set = |set, code| {
                let settings = read(
                    &record(order, &[(0x0109, set), (0x010B, code)]),
                    order,
                    model,
                );
                let increment = settings.setting(MenuItem::AutoBracketingIncrement);
                increment.map(|setting| setting.value_name().map(str::to_owned))
            };
            for set in [1, 2, 3] {
                assert_eq!(with_set(set, 4), Some(named("1.0")), "{model:?}, set {set}");
                // 0.5 EV, which the guides print at no step size.
                assert_eq!(with_set(set, 3), Some(None), "{model:?}, set {set}");
            }
            // White balance and ADL bracketing, or no set recorded.
            for set in [4, 5] {
                assert_eq!(with_set(set, 4), Some(None), "{model:?}, set {set}");
            }
            assert_eq!(one(0x010B, 4, model), increment(4, None), "{model:?}");
        }
    }

    #[test]
    fn a_minimum_shutter_speed_is_named_on_every_body_but_auto_made_slower_or_faster() {
        let order = ByteOrder::Little;
        // Codes 1, 2, 4 and 5 are Auto made slower or faster, which the
        // guides show on a scale; 58 is on no list.
        let speeds = [
            (3, named("Auto")),
            (6, named("1/4000 s")),
            (20, named("1/160 s")),
            (57, named("30 s")),
            (1, None),
            (5, None),
            (58, None),
        ];
        for model in [
            Some("NIKON D6"),
            Some("NIKON Z 7"),
            Some("NIKON D850"),
            None,
        ] {
            for (code, name) in speeds.clone() {
                let settings = read(&record(order, &[(0x0003, code)]), order, model);
                assert_eq!(
                    listed(&settings),
                    [(MenuItem::MinimumShutterSpeed, i64::from(code), name)],
                    "{model:?}, code {code}"
                );
            }
        }
    }

    #[test]
    fn a_role_is_named_only_for_the_bodies_whose_guide_offers_it() {
        let order = ByteOrder::Little;
        let bytes = record(order, &[(0x00A0, 21)]);
        let name = |model| {
            let settings = read(&bytes, order, Some(model));
            settings
                .setting(MenuItem::Fn1Button)
                .map(|setting| setting.value_name().map(str::to_owned))
        };
        // Silent photography: the Z 7II's guide offers it on Fn1.
        assert_eq!(
            name("NIKON Z 7_2"),
            Some(Some("Silent photography".to_owned()))
        );
        // The Z 5's list holds the code; its guide does not offer the role.
        assert_eq!(name("NIKON Z 5"), Some(None));
        // The Z 7's files contradict its list: none of its codes is named.
        assert_eq!(name("NIKON Z 7"), Some(None));
        let bytes = record(order, &[(0x00A0, 12)]);
        let settings = read(&bytes, order, Some("NIKON Z 7"));
        assert_eq!(listed(&settings), [(MenuItem::Fn1Button, 12, None)]);
        // A body the pages do not name gets no role's name.
        let settings = read(&bytes, order, Some("NIKON Z 9"));
        assert_eq!(listed(&settings), [(MenuItem::Fn1Button, 12, None)]);
    }

    #[test]
    fn a_role_whose_second_step_has_no_name_is_named_by_the_role_alone() {
        let order = ByteOrder::Little;
        let bytes = record(order, &[(0x00A0, 45), (0x00A2, 15)]);
        let settings = read(&bytes, order, Some("NIKON Z 7_2"));
        assert_eq!(
            listed(&settings),
            [
                (MenuItem::Fn1Button, 45, named("Rating")),
                (MenuItem::Fn2Button, 15, named("Sync. release selection")),
            ]
        );
    }

    #[test]
    fn the_tables_are_sorted_for_their_lookups() {
        assert!(TAGS.windows(2).all(|pair| pair[0].tag <= pair[1].tag));
        assert!(
            NAMES
                .windows(2)
                .all(|pair| (pair[0].tag, pair[0].code) <= (pair[1].tag, pair[1].code))
        );
        // A tag's rows, and a code's, are for bodies apart.
        for pair in TAGS.windows(2) {
            if pair[0].tag == pair[1].tag {
                assert_eq!(pair[0].bodies & pair[1].bodies, 0, "{pair:?}");
            }
        }
        for pair in NAMES.windows(2) {
            if (pair[0].tag, pair[0].code) == (pair[1].tag, pair[1].code) {
                assert_eq!(pair[0].bodies & pair[1].bodies, 0, "{pair:?}");
            }
        }
        // Every name belongs to a tag of the table.
        assert!(
            NAMES
                .iter()
                .all(|name| TAGS.iter().any(|row| row.tag == name.tag))
        );
        // A body reads each setting from one tag at most.
        for bit in (0..13).map(|shift| 1u16 << shift) {
            for &(_, item) in ALL_ITEMS {
                let tags = TAGS
                    .iter()
                    .filter(|row| row.item == item && row.bodies & bit != 0)
                    .count();
                assert!(tags <= 1, "{item:?} on {bit:#x}");
            }
        }
    }

    #[test]
    fn opening_a_file_reads_its_record_named_for_its_model() {
        use super::super::NIKON_SETTINGS;
        use super::super::testing::{AT, ORDERS as FILE_ORDERS, TAIL, entry_at, metadata_of};
        use super::super::testing::{nikon_file_with, tags_block, whole};
        use crate::containers::tiff::tags::{MAKER_NOTE, MODEL};
        use crate::tiff_builder::{Order, UNDEFINED};

        for order in FILE_ORDERS {
            let byte_order = match order {
                Order::Little => ByteOrder::Little,
                Order::Big => ByteOrder::Big,
            };
            let bytes = record(byte_order, &[(0x00B1, 1), (0x000B, 2)]);
            let block = tags_block(order, |inner, ifd| {
                inner.undefined(ifd, NIKON_SETTINGS, &bytes);
            })
            .0;
            let count = whole(&block);
            let file = |model: Option<&str>| {
                nikon_file_with(order, AT, &block, TAIL, |builder, ifd0, exif| {
                    if let Some(model) = model {
                        builder.ascii(ifd0, MODEL, model);
                    }
                    entry_at(builder, exif, MAKER_NOTE, UNDEFINED, AT, count);
                })
            };
            let metadata = metadata_of(file(Some("NIKON D6")));
            assert_eq!(
                listed(metadata.menu_settings()),
                [
                    (MenuItem::PhotoFlickerReduction, 2, named("OFF")),
                    (
                        MenuItem::VideoPreviewButton,
                        1,
                        named("Power aperture (open)")
                    ),
                ],
                "{order:?}"
            );
            let metadata = metadata_of(file(None));
            assert_eq!(
                listed(metadata.menu_settings()),
                [(MenuItem::PhotoFlickerReduction, 2, named("OFF"))],
                "{order:?}"
            );
        }
    }

    /// The seeds of the fuzz target, each a first byte picking the body
    /// and the byte order, then a record: a D6's, little-endian, with a
    /// role and a code named for the D6 alone; a Z 7II's, big-endian, with
    /// roles and a setting recorded twice; and one of a body the pages do
    /// not name.
    fn seeds() -> Vec<(&'static str, Vec<u8>)> {
        let seed = |first: u8, order: ByteOrder, records: &[(u16, u32)]| {
            let mut bytes = vec![first];
            bytes.extend(record(order, records));
            bytes
        };
        vec![
            (
                "d6.bin",
                seed(
                    0x00,
                    ByteOrder::Little,
                    &[
                        (0x00D4, 1),
                        (0x001D, 2),
                        (0x00B1, 1),
                        (0x0120, 6),
                        (0x00A0, 50),
                    ],
                ),
            ),
            (
                "z7ii-big.bin",
                seed(
                    0x8A,
                    ByteOrder::Big,
                    &[
                        (0x00A0, 45),
                        (0x00A2, 15),
                        (0x000B, 2),
                        (0x000B, 2),
                        (0x003F, 200),
                    ],
                ),
            ),
            (
                "other.bin",
                seed(
                    0x0C,
                    ByteOrder::Little,
                    &[(0x00B3, 1), (0x0063, 4), (0x00FE, 2)],
                ),
            ),
        ]
    }

    /// Where the seed files live, under the crate's root.
    fn seeds_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/menu_settings")
    }

    #[test]
    fn the_fuzz_entry_holds_on_its_seeds() {
        for (name, seed) in seeds() {
            crate::formats::fuzz_menu_settings(&seed);
            // Each seed cut short anywhere, and with its first byte
            // changed, holds too.
            for len in 0..seed.len() {
                crate::formats::fuzz_menu_settings(&seed[..len]);
            }
            for first in 0..=u8::MAX {
                let mut other = seed.clone();
                other[0] = first;
                crate::formats::fuzz_menu_settings(&other);
            }
            // The seed's record gives settings.
            let order = if seed[0] & 0x80 == 0 {
                ByteOrder::Little
            } else {
                ByteOrder::Big
            };
            assert!(!read(&seed[1..], order, None).is_empty(), "{name}");
        }
    }

    /// Writes the seeds to `fuzz/seeds/menu_settings`. Run it by hand
    /// after changing a seed: `cargo test write_fuzz_seeds -- --ignored`,
    /// which writes the other targets' seeds too.
    #[test]
    #[ignore = "writes the seed files; run it to regenerate them"]
    fn write_fuzz_seeds() {
        let dir = seeds_dir();
        std::fs::create_dir_all(&dir).unwrap();
        for (name, bytes) in seeds() {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
    }

    /// The committed seed files hold the seeds' bytes. Skipped where
    /// `fuzz/Cargo.toml` is missing, as in the packaged crate; with it,
    /// every seed file must exist and match.
    #[test]
    fn the_menu_settings_fuzz_seeds_match_the_records() {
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
            let committed = std::fs::read(dir.join(name)).ok();
            assert!(
                committed.as_deref() == Some(&bytes[..]),
                "fuzz/seeds/menu_settings/{name} is missing or differs from its records: \
                 regenerate it with `cargo test write_fuzz_seeds -- --ignored`"
            );
        }
    }

    // ---- The tables against the pages ----------------------------------

    /// The bodies as the pages write them, and their bits.
    const PAGE_BODIES: [(&str, u16); 12] = [
        ("D6", D6),
        ("D7500", D7500),
        ("D780", D780),
        ("D850", D850),
        ("Z 30", Z30),
        ("Z 5", Z5),
        ("Z 50", Z50),
        ("Z 6", Z6),
        ("Z 6II", Z6II),
        ("Z 7", Z7),
        ("Z 7II", Z7II),
        ("Z fc", ZFC),
    ];

    /// The guides as the pages write them, and the bodies each is the
    /// guide of among those that write the record.
    const PAGE_GUIDES: [(&str, u16); 13] = [
        ("D6", D6),
        ("D7500", D7500),
        ("D780", D780),
        ("D850", D850),
        ("Z 30", Z30),
        ("Z 5", Z5),
        ("Z 50", Z50),
        ("Z fc", ZFC),
        ("Z 7II/Z 6II", Z7II | Z6II),
        ("Z 7/Z 6", Z7 | Z6),
        ("Z 8", 0),
        ("Z 9", 0),
        ("Z6III", 0),
    ];

    /// The bodies of a list such as `D6, Z 5`.
    fn bodies_of(list: &str) -> u16 {
        list.split(", ")
            .map(|body| {
                let found = PAGE_BODIES.iter().find(|(name, _)| *name == body);
                found.unwrap_or_else(|| panic!("body {body:?}")).1
            })
            .fold(0, |bits, bit| bits | bit)
    }

    /// The bodies whose guides a list such as `Z fc, Z 7II/Z 6II and Z 5`
    /// names.
    fn guides_of(list: &str) -> u16 {
        list.split(", ")
            .flat_map(|part| part.split(" and "))
            .map(|guide| {
                let found = PAGE_GUIDES.iter().find(|(name, _)| *name == guide);
                found.unwrap_or_else(|| panic!("guide {guide:?}")).1
            })
            .fold(0, |bits, bit| bits | bit)
    }

    /// The cells of a row of a Markdown table, trimmed.
    fn cells(line: &str) -> Vec<&str> {
        line.trim()
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect()
    }

    /// The part of `text` from `start` up to `end`.
    fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
        let from = text.find(start).unwrap();
        let to = from + text[from..].find(end).unwrap();
        &text[from..to]
    }

    /// The rows of section 3 that the record holds, in order: each row's
    /// number and its tags, each with the bodies the row lists for it.
    fn held_rows(notes: &str) -> Vec<(u32, Vec<(u16, u16)>)> {
        let mut rows = Vec::new();
        let mut custom = false;
        for line in between(notes, "\n## 3. The settings", "\n## 4. The values").lines() {
            if let Some(heading) = line.strip_prefix("### ") {
                custom = heading == "Custom settings menu";
                continue;
            }
            let row = cells(line);
            let Some(number) = row.first().and_then(|first| first.parse().ok()) else {
                continue;
            };
            let record = if custom { row[6] } else { row[5] };
            if record == "—" {
                continue;
            }
            let tags = record
                .split("; ")
                .map(|part| {
                    let (tag, bodies) = part.split_once(": ").unwrap();
                    let tag = tag.trim_matches('`').trim_start_matches("0x");
                    (u16::from_str_radix(tag, 16).unwrap(), bodies_of(bodies))
                })
                .collect();
            rows.push((number, tags));
        }
        rows
    }

    /// Each tag's uses: the rows it is in, each with the bodies it holds
    /// that row's setting on. A tag that is its row's only tag and in no
    /// other row holds it on every body; a tag in two rows, or one of two
    /// tags of a row, on the bodies the row lists for it.
    fn tag_uses(rows: &[(u32, Vec<(u16, u16)>)]) -> BTreeMap<u16, Vec<(u32, u16)>> {
        let mut uses: BTreeMap<u16, Vec<(u32, u16)>> = BTreeMap::new();
        let mut shared = Vec::new();
        for (row, tags) in rows {
            for &(tag, bodies) in tags {
                uses.entry(tag).or_default().push((*row, bodies));
            }
            if tags.len() > 1 {
                shared.extend(tags.iter().map(|&(tag, _)| tag));
            }
        }
        for (tag, rows) in &mut uses {
            if let [(_, bodies)] = rows.as_mut_slice()
                && !shared.contains(tag)
            {
                *bodies = ALL;
            }
        }
        uses
    }

    /// `name` without the guide the pages write after it in brackets
    /// where the name is another guide's words than the row's.
    fn unmarked(name: &str) -> &str {
        PAGE_GUIDES
            .iter()
            .find_map(|(guide, _)| {
                name.strip_suffix(')')
                    .and_then(|name| name.strip_suffix(guide))
                    .and_then(|name| name.strip_suffix(" ("))
            })
            .unwrap_or(name)
    }

    /// Adds `name` for `tag`'s `code` on each body of `bodies`, checking
    /// that no body takes two names.
    fn add(
        names: &mut BTreeMap<(u16, u32, u16), String>,
        (tag, code): (u16, u32),
        bodies: u16,
        name: &str,
    ) {
        for bit in (0..13).map(|shift| 1u16 << shift) {
            if bodies & bit != 0 {
                let earlier = names.insert((tag, code, bit), name.to_owned());
                assert!(
                    earlier.is_none_or(|earlier| earlier == name),
                    "{tag:#06x} {code}"
                );
            }
        }
    }

    /// The names section 4 of the settings page gives the record's codes.
    fn settings_page_names(
        notes: &str,
        rows: &[(u32, Vec<(u16, u16)>)],
        uses: &BTreeMap<u16, Vec<(u32, u16)>>,
        names: &mut BTreeMap<(u16, u32, u16), String>,
    ) {
        let mut current = 0;
        for line in between(notes, "\n## 4. The values", "\n## 5. ").lines() {
            if !line.starts_with("| ") || line.starts_with("| # ") {
                continue;
            }
            let row = cells(line);
            if let Ok(number) = row[0].parse() {
                current = number;
            }
            let (source, code, name) = (row[2], row[3], row[4]);
            // These rows give every code its name or its reason (#273).
            assert!(
                !(RULE_FREE_ROWS.contains(&current) && name == "by the rule below"),
                "row {current} names a code by a rule"
            );
            let bodies = match source {
                "0x004E" => ALL,
                "0x004E, D6" => D6,
                "0x004E, Z bodies to November 2021" => Z_LIST,
                "0x004E, D7500, D780, D850, Z 30" => D7500 | D780 | D850 | Z30 | OTHER,
                "0x004E, Z 7 and Z 7II" => Z7_LIST,
                "0x004E, other bodies" => ALL & !(D6 | Z7_LIST),
                _ => continue,
            };
            let Ok(code) = code.parse() else {
                continue;
            };
            if name == "no name" || name == "by the rule below" {
                continue;
            }
            let (_, tags) = rows.iter().find(|(number, _)| *number == current).unwrap();
            for &(tag, _) in tags {
                let used = uses[&tag]
                    .iter()
                    .filter(|(row, _)| *row == current)
                    .fold(0, |bits, (_, bodies)| bits | bodies);
                add(names, (tag, code), bodies & used, unmarked(name));
            }
        }
    }

    /// The names section 3 of the roles page gives the codes of the
    /// record's button tags.
    fn roles_page_names(
        roles: &str,
        rows: &[(u32, Vec<(u16, u16)>)],
        uses: &BTreeMap<u16, Vec<(u32, u16)>>,
        names: &mut BTreeMap<(u16, u32, u16), String>,
    ) {
        let lists = between(roles, "\n## 3. The lists", "\n## 4. ");
        for block in lists.split("\n### ").skip(1) {
            let title = block.lines().next().unwrap().trim();
            let Some(tag) = title.strip_prefix("0x") else {
                continue; // a menu block's list
            };
            let tag = u16::from_str_radix(tag, 16).unwrap();
            let used = uses[&tag].iter().fold(0, |bits, (_, bodies)| bits | bodies);
            // A tag's one list is for the bodies that record it: those the
            // settings page lists for it.
            let listed = rows
                .iter()
                .flat_map(|(_, tags)| tags)
                .filter(|&&(listed, _)| listed == tag)
                .fold(0, |bits, (_, bodies)| bits | bodies);
            let lines: Vec<&str> = block
                .lines()
                .filter(|line| line.starts_with("| "))
                .collect();
            let head = cells(lines[0]);
            let columns = &head[1..head.len() - 1];
            let own_z6_z7 = columns.contains(&"The Z 6 and Z 7's list");
            let column_bodies: Vec<u16> = columns
                .iter()
                .map(|&column| match column {
                    "Role" => listed,
                    "The D6's list" => D6,
                    "The Z 6 and Z 7's list" => Z6 | Z7,
                    "The Z bodies' list" if own_z6_z7 => Z_LIST & !(Z6 | Z7),
                    "The Z bodies' list" => Z_LIST,
                    bodies => bodies_of(bodies),
                })
                .collect();
            // The separator row starts `|---`, so `lines` lacks it.
            let rows: Vec<Vec<&str>> = lines[1..].iter().map(|line| cells(line)).collect();
            // The bodies whose files contradict the lists: none of their
            // codes is named.
            let mut contradicting = 0;
            for row in &rows {
                // Such as `Z 6II: 6 (no list); no list gives the code`.
                for held in row[row.len() - 1].split([',', ';']) {
                    if let Some((body, _)) = held.trim().split_once(" (no list)") {
                        let (body, _) = body.split_once(": ").unwrap();
                        contradicting |= bodies_of(body);
                    }
                }
            }
            for row in &rows {
                let code = row[0].parse().unwrap();
                for (&cell, &bodies) in row[1..row.len() - 1].iter().zip(&column_bodies) {
                    let (cell, bodies) = match cell
                        .strip_suffix(" only)")
                        .and_then(|cell| cell.rsplit_once(" ("))
                    {
                        Some((cell, guides)) => (cell, bodies & guides_of(guides)),
                        None => (cell, bodies),
                    };
                    let name = match cell {
                        "—" | "no name" => continue,
                        cell => cell.strip_suffix(" > no name").unwrap_or(cell),
                    };
                    add(names, (tag, code), bodies & used & !contradicting, name);
                }
            }
        }
    }

    #[test]
    fn the_tables_give_each_setting_and_name_the_pages_give_on_each_body() {
        let (Some(notes), Some(roles)) = (
            format_notes("nef/menu-settings.md"),
            format_notes("nef/button-roles.md"),
        ) else {
            return;
        };
        let rows = held_rows(&notes);
        let uses = tag_uses(&rows);
        let bodies: Vec<u16> = (0..13).map(|shift| 1u16 << shift).collect();
        // Each tag holds, on each body, the item of the row whose bodies
        // hold it.
        for (&tag, rows_of_tag) in &uses {
            for &body in &bodies {
                let expected = rows_of_tag
                    .iter()
                    .find(|(_, bodies)| bodies & body != 0)
                    .map(|(row, _)| {
                        let found = ALL_ITEMS.iter().find(|(number, _)| number == row);
                        found.map(|&(_, item)| item).expect("an item for the row")
                    });
                assert_eq!(item(tag, body), expected, "{tag:#06x} on {body:#x}");
            }
        }
        assert!(TAGS.iter().all(|row| uses.contains_key(&row.tag)));
        // Each code takes, on each body, the name the pages give it there.
        let mut names = BTreeMap::new();
        settings_page_names(&notes, &rows, &uses, &mut names);
        roles_page_names(&roles, &rows, &uses, &mut names);
        let mut codes: Vec<(u16, u32)> = names.keys().map(|&(tag, code, _)| (tag, code)).collect();
        codes.extend(NAMES.iter().map(|name| (name.tag, name.code)));
        codes.sort_unstable();
        codes.dedup();
        for (tag, code) in codes {
            for &body in &bodies {
                let expected = names.get(&(tag, code, body)).map(String::as_str);
                assert_eq!(
                    name(tag, code, body),
                    expected,
                    "{tag:#06x} {code} on {body:#x}"
                );
            }
        }
    }
}
