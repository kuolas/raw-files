// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::settings::recorded_focus_mode;
use super::super::testing::{
    AREA_7M4, CENTER_7M4, FRAME_7M4, Tags, expected, far_file_with, focus_7m4, focus_file,
    frame_size, location_of, makernote_at, read_file, sony, tags_7m4, tags_7m4_with,
};
use super::super::{FOCUS_FRAME_SIZE, FOCUS_LOCATION, FOCUS_LOCATION2, FOCUS_MODE, read};
use super::*;
use crate::containers::tiff::tags::MAKER_NOTE;
use crate::containers::tiff::{Block, walk};
use crate::error::ErrorKind;
use crate::limits::Limits;
use crate::metadata::camera_settings::focusing::FocusMode;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{IfdId, ORDERS, Order, TiffBuilder, UNDEFINED};
use std::io::Cursor;

/// Whether `makernote` records manual focus, as the reader's
/// [`metadata`](super::super::metadata) tells it from the focus mode it
/// reads.
fn manual(makernote: &MakerNote) -> bool {
    recorded_focus_mode(makernote) == Some(FocusMode::Manual)
}

/// What [`focus`] gives for a Sony file in byte order `order` whose
/// headerless MakerNote holds what `tags` adds to its IFD.
fn focus_of(order: Order, tags: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<Focus> {
    let (mut src, makernote) = focus_file(order, b"", tags);
    focus(&mut src, &makernote, manual(&makernote)).unwrap()
}

#[test]
fn the_7m4s_tags_give_its_focus_point() {
    // Headerless, as on the ILCE-7M4, and after the A100's header, as
    // no body with FocusLocation writes it.
    for order in ORDERS {
        for prefix in [&b""[..], b"SONY DSC \0\0\0"] {
            let (mut src, makernote) = focus_file(order, prefix, |builder, ifd| {
                tags_7m4(builder, ifd, order);
            });
            let found = focus(&mut src, &makernote, manual(&makernote)).unwrap();
            let found = found.unwrap_or_else(|| panic!("{order:?}, {prefix:?}"));
            let label = format!("{order:?}, {prefix:?}");
            let size = |width, height| Size { width, height };
            assert_eq!(found.frame(), size(7008, 4672), "{label}");
            assert_eq!(found.center(), Point { x: 3832, y: 2102 }, "{label}");
            assert_eq!(found.size(), Some(size(350, 351)), "{label}");
            assert_eq!(found.in_focus(), None, "{label}");
        }
    }
}

/// Where the tests of a TIFF structure inside a larger file place its
/// header, as a JPEG file holds the structure of its Exif segment.
const POS: u64 = 1000;

#[test]
fn a_makernote_inside_a_file_counts_from_its_structures_header() {
    // The Sony file's structure at POS in a larger file, walked with its
    // header as the base and its bytes as the bounds. Counted from the
    // start of the file, the offsets of the values stored out of line,
    // FocusLocation's among them, would lie before the block.
    for order in ORDERS {
        for prefix in [&b""[..], b"SONY DSC \0\0\0"] {
            let (mut builder, _, exif) = sony(order);
            let ifd = builder.ifd();
            builder.prefix(ifd, prefix);
            tags_7m4(&mut builder, ifd, order);
            builder.undefined_ifd(exif, MAKER_NOTE, ifd);
            let built = builder.build();
            let mut bytes = vec![0; usize::try_from(POS).unwrap()];
            bytes.extend_from_slice(&built.bytes);

            let mut src = Source::new(Cursor::new(bytes)).unwrap();
            let block = Block::new(POS, POS..src.len());
            let tree = walk(&mut src, &block, &Limits::default()).unwrap();
            let makernote = read(&mut src, &tree, &Limits::default())
                .unwrap()
                .unwrap_or_else(|| panic!("a MakerNote ({order:?}, {prefix:?})"));
            let label = format!("{order:?}, {prefix:?}");
            let found = &makernote.ifd;
            assert_eq!(found.offset(), POS + built.ifd_offset(ifd), "{label}");
            assert_eq!(found.block().base(), POS, "{label}");
            let range = built.ifd_block(ifd);
            assert_eq!(
                found.block().bounds(),
                &(POS + range.start..POS + range.end),
                "{label}"
            );
            assert_eq!(found.invalid_entries(), 0, "{label}");
            let focus = focus(&mut src, &makernote, manual(&makernote)).unwrap();
            assert_eq!(focus, Some(focus_7m4()), "{label}");
        }
    }
}

#[test]
fn focus_mode_0_gives_none() {
    // As the ILCE-9M3 writes a manual-focus shot: the frame's exact
    // center and an area of zeros (public sample 7361).
    for order in ORDERS {
        let manual = focus_of(order, |builder, ifd| {
            builder
                .byte(ifd, FOCUS_MODE, &[0])
                .short(
                    ifd,
                    FOCUS_LOCATION,
                    &location_of([6000, 4000], [3000, 2000]),
                )
                .undefined(ifd, FOCUS_FRAME_SIZE, &[0; 6]);
        });
        assert_eq!(manual, None, "{order:?}");
        // With the ILCE-7M4's location and area too.
        let manual = focus_of(order, |builder, ifd| {
            tags_7m4_with(builder, ifd, order, Some(0), AREA_7M4);
        });
        assert_eq!(manual, None, "{order:?}");
    }
}

#[test]
fn every_other_focus_mode_or_none_keeps_the_point() {
    // AF-S, AF-C, AF-A, DMF and AF-D, and values no mode has.
    for order in ORDERS {
        for mode in [2, 3, 4, 6, 7, 1, 5, 255] {
            let found = focus_of(order, |builder, ifd| {
                tags_7m4_with(builder, ifd, order, Some(mode), AREA_7M4);
            });
            assert_eq!(found, Some(focus_7m4()), "{order:?}, {mode}");
        }
        let found = focus_of(order, |builder, ifd| {
            tags_7m4_with(builder, ifd, order, None, AREA_7M4);
        });
        assert_eq!(found, Some(focus_7m4()), "{order:?}, no FocusMode");
    }
}

#[test]
fn a_focus_mode_of_another_shape_is_not_read() {
    // A 0 that is not one BYTE says nothing of manual focus: a SHORT,
    // two BYTEs, and one UNDEFINED byte.
    for order in ORDERS {
        for (what, mode) in [
            (
                "a SHORT",
                &(|builder: &mut TiffBuilder, ifd| {
                    builder.short(ifd, FOCUS_MODE, &[0]);
                }) as Tags,
            ),
            ("two BYTEs", &|builder, ifd| {
                builder.byte(ifd, FOCUS_MODE, &[0, 0]);
            }),
            ("UNDEFINED", &|builder, ifd| {
                builder.undefined(ifd, FOCUS_MODE, &[0]);
            }),
        ] {
            let found = focus_of(order, |builder, ifd| {
                tags_7m4_with(builder, ifd, order, None, AREA_7M4);
                mode(builder, ifd);
            });
            assert_eq!(found, Some(focus_7m4()), "{order:?}, {what}");
        }
    }
}

#[test]
fn a_focus_location_of_another_shape_gives_none() {
    // Three values, five, and four LONGs, with no FocusLocation2.
    for order in ORDERS {
        let [width, height, x, y] = location_of(FRAME_7M4, CENTER_7M4);
        for (what, location) in [
            (
                "three SHORTs",
                &(|builder: &mut TiffBuilder, ifd| {
                    builder.short(ifd, FOCUS_LOCATION, &[width, height, x]);
                }) as Tags,
            ),
            ("five SHORTs", &|builder, ifd| {
                builder.short(ifd, FOCUS_LOCATION, &[width, height, x, y, 0]);
            }),
            ("four LONGs", &|builder, ifd| {
                let longs = [width, height, x, y].map(u32::from);
                builder.long(ifd, FOCUS_LOCATION, &longs);
            }),
        ] {
            let found = focus_of(order, |builder, ifd| {
                builder.byte(ifd, FOCUS_MODE, &[3]);
                location(builder, ifd);
            });
            assert_eq!(found, None, "{order:?}, {what}");
        }
    }
}

#[test]
fn without_focus_location_focus_location2_gives_the_point() {
    for order in ORDERS {
        let found = focus_of(order, |builder, ifd| {
            builder
                .byte(ifd, FOCUS_MODE, &[3])
                .short(ifd, FOCUS_LOCATION2, &location_of(FRAME_7M4, CENTER_7M4))
                .undefined(ifd, FOCUS_FRAME_SIZE, &frame_size(order, AREA_7M4, 257));
        });
        assert_eq!(found, Some(focus_7m4()), "{order:?}");
    }
}

#[test]
fn focus_location_wins_over_focus_location2() {
    for order in ORDERS {
        let found = focus_of(order, |builder, ifd| {
            tags_7m4(builder, ifd, order);
            builder.short(ifd, FOCUS_LOCATION2, &location_of(FRAME_7M4, [3504, 2336]));
        });
        assert_eq!(found, Some(focus_7m4()), "{order:?}");
    }
}

#[test]
fn a_focus_location_that_cannot_be_used_does_not_give_way_to_focus_location2() {
    // FocusLocation of the right shape but with a zero frame is the
    // location, refused as a whole: a sound FocusLocation2 beside it
    // does not stand in.
    for order in ORDERS {
        let found = focus_of(order, |builder, ifd| {
            builder
                .short(ifd, FOCUS_LOCATION, &location_of([0, 4672], [0, 0]))
                .short(ifd, FOCUS_LOCATION2, &location_of(FRAME_7M4, CENTER_7M4));
        });
        assert_eq!(found, None, "{order:?}");
    }
}

#[test]
fn a_focus_location_of_another_shape_gives_way_to_focus_location2() {
    // FocusLocation read as missing: three SHORTs, and four LONGs.
    for order in ORDERS {
        let [width, height, x, y] = location_of(FRAME_7M4, [3504, 2336]);
        for (what, location) in [
            (
                "three SHORTs",
                &(|builder: &mut TiffBuilder, ifd| {
                    builder.short(ifd, FOCUS_LOCATION, &[width, height, x]);
                }) as Tags,
            ),
            ("four LONGs", &|builder, ifd| {
                let longs = [width, height, x, y].map(u32::from);
                builder.long(ifd, FOCUS_LOCATION, &longs);
            }),
        ] {
            let found = focus_of(order, |builder, ifd| {
                builder
                    .byte(ifd, FOCUS_MODE, &[3])
                    .short(ifd, FOCUS_LOCATION2, &location_of(FRAME_7M4, CENTER_7M4))
                    .undefined(ifd, FOCUS_FRAME_SIZE, &frame_size(order, AREA_7M4, 257));
                location(builder, ifd);
            });
            assert_eq!(found, Some(focus_7m4()), "{order:?}, {what}");
        }
    }
}

/// What [`focus`] gives for a Sony file in byte order `order` whose
/// MakerNote holds FocusMode 3 and a FocusLocation of `frame` and
/// `center`, and no FocusFrameSize, so that no area is checked.
fn location_focus(order: Order, frame: [u16; 2], center: [u16; 2]) -> Option<Focus> {
    focus_of(order, |builder, ifd| {
        builder
            .byte(ifd, FOCUS_MODE, &[3])
            .short(ifd, FOCUS_LOCATION, &location_of(frame, center));
    })
}

#[test]
fn a_frame_with_a_zero_side_gives_none() {
    for order in ORDERS {
        for frame in [[0, 4672], [7008, 0], [0, 0]] {
            let found = location_focus(order, frame, [0, 0]);
            assert_eq!(found, None, "{order:?}, {frame:?}");
        }
    }
}

#[test]
fn a_center_on_the_far_edge_is_kept_and_one_past_it_gives_none() {
    for order in ORDERS {
        for center in [[7008, 2102], [3832, 4672], [7008, 4672], [0, 0]] {
            assert_eq!(
                location_focus(order, FRAME_7M4, center),
                Some(expected(FRAME_7M4, center, None)),
                "{order:?}, {center:?}"
            );
        }
        for center in [[7009, 2102], [3832, 4673]] {
            let found = location_focus(order, FRAME_7M4, center);
            assert_eq!(found, None, "{order:?}, {center:?}");
        }
    }
}

#[test]
fn a_focus_frame_size_that_gives_no_area_keeps_the_point_without_one() {
    // Missing; all zeros, as on the ILCE-9M3's manual-focus files; a
    // zero side, either one; four or eight bytes; and three SHORTs or
    // six BYTEs, holding the area as numbers or as bytes.
    for order in ORDERS {
        let [width, height] = AREA_7M4;
        let sound = frame_size(order, AREA_7M4, 257);
        let cases: [(&str, Tags); 8] = [
            ("missing", &|_, _| {}),
            ("all zeros", &|builder, ifd| {
                builder.undefined(ifd, FOCUS_FRAME_SIZE, &[0; 6]);
            }),
            ("a zero width", &|builder, ifd| {
                let value = frame_size(order, [0, height], 257);
                builder.undefined(ifd, FOCUS_FRAME_SIZE, &value);
            }),
            ("a zero height", &|builder, ifd| {
                let value = frame_size(order, [width, 0], 257);
                builder.undefined(ifd, FOCUS_FRAME_SIZE, &value);
            }),
            ("four bytes", &|builder, ifd| {
                builder.undefined(ifd, FOCUS_FRAME_SIZE, &sound[..4]);
            }),
            ("eight bytes", &|builder, ifd| {
                let value = [&sound[..], &[0, 0]].concat();
                builder.undefined(ifd, FOCUS_FRAME_SIZE, &value);
            }),
            ("three SHORTs", &|builder, ifd| {
                builder.short(ifd, FOCUS_FRAME_SIZE, &[width, height, 257]);
            }),
            ("six BYTEs", &|builder, ifd| {
                builder.byte(ifd, FOCUS_FRAME_SIZE, &sound);
            }),
        ];
        for (what, frame_size) in cases {
            let found = focus_of(order, |builder, ifd| {
                builder.byte(ifd, FOCUS_MODE, &[3]).short(
                    ifd,
                    FOCUS_LOCATION,
                    &location_of(FRAME_7M4, CENTER_7M4),
                );
                frame_size(builder, ifd);
            });
            assert_eq!(
                found,
                Some(expected(FRAME_7M4, CENTER_7M4, None)),
                "{order:?}, {what}"
            );
        }
    }
}

#[test]
fn an_area_that_does_not_fit_around_the_center_gives_none() {
    // At (3832, 2102) in 7008 by 4672, an area fits up to twice the
    // distance to the nearer edge: 2 × (7008 - 3832) = 6352 wide and
    // 2 × 2102 = 4204 high.
    for order in ORDERS {
        let with_area = |area: [u16; 2]| {
            focus_of(order, |builder, ifd| {
                tags_7m4_with(builder, ifd, order, Some(3), area);
            })
        };
        for area in [[6352, 351], [350, 4204], [6352, 4204]] {
            assert_eq!(
                with_area(area),
                Some(expected(FRAME_7M4, CENTER_7M4, Some(area))),
                "{order:?}, {area:?}"
            );
        }
        for area in [[6353, 351], [350, 4205]] {
            assert_eq!(with_area(area), None, "{order:?}, {area:?}");
        }
    }
}

#[test]
fn focus_frame_sizes_numbers_are_read_in_the_files_byte_order() {
    // The same area gives other bytes in each order: 5E 01 5F 01 01 01
    // little-endian, 01 5E 01 5F 01 01 big-endian.
    let mut stored = Vec::new();
    for order in ORDERS {
        let (mut src, makernote) = focus_file(order, b"", |builder, ifd| {
            tags_7m4(builder, ifd, order);
        });
        let bytes = makernote
            .ifd
            .get(&mut src, rules::FOCUS_FRAME_SIZE)
            .unwrap();
        stored.push(bytes.expect("FocusFrameSize").to_vec());
        let found = focus(&mut src, &makernote, manual(&makernote)).unwrap();
        assert_eq!(found, Some(focus_7m4()), "{order:?}");
    }
    assert_eq!(
        stored,
        [
            vec![0x5E, 0x01, 0x5F, 0x01, 0x01, 0x01],
            vec![0x01, 0x5E, 0x01, 0x5F, 0x01, 0x01]
        ]
    );
}

#[test]
fn a_focus_location_whose_value_runs_past_the_block_gives_none() {
    // FocusLocation's eight bytes are the block's last: a block one
    // byte shorter drops the entry.
    for order in ORDERS {
        let (mut builder, _, exif) = sony(order);
        let ifd = builder.ifd();
        builder.byte(ifd, FOCUS_MODE, &[3]).short(
            ifd,
            FOCUS_LOCATION,
            &location_of(FRAME_7M4, CENTER_7M4),
        );
        let mut probe = builder.clone();
        makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
        let block = probe.build().ifd_block(ifd);
        let len = block.end - block.start;

        let mut cut = builder.clone();
        makernote_at(&mut cut, exif, UNDEFINED, len - 1, block.start);
        let (mut src, found) = read_file(cut.build().bytes);
        let found = found.expect("a MakerNote");
        assert!(found.ifd.entry(FOCUS_LOCATION).is_none(), "{order:?}");
        assert_eq!(
            focus(&mut src, &found, manual(&found)).unwrap(),
            None,
            "{order:?}"
        );

        // The control: the whole block gives the point.
        makernote_at(&mut builder, exif, UNDEFINED, len, block.start);
        let (mut src, found) = read_file(builder.build().bytes);
        let found = found.expect("a MakerNote");
        assert_eq!(
            focus(&mut src, &found, manual(&found)).unwrap(),
            Some(expected(FRAME_7M4, CENTER_7M4, None)),
            "{order:?}"
        );
    }
}

#[test]
fn a_failure_of_the_reader_while_reading_the_focus_is_an_error() {
    // A headerless MakerNote of two entries whose table ends just
    // before FAR, so that the MakerNote is read, and FocusLocation's
    // value, stored out of line, starts at FAR, so that reading it
    // fails.
    let order = Order::Little;
    let start = FAR - (2 + 2 * 12 + 4);
    let (built, ifd) = far_file_with(order, start, |builder| {
        let ifd = builder.ifd();
        builder.byte(ifd, FOCUS_MODE, &[3]).short(
            ifd,
            FOCUS_LOCATION,
            &location_of(FRAME_7M4, CENTER_7M4),
        );
        ifd
    });
    assert_eq!(built.ifd_block(ifd), start..FAR + 8);
    // The file is sound, for a reader that does not fail.
    let (mut src, found) = read_file(built.bytes.clone());
    let found = found.expect("a MakerNote");
    assert_eq!(
        focus(&mut src, &found, manual(&found)).unwrap(),
        Some(expected(FRAME_7M4, CENTER_7M4, None))
    );

    let limits = Limits::default();
    let mut src = Source::new(FailsFar(Cursor::new(built.bytes))).unwrap();
    let file_block = Block::file(src.len());
    let tree = walk(&mut src, &file_block, &limits).unwrap();
    let makernote = read(&mut src, &tree, &limits)
        .unwrap()
        .expect("a MakerNote");
    let err = focus(&mut src, &makernote, manual(&makernote)).expect_err("the read fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
}
