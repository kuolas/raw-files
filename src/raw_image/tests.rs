// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;
use crate::{
    CfaColor, CfaPattern, ChromaSubsampling, Opcode, OpcodeList, OpcodeStage, Plane, Point, Samples,
};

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
    mosaic.set_active_area(crop(0)).unwrap();
    mosaic.set_default_crop(crop(1)).unwrap();
    mosaic.set_damage(damage(1)).unwrap();
    let image = RawImage::from(mosaic.clone());
    assert_eq!(image, RawImage::Mosaic(mosaic));
    assert_eq!(image.size(), size(3, 1));
    assert_eq!(image.active_area(), Some(crop(0)));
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
    assert_eq!(image.active_area(), None);
    assert_eq!(image.default_crop(), Some(crop(2)));
    assert_eq!(image.damage(), Some(&damage(5)));

    let colors = [CfaColor::Red, CfaColor::Green, CfaColor::Blue];
    let samples = Samples::U16(vec![0; 15]);
    let mut linear = LinearRaw::new(size(5, 1), samples, 12, &colors).unwrap();
    linear.set_active_area(crop(1)).unwrap();
    linear.set_default_crop(crop(3)).unwrap();
    linear.set_damage(damage(15)).unwrap();
    let image = RawImage::from(linear.clone());
    assert_eq!(image, RawImage::LinearRaw(linear));
    assert_eq!(image.size(), size(5, 1));
    assert_eq!(image.active_area(), Some(crop(1)));
    assert_eq!(image.default_crop(), Some(crop(3)));
    assert_eq!(image.damage(), Some(&damage(15)));

    let samples = Samples::U16(vec![0; 6]);
    let mut monochrome = Monochrome::new(size(6, 1), samples, 12).unwrap();
    monochrome.set_active_area(crop(2)).unwrap();
    monochrome.set_default_crop(crop(4)).unwrap();
    monochrome.set_damage(damage(6)).unwrap();
    let image = RawImage::from(monochrome.clone());
    assert_eq!(image, RawImage::Monochrome(monochrome));
    assert_eq!(image.size(), size(6, 1));
    assert_eq!(image.active_area(), Some(crop(2)));
    assert_eq!(image.default_crop(), Some(crop(4)));
    assert_eq!(image.damage(), Some(&damage(6)));
}

#[test]
fn each_kind_with_opcode_lists_gives_the_one_of_each_stage() {
    let list = |id| OpcodeList::new(vec![Opcode::new(id, [1, 3, 0, 0], Vec::new())]);
    /// Checks the lists of `$image`, which has none yet.
    macro_rules! check {
        ($image:expr) => {
            let mut image = $image;
            let stages = OpcodeStage::all();
            for &stage in stages {
                assert_eq!(image.opcode_list(stage), None);
            }
            // The later ones first, and the first one twice.
            for (id, stage) in [(3, 2), (2, 1), (9, 0), (1, 0)] {
                image.set_opcode_list(stages[stage], list(id));
            }
            for (id, &stage) in (1..).zip(stages) {
                assert_eq!(image.opcode_list(stage), Some(&list(id)), "{stage:?}");
            }
            // The image asked with no regard to its kind gives the same.
            let any = RawImage::from(image);
            for (id, &stage) in (1..).zip(stages) {
                assert_eq!(any.opcode_list(stage), Some(&list(id)), "{stage:?}");
            }
        };
    }
    let one = size(1, 1);
    let samples = || Samples::U16(vec![1]);
    let green = [CfaColor::Green];
    let pattern = CfaPattern::new(one, &green).unwrap();
    check!(Mosaic::new(one, samples(), 14, pattern).unwrap());
    check!(LinearRaw::new(one, samples(), 14, &green).unwrap());
    check!(Monochrome::new(one, samples(), 14).unwrap());

    let plane = |width: u32| {
        let samples = Samples::U16(vec![0; width as usize]);
        Plane::new(size(width, 1), samples).unwrap()
    };
    let subsampling = ChromaSubsampling::HalfWidth;
    let image = YCbCr::new(plane(2), plane(1), plane(1), subsampling, 14).unwrap();
    for &stage in OpcodeStage::all() {
        assert_eq!(RawImage::from(image.clone()).opcode_list(stage), None);
    }
}

#[test]
fn other_samples_leave_the_rest_of_an_image_as_it_was() {
    /// Checks `set_samples` of `$image`, which holds `$count` samples of 12 bits.
    macro_rules! check {
        ($image:expr, $count:expr) => {
            let mut image = $image;
            let damage = RawDamage::new(0, 1).unwrap();
            image.set_damage(damage.clone()).unwrap();
            let list = OpcodeList::new(vec![Opcode::new(4, [1, 3, 0, 0], Vec::new())]);
            image.set_opcode_list(OpcodeStage::Stored, list.clone());
            let before = image.clone();

            // Each row breaks its own rule and every one after it.
            for (samples, bit_depth, error) in [
                (vec![9; $count - 1], 0, ValueError::SampleCountMismatch),
                (vec![9; $count + 1], 0, ValueError::SampleCountMismatch),
                (vec![9; $count], 0, ValueError::BitDepthOutOfRange),
                (vec![9; $count], 17, ValueError::BitDepthOutOfRange),
                (vec![9; $count], 3, ValueError::SampleAboveBitDepth),
            ] {
                let set = image.set_samples(Samples::U16(samples), bit_depth);
                assert_eq!(set, Err(error));
                assert_eq!(image, before);
            }

            let samples = Samples::U16(vec![9; $count]);
            image.set_samples(samples.clone(), 4).unwrap();
            assert_eq!((image.samples(), image.bit_depth()), (&samples, 4));
            // Setting the old ones again gives the old image: nothing else moved.
            assert_ne!(image, before);
            image.set_samples(before.samples().clone(), 12).unwrap();
            assert_eq!(image, before);
        };
    }
    let sides = size(2, 3);
    let samples = |count| Samples::U16(vec![1; count]);
    let rgb = [CfaColor::Red, CfaColor::Green, CfaColor::Blue];
    let pattern = CfaPattern::new(size(1, 1), &[CfaColor::Green]).unwrap();
    check!(Mosaic::new(sides, samples(6), 12, pattern).unwrap(), 6);
    check!(LinearRaw::new(sides, samples(18), 12, &rgb).unwrap(), 18);
    check!(Monochrome::new(sides, samples(6), 12).unwrap(), 6);
}
