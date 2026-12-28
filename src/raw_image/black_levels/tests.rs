// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::Point;
use crate::testing::size;

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<BlackLevels>();

/// The DSC-R1's four levels, all different.
fn tile() -> BlackLevels {
    BlackLevels::new(size(2, 2), &[514.0, 511.0, 512.0, 513.0]).unwrap()
}

/// An area of `width` by `height` whose top-left corner is at `x`, `y`.
fn area(x: u32, y: u32, width: u32, height: u32) -> Rectangle {
    Rectangle {
        top_left: Point { x, y },
        size: size(width, height),
    }
}

#[test]
fn every_place_has_the_level_of_its_tile() {
    // The DSC-R1's four levels, all different.
    let levels = [514.0, 511.0, 512.0, 513.0];
    let black = BlackLevels::new(size(2, 2), &levels).unwrap();
    assert_eq!(black.size(), size(2, 2));
    assert_eq!(black.levels(), levels);
    assert_eq!(black.level_at(1, 0), 511.0);
    assert_eq!(black.level_at(0, 1), 512.0);
    assert_eq!(black.level_at(3982, 2607), 512.0);
    assert_eq!(black.level_at(u32::MAX, u32::MAX), 513.0);

    let one = BlackLevels::new(size(1, 1), &[150.25]).unwrap();
    assert_eq!(one.level_at(u32::MAX, 0), 150.25);
}

#[test]
fn a_level_of_zero_is_accepted() {
    let black = BlackLevels::new(size(1, 1), &[0.0]).unwrap();
    assert_eq!(black.level_at(0, 0), 0.0);
}

#[test]
fn a_level_below_zero_or_not_finite_is_refused() {
    for level in [
        -0.25,
        f32::MIN,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NAN,
        -f32::NAN,
    ] {
        // In the last place, so that every place is looked at.
        assert_eq!(
            BlackLevels::new(size(2, 2), &[512.0, 512.0, 512.0, level]),
            Err(ValueError::BlackLevelOutOfRange),
            "{level}"
        );
    }
}

#[test]
fn levels_are_refused_by_their_first_broken_rule() {
    assert_eq!(
        BlackLevels::new(size(2, 7), &[f32::NAN]),
        Err(ValueError::TileSideOutOfRange)
    );
    assert_eq!(
        BlackLevels::new(size(2, 2), &[f32::NAN]),
        Err(ValueError::LevelCountMismatch)
    );
}

#[test]
fn equality_is_of_the_tiles() {
    let one = BlackLevels::new(size(1, 1), &[0.0]).unwrap();
    // The unused places hold zero, which must not make these two equal.
    let two = BlackLevels::new(size(2, 1), &[0.0, 0.0]).unwrap();
    assert_ne!(one, two);
    assert_eq!(two, BlackLevels::new(size(2, 1), &[0.0, 0.0]).unwrap());
}

#[test]
fn debug_prints_the_tiles_own_levels_only() {
    let black = BlackLevels::new(size(2, 1), &[512.0, 511.5]).unwrap();
    assert_eq!(
        format!("{black:?}"),
        "BlackLevels { size: Size { width: 2, height: 1 }, levels: [512.0, 511.5], \
         column_deltas: 0, row_deltas: 0 }"
    );
    let many = black.with_column_deltas(&[0.5; 8280]).unwrap();
    let printed = format!("{many:?}");
    assert!(printed.ends_with("column_deltas: 8280, row_deltas: 0 }"));
}

#[test]
fn a_level_is_its_tiles_with_the_differences_of_its_column_and_row() {
    let black = tile().with_column_deltas(&[1.0, -2.0, 4.0]).unwrap();
    let black = black.with_row_deltas(&[8.0, 0.0, -16.5]).unwrap();
    // The tile alone.
    assert_eq!(black.levels(), tile().levels());
    assert_eq!(black.column_deltas(), [1.0, -2.0, 4.0]);
    assert_eq!(black.row_deltas(), [8.0, 0.0, -16.5]);
    assert_eq!(black.level_at(0, 0), 514.0 + 1.0 + 8.0);
    assert_eq!(black.level_at(1, 0), 511.0 - 2.0 + 8.0);
    assert_eq!(black.level_at(2, 1), 512.0 + 4.0);
    assert_eq!(black.level_at(1, 2), 511.0 - 2.0 - 16.5);
    // Past the end of one list, then of both.
    assert_eq!(black.level_at(3, 0), 511.0 + 8.0);
    assert_eq!(black.level_at(0, 3), 512.0 + 1.0);
    assert_eq!(black.level_at(u32::MAX, u32::MAX), 513.0);
}

#[test]
fn differences_replace_those_of_before_and_an_empty_list_is_none() {
    let once = tile().with_column_deltas(&[1.0, 2.0, 3.0]).unwrap();
    let twice = once.with_column_deltas(&[4.0]).unwrap();
    assert_eq!(twice.column_deltas(), [4.0]);
    assert_eq!(twice.with_column_deltas(&[]).unwrap(), tile());
    assert_eq!(tile().with_row_deltas(&[]).unwrap(), tile());
    // Equality is of the lists as given.
    assert_ne!(tile().with_column_deltas(&[0.0]).unwrap(), tile());
    assert_ne!(
        tile().with_column_deltas(&[1.0]).unwrap(),
        tile().with_row_deltas(&[1.0]).unwrap()
    );
}

#[test]
fn a_difference_may_take_a_level_below_zero() {
    let zero = BlackLevels::new(size(1, 1), &[0.0]).unwrap();
    let black = zero.with_column_deltas(&[-0.5, 0.5]).unwrap();
    assert_eq!(black.level_at(0, 0), -0.5);
    let black = black.with_row_deltas(&[-1.0]).unwrap();
    assert_eq!(black.level_at(0, 0), -1.5);
}

#[test]
fn a_difference_that_leaves_a_level_that_is_not_finite_is_refused() {
    let error = Err(ValueError::BlackLevelDeltaOutOfRange);
    for delta in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN, -f32::NAN] {
        // In the last place, so that every one is looked at.
        assert_eq!(tile().with_column_deltas(&[0.0, delta]), error, "{delta}");
        assert_eq!(tile().with_row_deltas(&[0.0, delta]), error, "{delta}");
    }
    for far in [f32::MAX, f32::MIN] {
        // One alone is a finite level, and the two together are none.
        let columns = tile().with_column_deltas(&[0.0, far]).unwrap();
        assert_eq!(columns.with_row_deltas(&[far]), error, "{far}");
        let rows = tile().with_row_deltas(&[0.0, far]).unwrap();
        assert_eq!(rows.with_column_deltas(&[far]), error, "{far}");
    }
    // The largest level of the tile counts, and not its first.
    let levels = [0.0, f32::MAX];
    let far = BlackLevels::new(size(2, 1), &levels).unwrap();
    assert_eq!(far.with_row_deltas(&[f32::MAX]), error);
    // A column that brings its levels back does not help those past the list.
    let far = BlackLevels::new(size(1, 1), &[f32::MAX]).unwrap();
    let far = far.with_column_deltas(&[f32::MIN]).unwrap();
    assert_eq!(far.with_row_deltas(&[f32::MAX]), error);
}

#[test]
fn the_largest_level_of_an_area_is_that_of_its_largest_place() {
    let six: Vec<f32> = (0_u8..12).map(|n| f32::from(n * 7 % 12) * 0.3).collect();
    let tiles = [
        tile(),
        BlackLevels::new(size(1, 1), &[0.1]).unwrap(),
        BlackLevels::new(size(6, 2), &six).unwrap(),
        BlackLevels::new(size(2, 6), &six).unwrap(),
    ];
    let lists: [(&[f32], &[f32]); 5] = [
        (&[], &[]),
        (&[-0.3, -5.1, -0.7, -2.0, -9.0], &[]),
        (&[], &[-1.7, -0.9, -3.3]),
        (
            &[0.7, -1.1, 3.3, 0.2, -4.0, 1.9, 2.8],
            &[-0.1, 5.7, -2.2, 1.3],
        ),
        (&[-1.0; 9], &[-2.0; 9]),
    ];
    let mut areas = 0;
    for black in tiles {
        for (columns, rows) in lists {
            let black = black.clone().with_column_deltas(columns).unwrap();
            let black = black.with_row_deltas(rows).unwrap();
            for (x, y, width, height) in (0..9_u32.pow(4))
                .map(|n| (n % 9, n / 9 % 9, n / 81 % 9, n / 729))
                .filter(|&(x, y, ..)| x % 2 == y % 3)
            {
                let places = (y..y + height).flat_map(|y| (x..x + width).map(move |x| (x, y)));
                let largest = places.map(|(x, y)| black.level_at(x, y)).reduce(f32::max);
                let area = area(x, y, width, height);
                assert_eq!(black.largest_level_in(area), largest, "{black:?} {area}");
                areas += 1;
            }
        }
    }
    assert!(areas > 10_000, "{areas}");
}

#[test]
fn an_area_that_reaches_past_every_number_has_a_largest_level() {
    let black = tile().with_column_deltas(&[-1.0, 9.0]).unwrap();
    let whole = area(0, 0, u32::MAX, u32::MAX);
    assert_eq!(black.largest_level_in(whole), Some(513.0 + 9.0));
    let far = area(u32::MAX, u32::MAX, u32::MAX, u32::MAX);
    assert_eq!(black.largest_level_in(far), Some(514.0));
    assert_eq!(black.largest_level_in(area(1, 1, 0, 5)), None);
    assert_eq!(black.largest_level_in(area(1, 1, 5, 0)), None);
}
