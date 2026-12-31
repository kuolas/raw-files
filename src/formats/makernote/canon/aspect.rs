// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera's aspect ratio, from Canon's AspectInfo: the part of the picture that
//! the ratio keeps, and the part of the sensor that the picture uses.
//!
//! AspectInfo is five LONGs: a code, then the width, the height, the left and the top
//! of the cropped picture. It has no length in front, unlike Canon's records.
//!
//! The CR3 notes say what the files hold
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 5).

use crate::formats::makernote::Picture;
use crate::geometry::{Point, Rectangle, Size};
use crate::metadata::camera_settings::image_area::ImageArea;

/// The codes of AspectInfo that name an image area, as the CR3 notes list them.
mod code {
    /// 3:2, the shape of an EOS body's sensor.
    pub(super) const THREE_BY_TWO: u32 = 0;
    pub(super) const SQUARE: u32 = 1;
    pub(super) const FOUR_BY_THREE: u32 = 2;
    pub(super) const WIDE: u32 = 7;
    pub(super) const FOUR_BY_FIVE: u32 = 8;
    /// A full-frame body's crop to APS-C.
    pub(super) const APS_C_CROP: u32 = 13;
}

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

/// The image area of the picture of a file, from AspectInfo, `info`, and the format of
/// the body's `sensor`, `None` where raw-files' table of bodies has none:
///
/// - the crop to APS-C gives [`ApsC`](ImageArea::ApsC), whatever the sensor;
/// - 3:2 gives the sensor's format;
/// - another ratio gives the sensor's format in a raw file, whose picture the ratio does
///   not cut. [`crop`] says what the ratio keeps;
/// - the camera cuts a picture file to the ratio, so 1:1 and 16:9 give the areas of those
///   shapes. An [`ImageArea`] has no word for 4:3 and 4:5.
///
/// `None` for every other code: 256, which the EOS 7D writes and nothing names, the crop
/// to APS-H and the crop to 4:3. `None` too for a ratio in a DNG, which no file read has.
pub(super) fn image_area(
    info: [u32; 5],
    sensor: Option<ImageArea>,
    picture: Picture,
) -> Option<ImageArea> {
    let [code, ..] = info;
    match (code, picture) {
        (code::APS_C_CROP, _) => Some(ImageArea::ApsC),
        (code::THREE_BY_TWO, _)
        | (code::SQUARE | code::FOUR_BY_THREE | code::WIDE | code::FOUR_BY_FIVE, Picture::Raw) => {
            sensor
        }
        (code::SQUARE, Picture::Rendered) => match sensor? {
            ImageArea::FullFrame => Some(ImageArea::Square),
            ImageArea::ApsC => Some(ImageArea::ApsCSquare),
            _ => None,
        },
        (code::WIDE, Picture::Rendered) => match sensor? {
            ImageArea::FullFrame => Some(ImageArea::Wide),
            ImageArea::ApsC => Some(ImageArea::ApsCWide),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests;
