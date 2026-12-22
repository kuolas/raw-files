// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;
use crate::{CfaColor, CfaPattern, ChromaSubsampling, Plane, Point, Samples};

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<RawImage>();

#[test]
fn an_image_gives_what_its_kind_gives() {
    let crop = |x| Rectangle {
        top_left: Point { x, y: 0 },
        size: size(2, 1),
    };
    let damage = |missing| RawDamage::new(0, missing).unwrap();

    let pattern = CfaPattern::new(size(1, 1), &[CfaColor::Green]).unwrap();
    let mosaic = Mosaic::new(size(3, 1), Samples::U16(vec![1, 2, 3]), 12, pattern)
        .and_then(|mosaic| mosaic.with_default_crop(crop(1)))
        .and_then(|mosaic| mosaic.with_damage(damage(1)))
        .unwrap();
    let image = RawImage::Mosaic(mosaic);
    assert_eq!(image.size(), size(3, 1));
    assert_eq!(image.default_crop(), Some(crop(1)));
    assert_eq!(image.damage(), Some(&damage(1)));

    let plane = |width: u32| {
        let samples = Samples::U16(vec![0; width as usize]);
        Plane::new(size(width, 1), samples).unwrap()
    };
    let subsampling = ChromaSubsampling::HalfWidth;
    let ycbcr = YCbCr::new(plane(4), plane(2), plane(2), subsampling, 12)
        .and_then(|image| image.with_default_crop(crop(2)))
        .and_then(|image| image.with_damage(damage(5)))
        .unwrap();
    let image = RawImage::YCbCr(ycbcr);
    assert_eq!(image.size(), size(4, 1));
    assert_eq!(image.default_crop(), Some(crop(2)));
    assert_eq!(image.damage(), Some(&damage(5)));
}
