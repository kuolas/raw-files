// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera's aspect ratio, from Canon's AspectInfo: the part of the picture that
//! the ratio keeps, and the crop to APS-C.
//!
//! AspectInfo is five LONGs: a code, then the width, the height, the left and the top
//! of the cropped picture. It has no length in front, unlike Canon's records.
//!
//! The CR3 notes say what the files hold
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 5).

use crate::geometry::{Point, Rectangle, Size};
use crate::metadata::camera_settings::image_area::ImageArea;

/// The code of a full-frame body's crop to APS-C.
const APS_C_CROP: u32 = 13;

/// The rectangle that the camera's aspect ratio keeps of a picture of `image_size`,
/// from AspectInfo, `info`.
///
/// `None` when the rectangle is empty, is the whole picture or does not lie inside it.
/// `None` too when it is not in the picture's middle, where every crop of the public
/// files is. Three CR2 files of a reduced raw size have a smaller rectangle at the
/// corner, and none of them is cropped.
pub(super) fn crop(info: [u32; 5], image_size: Size) -> Option<Rectangle> {
    let [_, width, height, left, top] = info;
    let crop = Rectangle {
        top_left: Point { x: left, y: top },
        size: Size { width, height },
    };
    let empty = width == 0 || height == 0;
    // As much on the right as on the left, and below as above. Such a rectangle lies
    // inside the picture.
    let centered = |start: u32, len: u32, whole: u32| {
        u64::from(start) * 2 + u64::from(len) == u64::from(whole)
    };
    let centered =
        centered(left, width, image_size.width) && centered(top, height, image_size.height);
    (!empty && centered && crop.size != image_size).then_some(crop)
}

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
