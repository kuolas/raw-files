// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::canon_builder::{SENSOR_INFO, sensor_info, with};
use crate::containers::tiff::tags::{MAKE, MAKER_NOTE};
use crate::formats::makernote::lookup;
use crate::formats::testing;
use crate::geometry::Point;
use crate::limits::Limits;

/// What a MakerNote whose SensorInfo is `numbers` says.
fn info_of(numbers: &[u16]) -> Option<SensorInfo> {
    let (mut src, tree) = testing::file(|tiff, ifd0| {
        let (exif, note) = (tiff.ifd(), tiff.ifd());
        tiff.ascii(ifd0, MAKE, "Canon")
            .exif(ifd0, exif)
            .undefined_ifd(exif, MAKER_NOTE, note)
            .short(note, SENSOR_INFO, numbers);
    });
    let makernote = lookup::<MakerNote, _>(&mut src, &tree, &Limits::default()).unwrap();
    let makernote = makernote.found().expect("a MakerNote");
    makernote.sensor_info(&mut src).unwrap()
}

fn size(width: u32, height: u32) -> Size {
    Size { width, height }
}

/// The record of an EOS 40D's mosaic.
fn mosaic() -> Vec<u16> {
    sensor_info((3944, 2622), [40, 24, 3927, 2615])
}

#[test]
fn the_last_column_and_row_belong_to_the_picture() {
    let info = info_of(&mosaic()).unwrap();
    assert_eq!(info.size, size(3944, 2622));
    let picture = Rectangle {
        top_left: Point { x: 40, y: 24 },
        size: size(3888, 2592),
    };
    assert_eq!(info.picture, Some(picture));
    // The picture of a small raw can be the whole of it.
    let whole = info_of(&sensor_info((1944, 1296), [0, 0, 1943, 1295])).unwrap();
    assert_eq!(whole.picture, Some(Rectangle::from_size(size(1944, 1296))));
}

#[test]
fn borders_that_bound_nothing_inside_the_image_cost_the_picture_alone() {
    for borders in [
        [40, 24, 3944, 2615],
        [40, 24, 3927, 2622],
        [40, 24, 39, 2615],
        [40, 24, 3927, 23],
        [40, 24, 0, 0],
        [0, 0, u16::MAX, u16::MAX],
    ] {
        let info = info_of(&sensor_info((3944, 2622), borders)).unwrap();
        assert_eq!(info.size, size(3944, 2622), "{borders:?}");
        assert_eq!(info.picture, None, "{borders:?}");
    }
}

#[test]
fn a_record_that_is_not_sound_says_nothing() {
    assert_eq!(info_of(&with(mosaic(), &[(1, 0)])), None);
    assert_eq!(info_of(&with(mosaic(), &[(2, 0)])), None);
    // The record does not have the length that it says.
    assert_eq!(info_of(&with(mosaic(), &[(0, 32)])), None);
    // It ends before the last row, with the length right.
    let short = with(mosaic()[..8].to_vec(), &[(0, 16)]);
    assert_eq!(info_of(&short), None);
}
