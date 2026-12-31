// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{check_codes, directory, record_of, written};
use super::super::{AF_INFO, AF_INFO_2, AF_INFO_3};
use super::*;
use crate::canon_builder::{FocusAreas, record as canon_record};
use crate::error::ErrorKind;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{IfdId, Order, TiffBuilder};
use std::io::Cursor;

/// The focus record of the directory that `note` writes.
fn focus_record(note: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<FocusRecord> {
    let (mut src, ifd) = written(note);
    FocusRecord::read(&mut src, &ifd).unwrap()
}

#[test]
fn the_area_mode_is_named_by_the_documented_codes() {
    check_codes(
        area_mode,
        &[
            (&[2, 13], FocusAreaMode::Single),
            (&[9], FocusAreaMode::Pinpoint),
            (&[1, 8, 10], FocusAreaMode::Dynamic),
            (&[4, 6, 11, 22], FocusAreaMode::Auto),
            (&[7, 12, 14, 16, 17, 19, 20, 21], FocusAreaMode::Zone),
        ],
    );
}

#[test]
fn the_area_mode_is_that_of_the_focus_record_the_body_writes() {
    let of = |tag, code| {
        let record = canon_record(49, &[(1, code)]);
        focus_record(|tiff, ifd| _ = tiff.short(ifd, tag, &record))?.area_mode()
    };
    assert_eq!(of(AF_INFO_2, 9), Some(FocusAreaMode::Pinpoint));
    assert_eq!(of(AF_INFO_3, 6), Some(FocusAreaMode::Auto));
    // The oldest bodies' record has no mode.
    assert_eq!(of(AF_INFO, 9), None);
    // A record of another type.
    assert!(focus_record(|tiff, ifd| _ = tiff.long(ifd, AF_INFO_2, &[8, 2])).is_none());
}

#[test]
fn a_reader_that_fails_at_the_focus_record_is_an_error() {
    for tag in [AF_INFO, AF_INFO_2, AF_INFO_3] {
        let mut tiff = TiffBuilder::new(Order::Little);
        let ifd = tiff.ifd();
        tiff.unsorted(ifd)
            .undefined(ifd, 0x4001, &vec![0; usize::try_from(FAR).unwrap()])
            .short(ifd, tag, &[8, 0, 0, 0]);
        let bytes = tiff.build().bytes;
        let (_, ifd) = directory(bytes.clone());
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let read = FocusRecord::read(&mut src, &ifd);
        assert_eq!(read.unwrap_err().kind(), ErrorKind::Io, "{tag:#06x}");
    }
}

/// The size of the picture of the files here, unless a test says otherwise.
const PICTURE: Size = Size {
    width: 6000,
    height: 4000,
};

/// One area in each quarter of the frame, in the order they are read: right and up as
/// numbers above 0, then left, then below. All are in focus.
const QUARTERS: FocusAreas = FocusAreas {
    picture: (6000, 4000),
    frame: (6000, 4000),
    valid: 4,
    areas: &[
        (360, 300, 1000, 500),
        (360, 300, -1000, 500),
        (360, 300, -1000, -500),
        (360, 300, 1000, -500),
    ],
    in_focus: &[0, 1, 2, 3],
    selected: &[],
    primary: u16::MAX,
};

/// The focus points of `record`, of a camera of the type `code` with a picture of `picture`.
fn points_of(record: &FocusRecord, code: u16, picture: Size) -> Option<FocusPoints> {
    let shot_info = record_of(&canon_record(34, &[(26, code)])).unwrap();
    record.focus_points(Some(&shot_info), Some(picture))
}

/// `areas` as AFInfo2 holds them.
fn new_form(areas: &FocusAreas) -> FocusRecord {
    focus_record(|tiff, ifd| _ = tiff.short(ifd, AF_INFO_2, &areas.record(2))).unwrap()
}

/// `areas` as AFInfo holds them.
fn old_form(areas: &FocusAreas) -> FocusRecord {
    focus_record(|tiff, ifd| _ = tiff.short(ifd, AF_INFO, &areas.old_record())).unwrap()
}

/// The centers of the points, in their order.
fn centers(points: &FocusPoints) -> Vec<(u32, u32)> {
    let centers = points.points().iter().map(FocusPoint::center);
    centers.map(|center| (center.x, center.y)).collect()
}

/// The centers of the points a record gives, and the index of the primary.
type Given = (Vec<(u32, u32)>, Option<usize>);

/// What AFInfo2 gives of `areas` on a camera of the type `code`.
fn given(areas: &FocusAreas, code: u16) -> Option<Given> {
    let points = points_of(&new_form(areas), code, PICTURE)?;
    Some((centers(&points), points.primary_index()))
}

#[test]
fn y_points_up_but_on_a_compact() {
    let up = [(4000, 1500), (2000, 1500), (2000, 2500), (4000, 2500)];
    let down = [(4000, 2500), (2000, 2500), (2000, 1500), (4000, 1500)];
    for (code, expected) in [(248, up), (252, up), (250, down)] {
        for record in [new_form(&QUARTERS), old_form(&QUARTERS)] {
            let points = points_of(&record, code, PICTURE).unwrap();
            assert_eq!(centers(&points), expected, "{code} {record:?}");
            assert_eq!(points.frame(), PICTURE);
            assert_eq!(points.origin(), FocusOrigin::Recorded);
            for point in points.points() {
                assert_eq!(point.size().unwrap().to_string(), "360x300");
                assert_eq!((point.in_focus(), point.number()), (Some(true), None));
            }
        }
    }
}

#[test]
fn a_camera_of_no_known_type_gives_no_points() {
    for code in [0, 247, 249, 251, 253, 255, 504] {
        assert_eq!(given(&QUARTERS, code), None, "{code}");
    }
    let record = new_form(&QUARTERS);
    assert_eq!(record.focus_points(None, Some(PICTURE)), None);
    // One that ends before the camera type.
    let short = record_of(&canon_record(26, &[(25, 248)])).unwrap();
    assert_eq!(record.focus_points(Some(&short), Some(PICTURE)), None);
}

#[test]
fn each_area_has_a_size_of_its_own_and_in_the_old_form_the_first_ones() {
    let areas = FocusAreas {
        areas: &[(100, 50, 0, 0), (200, 80, 500, 0)],
        valid: 2,
        in_focus: &[0, 1],
        ..QUARTERS
    };
    let sizes = |record: &FocusRecord| {
        let points = points_of(record, 248, PICTURE).unwrap();
        let sizes = points.points().iter().map(|point| point.size().unwrap());
        sizes.map(|size| size.to_string()).collect::<Vec<_>>()
    };
    assert_eq!(sizes(&new_form(&areas)), ["100x50", "200x80"]);
    assert_eq!(sizes(&old_form(&areas)), ["100x50", "100x50"]);
}

#[test]
fn only_the_areas_in_focus_that_count_are_points() {
    let mut without_the_last = QUARTERS.areas.to_vec();
    without_the_last[3] = (0, 0, 0, 0);
    let marked = |valid, in_focus| {
        let areas = FocusAreas {
            valid,
            in_focus,
            areas: match valid {
                0 => &without_the_last,
                _ => QUARTERS.areas,
            },
            ..QUARTERS
        };
        given(&areas, 248)
    };
    let [first, second, fourth] = [(4000, 1500), (2000, 1500), (4000, 2500)];
    assert_eq!(marked(4, &[1, 3]), Some((vec![second, fourth], None)));
    // The places past the valid ones hold leftovers.
    assert_eq!(marked(3, &[1, 3]), Some((vec![second], Some(0))));
    // More valid areas than the record has room for: the sixth is none.
    assert_eq!(marked(9, &[1, 5]), Some((vec![second], Some(0))));
    // A PowerShot that writes a CR3 says 0. Its areas are those with a size.
    assert_eq!(marked(0, &[0, 1]), Some((vec![first, second], None)));
    assert_eq!(marked(0, &[1, 3]), Some((vec![second], Some(0))));
    // None in focus, as in manual focus.
    assert_eq!(marked(4, &[]), None);
    assert_eq!(marked(0, &[]), None);
}

/// A JPEG of the PowerShot A620 marks an area as in focus and says that none is valid.
#[test]
fn a_compact_with_no_valid_area_gives_no_points() {
    let areas = FocusAreas {
        valid: 0,
        primary: 0,
        ..QUARTERS
    };
    for record in [new_form(&areas), old_form(&areas)] {
        assert_eq!(points_of(&record, 250, PICTURE), None, "{record:?}");
    }
    // On another camera, AFInfo2 says so with areas there.
    assert!(given(&areas, 248).is_some());
}

/// An area past the first 16, whose bit is in the second number of each run.
#[test]
fn the_bits_of_many_areas_run_on_in_the_next_number() {
    let mut areas = [(10, 10, 0, 0); 40];
    areas[33] = (10, 10, 100, 0);
    let areas = FocusAreas {
        areas: &areas,
        valid: 40,
        in_focus: &[17, 33],
        primary: 33,
        ..QUARTERS
    };
    let expected = vec![(3000, 2000), (3100, 2000)];
    assert_eq!(given(&areas, 250), Some((expected.clone(), Some(1))));
    let old = points_of(&old_form(&areas), 250, PICTURE).unwrap();
    assert_eq!((centers(&old), old.primary_index()), (expected, Some(1)));
}

#[test]
fn the_primary_is_the_one_named_or_the_only_one_in_focus() {
    let primary = |code, in_focus, primary| {
        let areas = FocusAreas {
            in_focus,
            primary,
            ..QUARTERS
        };
        given(&areas, code).unwrap().1
    };
    // A compact names it by the number of the area, not by its place among the points.
    assert_eq!(primary(250, &[1, 2, 3], 2), Some(1));
    // Another camera writes 65535. Nothing else says which one it is.
    assert_eq!(primary(248, &[1, 2, 3], u16::MAX), None);
    assert_eq!(primary(248, &[1, 2, 3], 2), None);
    assert_eq!(primary(248, &[2], u16::MAX), Some(0));
    assert_eq!(primary(250, &[2], 2), Some(0));
    // One that is not in focus, and one that is no area.
    assert_eq!(primary(250, &[1, 2], 0), None);
    assert_eq!(primary(250, &[1, 2], 9), None);
}

#[test]
fn an_area_that_leaves_the_frame_is_left_out_alone() {
    let with = |last, in_focus, code| {
        let areas = FocusAreas {
            areas: &[(360, 300, 1000, 500), last],
            valid: 2,
            in_focus,
            primary: 1,
            ..QUARTERS
        };
        given(&areas, code)
    };
    let kept = vec![(4000, 1500)];
    // It touches the edge, then crosses it by one.
    let inside = Some((vec![(4000, 1500), (5820, 2000)], None));
    assert_eq!(with((360, 300, 2820, 0), &[0, 1], 248), inside);
    // Past each edge, and off the frame.
    for last in [
        (360, 300, 2821, 0),
        (360, 300, -2821, 0),
        (360, 300, 0, 1851),
        (360, 300, 0, -1851),
        (360, 300, 5265, 0),
        (360, 300, -5265, i16::MIN),
    ] {
        // The area that stays is not the primary: two were in focus.
        assert_eq!(with(last, &[0, 1], 248), Some((kept.clone(), None)));
        assert_eq!(with(last, &[1], 248), None, "{last:?}");
    }
}

/// The frame, the center and the size of the one point of a compact that focused right of
/// the middle and below it, by an eighth of `frame` each way, with an area of a tenth.
fn placed(frame: (u16, u16), recorded: (u16, u16), picture: (u32, u32)) -> Option<[String; 3]> {
    let eighth = |side: u16| i16::try_from(side / 8).unwrap();
    let area = (frame.0 / 10, frame.1 / 10, eighth(frame.0), eighth(frame.1));
    let areas = FocusAreas {
        picture: recorded,
        frame,
        valid: 1,
        areas: &[area],
        in_focus: &[0],
        selected: &[],
        primary: 0,
    };
    let (width, height) = picture;
    let points = points_of(&new_form(&areas), 250, Size { width, height })?;
    assert_eq!(points.primary_index(), Some(0));
    let point = points.points()[0];
    let size = point.size().unwrap();
    Some([
        points.frame().to_string(),
        point.center().to_string(),
        size.to_string(),
    ])
}

#[test]
fn a_frame_of_the_pictures_shape_is_kept_at_its_scale() {
    let given = Some(["4000x3000", "(2500, 1875)", "400x300"].map(str::to_owned));
    assert_eq!(placed((4000, 3000), (4000, 3000), (4000, 3000)), given);
    // A smaller picture, and a record that gives the size of a preview.
    assert_eq!(placed((4000, 3000), (2000, 1500), (2000, 1500)), given);
    assert_eq!(placed((4000, 3000), (1600, 1064), (4000, 3000)), given);
    // A frame smaller than the picture.
    let given = Some(["320x240", "(200, 150)", "32x24"].map(str::to_owned));
    assert_eq!(placed((320, 240), (4000, 3000), (4000, 3000)), given);
}

#[test]
fn a_frame_with_units_of_its_own_is_scaled_onto_the_picture_it_records() {
    // 100 across and down: 12 of 100 right of the middle, on each axis.
    let given = Some(["4000x3000", "(2480, 1860)", "400x300"].map(str::to_owned));
    assert_eq!(placed((100, 100), (4000, 3000), (4000, 3000)), given);
    // A copy that a program made smaller.
    assert_eq!(placed((100, 100), (4000, 3000), (800, 600)), given);
    // One that a program cut.
    assert_eq!(placed((100, 100), (4000, 3000), (4000, 2250)), None);
    let given = Some(["1600x1200", "(1000, 750)", "160x120"].map(str::to_owned));
    assert_eq!(placed((2592, 240), (1600, 1200), (1600, 1200)), given);
}

#[test]
fn a_frame_that_does_not_fit_the_picture_gives_no_points() {
    assert_eq!(placed((4000, 3000), (4000, 3000), (4000, 2250)), None);
    // Turned upright in its pixels.
    assert_eq!(placed((4000, 3000), (4000, 3000), (3000, 4000)), None);
    // A frame with no side holds no place.
    assert_eq!(placed((0, 0), (4000, 3000), (4000, 3000)), None);
    // Without a size of the picture, nothing checks the frame.
    let shot_info = record_of(&canon_record(34, &[(26, 248)])).unwrap();
    let points = new_form(&QUARTERS).focus_points(Some(&shot_info), None);
    assert_eq!(points, None);
}

/// The EOS-1D Mark II lays its AFInfo out in another way: it has room for more areas than
/// are valid.
#[test]
fn an_old_record_with_areas_that_are_not_valid_is_read_on_a_compact_alone() {
    let areas = FocusAreas {
        valid: 3,
        ..QUARTERS
    };
    let record = old_form(&areas);
    for code in [248, 252] {
        assert_eq!(points_of(&record, code, PICTURE), None, "{code}");
        assert!(given(&areas, code).is_some(), "{code}");
    }
    let points = points_of(&record, 250, PICTURE).unwrap();
    assert_eq!(points.points().len(), 3);
}

#[test]
fn a_record_that_ends_early_gives_points_only_with_every_part_that_places_them() {
    let area = FocusAreas {
        in_focus: &[1, 2],
        primary: 1,
        ..QUARTERS
    };
    let (new, old) = (area.record(2), area.old_record());
    // In AFInfo2 the bits of the areas in focus come before three more numbers, and in
    // AFInfo before one.
    for (numbers, tag, needed) in [(new, AF_INFO_2, 25), (old, AF_INFO, 17)] {
        for len in 1..=numbers.len() {
            let mut cut = numbers[..len].to_vec();
            if tag == AF_INFO_2 {
                cut[0] = u16::try_from(len * 2).unwrap();
            }
            let record = focus_record(|tiff, ifd| _ = tiff.short(ifd, tag, &cut));
            let points = points_of(&record.unwrap(), 250, PICTURE);
            assert_eq!(points.is_some(), len >= needed, "{tag:#06x} {len}");
            let primary = points.and_then(|points| points.primary_index());
            assert_eq!(primary.is_some(), len == numbers.len(), "{tag:#06x} {len}");
        }
    }
}

/// A record that says it has room for 65,535 areas, and has none.
#[test]
fn a_record_of_the_largest_numbers_gives_no_points() {
    let mut numbers = vec![u16::MAX; 300];
    numbers[0] = 600;
    let new = focus_record(|tiff, ifd| _ = tiff.short(ifd, AF_INFO_2, &numbers));
    let old = focus_record(|tiff, ifd| _ = tiff.short(ifd, AF_INFO, &numbers[1..]));
    for record in [new.unwrap(), old.unwrap()] {
        for code in [248, 250] {
            assert_eq!(points_of(&record, code, PICTURE), None);
        }
    }
}
