// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;

/// The error a tile here gives for a wrong number of values.
const MISMATCH: ValueError = ValueError::ColorCountMismatch;

/// A tile of `width` by `height` whose values count up from 1.
fn counted(width: u32, height: u32) -> Tile<u8> {
    let values: Vec<u8> = (1..).take((width * height) as usize).collect();
    Tile::new(size(width, height), &values, 0, MISMATCH).unwrap()
}

#[test]
fn a_tile_repeats_over_the_grid() {
    // Three columns and two rows, so that a swap of x and y shows.
    let tile = counted(3, 2);
    assert_eq!(tile.values(), [1, 2, 3, 4, 5, 6]);
    let rows: Vec<Vec<u8>> = (0..4)
        .map(|y| (0..5).map(|x| tile.at(x, y)).collect())
        .collect();
    assert_eq!(
        rows,
        [
            [1, 2, 3, 1, 2],
            [4, 5, 6, 4, 5],
            [1, 2, 3, 1, 2],
            [4, 5, 6, 4, 5],
        ]
    );
}

#[test]
fn the_farthest_place_is_inside_the_tile() {
    // u32::MAX is odd and a multiple of 3 and of 5.
    assert_eq!(counted(2, 2).at(u32::MAX, u32::MAX), 4);
    assert_eq!(counted(3, 2).at(u32::MAX, u32::MAX), 4);
    assert_eq!(counted(6, 6).at(u32::MAX, u32::MAX), 22);
}

#[test]
fn a_side_outside_1_to_6_is_refused_before_the_count() {
    for (width, height) in [(0, 2), (2, 0), (7, 1), (1, 7), (u32::MAX, u32::MAX)] {
        assert_eq!(
            Tile::new(size(width, height), &[], 0_u8, MISMATCH).err(),
            Some(ValueError::TileSideOutOfRange),
            "{width} x {height}"
        );
    }
}

#[test]
fn a_count_other_than_the_tiles_is_refused() {
    for count in [0, 3, 5, 36] {
        assert_eq!(
            Tile::new(size(2, 2), &vec![0_u8; count], 0, MISMATCH).err(),
            Some(MISMATCH),
            "{count}"
        );
    }
}
