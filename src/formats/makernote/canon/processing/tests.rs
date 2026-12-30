// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{check_codes, record_of, written};
use super::super::{FILE_INFO, LIGHTING_OPT};
use super::*;
use crate::canon_builder::{long_record, record, signed};
use crate::error::ErrorKind;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{IfdId, Order, TiffBuilder};
use std::io::Cursor;

/// What the directory that `note` writes gives, with a FileInfo that holds `file_info`
/// at its places.
fn given(
    file_info: Option<&[(usize, u16)]>,
    note: impl FnOnce(&mut TiffBuilder, IfdId),
) -> CameraSettings {
    let (mut src, ifd) = written(note);
    let file_info = file_info.map(|numbers| record_of(&record(91, numbers)).unwrap());
    let settings = CameraSettings::default();
    processing(&mut src, &ifd, settings, file_info.as_ref()).unwrap()
}

/// What a LightingOpt of `count` numbers gives, with `numbers` at their places.
fn lighting(count: usize, numbers: &[(usize, u32)]) -> CameraSettings {
    given(None, |tiff, ifd| {
        tiff.long(ifd, LIGHTING_OPT, &long_record(count, numbers));
    })
}

#[test]
fn the_noise_reductions_are_named_by_their_codes() {
    check_codes(
        high_iso,
        &[
            (&[0], HighIsoNoiseReduction::Standard),
            (&[1], HighIsoNoiseReduction::Low),
            (&[2], HighIsoNoiseReduction::High),
            (&[3], HighIsoNoiseReduction::Off),
        ],
    );
    check_codes(
        long_exposure,
        &[
            (&[0], LongExposureNoiseReduction::Off),
            (&[1], LongExposureNoiseReduction::Auto),
            (&[2], LongExposureNoiseReduction::On),
        ],
    );
    check_codes(
        older_long_exposure,
        &[
            (&[1, 3], LongExposureNoiseReduction::On),
            (&[4], LongExposureNoiseReduction::Auto),
        ],
    );
}

#[test]
fn the_noise_reductions_are_lighting_opts() {
    let settings = lighting(14, &[(4, 2), (5, 1)]);
    let expected = CameraSettings::default()
        .with_high_iso_noise_reduction(HighIsoNoiseReduction::Low)
        .with_long_exposure_noise_reduction(LongExposureNoiseReduction::On);
    assert_eq!(settings, expected);
    // Many EOS bodies write three numbers alone.
    assert_eq!(lighting(3, &[]), CameraSettings::default());
}

#[test]
fn an_older_bodys_long_exposure_noise_reduction_is_file_infos() {
    let of = |code: u16, lighting: Option<u32>| {
        let settings = given(Some(&[(8, code)]), |tiff, ifd| {
            // A directory has at least one entry.
            tiff.short(ifd, FILE_INFO, &[2]);
            if let Some(code) = lighting {
                tiff.long(ifd, LIGHTING_OPT, &long_record(7, &[(4, code)]));
            }
        });
        settings.long_exposure_noise_reduction()
    };
    let (off, on) = (
        LongExposureNoiseReduction::Off,
        LongExposureNoiseReduction::On,
    );
    assert_eq!(of(3, None), Some(on));
    // 0 may say only that this picture was not reduced.
    assert_eq!(of(0, None), None);
    // A body that has the number in LightingOpt writes -1 in FileInfo.
    assert_eq!(of(signed(-1), None), None);
    assert_eq!(of(signed(-1), Some(0)), Some(off));
    // Where both have one, LightingOpt's counts, though it names nothing.
    assert_eq!(of(3, Some(0)), Some(off));
    assert_eq!(of(3, Some(7)), None);
}

#[test]
fn a_record_of_another_type_costs_its_own_values_alone() {
    let settings = given(Some(&[(8, 4)]), |tiff, ifd| {
        tiff.short(ifd, LIGHTING_OPT, &record(14, &[(4, 2), (5, 2)]))
            .short(ifd, FILE_INFO, &[2]);
    });
    let auto = LongExposureNoiseReduction::Auto;
    let expected = CameraSettings::default().with_long_exposure_noise_reduction(auto);
    assert_eq!(settings, expected);
}

#[test]
fn a_reader_that_fails_at_a_record_is_an_error() {
    // `tag` holds a record that is read here, far from the directory.
    let fails_at = |tag: u16| {
        let mut tiff = TiffBuilder::new(Order::Little);
        let ifd = tiff.ifd();
        tiff.unsorted(ifd)
            .undefined(ifd, 0x4001, &vec![0; usize::try_from(FAR).unwrap()])
            .long(ifd, tag, &long_record(4, &[]));
        let bytes = tiff.build().bytes;
        let (_, ifd) = super::super::testing::directory(bytes.clone());
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let given = processing(&mut src, &ifd, CameraSettings::default(), None);
        assert_eq!(given.unwrap_err().kind(), ErrorKind::Io, "{tag:#06x}");
    };
    fails_at(LIGHTING_OPT);
}
