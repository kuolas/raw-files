// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_field_holds_every_so_many_rows_and_follows_the_one_before() {
    for side in 1..=20 {
        // More fields than rows leave the rows as they are.
        for factor in 1..=23 {
            let rows = (0..factor).flat_map(|first| (first..side).step_by(factor as usize));
            let fields = Fields { factor, side };
            let places = (0..side).map(|stored| fields.place(stored));
            assert!(places.eq(rows), "{side} rows in {factor} fields");
        }
    }
}

#[test]
fn the_largest_side_does_not_overflow() {
    let last = u32::MAX - 1;
    for (factor, stored, place) in [
        (1, last, last),
        // The rows of even number are one more than the others.
        (2, u32::MAX / 2, last),
        (2, u32::MAX / 2 + 1, 1),
        (2, last, last - 1),
        (u32::MAX - 1, 1, last),
        (u32::MAX - 1, last, last - 1),
        (u32::MAX, last, last),
    ] {
        let side = u32::MAX;
        let fields = Fields { factor, side };
        assert_eq!(fields.place(stored), place, "{factor} fields");
    }
}

#[test]
fn a_part_is_found_by_the_number_of_its_piece() {
    let size = |width, height| Size { width, height };
    let part = |(plane, left, top), size| Part {
        plane,
        left,
        top,
        size,
    };
    // Two tiles across and three down, the last of which reach past the plane.
    let of = |tiled, piece, at| Part::of_piece(size(10, 9), piece, tiled, at);
    let tile = size(6, 4);
    assert_eq!(of(true, tile, 0), part((0, 0, 0), tile));
    assert_eq!(of(true, tile, 5), part((0, 6, 8), tile));
    assert_eq!(of(true, tile, 6 + 3), part((1, 6, 4), tile));
    // Three strips, the last of one row.
    let strip = size(10, 4);
    assert_eq!(of(false, strip, 1), part((0, 0, 4), strip));
    assert_eq!(of(false, strip, 3 + 2), part((1, 0, 8), size(10, 1)));
}

#[test]
fn more_pieces_than_32_bits_count_do_not_overflow() {
    // Tiles of one sample. A plane of 65,536 by 65,536 has 2^32 of them, which is 0
    // in 32 bits.
    let one = Size {
        width: 1,
        height: 1,
    };
    for side in [1 << 16, u32::MAX] {
        let plane = Size {
            width: side,
            height: side,
        };
        let of_a_plane = plane.area();
        let last = Part {
            plane: 0,
            left: side - 1,
            top: side - 1,
            size: one,
        };
        assert_eq!(Part::of_piece(plane, one, true, of_a_plane - 1), last);
        let next = Part {
            plane: 1,
            left: 0,
            top: 0,
            size: one,
        };
        assert_eq!(Part::of_piece(plane, one, true, of_a_plane), next);
    }
}
