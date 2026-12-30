// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera's aspect ratio, from Canon's AspectInfo: the crop to APS-C.
//!
//! AspectInfo is five LONGs: a code, then the width, the height, the left and the top
//! of the cropped picture. It has no length in front, unlike Canon's records.
//!
//! The CR3 notes say what the files hold
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 5).

use crate::metadata::camera_settings::image_area::ImageArea;

/// The code of a full-frame body's crop to APS-C.
const APS_C_CROP: u32 = 13;

/// The image area that AspectInfo, `info`, names: [`ApsC`](ImageArea::ApsC) for
/// [`APS_C_CROP`], a full-frame body's crop to that size.
///
/// `None` for every other code. The ratios say nothing of the sensor, and an
/// [`ImageArea`] names both.
pub(super) fn image_area(info: [u32; 5]) -> Option<ImageArea> {
    let [code, ..] = info;
    (code == APS_C_CROP).then_some(ImageArea::ApsC)
}

#[cfg(test)]
mod tests;
