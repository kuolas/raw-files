// SPDX-License-Identifier: GPL-3.0-or-later

//! The opcode lists of a DNG, read by `CameraFile::read_raw_image` from tiny files
//! built in code ([`support::raw_dng`]): each stage's list on every kind of
//! image, and what a damaged one gives.
//!
//! No public file has a list that ends inside an opcode, or one longer than the
//! default cap. So these are checked here alone.

mod support;

use raw_files::{
    CameraFile, Limits, Opcode, OpcodeKind, OpcodeList, OpcodeStage, Options, RawImage,
};
use support::raw_dng::{Cut, RawDng, opcode_list};
use support::tiff_builder::{IfdId, ORDERS, Order, RawValue, TiffBuilder};

const OPCODE_LIST1: u16 = 0xC740;
const OPCODE_LIST2: u16 = 0xC741;
const OPCODE_LIST3: u16 = 0xC74E;
const WHITE_LEVEL: u16 = 0xC61D;

/// Each list's tag with its stage.
const LISTS: [(u16, OpcodeStage); 3] = [
    (OPCODE_LIST1, OpcodeStage::Stored),
    (OPCODE_LIST2, OpcodeStage::Linearized),
    (OPCODE_LIST3, OpcodeStage::Demosaiced),
];

/// A DNG of 6 by 4 samples of 16 bits, in one strip.
fn dng(order: Order) -> RawDng {
    let samples: Vec<u16> = (1..=24).collect();
    RawDng::uncompressed(order, &samples, 6, Cut::Strips(4), 16, 0)
}

/// A list of two opcodes, the first of number `id`.
fn opcodes(id: u32) -> Vec<Opcode> {
    vec![
        Opcode::new(id, [1, 3, 0, 0], vec![1, 2, 3, 4, 5]).with_flags(1),
        Opcode::new(9, [1, 4, 0, 0], vec![6; 40]).with_flags(2),
    ]
}

/// The bytes of [`opcodes`] as a file stores them: 4 of the count, 21 of the first
/// opcode and 56 of the second.
fn stored(id: u32) -> Vec<u8> {
    opcode_list(&opcodes(id))
}

fn list_of(image: &RawImage, stage: OpcodeStage) -> Option<OpcodeList> {
    match image {
        RawImage::Mosaic(mosaic) => mosaic.opcode_list(stage),
        RawImage::LinearRaw(image) => image.opcode_list(stage),
        RawImage::Monochrome(image) => image.opcode_list(stage),
        other => panic!("a kind no DNG gives: {other:?}"),
    }
    .cloned()
}

fn image_of(bytes: &[u8]) -> RawImage {
    let file = CameraFile::from_bytes(bytes).unwrap();
    file.read_raw_image().unwrap().unwrap()
}

/// The first list of the file with the tags that `add` adds, which must decode
/// all the same.
fn first_list(add: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<OpcodeList> {
    let image = image_of(&dng(Order::Little).build_with(|builder, ifd| {
        builder.short(ifd, WHITE_LEVEL, &[4000]);
        add(builder, ifd);
    }));
    let RawImage::Mosaic(mosaic) = &image else {
        panic!("no mosaic: {image:?}");
    };
    assert_eq!(mosaic.recorded_white_level(), Some(4000.0));
    list_of(&image, OpcodeStage::Stored)
}

#[test]
fn every_kind_of_image_gives_the_list_of_each_stage() {
    for order in ORDERS {
        for dng in [dng(order), dng(order).linear(3), dng(order).linear(1)] {
            assert_eq!(
                LISTS.map(|(_, stage)| list_of(&image_of(&dng.build()), stage)),
                [None, None, None]
            );
            let image = image_of(&dng.build_with(|builder, ifd| {
                for (id, (tag, _)) in (1..).zip(LISTS) {
                    builder.undefined(ifd, tag, &stored(id));
                }
            }));
            for (id, (_, stage)) in (1..).zip(LISTS) {
                let list = list_of(&image, stage).unwrap();
                // Big-endian in a file of either byte order.
                assert_eq!(list.opcodes(), opcodes(id), "{order:?}, {stage:?}");
                assert_eq!(list.missing_opcodes(), 0);
            }
        }
    }
}

#[test]
fn a_later_raw_frame_gives_its_own_list() {
    let first = dng(Order::Little);
    let bytes = first.build_with(|builder, ifd| {
        builder.undefined(ifd, OPCODE_LIST1, &stored(1));
        // A second directory of the same strip.
        let second = builder.ifd();
        builder
            .next(ifd, Some(second))
            .long(second, 0x00FE, &[0])
            .long(second, 0x0100, &[6])
            .long(second, 0x0101, &[4])
            .short(second, 0x0102, &[16])
            .short(second, 0x0103, &[1])
            .short(second, 0x0106, &[34892])
            .long(
                second,
                0x0111,
                &[u32::try_from(first.offset_of(0)).unwrap()],
            )
            .short(second, 0x0115, &[1])
            .long(second, 0x0116, &[4])
            .long(second, 0x0117, &[48])
            .undefined(second, OPCODE_LIST1, &stored(2));
    });
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let ids: Vec<u32> = file
        .raw_frames()
        .iter()
        .map(|frame| {
            let image = file.read_raw_frame(frame).unwrap();
            let list = list_of(&image, OpcodeStage::Stored).unwrap();
            list.opcodes()[0].id()
        })
        .collect();
    assert_eq!(ids, [1, 2]);
}

#[test]
fn a_list_may_be_bytes_or_undefined_and_nothing_else() {
    let whole = Some(OpcodeList::new(opcodes(1)));
    let list = first_list(|builder, ifd| {
        builder.byte(ifd, OPCODE_LIST1, &stored(1));
    });
    assert_eq!(list, whole);
    // A count of no opcode, in every other type of which four bytes hold a value:
    // ASCII, SHORT, LONG, SBYTE, SSHORT, SLONG, FLOAT and IFD.
    for (field_type, count) in [
        (2, 4),
        (3, 2),
        (4, 1),
        (6, 4),
        (8, 2),
        (9, 1),
        (11, 1),
        (13, 1),
    ] {
        let list = first_list(|builder, ifd| {
            builder.raw(
                ifd,
                OPCODE_LIST1,
                field_type,
                count,
                RawValue::Inline([0; 4]),
            );
        });
        assert_eq!(list, None, "type {field_type}");
    }
}

#[test]
fn an_empty_list_is_a_list_and_a_tag_too_short_for_a_count_is_none() {
    let list = |bytes: &[u8]| {
        first_list(|builder, ifd| {
            builder.undefined(ifd, OPCODE_LIST1, bytes);
        })
    };
    assert_eq!(list(&[0; 4]), Some(OpcodeList::default()));
    assert_eq!(list(&[0; 3]), None);
    // As in a public file.
    assert_eq!(list(&[]), None);
}

#[test]
fn a_list_past_the_end_of_the_file_is_none() {
    let list = first_list(|builder, ifd| {
        builder.raw(ifd, OPCODE_LIST1, 7, 100, RawValue::Offset(0xFFFF_0000));
    });
    assert_eq!(list, None);
}

#[test]
fn a_list_cut_short_says_how_many_opcodes_are_missing() {
    let bytes = stored(1);
    let list = first_list(|builder, ifd| {
        builder.undefined(ifd, OPCODE_LIST1, &bytes[..bytes.len() - 1]);
    });
    let expected = OpcodeList::new(opcodes(1)[..1].to_vec()).with_missing_opcodes(1);
    assert_eq!(list, Some(expected));
}

#[test]
fn a_list_longer_than_the_cap_says_how_many_opcodes_are_missing() {
    let bytes = dng(Order::Little).build_with(|builder, ifd| {
        builder.undefined(ifd, OPCODE_LIST1, &stored(1));
    });
    let whole = stored(1).len() as u64;
    // Just enough, one byte too few, and too few for the first opcode or for the
    // count.
    for (cap, given) in [
        (whole, Some(2)),
        (whole - 1, Some(1)),
        (24, Some(0)),
        (3, None),
    ] {
        let limits = Limits::default().with_max_value_bytes(cap);
        let file = Options::new()
            .with_limits(limits)
            .from_bytes(&bytes)
            .unwrap();
        let image = file.read_raw_image().unwrap().unwrap();
        let list = list_of(&image, OpcodeStage::Stored);
        let expected = given.map(|given: usize| {
            let missing = 2 - u32::try_from(given).unwrap();
            OpcodeList::new(opcodes(1)[..given].to_vec()).with_missing_opcodes(missing)
        });
        assert_eq!(list, expected, "a cap of {cap} bytes");
    }
}

#[test]
fn the_lists_change_no_sample_and_no_level() {
    let plain = dng(Order::Little);
    // One that marks every sample of 5 as bad, and no reader may leave out.
    let constant = Opcode::new(
        OpcodeKind::FixBadPixelsConstant.to_id(),
        [1, 3, 0, 0],
        vec![0, 0, 0, 5, 0, 0, 0, 0],
    );
    let with_list = plain.build_with(|builder, ifd| {
        builder.undefined(ifd, OPCODE_LIST1, &opcode_list(&[constant]));
    });
    let (RawImage::Mosaic(mut plain), RawImage::Mosaic(asked)) =
        (image_of(&plain.build()), image_of(&with_list))
    else {
        panic!("no mosaics");
    };
    let stage = OpcodeStage::Stored;
    plain.set_opcode_list(stage, asked.opcode_list(stage).unwrap().clone());
    assert_eq!(plain, asked);
    assert!(asked.samples().as_u16().unwrap().contains(&5));
}
