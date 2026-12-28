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
    let samples = Samples::U16(vec![1, 2, 3]);
    let mut mosaic = Mosaic::new(size(3, 1), samples, 12, pattern).unwrap();
    mosaic.set_default_crop(crop(1)).unwrap();
    mosaic.set_damage(damage(1)).unwrap();
    let image = RawImage::from(mosaic.clone());
    assert_eq!(image, RawImage::Mosaic(mosaic));
    assert_eq!(image.size(), size(3, 1));
    assert_eq!(image.default_crop(), Some(crop(1)));
    assert_eq!(image.damage(), Some(&damage(1)));

    let plane = |width: u32| {
        let samples = Samples::U16(vec![0; width as usize]);
        Plane::new(size(width, 1), samples).unwrap()
    };
    let subsampling = ChromaSubsampling::HalfWidth;
    let mut ycbcr = YCbCr::new(plane(4), plane(2), plane(2), subsampling, 12).unwrap();
    ycbcr.set_default_crop(crop(2)).unwrap();
    ycbcr.set_damage(damage(5)).unwrap();
    let image = RawImage::from(ycbcr.clone());
    assert_eq!(image, RawImage::YCbCr(ycbcr));
    assert_eq!(image.size(), size(4, 1));
    assert_eq!(image.default_crop(), Some(crop(2)));
    assert_eq!(image.damage(), Some(&damage(5)));

    let colors = [CfaColor::Red, CfaColor::Green, CfaColor::Blue];
    let samples = Samples::U16(vec![0; 15]);
    let mut linear = LinearRaw::new(size(5, 1), samples, 12, &colors).unwrap();
    linear.set_default_crop(crop(3)).unwrap();
    linear.set_damage(damage(15)).unwrap();
    let image = RawImage::from(linear.clone());
    assert_eq!(image, RawImage::LinearRaw(linear));
    assert_eq!(image.size(), size(5, 1));
    assert_eq!(image.default_crop(), Some(crop(3)));
    assert_eq!(image.damage(), Some(&damage(15)));

    let samples = Samples::U16(vec![0; 6]);
    let mut monochrome = Monochrome::new(size(6, 1), samples, 12).unwrap();
    monochrome.set_default_crop(crop(4)).unwrap();
    monochrome.set_damage(damage(6)).unwrap();
    let image = RawImage::from(monochrome.clone());
    assert_eq!(image, RawImage::Monochrome(monochrome));
    assert_eq!(image.size(), size(6, 1));
    assert_eq!(image.default_crop(), Some(crop(4)));
    assert_eq!(image.damage(), Some(&damage(6)));
}
