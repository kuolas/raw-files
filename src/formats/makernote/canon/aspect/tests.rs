// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn only_the_crop_to_aps_c_names_an_image_area() {
    assert_eq!(image_area([13, 3408, 2272, 0, 0]), Some(ImageArea::ApsC));
    for code in [0, 1, 2, 7, 8, 12, 14, 256, 258] {
        assert_eq!(image_area([code, 6000, 4000, 0, 0]), None, "{code}");
    }
}
