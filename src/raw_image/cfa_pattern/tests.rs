// SPDX-License-Identifier: GPL-3.0-or-later

use super::CfaColor::{Blue, Cyan, Green, Magenta, Red, Yellow};
use super::*;
use crate::testing::{assert_names, assert_ordered, size};

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<CfaPattern>();
const fn assert_copy<T: Send + Sync + Copy + 'static>() {}
const _: () = assert_copy::<CfaColor>();

const ALL: [CfaColor; 6] = CfaColor::ALL;

/// The pattern of a 2 × 2 tile.
fn two_by_two(colors: [CfaColor; 4]) -> CfaPattern {
    CfaPattern::new(size(2, 2), &colors).unwrap()
}

#[test]
fn the_list_of_colors_holds_every_color() {
    for color in ALL {
        // A new variant fails to compile here until the list has it too.
        match color {
            Red | Green | Blue | Cyan | Magenta | Yellow => {}
        }
    }
}

#[test]
fn every_color_has_a_name_and_a_letter_of_its_own() {
    assert_names(
        &ALL,
        CfaColor::name,
        &["Red", "Green", "Blue", "Cyan", "Magenta", "Yellow"],
    );
    assert_ordered(&ALL);
    for (place, color) in ALL.into_iter().enumerate() {
        assert_eq!(color as usize, place, "{color:?}");
    }
    for color in ALL {
        assert!(color.name().starts_with(color.letter()), "{color:?}");
    }
}

#[test]
fn the_four_phases_give_the_color_of_every_place() {
    for (colors, text) in [
        ([Red, Green, Green, Blue], "RGGB"),
        ([Blue, Green, Green, Red], "BGGR"),
        ([Green, Red, Blue, Green], "GRBG"),
        ([Green, Blue, Red, Green], "GBRG"),
        // The Coolpix E5700's.
        ([Yellow, Cyan, Green, Magenta], "YCGM"),
    ] {
        let pattern = two_by_two(colors);
        assert_eq!(pattern.size(), size(2, 2));
        assert_eq!(pattern.colors(), colors);
        assert_eq!(pattern.to_string(), text);
        // The columns first: the second color is to the right of the first.
        assert_eq!(pattern.color_at(0, 0), colors[0], "{text}");
        assert_eq!(pattern.color_at(1, 0), colors[1], "{text}");
        assert_eq!(pattern.color_at(0, 1), colors[2], "{text}");
        assert_eq!(pattern.color_at(1, 1), colors[3], "{text}");
        // Far past the tile, in an even column and an odd row.
        assert_eq!(pattern.color_at(9726, 6655), colors[2], "{text}");
        assert_eq!(
            pattern.color_at(u32::MAX, u32::MAX - 1),
            colors[1],
            "{text}"
        );
    }
}

#[test]
fn a_tile_of_six_by_six_is_accepted() {
    // Every row is the one above moved by one color.
    let colors: Vec<CfaColor> = (0..36)
        .map(|place| ALL[(place / 6 + place % 6) % 6])
        .collect();
    let pattern = CfaPattern::new(size(6, 6), &colors).unwrap();
    assert_eq!(pattern.colors(), colors);
    assert_eq!(pattern.color_at(5, 0), Yellow);
    assert_eq!(pattern.color_at(6, 0), Red);
    assert_eq!(pattern.color_at(1, 5), Red);
    assert_eq!(pattern.to_string().len(), 36);
}

#[test]
fn a_tile_is_refused_by_its_first_broken_rule() {
    // Both rules are broken: the side comes first.
    assert_eq!(
        CfaPattern::new(size(7, 2), &[Red]),
        Err(ValueError::TileSideOutOfRange)
    );
    assert_eq!(
        CfaPattern::new(size(0, 2), &[]),
        Err(ValueError::TileSideOutOfRange)
    );
    assert_eq!(
        CfaPattern::new(size(2, 2), &[Red, Green, Blue]),
        Err(ValueError::ColorCountMismatch)
    );
}

#[test]
fn a_tile_that_repeats_another_is_not_equal_to_it() {
    let row = CfaPattern::new(size(2, 1), &[Red, Green]).unwrap();
    let twice = CfaPattern::new(size(4, 1), &[Red, Green, Red, Green]).unwrap();
    assert_ne!(row, twice);
    // The unused places hold red, which must not make these two equal.
    let red = CfaPattern::new(size(1, 1), &[Red]).unwrap();
    let reds = CfaPattern::new(size(1, 2), &[Red, Red]).unwrap();
    assert_ne!(red, reds);
}

#[test]
fn patterns_order_by_size_then_by_colors() {
    let blue = CfaPattern::new(size(1, 1), &[Blue]).unwrap();
    let reds = CfaPattern::new(size(2, 1), &[Red, Red]).unwrap();
    // By the size first, though blue comes after red...
    assert!(blue < reds);
    // ...then by the colors, in rows from the top.
    let [rggb, rgbg, bggr] = [
        [Red, Green, Green, Blue],
        [Red, Green, Blue, Green],
        [Blue, Green, Green, Red],
    ]
    .map(two_by_two);
    assert!(rggb < rgbg && rgbg < bggr);
}

#[test]
fn debug_prints_the_tiles_own_colors_only() {
    let pattern = CfaPattern::new(size(2, 1), &[Red, Green]).unwrap();
    assert_eq!(
        format!("{pattern:?}"),
        "CfaPattern { size: Size { width: 2, height: 1 }, colors: [Red, Green] }"
    );
}
