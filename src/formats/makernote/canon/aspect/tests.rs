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

/// The image area of a picture of `code`, on a body with the format `sensor`.
fn area(code: u32, sensor: Option<ImageArea>, picture: Picture) -> Option<ImageArea> {
    image_area([code, 6000, 4000, 0, 0], sensor, picture)
}

const PICTURES: [Picture; 3] = [Picture::Raw, Picture::Rendered, Picture::Converted];

#[test]
fn the_crop_to_aps_c_names_its_area_whatever_the_sensor_and_the_picture() {
    for picture in PICTURES {
        for sensor in [Some(ImageArea::FullFrame), None] {
            assert_eq!(area(13, sensor, picture), Some(ImageArea::ApsC));
        }
    }
}

#[test]
fn an_uncut_picture_has_the_format_of_the_sensor() {
    for sensor in [Some(ImageArea::FullFrame), Some(ImageArea::ApsC), None] {
        for picture in PICTURES {
            assert_eq!(area(0, sensor, picture), sensor, "{picture:?}");
        }
        // The ratio does not cut a raw file's picture.
        for code in [1, 2, 7, 8] {
            assert_eq!(area(code, sensor, Picture::Raw), sensor, "{code}");
        }
    }
}

#[test]
fn a_picture_file_cut_to_a_ratio_has_the_area_of_its_shape() {
    let of = |code, sensor| area(code, Some(sensor), Picture::Rendered);
    // 16:9, as an EOS M10 and an EOS REBEL T5i write it.
    assert_eq!(of(7, ImageArea::ApsC), Some(ImageArea::ApsCWide));
    assert_eq!(of(7, ImageArea::FullFrame), Some(ImageArea::Wide));
    assert_eq!(of(1, ImageArea::ApsC), Some(ImageArea::ApsCSquare));
    assert_eq!(of(1, ImageArea::FullFrame), Some(ImageArea::Square));
    for code in [2, 8] {
        assert_eq!(of(code, ImageArea::ApsC), None, "{code}");
        assert_eq!(of(code, ImageArea::FullFrame), None, "{code}");
    }
    for code in [1, 2, 7, 8] {
        assert_eq!(area(code, None, Picture::Rendered), None, "{code}");
    }
}

#[test]
fn a_ratio_in_a_dng_and_a_code_nothing_names_give_no_area() {
    for sensor in [Some(ImageArea::FullFrame), Some(ImageArea::ApsC)] {
        for code in [1, 2, 7, 8] {
            assert_eq!(area(code, sensor, Picture::Converted), None, "{code}");
        }
        for picture in PICTURES {
            for code in [3, 12, 14, 256, 258] {
                assert_eq!(area(code, sensor, picture), None, "{code} {picture:?}");
            }
        }
    }
}
