// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::{Opcode, OpcodeKind, OpcodeParameters, Point};

/// The map of `area`, the eight LONGs of an [`OpcodeArea`], with `points` down and
/// across, their spacing and the place of the first, each down and across, and the
/// `gains`, as many for each point as it has planes.
fn map(area: [u32; 8], points: [u32; 2], places: [f64; 4], gains: &[f32]) -> GainMap {
    let planes = u32::try_from(gains.len()).unwrap() / (points[0] * points[1]);
    let mut bytes: Vec<u8> = area
        .into_iter()
        .chain(points)
        .flat_map(u32::to_be_bytes)
        .collect();
    bytes.extend(places.into_iter().flat_map(f64::to_be_bytes));
    bytes.extend(planes.to_be_bytes());
    bytes.extend(gains.iter().copied().flat_map(f32::to_be_bytes));
    let opcode = Opcode::new(OpcodeKind::GainMap.id(), [1, 3, 0, 0], 0, bytes);
    let Some(OpcodeParameters::GainMap(map)) = opcode.parameters() else {
        panic!("not a gain map");
    };
    map
}

fn rectangle(x: u32, y: u32, width: u32, height: u32) -> Rectangle {
    Rectangle {
        top_left: Point { x, y },
        size: Size { width, height },
    }
}

/// A map of 3 rows and 4 columns of points in 2 planes, which works on every second
/// row and every third column of planes 1 to 3 of an image of 10 × 8.
fn uneven() -> GainMap {
    map(
        [1, 2, 8, 9, 1, 3, 2, 3],
        [3, 4],
        [0.375, 0.25, 0.0625, 0.125],
        &[
            1.0, 1.5, 1.25, 1.75, 1.5, 2.0, 1.75, 2.25, 2.0, 3.0, 2.3125, 3.3125, 2.75, 3.75,
            3.3125, 4.3125, 3.0, 4.5, 3.375, 4.875, 4.0, 5.5, 4.875, 6.375,
        ],
    )
}

/// The gains of [`uneven`], by column, row and plane: every sample it works on.
/// A script worked them out as fractions from the specification's text (1.7.1.0,
/// pp. 72, 115 and 116). Plane 3 has the gains of plane 2, the map's last.
const GAINS: [(u32, u32, [f32; 3]); 12] = [
    (2, 1, [1.468_75, 2.135_416_7, 2.135_416_7]),
    (5, 1, [1.822_916_6, 2.489_583_3, 2.489_583_3]),
    (8, 1, [2.235_416_7, 2.902_083_4, 2.902_083_4]),
    (2, 3, [2.156_25, 3.156_25, 3.156_25]),
    (5, 3, [2.618_75, 3.618_75, 3.618_75]),
    (8, 3, [3.256_25, 4.256_25, 4.256_25]),
    (2, 5, [2.843_75, 4.177_083_5, 4.177_083_5]),
    (5, 5, [3.414_583_4, 4.747_916_7, 4.747_916_7]),
    (8, 5, [4.277_083_4, 5.610_417, 5.610_417]),
    (2, 7, [3.187_5, 4.687_5, 4.687_5]),
    (5, 7, [3.812_5, 5.312_5, 5.312_5]),
    (8, 7, [4.787_5, 6.287_5, 6.287_5]),
];

#[test]
fn a_map_gives_back_the_files_numbers() {
    let map = uneven();
    assert_eq!(map.area().rectangle(), rectangle(2, 1, 7, 7));
    let expected = Size {
        width: 4,
        height: 3,
    };
    assert_eq!(map.points(), expected);
    assert_eq!((map.spacing_x(), map.spacing_y()), (0.25, 0.375));
    assert_eq!((map.origin_x(), map.origin_y()), (0.125, 0.0625));
    assert_eq!(map.map_plane_count(), 2);
    assert_eq!(map.gains().len(), 24);
    assert_eq!(map.gains()[..3], [1.0, 1.5, 1.25]);
}

#[test]
fn every_sample_of_the_area_has_the_specifications_gain_and_no_other_has_one() {
    let map = uneven();
    // The same image, whole, and inside a border of odd sides.
    for (left, top) in [(0, 0), (7, 5)] {
        let active_area = rectangle(left, top, 10, 8);
        for y in 0..20 {
            for x in 0..20 {
                for plane in 0..5_u32 {
                    let expected = GAINS
                        .iter()
                        .find(|row| (row.0 + left, row.1 + top) == (x, y))
                        .and_then(|row| row.2.get(plane.checked_sub(1)? as usize));
                    let given = map.gain_at(x, y, plane, active_area);
                    let equal = match (given, expected) {
                        (Some(given), Some(expected)) => (given - expected).abs() < 1e-6,
                        (None, None) => true,
                        _ => false,
                    };
                    assert!(equal, "{x}, {y}, {plane}: {given:?}, not {expected:?}");
                }
            }
        }
    }
}

#[test]
fn past_the_edge_of_the_grid_the_gain_is_that_of_the_edge() {
    // Four points in the middle tenth of an image of 100 × 100.
    let map = map(
        [0, 0, 100, 100, 0, 1, 1, 1],
        [2, 2],
        [0.1, 0.1, 0.45, 0.45],
        &[1.0, 2.0, 3.0, 4.0],
    );
    let image = rectangle(0, 0, 100, 100);
    for (x, y, gain) in [(0, 0, 1.0), (99, 0, 2.0), (0, 99, 3.0), (99, 99, 4.0)] {
        assert_eq!(map.gain_at(x, y, 0, image), Some(gain), "{x}, {y}");
    }
}

#[test]
fn a_map_of_one_point_gives_its_gain_everywhere() {
    let map = map(
        [0, 0, 4, 6, 0, 1, 1, 1],
        [1, 1],
        [1.0, 1.0, 0.0, 0.0],
        &[1.5],
    );
    let image = rectangle(0, 0, 6, 4);
    for (x, y) in [(0, 0), (5, 0), (0, 3), (5, 3)] {
        assert_eq!(map.gain_at(x, y, 0, image), Some(1.5), "{x}, {y}");
    }
}

#[test]
fn an_area_larger_than_the_image_gives_no_gain_outside_it() {
    let map = map(
        [0, 0, 90, 90, 0, 1, 1, 1],
        [1, 1],
        [1.0, 1.0, 0.0, 0.0],
        &[1.5],
    );
    let active_area = rectangle(3, 2, 6, 4);
    let with_gain = |x, y| map.gain_at(x, y, 0, active_area).is_some();
    assert!(with_gain(3, 2) && with_gain(8, 5));
    assert!(!with_gain(2, 2) && !with_gain(3, 1) && !with_gain(9, 5) && !with_gain(8, 6));
    assert_eq!(map.gain_at(0, 0, 0, rectangle(0, 0, 0, 0)), None);
}

#[test]
fn the_furthest_numbers_a_file_can_hold_give_a_gain() {
    for places in [
        [f64::MIN_POSITIVE, f64::MIN_POSITIVE, f64::MIN, f64::MIN],
        [f64::MIN_POSITIVE, f64::MIN_POSITIVE, f64::MAX, f64::MAX],
        [f64::MAX, f64::MAX, 0.0, 0.0],
    ] {
        let most = u32::MAX;
        let map = map(
            [0, 0, most, most, 0, 1, 1, 1],
            [1, 2],
            places,
            &[f32::MAX; 2],
        );
        let image = rectangle(0, 0, most, most);
        assert_eq!(map.gain_at(most - 1, most - 1, 0, image), Some(f32::MAX));
        assert_eq!(map.gain_at(0, 0, 0, image), Some(f32::MAX));
    }
}
