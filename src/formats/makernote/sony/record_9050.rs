// SPDX-License-Identifier: GPL-3.0-or-later

//! Sony's enciphered record 0x9050, and the values read from it: the
//! shutter count, the shutter used, the APS-C capture setting and the
//! E-mount lens's number.
//!
//! 0x9050 is one of the MakerNote records Sony enciphers ([`cipher`]).
//! Among other fields, it holds how many exposures the camera has made,
//! and whether the release was electronic. Its fields lie at places that
//! go with the body, in four documented
//! layouts, a to d. A wrong place gives a wrong value, never an error, so
//! a field is read only on a body whose files check its layout (ADR025):
//!
//! - a layout passes on a body when the exposure time and the f-number at
//!   its places agree with Exif's on every measured file of the body, and
//!   at another layout's places they do not. Layouts b and c hold both at
//!   the same places, so no file tells them apart;
//! - seven bodies that the documentation gives layout a pass b or c on
//!   every file, and are read at b and c's places;
//! - a body no layout passes on, or not measured, gives nothing: the
//!   compacts, the ZV-1 and ZV-1M2, the ILCE-9M3 and ILCE-1M2, and the
//!   ILCE-7M5, ILME-FX2 and ZV-E10M2, whose f-number at layout d's place
//!   differs from Exif's on every file.
//!
//! [`LAYOUTS`] gives each body's layout, by the Model Exif records. The
//! ARW notes give the layouts, the checks and the files behind them
//! (`docs/formats/arw/makernote-and-metadata.md`, section 4).
//!
//! Each file's record checks itself too: its exposure time, one of the
//! two fields its body's files were checked by, must agree with Exif's
//! ([`agrees`]). A record that does not gives none of its values. So does
//! one enciphered twice, as in a file that ExifTool 9.04 to 9.10
//! rewrote, and one from a firmware that moved the exposure time. The
//! check stands in for the firmware, which [`LAYOUTS`] does not name
//! (ADR025): a firmware that moved a field read but not the exposure time
//! would still give a wrong value.
//!
//! The values ([`Fields`]):
//!
//! - **the count**, the low 24 bits of a little-endian 32-bit number: at
//!   byte 50 in layout a, 58 in b and c, and 10 in d, where it counts the
//!   mechanical shutter's releases alone. The documentation says that it
//!   runs modulo 65536 on some bodies;
//! - **whether the release was electronic**: three little-endian 16-bit
//!   words at byte 32 in layout a and 38 in b and c, all zero for a
//!   silent, electronic release. Layout d holds no such words. Other
//!   words do not tell the mechanical shutter from the electronic front
//!   curtain. On every file where 0x9400 holds its documented shutter
//!   type, 7 for electronic and 23 for mechanical, the words agree with
//!   it: zero with 7 and set with 23;
//! - **the APS-C capture setting**, byte 276, 1 on and 0 off, or perhaps
//!   the menu's automatic setting, whose value no documentation gives. It
//!   is read only on the full-frame bodies of layout a ([`APS_C_CAPTURE`]). An APS-C body
//!   has no such setting, though most hold a 1 there. Layout b holds the
//!   setting at one of five documented places, 276 among them, which the
//!   documentation names for no body, and c and d hold none. No measured
//!   raw of the five bodies read holds 1, and a cropped ILCE-7S raw holds
//!   0;
//! - **the E-mount lens's number**, a little-endian 16-bit number at byte
//!   263 in layouts a and b, where byte 261, the lens's mount, is 2 for
//!   E-mount. Layout c holds no lens, so it is read only on the bodies the
//!   documentation gives b. The number is a claim the lens reader checks
//!   against 0x940C's, a second record ([`lens`]).
//!
//! [`lens`]: super::lens
//!
//! [`cipher`]: super::cipher

use std::io::{Read, Seek};

use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::Cipher;
use crate::io::Source;
use crate::metadata::camera_settings::image_area::ApsCCapture;
use crate::rational::Rational;

/// The Sony MakerNote tag of the record: UNDEFINED bytes, enciphered.
const TAG: u16 = 0x9050;

/// Where a body's 0x9050 puts its fields: the layout its files pass.
/// Layouts b and c hold the exposure time, the count and the shutter's
/// words at the same places, so no file tells them apart, and only the
/// documentation says which a body writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layout {
    /// Layout a, of the older bodies.
    A,
    /// Layout b, as the documentation gives it to the body, whose files
    /// pass b or c: its fields that c does not hold, the lens's, are read
    /// too.
    B,
    /// Layout b or c, for a body the documentation gives c, or gives a
    /// though its files pass b or c: only the fields the two share are
    /// read.
    BOrC,
    /// Layout d, of the newest bodies, whose count is the mechanical
    /// shutter's.
    D,
}

/// Each body's layout, by the Model its Exif records, in the order of
/// the ARW notes' table (section 4), the bodies documented as c set apart
/// from b. A body not listed gives no value.
const LAYOUTS: &[(&str, Layout)] = &[
    // Layout a.
    ("ILCA-68", Layout::A),
    ("ILCA-77M2", Layout::A),
    ("ILCE-3000", Layout::A),
    ("ILCE-3500", Layout::A),
    ("ILCE-5000", Layout::A),
    ("ILCE-5100", Layout::A),
    ("ILCE-6000", Layout::A),
    ("ILCE-6001", Layout::A),
    ("ILCE-7", Layout::A),
    ("ILCE-7M2", Layout::A),
    ("ILCE-7R", Layout::A),
    ("ILCE-7S", Layout::A),
    ("ILCE-QX1", Layout::A),
    ("Lunar", Layout::A),
    ("NEX-3N", Layout::A),
    ("NEX-5N", Layout::A),
    ("NEX-5R", Layout::A),
    ("NEX-5T", Layout::A),
    ("NEX-6", Layout::A),
    ("NEX-7", Layout::A),
    ("NEX-F3", Layout::A),
    ("SLT-A37", Layout::A),
    ("SLT-A57", Layout::A),
    ("SLT-A58", Layout::A),
    ("SLT-A65V", Layout::A),
    ("SLT-A77V", Layout::A),
    ("SLT-A99V", Layout::A),
    ("UMC-R10C", Layout::A),
    // Layout b, as documented.
    ("ILCA-99M2", Layout::B),
    ("ILCE-6100", Layout::B),
    ("ILCE-6300", Layout::B),
    ("ILCE-6400", Layout::B),
    ("ILCE-6500", Layout::B),
    ("ILCE-6600", Layout::B),
    ("ILCE-7C", Layout::B),
    ("ILCE-7M3", Layout::B),
    ("ILCE-7RM2", Layout::B),
    ("ILCE-7RM3", Layout::B),
    ("ILCE-7RM4", Layout::B),
    ("ILCE-7SM2", Layout::B),
    ("ILCE-9", Layout::B),
    ("ILCE-9M2", Layout::B),
    // Layout b or c: c as documented.
    ("ILCE-1", Layout::BOrC),
    ("ILCE-7SM3", Layout::BOrC),
    ("ILME-FX3", Layout::BOrC),
    // Layout b or c, though the documentation gives layout a.
    ("ILCE-6400A", Layout::BOrC),
    ("ILCE-7M4", Layout::BOrC),
    ("ILCE-7RM3A", Layout::BOrC),
    ("ILCE-7RM4A", Layout::BOrC),
    ("ILCE-7RM5", Layout::BOrC),
    ("ILME-FX30", Layout::BOrC),
    ("ZV-E10", Layout::BOrC),
    // Layout d.
    ("ILCE-6700", Layout::D),
    ("ILCE-7CM2", Layout::D),
    ("ILCE-7CR", Layout::D),
    ("ZV-E1", Layout::D),
];

/// The full-frame bodies of layout a, whose byte 276 is the APS-C capture
/// setting, by the Model their Exif records.
const APS_C_CAPTURE: &[&str] = &["ILCE-7", "ILCE-7M2", "ILCE-7R", "ILCE-7S", "SLT-A99V"];

/// The place of the APS-C capture setting in layout a.
const APS_C_CAPTURE_AT: usize = 276;

/// The layout of the body whose Model is `model`; `None` for a body
/// [`LAYOUTS`] does not list.
fn layout(model: &str) -> Option<Layout> {
    LAYOUTS
        .iter()
        .find(|&&(listed, _)| listed == model)
        .map(|&(_, layout)| layout)
}

/// Where a layout puts the fields read: the exposure time, a
/// little-endian 16-bit number, the count, the shutter's three words,
/// which layout d does not hold, and the lens's mount, which only a and
/// b hold, its number two bytes after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Places {
    exposure_time: usize,
    count: usize,
    shutter: Option<usize>,
    lens_mount: Option<usize>,
}

impl Layout {
    /// The places of `self`'s fields, as the documentation gives them.
    fn places(self) -> Places {
        let (exposure_time, count, shutter, lens_mount) = match self {
            Layout::A => (58, 50, Some(32), Some(261)),
            Layout::B => (70, 58, Some(38), Some(261)),
            Layout::BOrC => (70, 58, Some(38), None),
            Layout::D => (26, 10, None, None),
        };
        Places {
            exposure_time,
            count,
            shutter,
            lens_mount,
        }
    }
}

/// The lens mount byte's value for an E-mount lens.
const E_MOUNT: u8 = 2;

/// How many bytes of the record are read: up to the end of the latest
/// field read, the APS-C capture setting. Every measured record of a
/// body of layout a or b holds 944 bytes or more.
const HEAD: u32 = 277;

/// Whether `stored`, an exposure time as 0x9050 stores it, agrees with
/// `exif`, Exif's ExposureTime, within a third of a stop.
///
/// The record stores the time as 2^(16 − v/256) seconds, a scale measured
/// on the public files (ARW notes, section 4). Exif gives the nominal
/// time, such as 1/30 for an exposure of 1/36 s, and the record the exact
/// one, so the two may differ by a fraction of a stop. Every measured
/// file of the bodies [`LAYOUTS`] lists agrees, and at another layout's
/// place none does. An Exif time of 0 or with a denominator of 0 agrees
/// with nothing.
fn agrees(stored: u16, exif: Rational) -> bool {
    if exif.numerator == 0 || exif.denominator == 0 {
        return false;
    }
    let stops = 16.0 - f64::from(stored) / 256.0;
    let exif_stops = f64::from(exif.numerator).log2() - f64::from(exif.denominator).log2();
    (stops - exif_stops).abs() <= 1.0 / 3.0
}

/// A count 0x9050 holds, and which one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Count {
    /// Every exposure the camera made, as layouts a, b and c count them.
    Exposures(u32),
    /// The mechanical shutter's releases alone, as layout d counts them.
    Mechanical(u32),
}

/// The values read from a body's 0x9050, each `None` where the record
/// holds none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Fields {
    /// The count, and which one.
    pub(super) count: Option<Count>,
    /// Whether the release was electronic: `Some(true)` when the
    /// shutter's three words are all zero, `Some(false)` when they are
    /// not, which leaves the mechanical shutter and the electronic front
    /// curtain apart from each other untold.
    pub(super) electronic_release: Option<bool>,
    /// The APS-C capture setting, on the bodies [`APS_C_CAPTURE`] lists.
    pub(super) aps_c_capture: Option<ApsCCapture>,
    /// The number of the E-mount lens the record names, never 0: a claim
    /// to check against another record before it is read as the lens's.
    pub(super) e_mount_lens: Option<u16>,
}

/// The values of the 0x9050 that `ifd`, a Sony MakerNote IFD, holds, in
/// the file of the body whose Model is `model` and whose Exif records the
/// exposure time `exposure_time`, deciphered by `cipher`.
///
/// None of them when the body's layout is not known ([`LAYOUTS`]), when
/// there is no 0x9050 of type UNDEFINED or BYTE, or one too short for its
/// exposure time, or when `cipher` is not Sony's. None either when the
/// record's exposure time does not agree with Exif's ([`agrees`]), or
/// Exif records none. A record too short for a field gives no value of
/// it. A field whose bytes are all `FF`, as in a record mostly filled
/// with them, holds no value.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: Option<&str>,
    exposure_time: Option<Rational>,
    cipher: Cipher,
) -> Result<Fields> {
    let (Some(layout), Some(exposure_time)) = (model.and_then(layout), exposure_time) else {
        return Ok(Fields::default());
    };
    let Some(mut record) = ifd.head(src, TAG, HEAD)? else {
        return Ok(Fields::default());
    };
    if !cipher.decipher(TAG, &mut record)? {
        return Ok(Fields::default());
    }
    let places = layout.places();
    let Some(&[time_low, time_high]) = record.get(places.exposure_time..places.exposure_time + 2)
    else {
        return Ok(Fields::default());
    };
    if !agrees(u16::from_le_bytes([time_low, time_high]), exposure_time) {
        return Ok(Fields::default());
    }
    Ok(Fields {
        count: count(&record, layout, places.count),
        electronic_release: places
            .shutter
            .and_then(|at| electronic_release(&record, at)),
        aps_c_capture: model
            .filter(|model| APS_C_CAPTURE.contains(model))
            .and_then(|_| aps_c_capture(&record)),
        e_mount_lens: places.lens_mount.and_then(|at| e_mount_lens(&record, at)),
    })
}

/// The count `record` holds at `at`, the place of `layout`'s; `None` when
/// the record is too short for it, or its three bytes are all `FF`.
fn count(record: &[u8], layout: Layout, at: usize) -> Option<Count> {
    let &[low, middle, high] = record.get(at..at + 3)? else {
        return None;
    };
    if [low, middle, high] == [0xFF; 3] {
        return None;
    }
    let value = u32::from_le_bytes([low, middle, high, 0]);
    Some(match layout {
        Layout::A | Layout::B | Layout::BOrC => Count::Exposures(value),
        Layout::D => Count::Mechanical(value),
    })
}

/// Whether the shutter's three words that `record` holds at `at` say the
/// release was electronic: `Some(true)` when all three are zero. `None`
/// when the record is too short for them, or all six bytes are `FF`.
fn electronic_release(record: &[u8], at: usize) -> Option<bool> {
    let words = record.get(at..at + 6)?;
    if words.iter().all(|&byte| byte == 0xFF) {
        return None;
    }
    Some(words.iter().all(|&byte| byte == 0))
}

/// The APS-C capture setting `record` holds: 0 off, or perhaps automatic,
/// and 1 on. `None` for any other value, and when the record is too short
/// for it.
fn aps_c_capture(record: &[u8]) -> Option<ApsCCapture> {
    match record.get(APS_C_CAPTURE_AT)? {
        0 => Some(ApsCCapture::Off),
        1 => Some(ApsCCapture::On),
        _ => None,
    }
}

/// The E-mount lens's number `record` holds two bytes after `at`, the
/// lens mount's place, when the mount is E-mount and the number not 0.
/// `None` otherwise, and when the record is too short for them.
fn e_mount_lens(record: &[u8], at: usize) -> Option<u16> {
    let &[mount, _, low, high] = record.get(at..at + 4)? else {
        return None;
    };
    let number = u16::from_le_bytes([low, high]);
    (mount == E_MOUNT && number != 0).then_some(number)
}

#[cfg(test)]
mod tests;
