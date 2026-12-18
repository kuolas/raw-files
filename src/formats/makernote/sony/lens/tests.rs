// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{COUNT, EXIF_TIME, focus_file, plain_9050};
use super::super::{LENS_TYPE, cipher};
use super::*;
use crate::formats::makernote::{Picture, Reader};
use crate::formats::standard_tags::Standard;
use crate::metadata::Metadata;
use crate::metadata::camera::Camera;
use crate::metadata::exposure::Exposure;
use crate::metadata::lens::Lens;
use crate::tiff_builder::Order;

/// An E-mount lens number, and the firmware 0x940C records beside it,
/// 2.01 as stored.
const LENS: u16 = 32_868;
const FIRMWARE: u16 = 0x0201;

/// [`plain_9050`]'s record for a body of layout a, or of b or c,
/// naming the lens `number` of the mount `mount` at bytes 261 and
/// 263, with the lens's format, 2, between them; enciphered.
fn lens_9050(layout_a: bool, mount: u8, number: u16) -> Vec<u8> {
    let (time_at, count_at) = if layout_a { (58, 50) } else { (70, 58) };
    let mut plain = plain_9050(time_at, count_at, COUNT);
    let [low, high] = number.to_le_bytes();
    plain[261..265].copy_from_slice(&[mount, 2, low, high]);
    cipher::encipher(&plain)
}

/// A 0x940C record of 64 bytes, all 0x11, but the lens `number` at
/// byte 9 and `firmware` at byte 20; enciphered.
fn record_940c(number: u16, firmware: u16) -> Vec<u8> {
    let mut plain = vec![0x11; 64];
    plain[9..11].copy_from_slice(&number.to_le_bytes());
    plain[20..22].copy_from_slice(&firmware.to_le_bytes());
    cipher::encipher(&plain)
}

/// A 0x9416 record of 128 bytes, all 0x11, but the lens's `mount` at
/// byte 74 and its `number` at 75; enciphered.
fn record_9416(mount: u8, number: u16) -> Vec<u8> {
    let mut plain = vec![0x11; 128];
    plain[74] = mount;
    plain[75..77].copy_from_slice(&number.to_le_bytes());
    cipher::encipher(&plain)
}

/// The lens that [`MakerNote::metadata`] gives for a little-endian
/// file of the body `model` whose Exif records [`EXIF_TIME`], whose
/// MakerNote holds `records`, each tag with its UNDEFINED bytes, and,
/// if any, `lens_type` as its 0xB027, read under `cipher`.
///
/// [`MakerNote::metadata`]: Reader::metadata
fn lens_of(
    model: &str,
    records: &[(u16, Vec<u8>)],
    lens_type: Option<u32>,
    cipher: Cipher,
) -> Lens {
    let (mut src, makernote) = focus_file(Order::Little, b"", |builder, ifd| {
        for (tag, bytes) in records {
            builder.undefined(ifd, *tag, bytes);
        }
        if let Some(number) = lens_type {
            builder.long(ifd, LENS_TYPE, &[number]);
        }
    });
    let standard = Standard {
        metadata: Metadata::default()
            .with_camera(Camera::default().with_recorded_model(model))
            .with_exposure(Exposure::default().with_exposure_time(EXIF_TIME)),
        ..Standard::default()
    };
    makernote
        .metadata(&mut src, standard, Picture::Raw, cipher)
        .unwrap()
        .lens()
        .clone()
}

/// The identifier and the firmware of [`lens_of`]'s lens, under Sony's
/// cipher.
fn identity_of(
    model: &str,
    records: &[(u16, Vec<u8>)],
    lens_type: Option<u32>,
) -> (Option<LensIdentifier>, Option<FirmwareVersion>) {
    let lens = lens_of(model, records, lens_type, Cipher::Sony);
    (lens.identifier, lens.firmware())
}

/// An E-mount lens of number [`LENS`] and firmware 2.01.
const E_LENS: (Option<LensIdentifier>, Option<FirmwareVersion>) = (
    Some(LensIdentifier::SonyE(LENS)),
    Some(FirmwareVersion { major: 2, minor: 1 }),
);

#[test]
fn an_e_mount_lens_is_read_where_0x9050_agrees_with_0x940c() {
    // Layout a and layout b as documented; the lens type an E-mount
    // body records beside it changes nothing.
    for (model, layout_a) in [("ILCE-7M2", true), ("ILCE-9", false)] {
        let records = [
            (0x9050, lens_9050(layout_a, 2, LENS)),
            (0x940C, record_940c(LENS, FIRMWARE)),
        ];
        assert_eq!(identity_of(model, &records, Some(65535)), E_LENS, "{model}");
    }
}

#[test]
fn an_e_mount_lens_is_read_where_0x9416_agrees_with_0x940c() {
    // A body of layout c, one documented as a that passes b or c, one
    // of layout d, and one with no checked layout of 0x9050.
    for model in ["ILCE-1", "ILCE-7M4", "ILCE-6700", "ILCE-9M3"] {
        let records = [
            (0x940C, record_940c(LENS, FIRMWARE)),
            (0x9416, record_9416(2, LENS)),
        ];
        assert_eq!(identity_of(model, &records, None), E_LENS, "{model}");
    }
}

#[test]
fn a_lens_number_no_second_record_confirms_gives_none() {
    let records_of = |second: Vec<(u16, Vec<u8>)>| {
        let mut records = vec![(0x940C, record_940c(LENS, FIRMWARE))];
        records.extend(second);
        records
    };
    for (model, second) in [
        // 0x940C alone.
        ("ILCE-9", vec![]),
        // 0x9050 or 0x9416 naming another lens.
        ("ILCE-9", vec![(0x9050, lens_9050(false, 2, LENS + 1))]),
        ("ILCE-7M4", vec![(0x9416, record_9416(2, LENS + 1))]),
        // The same number for an A-mount lens.
        ("ILCE-9", vec![(0x9050, lens_9050(false, 1, LENS))]),
        ("ILCE-7M4", vec![(0x9416, record_9416(1, LENS))]),
        // Layout c, and a body documented as a that passes b or c,
        // hold no lens in 0x9050, whatever bytes 261 to 264 hold.
        ("ILCE-1", vec![(0x9050, lens_9050(false, 2, LENS))]),
        ("ILCE-7M4", vec![(0x9050, lens_9050(false, 2, LENS))]),
        // A body with no checked layout.
        ("ILCE-9M3", vec![(0x9050, lens_9050(false, 2, LENS))]),
    ] {
        assert_eq!(
            identity_of(model, &records_of(second.clone()), Some(65535)),
            (None, None),
            "{model}, {:?}",
            second.iter().map(|(tag, _)| tag).collect::<Vec<_>>()
        );
    }
}

#[test]
fn a_lens_number_of_0_gives_none() {
    // As behind a manual lens: every record holds 0.
    let records = [
        (0x9050, lens_9050(true, 2, 0)),
        (0x940C, record_940c(0, 0)),
        (0x9416, record_9416(2, 0)),
    ];
    assert_eq!(identity_of("ILCE-7M2", &records, Some(65535)), (None, None));
}

#[test]
fn a_0x9050_that_does_not_check_confirms_no_lens() {
    let mut plain = plain_9050(58, 50, COUNT);
    let [low, high] = LENS.to_le_bytes();
    plain[261..265].copy_from_slice(&[2, 2, low, high]);
    plain[58..60].copy_from_slice(&[0x00, 0x10]);
    let records = [
        (0x9050, cipher::encipher(&plain)),
        (0x940C, record_940c(LENS, FIRMWARE)),
    ];
    assert_eq!(identity_of("ILCE-7M2", &records, None), (None, None));
}

#[test]
fn a_firmware_of_0_gives_the_lens_alone() {
    let records = [
        (0x9050, lens_9050(true, 2, LENS)),
        (0x940C, record_940c(LENS, 0)),
    ];
    assert_eq!(
        identity_of("ILCE-7M2", &records, None),
        (Some(LensIdentifier::SonyE(LENS)), None)
    );
}

#[test]
fn a_lens_type_other_than_65535_is_an_a_mount_lens() {
    // An A-mount lens on an A-mount body, and on an E-mount body
    // behind an adapter, where 0x9050 says A-mount; 0 is a number too.
    let a_mount = [(0x9050, lens_9050(true, 1, 0))];
    for (model, records) in [
        ("SLT-A99V", &a_mount[..]),
        ("ILCE-7M2", &a_mount[..]),
        ("DSLR-A700", &[][..]),
    ] {
        for number in [45, 0, 0xEF00] {
            assert_eq!(
                identity_of(model, records, Some(number)),
                (Some(LensIdentifier::SonyA(number)), None),
                "{model}, {number}"
            );
        }
    }
    assert_eq!(identity_of("DSLR-A700", &[], Some(65535)), (None, None));
    let unrelated = [(0x940C, record_940c(0, 0))];
    assert_eq!(identity_of("DSLR-A700", &unrelated, None), (None, None));
}

#[test]
fn an_e_mount_lens_is_taken_before_a_lens_type() {
    let records = [
        (0x9050, lens_9050(true, 2, LENS)),
        (0x940C, record_940c(LENS, FIRMWARE)),
    ];
    assert_eq!(identity_of("ILCE-7M2", &records, Some(45)), E_LENS);
}

#[test]
fn under_no_cipher_only_the_plain_lens_type_is_read() {
    let records = [
        (0x9050, lens_9050(true, 2, LENS)),
        (0x940C, record_940c(LENS, FIRMWARE)),
    ];
    let lens = lens_of("ILCE-7M2", &records, Some(45), Cipher::None);
    assert_eq!(lens.identifier, Some(LensIdentifier::SonyA(45)));
    assert_eq!(lens.firmware(), None);
}

#[test]
fn a_record_too_short_for_a_field_gives_none_of_it() {
    // 0x940C ending before its firmware's high byte gives the lens
    // alone, and before its number's, nothing; 0x9416 ending before its
    // number's high byte confirms nothing.
    let lens_940c = |len: usize| {
        let records = [
            (0x9050, lens_9050(true, 2, LENS)),
            (0x940C, record_940c(LENS, FIRMWARE)[..len].to_vec()),
        ];
        identity_of("ILCE-7M2", &records, None)
    };
    assert_eq!(lens_940c(22), E_LENS);
    assert_eq!(lens_940c(21), (Some(LensIdentifier::SonyE(LENS)), None));
    assert_eq!(lens_940c(11), (Some(LensIdentifier::SonyE(LENS)), None));
    assert_eq!(lens_940c(10), (None, None));
    let records = [
        (0x940C, record_940c(LENS, FIRMWARE)),
        (0x9416, record_9416(2, LENS)[..76].to_vec()),
    ];
    assert_eq!(identity_of("ILCE-7M4", &records, None), (None, None));
}
