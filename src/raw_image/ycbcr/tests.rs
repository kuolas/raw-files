// SPDX-License-Identifier: GPL-3.0-or-later

use super::ChromaSubsampling::{HalfWidth, HalfWidthAndHeight};
use super::*;
use crate::testing::{assert_names, assert_ordered, size};
use crate::{Point, Samples};

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<YCbCr>();
const _: () = assert_traits::<ChromaSubsampling>();

/// A plane of `width` by `height` whose samples are all `sample`.
fn plane(width: u32, height: u32, sample: u16) -> Plane {
    let samples = vec![sample; (width * height) as usize];
    Plane::new(size(width, height), Samples::U16(samples)).unwrap()
}

/// An image of 4 by 2 at 4:2:2 and 12 bits, each plane of its own number.
fn image() -> YCbCr {
    let (luma, blue, red) = (plane(4, 2, 1), plane(2, 2, 2), plane(2, 2, 3));
    YCbCr::new(luma, blue, red, HalfWidth, 12).unwrap()
}

#[test]
fn the_subsamplings_have_the_usual_notation() {
    let all = [HalfWidth, HalfWidthAndHeight];
    assert_names(&all, ChromaSubsampling::name, &["4:2:2", "4:2:0"]);
    assert_ordered(&all);
}

#[test]
fn an_image_gives_back_each_plane_as_its_own() {
    let image = image();
    assert_eq!(image.size(), size(4, 2));
    assert_eq!(image.bit_depth(), 12);
    assert_eq!(image.subsampling(), HalfWidth);
    assert_eq!(image.luma(), &plane(4, 2, 1));
    assert_eq!(image.chroma_blue(), &plane(2, 2, 2));
    assert_eq!(image.chroma_red(), &plane(2, 2, 3));
    assert_eq!(image.default_crop(), None);
    assert_eq!(image.damage(), None);
    let planes = [plane(4, 2, 1), plane(2, 2, 2), plane(2, 2, 3)];
    assert_eq!(image.into_planes(), planes);
}

#[test]
fn taking_the_planes_out_copies_nothing() {
    let addresses =
        |planes: [&Plane; 3]| planes.map(|plane| plane.samples().as_u16().map(<[u16]>::as_ptr));
    let image = image();
    let before = addresses([image.luma(), image.chroma_blue(), image.chroma_red()]);
    let [luma, blue, red] = image.into_planes();
    assert_eq!(addresses([&luma, &blue, &red]), before);
}

#[test]
fn the_planes_must_have_the_sizes_the_subsampling_gives() {
    let new = |luma: (u32, u32), blue: (u32, u32), red: (u32, u32), subsampling| {
        YCbCr::new(
            plane(luma.0, luma.1, 0),
            plane(blue.0, blue.1, 0),
            plane(red.0, red.1, 0),
            subsampling,
            12,
        )
        .err()
    };
    let error = Some(ValueError::ChromaSizeMismatch);
    assert_eq!(new((6, 4), (3, 4), (3, 4), HalfWidth), None);
    assert_eq!(new((6, 4), (3, 2), (3, 2), HalfWidthAndHeight), None);
    // An odd number of rows is halved by 4:2:0 alone.
    assert_eq!(new((6, 3), (3, 3), (3, 3), HalfWidth), None);
    for halves in [1, 2] {
        let chroma = (3, halves);
        assert_eq!(new((6, 3), chroma, chroma, HalfWidthAndHeight), error);
    }
    // An odd number of columns has no half, rounded down or up.
    for halves in [2, 3] {
        let chroma = (halves, 4);
        assert_eq!(new((5, 4), chroma, chroma, HalfWidth), error);
    }
    // The other subsampling's size, no reduction, and one plane wrong.
    assert_eq!(new((6, 4), (3, 2), (3, 2), HalfWidth), error);
    assert_eq!(new((6, 4), (3, 4), (3, 4), HalfWidthAndHeight), error);
    assert_eq!(new((6, 4), (6, 4), (6, 4), HalfWidth), error);
    assert_eq!(new((6, 4), (3, 4), (3, 2), HalfWidth), error);
    assert_eq!(new((6, 4), (3, 2), (3, 4), HalfWidth), error);
}

#[test]
fn an_image_is_refused_by_its_first_broken_rule() {
    let new = |chroma_width, bit_depth| {
        let (blue, red) = (plane(chroma_width, 2, 9), plane(chroma_width, 2, 9));
        YCbCr::new(plane(4, 2, 9), blue, red, HalfWidth, bit_depth).err()
    };
    assert_eq!(new(3, 0), Some(ValueError::ChromaSizeMismatch));
    assert_eq!(new(2, 0), Some(ValueError::BitDepthOutOfRange));
    assert_eq!(new(2, 17), Some(ValueError::BitDepthOutOfRange));
    assert_eq!(new(2, 3), Some(ValueError::SampleAboveBitDepth));
    assert_eq!(new(2, 4), None);
}

#[test]
fn a_sample_too_large_is_found_in_every_plane() {
    for [luma, blue, red] in [[8, 7, 7], [7, 8, 7], [7, 7, 8]] {
        let (blue, red) = (plane(2, 2, blue), plane(2, 2, red));
        assert_eq!(
            YCbCr::new(plane(4, 2, luma), blue, red, HalfWidth, 3).err(),
            Some(ValueError::SampleAboveBitDepth),
            "{luma}"
        );
    }
}

#[test]
fn the_crop_is_held_to_the_grid_of_the_luma() {
    let crop = |width, height| Rectangle {
        top_left: Point { x: 0, y: 0 },
        size: size(width, height),
    };
    // Wider than the chroma planes, and as wide as the luma's.
    let mut cropped = image();
    cropped.set_default_crop(crop(4, 2)).unwrap();
    assert_eq!(cropped.default_crop(), Some(crop(4, 2)));
    let set = |crop| image().set_default_crop(crop).err();
    assert_eq!(set(crop(5, 2)), Some(ValueError::RectangleOffGrid));
    assert_eq!(set(crop(0, 9)), Some(ValueError::ZeroRectangleSide));
}

#[test]
fn the_chromas_zero_is_any_finite_number_from_zero_up() {
    assert_eq!(image().chroma_zero(), None);
    for zero in [0.0, 0.5, 2048.0, 1e9] {
        let mut image = image();
        image.set_chroma_zero(zero).unwrap();
        assert_eq!(image.chroma_zero(), Some(zero));
    }
    for zero in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let refused = image().set_chroma_zero(zero).err();
        assert_eq!(refused, Some(ValueError::ChromaZeroOutOfRange), "{zero}");
    }
}

#[test]
fn the_damage_counts_the_samples_of_the_three_planes() {
    // 8 of luma and 4 of each chroma.
    let all = RawDamage::new(6, 10).unwrap();
    let mut damaged = image();
    damaged.set_damage(all.clone()).unwrap();
    assert_eq!(damaged.damage(), Some(&all));
    let more = RawDamage::new(7, 10).unwrap();
    assert_eq!(
        image().set_damage(more).err(),
        Some(ValueError::DamagedSamplesOutOfRange)
    );
}

#[test]
fn a_refused_value_leaves_the_image_as_it_was() {
    let crop = |width| Rectangle {
        top_left: Point { x: 0, y: 0 },
        size: size(width, 2),
    };
    let mut image = image();
    image.set_default_crop(crop(2)).unwrap();
    image.set_chroma_zero(2048.0).unwrap();
    image.set_damage(RawDamage::new(1, 2).unwrap()).unwrap();
    let before = image.clone();
    assert!(image.set_default_crop(crop(5)).is_err());
    assert!(image.set_chroma_zero(-1.0).is_err());
    assert!(image.set_damage(RawDamage::new(7, 10).unwrap()).is_err());
    assert_eq!(image, before);
}

#[test]
fn debug_of_a_million_samples_is_short() {
    let chroma = plane(500, 1000, 2);
    let image = YCbCr::new(plane(1000, 1000, 1), chroma.clone(), chroma, HalfWidth, 12);
    let printed = format!("{:?}", image.unwrap());
    assert!(printed.contains("U16 { len: 1000000, .. }"), "{printed}");
    assert!(printed.len() < 600, "{} bytes", printed.len());
}
