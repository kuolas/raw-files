// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<BlackLevels>();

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
        "BlackLevels { size: Size { width: 2, height: 1 }, levels: [512.0, 511.5] }"
    );
}
