// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;

#[test]
fn a_frame_of_the_pictures_shape_has_its_shape() {
    for (frame, picture) in [
        // The same size, and a frame twice the picture's.
        (size(8256, 5504), size(8256, 5504)),
        (size(8256, 5504), size(4128, 2752)),
        // A 3:2 frame rounded to 640 by 427: 640 x 4000 and 427 x 6000
        // differ by 2,000, within the longest side, 6,000, which a
        // tolerance of the frame's longer side, 640, would refuse; and
        // the other way round.
        (size(640, 427), size(6000, 4000)),
        (size(6000, 4000), size(640, 427)),
        // A 1:1 window of a Z 9's frame, on a JPEG of its middle size.
        (size(5504, 5504), size(4128, 4128)),
        // 3 x 3 and 2 x 3 differ by 3, exactly the longest side.
        (size(3, 2), size(3, 3)),
    ] {
        assert!(frame.same_shape(picture), "{frame:?}, {picture:?}");
    }
}

#[test]
fn a_frame_of_another_shape_has_not_the_pictures() {
    for (frame, picture) in [
        // A landscape frame on a portrait picture, as on an export
        // turned upright in its pixels or cut to portrait.
        (size(8256, 5504), size(5504, 8256)),
        (size(8256, 5504), size(3648, 5472)),
        // A landscape frame on a square export.
        (size(8256, 5504), size(1742, 1742)),
        // 7 x 4 and 5 x 4 differ by 8, one more than the longest side.
        (size(7, 5), size(4, 4)),
    ] {
        assert!(!frame.same_shape(picture), "{frame:?}, {picture:?}");
    }
}

#[test]
fn the_largest_sides_do_not_overflow() {
    let largest = size(u32::MAX, u32::MAX);
    assert!(largest.same_shape(largest));
    assert!(!largest.same_shape(size(1, u32::MAX)));
}

#[test]
fn construction_and_equality() {
    let size = Size {
        width: 640,
        height: 480,
    };
    assert_eq!(size.width, 640);
    assert_eq!(size.height, 480);
    assert_eq!(
        size,
        Size {
            width: 640,
            height: 480
        }
    );
    assert_ne!(
        size,
        Size {
            width: 480,
            height: 640
        }
    );
}

#[test]
fn area_is_the_number_of_pixels() {
    let size = |width, height| Size { width, height };
    assert_eq!(size(640, 480).area(), 307_200);
    assert_eq!(size(0, 480).area(), 0);
    // 65537 × 65537 is past 2^32: computed in u32 it would wrap to
    // 131073.
    assert_eq!(size(65_537, 65_537).area(), 4_295_098_369);
    assert_eq!(size(u32::MAX, u32::MAX).area(), 18_446_744_065_119_617_025);
}

#[test]
fn point_construction_equality_and_order() {
    let point = Point { x: 3, y: 7 };
    assert_eq!(point.x, 3);
    assert_eq!(point.y, 7);
    assert_eq!(point, Point { x: 3, y: 7 });
    assert_ne!(point, Point { x: 7, y: 3 });

    // By x first, whatever y...
    assert!(Point { x: 1, y: 9 } < Point { x: 2, y: 0 });
    // ...then by y for the same x.
    assert!(Point { x: 1, y: 2 } < Point { x: 1, y: 3 });
}

#[test]
fn size_prints_width_x_height() {
    let size = Size {
        width: 8256,
        height: 5504,
    };
    assert_eq!(size.to_string(), "8256x5504");
    let zero = Size {
        width: 0,
        height: 0,
    };
    assert_eq!(zero.to_string(), "0x0");
    let largest = Size {
        width: u32::MAX,
        height: 1,
    };
    assert_eq!(largest.to_string(), "4294967295x1");
}

#[test]
fn point_prints_x_then_y_in_parentheses() {
    assert_eq!(Point { x: 4905, y: 2461 }.to_string(), "(4905, 2461)");
    assert_eq!(Point { x: 0, y: 0 }.to_string(), "(0, 0)");
    assert_eq!(Point { x: 1, y: u32::MAX }.to_string(), "(1, 4294967295)");
}

/// A rectangle of `width` by `height` whose top-left corner is at `x`, `y`.
fn rectangle(x: u32, y: u32, width: u32, height: u32) -> Rectangle {
    Rectangle {
        top_left: Point { x, y },
        size: size(width, height),
    }
}

#[test]
fn rectangles_order_by_corner_then_by_size() {
    // By the corner first, however large the rectangle...
    assert!(rectangle(1, 9, 100, 100) < rectangle(2, 0, 1, 1));
    // ...then by the size at the same corner.
    assert!(rectangle(1, 2, 3, 9) < rectangle(1, 2, 4, 1));
    assert_eq!(rectangle(1, 2, 3, 4), rectangle(1, 2, 3, 4));
    assert_ne!(rectangle(1, 2, 3, 4), rectangle(3, 4, 1, 2));
}

#[test]
fn a_rectangle_from_a_size_covers_the_whole_image() {
    let whole = size(6048, 4024);
    assert_eq!(Rectangle::from_size(whole), rectangle(0, 0, 6048, 4024));
    assert!(Rectangle::from_size(whole).fits_inside(whole));
}

#[test]
fn a_rectangle_prints_its_size_and_its_corner() {
    assert_eq!(
        rectangle(12, 8, 7008, 4672).to_string(),
        "7008x4672 at (12, 8)"
    );
}
