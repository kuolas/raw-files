// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::read;
use super::super::testing::{
    TOO_LONG, read_bytes, too_long_of, z9_except, z9_expected_with, z9_exposure, z9_file,
};
use super::*;
use crate::containers::tiff::tags::*;
use crate::containers::tiff::{Block, walk};
use crate::error::ErrorKind;
use crate::formats::testing;
use crate::limits::Limits;
use crate::testing::{FAR, FailsFar, fraction, signed_fraction};
use crate::tiff_builder::{IfdId, LONG, Order, RATIONAL, RawValue, SHORT, SRATIONAL, TiffBuilder};
use std::io::Cursor;

/// The exposure read from a file whose Exif IFD holds only what `build`
/// adds, given the builder and the Exif IFD's ID.
fn exposure(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> Exposure {
    let (mut src, tree) = testing::file(|builder, ifd| {
        let exif = builder.ifd();
        builder.exif(ifd, exif);
        build(builder, exif);
    });
    read(&mut src, &tree).unwrap().metadata.exposure
}

/// The ISO read from a file whose Exif IFD holds only what `build` adds,
/// as [`exposure`] builds it.
fn iso(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<u32> {
    exposure(build).iso
}

#[test]
fn a_failure_of_the_reader_reading_the_exposure_is_the_readers_error() {
    /// `values` as little-endian LONGs.
    fn longs(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    let only = |change: fn(&mut Exposure)| {
        let mut exposure = Exposure::default();
        change(&mut exposure);
        exposure
    };
    // Each value stored far away, so that it is read through the
    // failing part of the reader: of its tag's type, its first value
    // the one expected, and longer than four bytes, so not held in its
    // entry. The ISO's fallbacks are read only when the
    // PhotographicSensitivity does not give it, so their files hold an
    // inline one that does not. The focal length in 35 mm terms is not
    // among them: it is read only as one SHORT, which its entry holds,
    // so reading it never reads the file.
    let cases = [
        (
            EXPOSURE_TIME,
            RATIONAL,
            1,
            longs(&[10, 3200]),
            None,
            only(|e| e.exposure_time = Some(fraction(10, 3200))),
        ),
        (
            F_NUMBER,
            RATIONAL,
            1,
            longs(&[900, 100]),
            None,
            only(|e| e.f_number = Some(fraction(900, 100))),
        ),
        (
            FOCAL_LENGTH,
            RATIONAL,
            1,
            longs(&[180, 10]),
            None,
            only(|e| e.focal_length = Some(fraction(180, 10))),
        ),
        (
            EXPOSURE_BIAS_VALUE,
            SRATIONAL,
            1,
            longs(&[(-3_i32).cast_unsigned(), 10]),
            None,
            only(|e| e.exposure_bias = Some(signed_fraction(-3, 10))),
        ),
        (
            PHOTOGRAPHIC_SENSITIVITY,
            SHORT,
            3,
            vec![64, 0, 0, 0, 0, 0],
            None,
            only(|e| e.iso = Some(64)),
        ),
        (
            RECOMMENDED_EXPOSURE_INDEX,
            LONG,
            2,
            longs(&[100, 0]),
            Some(65535),
            only(|e| e.iso = Some(100)),
        ),
        (
            ISO_SPEED,
            LONG,
            2,
            longs(&[200, 0]),
            Some(0),
            only(|e| e.iso = Some(200)),
        ),
    ];
    let far = u32::try_from(2 * FAR).unwrap();
    for (tag, typ, count, value, sensitivity, expected) in cases {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let exif = builder.ifd();
        builder.exif(ifd0, exif).blob_at(2 * FAR, &value);
        builder.raw(exif, tag, typ, count, RawValue::Offset(far));
        if let Some(sensitivity) = sensitivity {
            builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[sensitivity]);
        }
        let bytes = builder.build().bytes;
        // The file is sound, for a reader that does not fail.
        assert_eq!(read_bytes(bytes.clone()).exposure, expected, "{tag:#06X}");

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = read(&mut src, &tree).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{tag:#06X}: {err:?}");
    }
}

#[test]
fn an_iso_of_65535_is_replaced_by_the_recommended_exposure_index_or_else_the_iso_speed() {
    // Exif writes 65535 for a sensitivity of 65535 or more.
    assert_eq!(
        iso(|builder, exif| {
            builder
                .short(exif, PHOTOGRAPHIC_SENSITIVITY, &[65535])
                .long(exif, RECOMMENDED_EXPOSURE_INDEX, &[102_400])
                .long(exif, ISO_SPEED, &[204_800]);
        }),
        Some(102_400)
    );
    assert_eq!(
        iso(|builder, exif| {
            builder
                .short(exif, PHOTOGRAPHIC_SENSITIVITY, &[65535])
                .long(exif, ISO_SPEED, &[204_800]);
        }),
        Some(204_800)
    );
}

#[test]
fn an_iso_of_65535_that_nothing_replaces_stands() {
    assert_eq!(
        iso(|builder, exif| {
            builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[65535]);
        }),
        Some(65535)
    );
    // Zeros replace nothing.
    assert_eq!(
        iso(|builder, exif| {
            builder
                .short(exif, PHOTOGRAPHIC_SENSITIVITY, &[65535])
                .long(exif, RECOMMENDED_EXPOSURE_INDEX, &[0])
                .long(exif, ISO_SPEED, &[0]);
        }),
        Some(65535)
    );
}

#[test]
fn a_missing_iso_is_the_recommended_exposure_index_or_else_the_iso_speed() {
    assert_eq!(
        iso(|builder, exif| {
            builder
                .long(exif, RECOMMENDED_EXPOSURE_INDEX, &[64])
                .long(exif, ISO_SPEED, &[100]);
        }),
        Some(64)
    );
    assert_eq!(
        iso(|builder, exif| {
            builder.long(exif, ISO_SPEED, &[100]);
        }),
        Some(100)
    );
    // An Exif IFD with another tag: one with no entries at all is
    // damage, which the walk leaves out of the tree.
    assert_eq!(
        iso(|builder, exif| {
            builder.rational(exif, EXPOSURE_TIME, &[(10, 3200)]);
        }),
        None
    );
}

#[test]
fn a_recommended_exposure_index_of_zero_is_skipped_for_the_iso_speed() {
    assert_eq!(
        iso(|builder, exif| {
            builder
                .long(exif, RECOMMENDED_EXPOSURE_INDEX, &[0])
                .long(exif, ISO_SPEED, &[200]);
        }),
        Some(200)
    );
}

#[test]
fn an_iso_of_zero_is_unknown() {
    assert_eq!(
        iso(|builder, exif| {
            builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[0]).long(
                exif,
                RECOMMENDED_EXPOSURE_INDEX,
                &[100],
            );
        }),
        Some(100)
    );
    assert_eq!(
        iso(|builder, exif| {
            builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[0]);
        }),
        None
    );
    assert_eq!(
        iso(|builder, exif| {
            builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[0]).long(
                exif,
                RECOMMENDED_EXPOSURE_INDEX,
                &[0],
            );
        }),
        None
    );
}

#[test]
fn a_known_iso_is_taken_over_the_other_tags() {
    assert_eq!(
        iso(|builder, exif| {
            builder
                .short(exif, PHOTOGRAPHIC_SENSITIVITY, &[64])
                .long(exif, RECOMMENDED_EXPOSURE_INDEX, &[100])
                .long(exif, ISO_SPEED, &[200]);
        }),
        Some(64)
    );
}

#[test]
fn an_iso_is_read_as_a_short_or_a_long_its_first_value() {
    assert_eq!(
        iso(|builder, exif| {
            builder.long(exif, PHOTOGRAPHIC_SENSITIVITY, &[64]);
        }),
        Some(64)
    );
    assert_eq!(
        iso(|builder, exif| {
            builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[200, 100]);
        }),
        Some(200)
    );
}

#[test]
fn an_iso_of_another_type_is_missing() {
    assert_eq!(
        iso(|builder, exif| {
            builder
                .rational(exif, PHOTOGRAPHIC_SENSITIVITY, &[(64, 1)])
                .long(exif, RECOMMENDED_EXPOSURE_INDEX, &[100]);
        }),
        Some(100)
    );
    assert_eq!(
        iso(|builder, exif| {
            builder.rational(exif, PHOTOGRAPHIC_SENSITIVITY, &[(64, 1)]);
        }),
        None
    );
    // A fallback of another type is missing too.
    assert_eq!(
        iso(|builder, exif| {
            builder
                .rational(exif, RECOMMENDED_EXPOSURE_INDEX, &[(100, 1)])
                .long(exif, ISO_SPEED, &[200]);
        }),
        Some(200)
    );
}

#[test]
fn an_iso_that_cannot_be_read_is_missing() {
    assert_eq!(
        iso(|builder, exif| {
            too_long_of(builder, exif, PHOTOGRAPHIC_SENSITIVITY, SHORT, 2);
            builder.long(exif, RECOMMENDED_EXPOSURE_INDEX, &[100]);
        }),
        Some(100)
    );
    assert_eq!(
        iso(|builder, exif| {
            too_long_of(builder, exif, PHOTOGRAPHIC_SENSITIVITY, SHORT, 2);
        }),
        None
    );
    assert_eq!(
        iso(|builder, exif| {
            builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[65535]);
            too_long_of(builder, exif, RECOMMENDED_EXPOSURE_INDEX, LONG, 4);
        }),
        Some(65535)
    );
}

#[test]
fn a_fraction_of_zero_is_none() {
    type Unset = fn(&mut Exposure);
    let unknown: [(u16, (u32, u32), Unset); 3] = [
        (EXPOSURE_TIME, (0, 1), |exposure| {
            exposure.exposure_time = None
        }),
        // These two as Sony's ILCE-7S with a manual lens records them,
        // on the public sample 1582.
        (F_NUMBER, (0, 10), |exposure| exposure.f_number = None),
        (FOCAL_LENGTH, (0, 10), |exposure| {
            exposure.focal_length = None
        }),
    ];
    for (tag, value, unset) in unknown {
        let mut expected = z9_exposure();
        unset(&mut expected);
        let metadata = z9_except(tag, |builder, _, exif| {
            builder.rational(exif, tag, &[value]);
        });
        assert_eq!(metadata, z9_expected_with(expected), "{tag:#06X}");
    }
}

#[test]
fn a_fraction_with_a_zero_denominator_is_none() {
    type Unset = fn(&mut Exposure);
    let unsigned: [(u16, Unset); 3] = [
        (EXPOSURE_TIME, |exposure| exposure.exposure_time = None),
        (F_NUMBER, |exposure| exposure.f_number = None),
        (FOCAL_LENGTH, |exposure| exposure.focal_length = None),
    ];
    for (tag, unset) in unsigned {
        let mut expected = z9_exposure();
        unset(&mut expected);
        for value in [(10, 0), (0, 0)] {
            let metadata = z9_except(tag, |builder, _, exif| {
                builder.rational(exif, tag, &[value]);
            });
            assert_eq!(metadata.exposure, expected, "{tag:#06X}: {value:?}");
        }
    }
    for value in [(-3, 0), (0, 0)] {
        let metadata = z9_except(EXPOSURE_BIAS_VALUE, |builder, _, exif| {
            builder.srational(exif, EXPOSURE_BIAS_VALUE, &[value]);
        });
        assert_eq!(
            metadata.exposure,
            Exposure {
                exposure_bias: None,
                ..z9_exposure()
            },
            "{value:?}"
        );
    }
}

#[test]
fn no_compensation_is_a_real_zero_kept_as_stored() {
    assert_eq!(
        z9_file().exposure.exposure_bias,
        Some(signed_fraction(0, 6))
    );
    let bias = exposure(|builder, exif| {
        builder.srational(exif, EXPOSURE_BIAS_VALUE, &[(0, 10)]);
    })
    .exposure_bias;
    assert_eq!(bias, Some(signed_fraction(0, 10)));
}

#[test]
fn a_negative_bias_is_kept_as_stored() {
    for value in [(-3, 10), (3, -10), (-2, 3)] {
        let bias = exposure(|builder, exif| {
            builder.srational(exif, EXPOSURE_BIAS_VALUE, &[value]);
        })
        .exposure_bias;
        assert_eq!(bias, Some(signed_fraction(value.0, value.1)), "{value:?}");
    }
}

#[test]
fn a_fraction_of_the_other_type_is_none() {
    let read = exposure(|builder, exif| {
        builder
            .srational(exif, EXPOSURE_TIME, &[(10, 3200)])
            .srational(exif, F_NUMBER, &[(900, 100)])
            .srational(exif, FOCAL_LENGTH, &[(180, 10)])
            .rational(exif, EXPOSURE_BIAS_VALUE, &[(0, 6)]);
    });
    assert_eq!(read, Exposure::default());
}

#[test]
fn the_subject_distance_is_read_as_exif_defines_it() {
    let distance = |value: (u32, u32)| {
        exposure(|builder, exif| {
            builder.rational(exif, SUBJECT_DISTANCE, &[value]);
        })
        .subject_distance
    };
    assert_eq!(
        distance((25, 10)),
        Some(SubjectDistance::Meters(fraction(25, 10)))
    );
    // A numerator of 0xFFFFFFFF is infinity, whatever the denominator.
    assert_eq!(distance((u32::MAX, 1)), Some(SubjectDistance::Infinity));
    assert_eq!(distance((u32::MAX, 0)), Some(SubjectDistance::Infinity));
    // A numerator of 0 is a distance not known, and a denominator of 0
    // no distance either.
    assert_eq!(distance((0, 1)), None);
    assert_eq!(distance((25, 0)), None);
    // Of another type than RATIONAL, or missing: none.
    let signed = exposure(|builder, exif| {
        builder.srational(exif, SUBJECT_DISTANCE, &[(25, 10)]);
    });
    assert_eq!(signed.subject_distance, None);
    assert_eq!(exposure(|_, _| {}).subject_distance, None);
}

#[test]
fn a_fraction_with_several_values_gives_its_first() {
    let read = exposure(|builder, exif| {
        builder
            .rational(exif, EXPOSURE_TIME, &[(1, 50), (1, 100)])
            .rational(exif, F_NUMBER, &[(56, 10), (80, 10)])
            .rational(exif, FOCAL_LENGTH, &[(180, 10), (500, 10)])
            .srational(exif, EXPOSURE_BIAS_VALUE, &[(-3, 10), (0, 6)])
            .rational(exif, SUBJECT_DISTANCE, &[(25, 10), (u32::MAX, 1)]);
    });
    assert_eq!(
        read,
        Exposure {
            iso: None,
            exposure_time: Some(fraction(1, 50)),
            f_number: Some(fraction(56, 10)),
            focal_length: Some(fraction(180, 10)),
            focal_length_in_35mm_film: None,
            exposure_bias: Some(signed_fraction(-3, 10)),
            subject_distance: Some(SubjectDistance::Meters(fraction(25, 10))),
        }
    );
}

#[test]
fn a_fraction_too_long_to_read_whole_gives_its_first() {
    // Each of the exposure's fractions with more values than the cap on
    // one value lets through, the first of them a real one: the first
    // is read alone, as the ISO's is, and the others are not read.
    let count = TOO_LONG.div_ceil(8);
    let too_long = |builder: &mut TiffBuilder, exif, tag, typ, first: [u32; 2]| {
        builder.blob_at(
            4096,
            &[first[0].to_le_bytes(), first[1].to_le_bytes()].concat(),
        );
        builder.raw(exif, tag, typ, count, RawValue::Offset(4096));
        builder.pad_to(4096 + u64::from(count) * 8);
    };
    let read = exposure(|builder, exif| too_long(builder, exif, EXPOSURE_TIME, RATIONAL, [1, 250]));
    assert_eq!(read.exposure_time, Some(fraction(1, 250)));
    let read = exposure(|builder, exif| too_long(builder, exif, F_NUMBER, RATIONAL, [28, 10]));
    assert_eq!(read.f_number, Some(fraction(28, 10)));
    let read = exposure(|builder, exif| too_long(builder, exif, FOCAL_LENGTH, RATIONAL, [500, 10]));
    assert_eq!(read.focal_length, Some(fraction(500, 10)));
    let minus_one_third = [(-1_i32).cast_unsigned(), 3];
    let read = exposure(|builder, exif| {
        too_long(
            builder,
            exif,
            EXPOSURE_BIAS_VALUE,
            SRATIONAL,
            minus_one_third,
        );
    });
    assert_eq!(read.exposure_bias, Some(signed_fraction(-1, 3)));
}

#[test]
fn a_fraction_whose_first_value_is_unknown_is_none_whatever_follows() {
    // Only the first value is the picture's.
    let read = exposure(|builder, exif| {
        builder.rational(exif, F_NUMBER, &[(0, 10), (56, 10)]);
    });
    assert_eq!(read.f_number, None);
}

#[test]
fn a_focal_length_in_35mm_film_of_zero_is_unknown() {
    // Sony's ILCE-7S with a manual lens, as on the public sample 1582.
    let metadata = z9_except(FOCAL_LENGTH_IN_35MM_FILM, |builder, _, exif| {
        builder.short(exif, FOCAL_LENGTH_IN_35MM_FILM, &[0]);
    });
    assert_eq!(
        metadata,
        z9_expected_with(Exposure {
            focal_length_in_35mm_film: None,
            ..z9_exposure()
        })
    );
}

#[test]
fn a_missing_focal_length_in_35mm_film_is_none() {
    // As on the D1H's, the D1X's and the Coolpix E5700's public samples.
    let metadata = z9_except(FOCAL_LENGTH_IN_35MM_FILM, |_, _, _| {});
    assert_eq!(
        metadata,
        z9_expected_with(Exposure {
            focal_length_in_35mm_film: None,
            ..z9_exposure()
        })
    );
}

#[test]
fn a_focal_length_in_35mm_film_of_another_type_than_short_is_none() {
    // Unlike the ISO, not even a LONG, which the standard does not allow
    // this tag.
    type Add = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Add); 3] = [
        ("LONG", |builder, exif| {
            builder.long(exif, FOCAL_LENGTH_IN_35MM_FILM, &[18]);
        }),
        ("RATIONAL", |builder, exif| {
            builder.rational(exif, FOCAL_LENGTH_IN_35MM_FILM, &[(18, 1)]);
        }),
        ("ASCII", |builder, exif| {
            builder.ascii(exif, FOCAL_LENGTH_IN_35MM_FILM, "18");
        }),
    ];
    for (case, add) in cases {
        let read = exposure(|builder, exif| {
            builder.rational(exif, FOCAL_LENGTH, &[(180, 10)]);
            add(builder, exif);
        });
        assert_eq!(read.focal_length_in_35mm_film, None, "{case}");
        // The other values of the Exif IFD are still read.
        assert_eq!(read.focal_length, Some(fraction(180, 10)), "{case}");
    }
}

#[test]
fn a_focal_length_in_35mm_film_of_other_than_one_value_is_none() {
    // The standard gives it one value: with several, even the first is
    // not trusted, and with none there is nothing to read.
    for values in [&[18, 50][..], &[18, 18, 18][..], &[][..]] {
        let read = exposure(|builder, exif| {
            builder.rational(exif, FOCAL_LENGTH, &[(180, 10)]);
            builder.short(exif, FOCAL_LENGTH_IN_35MM_FILM, values);
        });
        assert_eq!(read.focal_length_in_35mm_film, None, "{values:?}");
        // The other values of the Exif IFD are still read.
        assert_eq!(read.focal_length, Some(fraction(180, 10)), "{values:?}");
    }
}
