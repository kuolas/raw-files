// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// The size of the picture in every test here.
const PICTURE: Size = Size {
    width: 6000,
    height: 4000,
};

/// The rectangle of `[left, top, width, height]`.
fn rectangle([left, top, width, height]: [u32; 4]) -> Rectangle {
    Rectangle {
        top_left: Point { x: left, y: top },
        size: Size { width, height },
    }
}

#[test]
fn a_centered_crop_is_given_as_recorded_whatever_the_code() {
    // 1:1, 4:3 and 16:9, as the EOS 250D writes them, and a code that no file has.
    for (info, expected) in [
        ([1, 4000, 4000, 1000, 0], [1000, 0, 4000, 4000]),
        ([2, 5328, 4000, 336, 0], [336, 0, 5328, 4000]),
        ([7, 6000, 3368, 0, 316], [0, 316, 6000, 3368]),
        ([99, 2, 2, 2999, 1999], [2999, 1999, 2, 2]),
    ] {
        assert_eq!(crop(info, PICTURE), Some(rectangle(expected)), "{info:?}");
    }
}

#[test]
fn a_rectangle_that_is_no_crop_gives_none() {
    for (what, info) in [
        ("the whole picture", [0, 6000, 4000, 0, 0]),
        ("the corner, as a reduced raw size", [0, 2352, 1568, 0, 0]),
        ("no width", [1, 0, 4000, 3000, 0]),
        ("no height", [7, 6000, 0, 0, 2000]),
        ("a pixel to the right", [1, 4000, 4000, 1001, 0]),
        ("a pixel to the left", [1, 4000, 4000, 999, 0]),
        ("not centered downward", [7, 6000, 3368, 0, 315]),
        ("wider than the picture", [2, 8000, 4000, 0, 0]),
        ("higher than the picture", [2, 6000, 5000, 0, 0]),
        ("numbers near the limit", [2, u32::MAX, 2, u32::MAX, 1999]),
    ] {
        assert_eq!(crop(info, PICTURE), None, "{what}");
    }
}

#[test]
fn only_the_crop_to_aps_c_names_an_image_area() {
    assert_eq!(image_area([13, 3408, 2272, 0, 0]), Some(ImageArea::ApsC));
    for code in [0, 1, 2, 7, 8, 12, 14, 256, 258] {
        assert_eq!(image_area([code, 6000, 4000, 0, 0]), None, "{code}");
    }
}
