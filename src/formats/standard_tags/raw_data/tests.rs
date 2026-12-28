// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{metadata_of, read_bytes, standard_of, too_long_of};
use super::super::{Standard, read};
use super::*;
use crate::containers::tiff::tags::*;
use crate::containers::tiff::{Block, walk};
use crate::error::ErrorKind;
use crate::formats::testing::file;
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::metadata::camera::Camera;
use crate::metadata::camera_settings::image_quality::RawCompression;
use crate::orientation::Orientation;
use crate::testing::{FAR, FailsFar, size};
use crate::tiff_builder::{BYTE, IfdId, LONG, Order, RATIONAL, RawValue, SHORT, TiffBuilder};
use std::io::Cursor;

/// The size of the raw data in the files of the size tests.
const RAW: Size = Size {
    width: 6000,
    height: 4000,
};

/// The PhotometricInterpretation of a color filter array: raw data,
/// as the preview finder takes it.
const CFA: u16 = 32803;

/// Gives `ifd` the tags of raw data: samples of a color filter array,
/// and the ImageWidth `width` and ImageLength `height`, as LONGs.
fn raw_tags(builder: &mut TiffBuilder, ifd: IfdId, width: u32, height: u32) {
    builder
        .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
        .long(ifd, IMAGE_WIDTH, &[width])
        .long(ifd, IMAGE_LENGTH, &[height]);
}

/// The image size of a file whose IFD0 holds raw data of size [`RAW`]
/// and what `crop` adds; the raw size must be read.
fn image_size(crop: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<Size> {
    let metadata = metadata_of(|builder, ifd| {
        raw_tags(builder, ifd, RAW.width, RAW.height);
        crop(builder, ifd);
    });
    assert_eq!(metadata.raw_size, Some(RAW));
    metadata.image_size
}

/// The image size of a file whose IFD0 holds raw data of size [`RAW`]
/// and the default crop `origin` and `size`, as LONGs.
fn cropped(origin: [u32; 2], size: [u32; 2]) -> Option<Size> {
    image_size(|builder, ifd| {
        builder
            .long(ifd, DEFAULT_CROP_ORIGIN, &origin)
            .long(ifd, DEFAULT_CROP_SIZE, &size);
    })
}

#[test]
fn a_crop_inside_the_raw_is_the_image_size() {
    assert_eq!(
        cropped([12, 8], [5976, 3984]),
        Some(Size {
            width: 5976,
            height: 3984
        })
    );
}

#[test]
fn a_crop_that_reaches_the_raws_edge_is_inside_it() {
    assert_eq!(
        cropped([24, 0], [5976, 4000]),
        Some(Size {
            width: 5976,
            height: 4000
        })
    );
    assert_eq!(
        cropped([0, 16], [6000, 3984]),
        Some(Size {
            width: 6000,
            height: 3984
        })
    );
    assert_eq!(cropped([0, 0], [6000, 4000]), Some(RAW));
}

#[test]
fn a_crop_outside_the_raw_gives_the_raw_size() {
    assert_eq!(cropped([12, 8], [5990, 3984]), Some(RAW));
    assert_eq!(cropped([12, 8], [5976, 3993]), Some(RAW));
    assert_eq!(cropped([0, 0], [6001, 4000]), Some(RAW));
    assert_eq!(cropped([6000, 0], [1, 4000]), Some(RAW));
}

#[test]
fn a_crop_whose_end_overflows_gives_the_raw_size() {
    // The sum would wrap round to 1, inside the raw.
    assert_eq!(cropped([u32::MAX, 0], [2, 4000]), Some(RAW));
    assert_eq!(cropped([0, u32::MAX], [6000, 2]), Some(RAW));
}

#[test]
fn a_crop_of_zero_size_gives_the_raw_size() {
    assert_eq!(cropped([12, 8], [0, 3984]), Some(RAW));
    assert_eq!(cropped([12, 8], [5976, 0]), Some(RAW));
}

#[test]
fn a_crop_of_shorts_or_of_whole_fractions_is_read() {
    let expected = Some(Size {
        width: 5976,
        height: 3984,
    });
    let shorts = image_size(|builder, ifd| {
        builder.short(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]).short(
            ifd,
            DEFAULT_CROP_SIZE,
            &[5976, 3984],
        );
    });
    assert_eq!(shorts, expected);
    let fractions = image_size(|builder, ifd| {
        builder
            .rational(ifd, DEFAULT_CROP_ORIGIN, &[(12, 1), (8, 1)])
            .rational(ifd, DEFAULT_CROP_SIZE, &[(5976, 1), (3984, 1)]);
    });
    assert_eq!(fractions, expected);
    // Whole numbers over another denominator, as samples 1383 and 1421
    // write them.
    let other_denominators = image_size(|builder, ifd| {
        builder
            .rational(
                ifd,
                DEFAULT_CROP_ORIGIN,
                &[(1_610_612_736, 134_217_728), (16, 2)],
            )
            .rational(ifd, DEFAULT_CROP_SIZE, &[(5976 * 64, 64), (3984 * 3, 3)]);
    });
    assert_eq!(other_denominators, expected);
}

#[test]
fn a_crop_of_fractions_that_are_not_whole_gives_the_raw_size() {
    let origin = image_size(|builder, ifd| {
        builder
            .rational(ifd, DEFAULT_CROP_ORIGIN, &[(25, 2), (8, 1)])
            .long(ifd, DEFAULT_CROP_SIZE, &[5976, 3984]);
    });
    assert_eq!(origin, Some(RAW));
    // A denominator of zero, as three DNG files write.
    let zero = image_size(|builder, ifd| {
        builder
            .rational(ifd, DEFAULT_CROP_ORIGIN, &[(0, 0), (0, 0)])
            .long(ifd, DEFAULT_CROP_SIZE, &[5976, 3984]);
    });
    assert_eq!(zero, Some(RAW));
    let size = image_size(|builder, ifd| {
        builder.long(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]).rational(
            ifd,
            DEFAULT_CROP_SIZE,
            &[(5976, 1), (7969, 2)],
        );
    });
    assert_eq!(size, Some(RAW));
}

/// The default crop that a DNG's rules give for raw data of size [`RAW`] with
/// the crop of `size` at `origin` and what `area` adds.
fn dng_crop(
    [origin, size]: [[u32; 2]; 2],
    area: impl FnOnce(&mut TiffBuilder, IfdId),
) -> Option<Rectangle> {
    let (mut src, tree) = file(|builder, ifd| {
        raw_tags(builder, ifd, RAW.width, RAW.height);
        builder
            .long(ifd, DEFAULT_CROP_ORIGIN, &origin)
            .long(ifd, DEFAULT_CROP_SIZE, &size);
        area(builder, ifd);
    });
    let raw = dng_raw_data(&mut src, Link::Ifd0, tree.ifd0())
        .unwrap()
        .unwrap();
    assert_eq!(raw.directory.size, RAW);
    raw.default_crop
}

/// [`dng_crop`] in the active area `area`: its top, left, bottom and right.
fn dng_crop_in(crop: [[u32; 2]; 2], area: [u32; 4]) -> Option<Rectangle> {
    dng_crop(crop, |builder, ifd| {
        builder.long(ifd, ACTIVE_AREA, &area);
    })
}

/// The crop of `width` by `height` at column `x` and row `y`.
fn at([x, y]: [u32; 2], [width, height]: [u32; 2]) -> Option<Rectangle> {
    Some(Rectangle {
        top_left: Point { x, y },
        size: size(width, height),
    })
}

#[test]
fn a_dngs_crop_counts_from_the_corner_of_its_active_area() {
    // 100 rows and 60 columns are masked, above and at the left.
    let area = [100, 60, 4000, 6000];
    assert_eq!(
        dng_crop_in([[8, 4], [5900, 3880]], area),
        at([68, 104], [5900, 3880])
    );
    // SHORTs, as some files write it.
    let shorts = dng_crop([[8, 4], [5900, 3880]], |builder, ifd| {
        builder.short(ifd, ACTIVE_AREA, &[100, 60, 4000, 6000]);
    });
    assert_eq!(shorts, at([68, 104], [5900, 3880]));
    // As wide and as high as the area.
    assert_eq!(
        dng_crop_in([[0, 0], [5940, 3900]], area),
        at([60, 100], [5940, 3900])
    );
    // Without the tag, the area is the whole.
    assert_eq!(
        dng_crop([[8, 4], [5900, 3880]], |_, _| {}),
        at([8, 4], [5900, 3880])
    );
}

#[test]
fn a_dngs_crop_outside_its_active_area_is_none() {
    // Inside the raw data, but one column or one row over masked samples.
    let area = [10, 20, 3990, 5980];
    assert_eq!(dng_crop_in([[1, 0], [5960, 3980]], area), None);
    assert_eq!(dng_crop_in([[0, 1], [5960, 3980]], area), None);
    assert_eq!(
        dng_crop_in([[0, 0], [5960, 3980]], area),
        at([20, 10], [5960, 3980])
    );
}

#[test]
fn an_active_area_that_cannot_be_used_leaves_a_dng_no_crop() {
    let crop = [[0, 0], [100, 100]];
    for area in [
        // Its right before its left, and its bottom before its top.
        [0, 500, 4000, 400],
        [500, 0, 400, 6000],
        // Empty.
        [0, 500, 4000, 500],
        // Past the raw data.
        [0, 0, 4001, 6000],
        [0, 0, 4000, 6001],
        [u32::MAX, 0, u32::MAX, 6000],
    ] {
        assert_eq!(dng_crop_in(crop, area), None, "{area:?}");
    }
    let of_three = dng_crop(crop, |builder, ifd| {
        builder.long(ifd, ACTIVE_AREA, &[0, 0, 4000]);
    });
    assert_eq!(of_three, None);
    let of_fractions = dng_crop(crop, |builder, ifd| {
        builder.rational(ifd, ACTIVE_AREA, &[(0, 1), (0, 1), (4000, 1), (6000, 1)]);
    });
    assert_eq!(of_fractions, None);
    // An entry that cannot be read is not a missing one.
    let past_the_file = dng_crop(crop, |builder, ifd| {
        builder.raw(ifd, ACTIVE_AREA, LONG, 4, RawValue::Offset(0xFFFF_0000));
    });
    assert_eq!(past_the_file, None);
}

#[test]
fn an_active_area_moves_no_crop_but_a_dngs() {
    // The raw data of the other formats: read by its own rule.
    let standard = standard_of(|builder, ifd| {
        raw_tags(builder, ifd, RAW.width, RAW.height);
        builder
            .long(ifd, DEFAULT_CROP_ORIGIN, &[8, 4])
            .long(ifd, DEFAULT_CROP_SIZE, &[5900, 3880])
            .long(ifd, ACTIVE_AREA, &[100, 60, 4000, 6000]);
    });
    assert_eq!(standard.default_crop, at([8, 4], [5900, 3880]));
}

#[test]
fn a_crop_of_other_than_two_values_gives_the_raw_size() {
    assert_eq!(cropped_counts(&[12, 8, 0], &[5976, 3984]), Some(RAW));
    assert_eq!(cropped_counts(&[12, 8], &[5976, 3984, 1]), Some(RAW));
    assert_eq!(cropped_counts(&[12], &[5976, 3984]), Some(RAW));
    assert_eq!(cropped_counts(&[12, 8], &[5976]), Some(RAW));
    let fractions = image_size(|builder, ifd| {
        builder.long(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]).rational(
            ifd,
            DEFAULT_CROP_SIZE,
            &[(5976, 1), (3984, 1), (1, 1)],
        );
    });
    assert_eq!(fractions, Some(RAW));
}

/// The image size of a file whose IFD0 holds raw data of size [`RAW`]
/// and the crop tags with these values, as LONGs, of any count.
fn cropped_counts(origin: &[u32], size: &[u32]) -> Option<Size> {
    image_size(|builder, ifd| {
        builder
            .long(ifd, DEFAULT_CROP_ORIGIN, origin)
            .long(ifd, DEFAULT_CROP_SIZE, size);
    })
}

#[test]
fn half_a_crop_gives_the_raw_size() {
    let origin_only = image_size(|builder, ifd| {
        builder.long(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]);
    });
    assert_eq!(origin_only, Some(RAW));
    let size_only = image_size(|builder, ifd| {
        builder.long(ifd, DEFAULT_CROP_SIZE, &[5976, 3984]);
    });
    assert_eq!(size_only, Some(RAW));
}

#[test]
fn no_crop_gives_the_raw_size() {
    assert_eq!(image_size(|_, _| {}), Some(RAW));
}

#[test]
fn only_a_default_crop_is_reported_as_one() {
    let crop = |origin: [u32; 2], size: [u32; 2]| {
        move |builder: &mut TiffBuilder, ifd| {
            raw_tags(builder, ifd, RAW.width, RAW.height);
            builder
                .long(ifd, DEFAULT_CROP_ORIGIN, &origin)
                .long(ifd, DEFAULT_CROP_SIZE, &size);
        }
    };
    // A crop as large as the raw is a crop all the same, which the
    // image size alone could not tell from the raw size.
    for (origin, size) in [([12, 8], [5976, 3984]), ([0, 0], [6000, 4000])] {
        let standard = standard_of(crop(origin, size));
        let [x, y] = origin;
        let [width, height] = size;
        let expected = Rectangle {
            top_left: Point { x, y },
            size: Size { width, height },
        };
        assert_eq!(standard.default_crop, Some(expected));
        assert_eq!(standard.metadata.image_size, Some(expected.size));
    }
    // A crop outside the raw, no crop, and no raw data.
    let outside = standard_of(crop([12, 8], [5990, 3984]));
    assert_eq!(outside.default_crop, None);
    assert_eq!(outside.metadata.image_size, Some(RAW));
    let none = standard_of(|builder, ifd| raw_tags(builder, ifd, RAW.width, RAW.height));
    assert_eq!(none.default_crop, None);
    assert_eq!(none.metadata.image_size, Some(RAW));
    let no_raw = standard_of(|_, _| {});
    assert_eq!(no_raw.default_crop, None);
    assert_eq!(no_raw.metadata.image_size, None);
}

#[test]
fn a_file_without_raw_data_has_no_sizes() {
    // A preview's IFD, which declares a size of its own.
    let metadata = metadata_of(|builder, ifd| {
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[1])
            .long(ifd, IMAGE_WIDTH, &[640])
            .long(ifd, IMAGE_LENGTH, &[480]);
    });
    assert_eq!(metadata.raw_size, None);
    assert_eq!(metadata.image_size, None);
}

#[test]
fn a_raw_ifd_without_a_size_is_passed_over_for_the_next() {
    type Size0 = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Size0); 4] = [
        ("a width of zero", |builder, ifd| {
            raw_tags(builder, ifd, 0, 4000);
        }),
        ("a height of zero", |builder, ifd| {
            raw_tags(builder, ifd, 6000, 0);
        }),
        ("no ImageLength", |builder, ifd| {
            builder
                .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
                .long(ifd, IMAGE_WIDTH, &[6000]);
        }),
        ("an ImageWidth too long to read", |builder, ifd| {
            builder
                .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
                .long(ifd, IMAGE_LENGTH, &[4000]);
            too_long_of(builder, ifd, IMAGE_WIDTH, LONG, 4);
        }),
    ];
    // A size with a zero side would lose to the next IFD's anyway, by
    // its pixel count; `a_wider_raw_ifd_of_no_height_is_not_the_largest`
    // shows the zero test itself. What each case shows here is that
    // the IFD gives nothing: neither its size nor its crop.
    for (case, first) in cases {
        // The first raw IFD, IFD0, also holds a crop, which is not
        // taken for the next one's.
        let metadata = metadata_of(|builder, ifd| {
            first(builder, ifd);
            builder.long(ifd, DEFAULT_CROP_ORIGIN, &[0, 0]).long(
                ifd,
                DEFAULT_CROP_SIZE,
                &[100, 100],
            );
            let sub = builder.ifd();
            builder.subifds(ifd, &[sub]);
            raw_tags(builder, sub, 3000, 2000);
        });
        let next = Size {
            width: 3000,
            height: 2000,
        };
        assert_eq!(metadata.raw_size, Some(next), "{case}");
        assert_eq!(metadata.image_size, Some(next), "{case}");
    }
}

/// The metadata of a file whose IFD0 is a preview's and whose two
/// SubIFDs hold full-resolution raw data of the sizes `first` and
/// `second`, as LONGs, in that order, each with the default crop at
/// 0, 0 of the size its `crops` entry gives, when it gives one.
fn two_raw_ifds(first: Size, second: Size, crops: [Option<[u32; 2]>; 2]) -> Metadata {
    metadata_of(|builder, ifd| {
        builder.long(ifd, NEW_SUBFILE_TYPE, &[1]);
        let subs = [builder.ifd(), builder.ifd()];
        builder.subifds(ifd, &subs);
        for ((sub, size), crop) in subs.into_iter().zip([first, second]).zip(crops) {
            builder.long(sub, NEW_SUBFILE_TYPE, &[0]);
            raw_tags(builder, sub, size.width, size.height);
            if let Some(crop) = crop {
                builder
                    .long(sub, DEFAULT_CROP_ORIGIN, &[0, 0])
                    .long(sub, DEFAULT_CROP_SIZE, &crop);
            }
        }
    })
}

#[test]
fn the_largest_raw_ifd_gives_the_sizes() {
    // The Coolpix E5700's layout (public sample 4456): a small
    // full-resolution raw image, then the real one.
    let (small, large) = (size(656, 484), size(2576, 1924));
    for (first, second) in [(small, large), (large, small)] {
        let metadata = two_raw_ifds(first, second, [None, None]);
        assert_eq!(metadata.raw_size, Some(large), "{first:?} then {second:?}");
        assert_eq!(
            metadata.image_size,
            Some(large),
            "{first:?} then {second:?}"
        );
    }
}

#[test]
fn the_crop_is_the_largest_raw_ifds() {
    let (small, large) = (size(656, 484), size(2576, 1924));
    let metadata = two_raw_ifds(small, large, [Some([600, 400]), Some([2560, 1920])]);
    assert_eq!(metadata.raw_size, Some(large));
    assert_eq!(metadata.image_size, Some(size(2560, 1920)));
    let metadata = two_raw_ifds(large, small, [None, Some([600, 400])]);
    assert_eq!(metadata.image_size, Some(large));
}

#[test]
fn the_first_of_two_raw_ifds_of_equal_size_gives_the_sizes() {
    // Told apart by their crops.
    let metadata = two_raw_ifds(RAW, RAW, [Some([100, 100]), Some([200, 200])]);
    assert_eq!(metadata.raw_size, Some(RAW));
    assert_eq!(metadata.image_size, Some(size(100, 100)));
    // The same pixel count in another shape is a tie too.
    let metadata = two_raw_ifds(size(4000, 6000), RAW, [Some([100, 100]), Some([200, 200])]);
    assert_eq!(metadata.raw_size, Some(size(4000, 6000)));
    assert_eq!(metadata.image_size, Some(size(100, 100)));
}

#[test]
fn a_reduced_copy_never_gives_the_raw_size() {
    // The layout of the Z 6, Z 7 and Z 50: the raw data in one SubIFD, and
    // a small copy of it, a color filter array too, in another, marked as
    // reduced. When the first cannot be read, the copy does not stand in.
    for damaged in [false, true] {
        let metadata = metadata_of(|builder, ifd| {
            builder.long(ifd, NEW_SUBFILE_TYPE, &[1]);
            let subs = [builder.ifd(), builder.ifd()];
            builder.subifds(ifd, &subs);
            for (sub, size, reduced) in [(subs[0], RAW, 0), (subs[1], size(2072, 1380), 1)] {
                builder.long(sub, NEW_SUBFILE_TYPE, &[reduced]);
                raw_tags(builder, sub, size.width, size.height);
            }
            if damaged {
                // An entry of no known type leaves the whole SubIFD out.
                builder.raw(subs[0], 0x9999, 0xEEEE, 1, RawValue::Offset(0));
            }
        });
        let expected = (!damaged).then_some(RAW);
        assert_eq!(metadata.raw_size, expected, "damaged: {damaged}");
        assert_eq!(metadata.image_size, expected, "damaged: {damaged}");
    }
}

#[test]
fn a_wider_raw_ifd_of_no_height_is_not_the_largest() {
    let metadata = two_raw_ifds(RAW, size(60_000, 0), [None, None]);
    assert_eq!(metadata.raw_size, Some(RAW));
    let metadata = two_raw_ifds(size(0, 40_000), RAW, [None, None]);
    assert_eq!(metadata.raw_size, Some(RAW));
    // Alone, it gives no sizes: it has no pixels.
    for (width, height) in [(60_000, 0), (0, 40_000)] {
        let metadata = metadata_of(|builder, ifd| raw_tags(builder, ifd, width, height));
        assert_eq!(metadata.raw_size, None, "{width} by {height}");
        assert_eq!(metadata.image_size, None, "{width} by {height}");
    }
}

/// The raw bit depth of a file whose IFD0 holds raw data of size
/// [`RAW`] and what `bits` adds; the raw size must be read.
fn bit_depth(bits: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<u32> {
    let metadata = metadata_of(|builder, ifd| {
        raw_tags(builder, ifd, RAW.width, RAW.height);
        bits(builder, ifd);
    });
    assert_eq!(metadata.raw_size, Some(RAW));
    metadata.camera_settings.raw_bit_depth
}

#[test]
fn the_raw_bit_depth_is_the_raw_ifds_bits_per_sample() {
    // The file has no Exif IFD: the depth is the raw data's own.
    for bits in [8, 12, 14, 16] {
        let read = bit_depth(|builder, ifd| {
            builder.short(ifd, BITS_PER_SAMPLE, &[bits]);
        });
        assert_eq!(read, Some(u32::from(bits)), "{bits}");
    }
}

#[test]
fn a_bits_per_sample_of_another_shape_or_zero_gives_no_bit_depth() {
    type Bits = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Bits); 5] = [
        ("none", |_, _| {}),
        ("three values, as a YCbCr raw records", |builder, ifd| {
            builder.short(ifd, BITS_PER_SAMPLE, &[15, 15, 15]);
        }),
        ("zero", |builder, ifd| {
            builder.short(ifd, BITS_PER_SAMPLE, &[0]);
        }),
        ("a LONG", |builder, ifd| {
            builder.long(ifd, BITS_PER_SAMPLE, &[14]);
        }),
        ("no values", |builder, ifd| {
            builder.raw(ifd, BITS_PER_SAMPLE, SHORT, 0, RawValue::Inline([0; 4]));
        }),
    ];
    for (case, bits) in cases {
        assert_eq!(bit_depth(bits), None, "{case}");
    }
}

#[test]
fn the_bit_depth_is_the_largest_raw_ifds() {
    // A preview's IFD0, with the 8 bits a JPEG preview declares, then two
    // raw IFDs of different depths, the larger with 14 bits.
    let (small, large) = (size(656, 484), size(2576, 1924));
    for (first, second) in [(small, large), (large, small)] {
        let metadata = metadata_of(|builder, ifd| {
            builder
                .long(ifd, NEW_SUBFILE_TYPE, &[1])
                .short(ifd, BITS_PER_SAMPLE, &[8]);
            let subs = [builder.ifd(), builder.ifd()];
            builder.subifds(ifd, &subs);
            for (sub, size) in subs.into_iter().zip([first, second]) {
                let bits = if size == large { 14 } else { 12 };
                raw_tags(builder, sub, size.width, size.height);
                builder.short(sub, BITS_PER_SAMPLE, &[bits]);
            }
        });
        assert_eq!(metadata.raw_size, Some(large), "{first:?} then {second:?}");
        assert_eq!(
            metadata.camera_settings.raw_bit_depth,
            Some(14),
            "{first:?} then {second:?}"
        );
    }
}

/// What [`read`] gives of a file whose IFD0 holds raw data of size
/// [`RAW`] and what `tags` adds; the raw size must be read.
fn raw_standard(tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Standard {
    let standard = standard_of(|builder, ifd| {
        raw_tags(builder, ifd, RAW.width, RAW.height);
        tags(builder, ifd);
    });
    assert_eq!(standard.metadata.raw_size, Some(RAW));
    standard
}

#[test]
fn an_uncompressed_raw_is_uncompressed_whatever_the_maker() {
    // TIFF's 1 gives the compression; a maker's own code is left to its
    // MakerNote's reader, which gets it in the storage.
    for (code, expected) in [
        (1, Some(RawCompression::Uncompressed)),
        (7, None),
        (34713, None),
        (32767, None),
        (6, None),
    ] {
        let standard = raw_standard(|builder, ifd| {
            builder.short(ifd, COMPRESSION, &[code]);
        });
        assert_eq!(
            standard.metadata.camera_settings.raw_compression, expected,
            "{code}"
        );
        assert_eq!(
            standard.raw_storage.compression,
            Some(u32::from(code)),
            "{code}"
        );
    }
    // The Coolpix A1000 writes a LONG.
    let standard = raw_standard(|builder, ifd| {
        builder.long(ifd, COMPRESSION, &[1]);
    });
    assert_eq!(
        standard.metadata.camera_settings.raw_compression,
        Some(RawCompression::Uncompressed)
    );
    // A Compression of another type or count is none.
    type Compression = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Compression); 3] = [
        ("a BYTE", |builder, ifd| {
            builder.raw(ifd, COMPRESSION, BYTE, 1, RawValue::Inline([1, 0, 0, 0]));
        }),
        ("two values", |builder, ifd| {
            builder.short(ifd, COMPRESSION, &[1, 1]);
        }),
        ("none", |_, _| {}),
    ];
    for (case, compression) in cases {
        let standard = raw_standard(compression);
        assert_eq!(
            standard.metadata.camera_settings.raw_compression, None,
            "{case}"
        );
        assert_eq!(standard.raw_storage.compression, None, "{case}");
    }
}

#[test]
fn the_raw_storage_holds_the_byte_count_of_one_strip_alone() {
    type Counts = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Counts, Option<u32>); 6] = [
        (
            "one strip, a LONG",
            |builder, ifd| {
                builder.long(ifd, STRIP_BYTE_COUNTS, &[24_000_000]);
            },
            Some(24_000_000),
        ),
        (
            "one strip, a SHORT",
            |builder, ifd| {
                builder.short(ifd, STRIP_BYTE_COUNTS, &[60_000]);
            },
            Some(60_000),
        ),
        (
            "two strips",
            |builder, ifd| {
                builder.short(ifd, STRIP_BYTE_COUNTS, &[60_000, 5]);
            },
            None,
        ),
        (
            "tiles",
            |builder, ifd| {
                builder.long(ifd, TILE_BYTE_COUNTS, &[7]);
            },
            None,
        ),
        (
            "a RATIONAL",
            |builder, ifd| {
                builder.rational(ifd, STRIP_BYTE_COUNTS, &[(9, 1)]);
            },
            None,
        ),
        ("none", |_, _| {}, None),
    ];
    for (case, counts, expected) in cases {
        let standard = raw_standard(counts);
        assert_eq!(standard.raw_storage.strip_bytes, expected, "{case}");
    }
}

#[test]
fn a_file_without_raw_data_has_no_raw_storage() {
    // A preview's IFD, with a Compression and a strip of its own.
    let standard = standard_of(|builder, ifd| {
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[1])
            .short(ifd, COMPRESSION, &[1])
            .long(ifd, STRIP_BYTE_COUNTS, &[640 * 480 * 3])
            .long(ifd, IMAGE_WIDTH, &[640])
            .long(ifd, IMAGE_LENGTH, &[480]);
    });
    assert_eq!(standard.raw_storage, RawStorage::default());
    assert_eq!(standard.metadata.camera_settings.raw_compression, None);
}

#[test]
fn a_file_without_raw_data_has_no_bit_depth() {
    // A preview's IFD, with a BitsPerSample of its own.
    let metadata = metadata_of(|builder, ifd| {
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[1])
            .short(ifd, BITS_PER_SAMPLE, &[8])
            .long(ifd, IMAGE_WIDTH, &[640])
            .long(ifd, IMAGE_LENGTH, &[480]);
    });
    assert_eq!(metadata.camera_settings.raw_bit_depth, None);
}

#[test]
fn pixel_counts_beyond_32_bits_are_compared_whole() {
    // 65536 by 65536 is 2^32 pixels, which in 32 bits would wrap to 0
    // and lose to the smaller one.
    let huge = size(65_536, 65_536);
    let metadata = two_raw_ifds(RAW, huge, [None, None]);
    assert_eq!(metadata.raw_size, Some(huge));
}

#[test]
fn the_exif_ifd_never_gives_the_sizes() {
    // Raw-looking tags in the Exif IFD, where no image is.
    let metadata = metadata_of(|builder, ifd| {
        let exif = builder.ifd();
        builder.exif(ifd, exif);
        raw_tags(builder, exif, RAW.width, RAW.height);
    });
    assert_eq!(metadata.raw_size, None);
    assert_eq!(metadata.image_size, None);
}

#[test]
fn the_interoperability_ifd_never_gives_the_sizes() {
    // Raw-looking tags in the Interoperability IFD, where no image is.
    let metadata = metadata_of(|builder, ifd| {
        let (exif, interop) = (builder.ifd(), builder.ifd());
        builder.exif(ifd, exif).interop(exif, interop);
        raw_tags(builder, interop, RAW.width, RAW.height);
    });
    assert_eq!(metadata.raw_size, None);
    assert_eq!(metadata.image_size, None);
}

#[test]
fn an_ifd_whose_role_cannot_be_read_is_passed_over() {
    // IFD0's BitsPerSample cannot be read, so whether it holds raw data
    // is unknown, as for the preview finder, though it says it is the
    // full-resolution image.
    let metadata = metadata_of(|builder, ifd| {
        too_long_of(builder, ifd, BITS_PER_SAMPLE, SHORT, 2);
        builder
            .long(ifd, NEW_SUBFILE_TYPE, &[0])
            .long(ifd, IMAGE_WIDTH, &[RAW.width])
            .long(ifd, IMAGE_LENGTH, &[RAW.height]);
        let sub = builder.ifd();
        builder.subifds(ifd, &[sub]);
        raw_tags(builder, sub, 3000, 2000);
    });
    let next = Size {
        width: 3000,
        height: 2000,
    };
    assert_eq!(metadata.raw_size, Some(next));
    assert_eq!(metadata.image_size, Some(next));
}

#[test]
fn damage_to_the_crop_costs_only_the_crop() {
    type Damage = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Damage); 2] = [
        ("a DefaultCropOrigin too long to read", |builder, ifd| {
            too_long_of(builder, ifd, DEFAULT_CROP_ORIGIN, LONG, 4);
            builder.long(ifd, DEFAULT_CROP_SIZE, &[5976, 3984]);
        }),
        ("a DefaultCropSize too long to read", |builder, ifd| {
            builder.long(ifd, DEFAULT_CROP_ORIGIN, &[12, 8]);
            too_long_of(builder, ifd, DEFAULT_CROP_SIZE, RATIONAL, 8);
        }),
    ];
    for (case, damage) in cases {
        let metadata = metadata_of(|builder, ifd| {
            raw_tags(builder, ifd, RAW.width, RAW.height);
            builder.short(ifd, ORIENTATION, &[6]);
            damage(builder, ifd);
        });
        assert_eq!(
            metadata,
            Metadata {
                camera: Camera::default().with_recorded_make("SONY"),
                orientation: Orientation::Rotate90,
                raw_size: Some(RAW),
                image_size: Some(RAW),
                ..Metadata::default()
            },
            "{case}"
        );
    }
}

#[test]
fn a_failure_of_the_reader_reading_the_sizes_is_the_readers_error() {
    /// `values` as little-endian LONGs.
    fn longs(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    let crop = Size {
        width: 5976,
        height: 3984,
    };
    // Each value stored far away, so that it is read through the
    // failing part of the reader, with more than four bytes, so not
    // held in its entry; the other tags of the raw IFD are inline.
    let cases = [
        (IMAGE_WIDTH, LONG, 2, longs(&[6000, 0])),
        (IMAGE_LENGTH, LONG, 2, longs(&[4000, 0])),
        (DEFAULT_CROP_ORIGIN, LONG, 2, longs(&[12, 8])),
        (DEFAULT_CROP_SIZE, LONG, 2, longs(&[5976, 3984])),
        (DEFAULT_CROP_SIZE, RATIONAL, 2, longs(&[5976, 1, 3984, 1])),
    ];
    let far = u32::try_from(2 * FAR).unwrap();
    for (tag, typ, count, value) in cases {
        let label = format!("{tag:#06X}, type {typ}");
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd = builder.ifd();
        builder
            .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
            .blob_at(2 * FAR, &value);
        builder.raw(ifd, tag, typ, count, RawValue::Offset(far));
        let inline: [(u16, [u32; 2]); 4] = [
            (IMAGE_WIDTH, [6000, 0]),
            (IMAGE_LENGTH, [4000, 0]),
            (DEFAULT_CROP_ORIGIN, [12, 8]),
            (DEFAULT_CROP_SIZE, [5976, 3984]),
        ];
        for (other, values) in inline.into_iter().filter(|&(other, _)| other != tag) {
            if other == IMAGE_WIDTH || other == IMAGE_LENGTH {
                builder.long(ifd, other, &values[..1]);
            } else {
                builder.short(ifd, other, &values.map(|v| u16::try_from(v).unwrap()));
            }
        }
        let bytes = builder.build().bytes;
        // The file is sound, for a reader that does not fail.
        let metadata = read_bytes(bytes.clone());
        assert_eq!(metadata.raw_size, Some(RAW), "{label}");
        assert_eq!(metadata.image_size, Some(crop), "{label}");

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = read(&mut src, &tree).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{label}: {err:?}");
    }
}

#[test]
fn a_default_crop_of_another_count_than_two_is_not_read() {
    /// `values` as little-endian LONGs.
    fn longs(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    // Each of the default crop's tags of three values, as integers or
    // as fractions, stored far away, where every read fails. Its count
    // is checked before its values are read, so it gives no crop, and
    // reading the metadata succeeds, with the raw size as the image
    // size.
    let cases = [
        (DEFAULT_CROP_ORIGIN, LONG, longs(&[12, 8, 0])),
        (DEFAULT_CROP_SIZE, LONG, longs(&[5976, 3984, 0])),
        (DEFAULT_CROP_ORIGIN, RATIONAL, longs(&[12, 1, 8, 1, 0, 1])),
        (
            DEFAULT_CROP_SIZE,
            RATIONAL,
            longs(&[5976, 1, 3984, 1, 0, 1]),
        ),
    ];
    let far = u32::try_from(2 * FAR).unwrap();
    for (tag, typ, value) in cases {
        let label = format!("{tag:#06X}, type {typ}");
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd = builder.ifd();
        builder
            .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
            .long(ifd, IMAGE_WIDTH, &[RAW.width])
            .long(ifd, IMAGE_LENGTH, &[RAW.height])
            .blob_at(2 * FAR, &value);
        builder.raw(ifd, tag, typ, 3, RawValue::Offset(far));
        let other = if tag == DEFAULT_CROP_ORIGIN {
            (DEFAULT_CROP_SIZE, [5976, 3984])
        } else {
            (DEFAULT_CROP_ORIGIN, [12, 8])
        };
        builder.short(ifd, other.0, &other.1);
        let bytes = builder.build().bytes;
        // A reader that does not fail gives the same.
        let metadata = read_bytes(bytes.clone());
        assert_eq!(metadata.image_size, Some(RAW), "{label}");

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let read = read(&mut src, &tree).unwrap_or_else(|err| panic!("{label}: {err:?}"));
        assert_eq!(read.metadata.raw_size, Some(RAW), "{label}");
        assert_eq!(read.metadata.image_size, Some(RAW), "{label}");
    }
}
