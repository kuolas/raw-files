// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::read;
use super::super::testing::{
    LensValues, Z9_LENS_SPECIFICATION, padded_lens_model, read_bytes, z9_bytes_except, z9_except,
    z9_expected, z9_expected_with_lens, z9_lens_with,
};
use super::*;
use crate::containers::tiff::tags::*;
use crate::containers::tiff::{Block, walk};
use crate::error::ErrorKind;
use crate::formats::testing;
use crate::limits::Limits;
use crate::testing::{FAR, FailsFar, fraction};
use crate::tiff_builder::{IfdId, RATIONAL, RawValue, TiffBuilder};
use std::io::Cursor;

/// The lens read from a file whose Exif IFD holds only what `build`
/// adds, given the builder and the Exif IFD's ID.
fn lens(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> Lens {
    let (mut src, tree) = testing::file(|builder, ifd| {
        let exif = builder.ifd();
        builder.exif(ifd, exif);
        build(builder, exif);
    });
    read(&mut src, &tree).unwrap().metadata.lens
}

#[test]
fn a_failure_of_the_reader_reading_the_lens_range_is_the_readers_error() {
    // The lens's text values are covered with the others, by
    // `a_failure_of_the_reader_is_the_readers_error`; its range, stored
    // far away, is read here.
    let far = u32::try_from(2 * FAR).unwrap();
    let value: Vec<u8> = Z9_LENS_SPECIFICATION
        .iter()
        .flat_map(|&(n, d)| [n.to_le_bytes(), d.to_le_bytes()])
        .flatten()
        .collect();
    let bytes = z9_bytes_except(LENS_SPECIFICATION, |builder, _, exif| {
        builder.blob_at(2 * FAR, &value);
        builder.raw(exif, LENS_SPECIFICATION, RATIONAL, 4, RawValue::Offset(far));
    });
    // The file is sound, for a reader that does not fail.
    assert_eq!(read_bytes(bytes.clone()), z9_expected());

    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let file_block = Block::file(src.len());
    let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
    let err = read(&mut src, &tree).expect_err("the read fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
}

#[test]
fn a_lens_make_of_nul_bytes_is_none() {
    // As the D780 writes it for an adapted F-mount lens (sample 3827):
    // six NULs, the builder adding the last.
    let metadata = z9_except(LENS_MAKE, |builder, _, exif| {
        builder.ascii(exif, LENS_MAKE, "\0\0\0\0\0");
    });
    assert_eq!(
        metadata,
        z9_expected_with_lens(z9_lens_with(|lens| lens.recorded_make = None))
    );
}

#[test]
fn the_d780s_adapted_lens_gives_its_model_and_range_only() {
    // The lens tags of the public D780 sample 3827: a LensMake and a
    // LensSerialNumber of NULs only, a padded LensModel and a range.
    let read = lens(|builder, exif| {
        builder
            .ascii(exif, LENS_MAKE, "\0\0\0\0\0")
            .ascii(exif, LENS_MODEL, &padded_lens_model("VR 24-120mm f/4G"))
            .ascii(exif, LENS_SERIAL_NUMBER, &"\0".repeat(10))
            .rational(
                exif,
                LENS_SPECIFICATION,
                &[(240, 10), (1200, 10), (400, 100), (400, 100)],
            );
    });
    let expected = LensValues {
        recorded_model: Some("VR 24-120mm f/4G".to_owned()),
        range: [
            Some(fraction(240, 10)),
            Some(fraction(1200, 10)),
            Some(fraction(400, 100)),
            Some(fraction(400, 100)),
        ],
        ..LensValues::none()
    };
    assert_eq!(read, expected.lens());
}

#[test]
fn a_lens_model_of_dashes_only_names_no_lens() {
    // Sony's manual lens, as on the public ILCE-7S sample 1582.
    let metadata = z9_except(LENS_MODEL, |builder, _, exif| {
        builder.ascii(exif, LENS_MODEL, "----");
    });
    assert_eq!(
        metadata,
        z9_expected_with_lens(z9_lens_with(|lens| lens.recorded_model = None))
    );
    // With no other lens tag, as on that sample, the lens has no value.
    for model in ["----", "-", " -- "] {
        let read = lens(|builder, exif| {
            builder.ascii(exif, LENS_MODEL, model);
        });
        assert_eq!(read, Lens::default(), "{model:?}");
    }
}

#[test]
fn dashes_among_other_characters_are_kept() {
    for model in ["FE 24-70mm F2.8 GM", "-A-", "--x"] {
        let read = lens(|builder, exif| {
            builder.ascii(exif, LENS_MODEL, model);
        });
        assert_eq!(read.recorded_model(), Some(model), "{model:?}");
    }
}

#[test]
fn only_the_lens_model_is_refused_for_dashes() {
    let read = lens(|builder, exif| {
        builder
            .ascii(exif, LENS_MAKE, "----")
            .ascii(exif, LENS_SERIAL_NUMBER, "--");
    });
    let expected = LensValues {
        recorded_make: Some("----".to_owned()),
        serial_number: Some("--".to_owned()),
        ..LensValues::none()
    };
    assert_eq!(read, expected.lens());
}

#[test]
fn a_lens_specification_of_other_than_four_values_is_ignored_whole() {
    for values in [
        &[(140, 10), (300, 10), (400, 100)][..],
        &[(140, 10), (300, 10), (400, 100), (400, 100), (400, 100)][..],
        &[][..],
    ] {
        let metadata = z9_except(LENS_SPECIFICATION, |builder, _, exif| {
            builder.rational(exif, LENS_SPECIFICATION, values);
        });
        assert_eq!(
            metadata,
            z9_expected_with_lens(z9_lens_with(|lens| lens.range = [None; 4])),
            "{} values",
            values.len()
        );
    }
    // With no other lens tag the lens has no value.
    let read = lens(|builder, exif| {
        builder.rational(
            exif,
            LENS_SPECIFICATION,
            &[(140, 10), (300, 10), (400, 100)],
        );
    });
    assert_eq!(read, Lens::default());
}

#[test]
fn a_prime_lens_has_the_same_range_at_both_ends() {
    let read = lens(|builder, exif| {
        builder.rational(
            exif,
            LENS_SPECIFICATION,
            &[(550, 10), (550, 10), (18, 10), (18, 10)],
        );
    });
    let expected = LensValues {
        range: [
            Some(fraction(550, 10)),
            Some(fraction(550, 10)),
            Some(fraction(18, 10)),
            Some(fraction(18, 10)),
        ],
        ..LensValues::none()
    };
    assert_eq!(read, expected.lens());
}

#[test]
fn an_unknown_value_of_the_range_is_none_and_costs_no_other() {
    // Unknown apertures, as Exif writes them: 0/0.
    let metadata = z9_except(LENS_SPECIFICATION, |builder, _, exif| {
        builder.rational(
            exif,
            LENS_SPECIFICATION,
            &[(140, 10), (300, 10), (0, 0), (0, 0)],
        );
    });
    assert_eq!(
        metadata,
        z9_expected_with_lens(z9_lens_with(|lens| lens.range[2..].fill(None)))
    );
    // A zero numerator, or a zero denominator, in any one place.
    for place in 0..4 {
        for zero in [(0, 10), (10, 0)] {
            let mut values = Z9_LENS_SPECIFICATION;
            values[place] = zero;
            let metadata = z9_except(LENS_SPECIFICATION, |builder, _, exif| {
                builder.rational(exif, LENS_SPECIFICATION, &values);
            });
            assert_eq!(
                metadata,
                z9_expected_with_lens(z9_lens_with(|lens| lens.range[place] = None)),
                "{place}: {zero:?}"
            );
        }
    }
}

#[test]
fn a_lens_specification_of_type_srational_is_ignored() {
    let metadata = z9_except(LENS_SPECIFICATION, |builder, _, exif| {
        builder.srational(
            exif,
            LENS_SPECIFICATION,
            &[(140, 10), (300, 10), (400, 100), (400, 100)],
        );
    });
    assert_eq!(
        metadata,
        z9_expected_with_lens(z9_lens_with(|lens| lens.range = [None; 4]))
    );
}

#[test]
fn a_lens_with_only_a_serial_number_keeps_it() {
    let read = lens(|builder, exif| {
        builder.ascii(exif, LENS_SERIAL_NUMBER, "12345678  ");
    });
    let expected = LensValues {
        serial_number: Some("12345678".to_owned()),
        ..LensValues::none()
    };
    assert_eq!(read, expected.lens());
}

#[test]
fn an_exif_ifd_without_lens_tags_gives_an_empty_lens() {
    // An IFD without entries is damage and not read at all, so the Exif
    // IFD holds a tag other than the lens's.
    let read = lens(|builder, exif| {
        builder.ascii(exif, DATE_TIME_ORIGINAL, "2022:02:05 13:46:41");
    });
    assert_eq!(read, Lens::default());
}
