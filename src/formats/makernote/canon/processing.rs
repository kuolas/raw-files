// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera processed the picture, as Canon's MakerNote records it.
//!
//! The CR3 notes say where each value lies, which codes files hold and which of two
//! records is read where both have a value
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 11). The codes and their
//! names are ExifTool's, read in its published tag documentation, with Canon's own
//! words where its manuals have others.
//!
//! A list of codes is read whole, since files hold part of each (ADR011).

use std::io::{Read, Seek};

use super::record::Record;
use super::rules;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::noise_reduction::{
    HighIsoNoiseReduction, LongExposureNoiseReduction,
};

/// The places in FileInfo that this file reads.
mod file_info_places {
    /// The long exposure noise reduction, on a body that does not have it in
    /// LightingOpt. Every body that has it there writes -1 here.
    pub(super) const LONG_EXPOSURE_NOISE_REDUCTION: usize = 8;
}

/// The places in LightingOpt that this file reads.
mod lighting_places {
    /// The long exposure noise reduction.
    pub(super) const LONG_EXPOSURE_NOISE_REDUCTION: usize = 4;
    /// The high ISO speed noise reduction.
    pub(super) const HIGH_ISO_NOISE_REDUCTION: usize = 5;
}

/// `settings` with how the camera processed the picture, from what the MakerNote's
/// directory `ifd` records. `file_info` is its record FileInfo, which the caller has
/// read. Each value is read by its own rule, so that a damaged one costs only itself:
///
/// - **the long exposure noise reduction** is LightingOpt's ([`long_exposure`]), or
///   FileInfo's where LightingOpt is missing or ends before it, as on many EOS bodies
///   ([`older_long_exposure`]);
/// - **the high ISO noise reduction** is LightingOpt's ([`high_iso`]).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn processing<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    mut settings: CameraSettings,
    file_info: Option<&Record>,
) -> Result<CameraSettings> {
    let lighting = Record::read(src, ifd, rules::LIGHTING_OPT)?;
    let lighting = |place| lighting.as_ref().and_then(|record| record.number(place));
    let file_info = |place| file_info.and_then(|record| record.number(place));
    settings.high_iso_noise_reduction =
        lighting(lighting_places::HIGH_ISO_NOISE_REDUCTION).and_then(high_iso);
    settings.long_exposure_noise_reduction =
        match lighting(lighting_places::LONG_EXPOSURE_NOISE_REDUCTION) {
            Some(code) => long_exposure(code),
            None => file_info(file_info_places::LONG_EXPOSURE_NOISE_REDUCTION)
                .and_then(older_long_exposure),
        };
    Ok(settings)
}

/// The high ISO noise reduction that a `code` of LightingOpt names: 0
/// [`Standard`](HighIsoNoiseReduction::Standard), 1
/// [`Low`](HighIsoNoiseReduction::Low), 2 [`High`](HighIsoNoiseReduction::High), which
/// the documentation calls strong, and 3 [`Off`](HighIsoNoiseReduction::Off), each on
/// files. `None` for every other code.
fn high_iso(code: u32) -> Option<HighIsoNoiseReduction> {
    Some(match code {
        0 => HighIsoNoiseReduction::Standard,
        1 => HighIsoNoiseReduction::Low,
        2 => HighIsoNoiseReduction::High,
        3 => HighIsoNoiseReduction::Off,
        _ => return None,
    })
}

/// The long exposure noise reduction that a `code` of LightingOpt names: 0
/// [`Off`](LongExposureNoiseReduction::Off), 1
/// [`Auto`](LongExposureNoiseReduction::Auto) and 2
/// [`On`](LongExposureNoiseReduction::On), each on files. `None` for every other code.
fn long_exposure(code: u32) -> Option<LongExposureNoiseReduction> {
    Some(match code {
        0 => LongExposureNoiseReduction::Off,
        1 => LongExposureNoiseReduction::Auto,
        2 => LongExposureNoiseReduction::On,
        _ => return None,
    })
}

/// The long exposure noise reduction that a `code` of FileInfo names: 3, and 1 on the
/// EOS-1D, [`On`](LongExposureNoiseReduction::On), and 4
/// [`Auto`](LongExposureNoiseReduction::Auto). 1 is documented only.
///
/// `None` for 0, which is documented as off. The documentation says that the number is
/// on some bodies how the camera was set, and on others what it did. A 0 of the second
/// kind says that this picture was not reduced, and nothing of the setting. The number is
/// the setting on eight bodies, whose files hold 3 or 4 on a short exposure. Nothing tells
/// for the others. One rule serves them all, so a file of these bodies never says off, as
/// a Nikon file never does.
///
/// `None` for every other code, the 65535 of a body that has it in LightingOpt among
/// them.
fn older_long_exposure(code: u32) -> Option<LongExposureNoiseReduction> {
    Some(match code {
        1 | 3 => LongExposureNoiseReduction::On,
        4 => LongExposureNoiseReduction::Auto,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
