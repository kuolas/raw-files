// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered, point, size, z9_focus, z9_focus_from};

/// The focus a reader builds from these values, a step at a time: the
/// center in the frame, from `origin`, then the area when there is
/// one, then whether focus was confirmed when that is known. The
/// error of the first step that refuses its value.
fn built_from(
    origin: FocusOrigin,
    frame: Size,
    center: Point,
    area: Option<Size>,
    in_focus: Option<bool>,
) -> Result<Focus, ValueError> {
    let mut focus = Focus::new(frame, center, origin)?;
    if let Some(area) = area {
        focus = focus.with_size(area)?;
    }
    if let Some(in_focus) = in_focus {
        focus = focus.with_in_focus(in_focus);
    }
    Ok(focus)
}

/// The focus [`built_from`] builds from these values, as the camera
/// recorded it.
fn built(
    frame: Size,
    center: Point,
    area: Option<Size>,
    in_focus: Option<bool>,
) -> Result<Focus, ValueError> {
    built_from(FocusOrigin::Recorded, frame, center, area, in_focus)
}

/// `focus` built again from `origin`, its other values the same.
fn again_from(origin: FocusOrigin, focus: Focus) -> Focus {
    let (frame, center) = (focus.frame(), focus.center());
    built_from(origin, frame, center, focus.size(), focus.in_focus()).unwrap()
}

#[test]
fn a_focus_needs_a_frame_with_no_zero_side() {
    // Refused even with the center at 0, which lies on both edges of a
    // zero side.
    let new = |frame| Focus::new(frame, point(0, 0), FocusOrigin::Recorded);
    assert_eq!(new(size(0, 100)), Err(ValueError::ZeroFrameSide));
    assert_eq!(new(size(100, 0)), Err(ValueError::ZeroFrameSide));
    assert_eq!(new(size(0, 0)), Err(ValueError::ZeroFrameSide));
    assert!(new(size(1, 1)).is_ok());
}

#[test]
fn a_focus_needs_its_center_on_the_frame() {
    let new = |center| Focus::new(size(100, 50), center, FocusOrigin::Recorded);
    assert_eq!(new(point(101, 0)), Err(ValueError::CenterOffFrame));
    assert_eq!(new(point(0, 51)), Err(ValueError::CenterOffFrame));
    assert_eq!(new(point(101, 51)), Err(ValueError::CenterOffFrame));
    // The far edges are on the frame.
    assert!(new(point(100, 50)).is_ok());
    // A zero side and a center off the frame: the frame is checked
    // first.
    let refused = Focus::new(size(0, 50), point(101, 51), FocusOrigin::Recorded);
    assert_eq!(refused, Err(ValueError::ZeroFrameSide));
}

#[test]
fn a_focus_without_a_size_may_be_anywhere_on_the_frame() {
    let frame = size(100, 50);
    let corners = [point(0, 0), point(100, 50), point(0, 50), point(100, 0)];
    for center in corners.into_iter().chain([point(99, 49)]) {
        let focus = Focus::new(frame, center, FocusOrigin::Recorded);
        assert_eq!(focus.map(|focus| focus.center()), Ok(center));
    }
}

#[test]
fn no_area_fits_around_a_center_on_an_edge() {
    let frame = size(100, 100);
    for center in [point(0, 50), point(100, 50), point(50, 0), point(50, 100)] {
        let focus = Focus::new(frame, center, FocusOrigin::Recorded).unwrap();
        assert_eq!(
            focus.with_size(size(1, 1)),
            Err(ValueError::AreaOffFrame),
            "{center:?}"
        );
        // One pixel in from the edge, an area of 2 fits.
        let inward = point(center.x.clamp(1, 99), center.y.clamp(1, 99));
        let focus = Focus::new(frame, inward, FocusOrigin::Recorded).unwrap();
        assert!(focus.with_size(size(2, 2)).is_ok(), "{inward:?}");
    }
}

#[test]
fn a_focus_area_needs_no_zero_side() {
    let focus = Focus::new(size(100, 100), point(50, 50), FocusOrigin::Recorded).unwrap();
    assert_eq!(focus.with_size(size(0, 10)), Err(ValueError::ZeroAreaSide));
    assert_eq!(focus.with_size(size(10, 0)), Err(ValueError::ZeroAreaSide));
    assert!(focus.with_size(size(10, 10)).is_ok());
    // A zero side that does not fit the other way either: the zero side
    // is checked first.
    assert_eq!(focus.with_size(size(0, 101)), Err(ValueError::ZeroAreaSide));
}

#[test]
fn a_focus_area_fits_around_its_center_by_half_its_side_rounded_up() {
    // In a frame of 100, an area of 10 (half 5) fits a center from 5 to
    // 95, and one of 11 (half 6) from 6 to 94: (side, center, accepted).
    let cases = [
        (10, 5, true),
        (10, 4, false),
        (10, 95, true),
        (10, 96, false),
        (11, 6, true),
        (11, 5, false),
        (11, 94, true),
        (11, 95, false),
    ];
    let frame = size(100, 100);
    for (side, at, accepted) in cases {
        let across = Focus::new(frame, point(at, 50), FocusOrigin::Recorded).unwrap();
        let refused = (!accepted).then_some(ValueError::AreaOffFrame);
        let across = across.with_size(size(side, 1));
        assert_eq!(across.err(), refused, "width {side} at x = {at}");
        let down = Focus::new(frame, point(50, at), FocusOrigin::Recorded).unwrap();
        let down = down.with_size(size(1, side));
        assert_eq!(down.err(), refused, "height {side} at y = {at}");
    }
}

#[test]
fn an_area_that_fits_stays_on_the_frame_with_its_left_edge_rounded_either_way() {
    let frame = Size {
        width: 12,
        height: 1000,
    };
    let mut odd = 0;
    for x in 0..=frame.width {
        let focus = Focus::new(frame, Point { x, y: 500 }, FocusOrigin::Recorded).unwrap();
        for width in 1..=frame.width {
            let Ok(focus) = focus.with_size(Size { width, height: 1 }) else {
                continue;
            };
            let x = focus.center().x;
            let up = x - width / 2;
            let down = x - width.div_ceil(2);
            assert!(up + width <= frame.width, "{width} at {x}");
            assert!(down + width <= frame.width, "{width} at {x}");
            if width % 2 == 1 {
                odd += 1;
                // Rounded up, column x has as many columns on each side.
                assert_eq!(x - up, up + width - 1 - x, "{width} at {x}");
            }
        }
    }
    assert!(odd > 0);
}

#[test]
fn a_refused_area_costs_the_focus_or_only_the_area_as_the_builder_chooses() {
    let (frame, center) = (size(100, 100), point(50, 50));
    let empty = size(0, 10);
    // With `?` on every step, the whole focus is refused.
    let whole = || Focus::new(frame, center, FocusOrigin::Recorded)?.with_size(empty);
    assert_eq!(whole(), Err(ValueError::ZeroAreaSide));
    // Falling back to the focus before the area keeps the point alone.
    let focus = Focus::new(frame, center, FocusOrigin::Recorded)
        .unwrap()
        .with_in_focus(true);
    let point_only = focus.with_size(empty).unwrap_or(focus);
    assert_eq!(point_only.center(), center);
    assert_eq!(point_only.size(), None);
    assert_eq!(point_only.in_focus(), Some(true));
}

#[test]
fn a_focus_near_the_largest_u32_follows_the_same_rules() {
    const MAX: u32 = u32::MAX;
    let frame = size(MAX, MAX);
    let new = |x, y, area: Option<u32>| {
        built(frame, point(x, y), area.map(|side| size(side, side)), None).is_ok()
    };
    // No `u32` lies past a frame of MAX, so every center is on it, the
    // far edges included; no area fits around a center there.
    assert!(new(MAX - 1, MAX - 1, None));
    assert!(new(MAX, 0, None));
    assert!(new(0, MAX, None));
    assert!(new(MAX, MAX, None));
    assert!(!new(MAX, MAX, Some(1)));

    // An area of MAX - 1, half 2^31 - 1, fits a center from 2^31 - 1 to
    // 2^31; past that, the center plus the half overflows a u32.
    let half = (MAX - 1) / 2;
    assert!(new(half, half, Some(MAX - 1)));
    assert!(new(half + 1, half + 1, Some(MAX - 1)));
    assert!(!new(half - 1, half, Some(MAX - 1)));
    assert!(!new(half + 2, half, Some(MAX - 1)));
    assert!(!new(half, half + 2, Some(MAX - 1)));

    // An area of MAX, half 2^31, fits no center.
    assert!(!new(half, half, Some(MAX)));
    assert!(!new(half + 1, half + 1, Some(MAX)));

    // One pixel from the far edges, an area of 2 (half 1) reaches them,
    // and one of 3 (half 2) would sum past MAX.
    assert!(new(MAX - 1, MAX - 1, Some(2)));
    assert!(!new(MAX - 1, MAX - 1, Some(3)));
    assert!(!new(MAX - 1, MAX - 1, Some(MAX)));
}

#[test]
fn focus_getters_return_what_was_built() {
    let unconfirmed = |origin| {
        Focus::new(size(8_256, 5_504), point(4_905, 2_461), origin)
            .unwrap()
            .with_size(size(291, 323))
            .unwrap()
    };
    // `with_in_focus` never called is `None`, and the origin is the one
    // `new` was given.
    let (recorded, table) = (FocusOrigin::Recorded, FocusOrigin::Table);
    let all = [
        (
            unconfirmed(recorded).with_in_focus(true),
            Some(true),
            recorded,
        ),
        (
            unconfirmed(recorded).with_in_focus(false),
            Some(false),
            recorded,
        ),
        (unconfirmed(recorded), None, recorded),
        (unconfirmed(table), None, table),
        (unconfirmed(table).with_in_focus(true), Some(true), table),
    ];
    for (focus, in_focus, origin) in all {
        assert_eq!(focus.frame(), size(8_256, 5_504));
        assert_eq!(focus.center(), point(4_905, 2_461));
        assert_eq!(focus.size(), Some(size(291, 323)));
        assert_eq!(focus.in_focus(), in_focus);
        assert_eq!(focus.origin(), origin);
    }
    let without_size = Focus::new(
        size(6_000, 4_000),
        point(3_000, 2_000),
        FocusOrigin::Recorded,
    )
    .unwrap();
    assert_eq!(without_size.size(), None);
    assert_eq!(without_size.in_focus(), None);
    assert_eq!(without_size.origin(), recorded);
}

#[test]
fn a_focus_keeps_the_origin_it_was_built_from() {
    for origin in all_origins() {
        let focus = Focus::new(size(100, 100), point(50, 50), origin).unwrap();
        assert_eq!(focus.origin(), origin, "{origin:?}");
        assert_eq!(focus.frame(), size(100, 100), "{origin:?}");
        assert_eq!(focus.center(), point(50, 50), "{origin:?}");
        // The other builders keep it.
        let built = focus.with_size(size(10, 10)).unwrap().with_in_focus(true);
        assert_eq!(built.origin(), origin, "{origin:?}");
        // It has no part in what `new` refuses.
        let refused = Focus::new(size(0, 100), point(0, 0), origin);
        assert_eq!(refused, Err(ValueError::ZeroFrameSide));
        let refused = Focus::new(size(100, 50), point(101, 0), origin);
        assert_eq!(refused, Err(ValueError::CenterOffFrame));
        assert!(Focus::new(size(100, 50), point(100, 50), origin).is_ok());
    }
    assert_eq!(z9_focus().origin(), FocusOrigin::Recorded);
    assert_eq!(
        z9_focus_from(FocusOrigin::Table).origin(),
        FocusOrigin::Table
    );
}

#[test]
fn a_later_area_or_confirmation_replaces_the_earlier_one() {
    let focus = Focus::new(size(100, 100), point(50, 50), FocusOrigin::Recorded)
        .unwrap()
        .with_size(size(10, 10))
        .unwrap()
        .with_in_focus(true);

    let resized = focus.with_size(size(20, 30)).unwrap();
    assert_eq!(resized.size(), Some(size(20, 30)));
    assert_eq!(resized.frame(), size(100, 100));
    assert_eq!(resized.center(), point(50, 50));
    assert_eq!(resized.in_focus(), Some(true));

    let missed = focus.with_in_focus(false);
    assert_eq!(missed.in_focus(), Some(false));
    assert_eq!(missed.frame(), size(100, 100));
    assert_eq!(missed.center(), point(50, 50));
    assert_eq!(missed.size(), Some(size(10, 10)));
    assert_eq!(missed.with_in_focus(true), focus);
}

#[test]
fn a_z9_focus_scales_onto_its_preview() {
    let preview = z9_focus().scaled_to(size(1_920, 1_280)).unwrap();
    // 4905 × 1920 / 8256 = 1140.70 and 2461 × 1280 / 5504 = 572.33;
    // 291 × 1920 / 8256 = 67.67 and 323 × 1280 / 5504 = 75.12.
    assert_eq!(preview.center(), point(1_141, 572));
    assert_eq!(preview.size(), Some(size(68, 75)));
    assert_eq!(preview.frame(), size(1_920, 1_280));
    assert_eq!(preview.in_focus(), Some(true));
}

#[test]
fn a_focus_scaled_to_its_own_frame_is_unchanged() {
    let z9 = z9_focus();
    assert_eq!(z9.scaled_to(z9.frame()), Ok(z9));
    let odd = Focus::new(size(7, 3), point(6, 0), FocusOrigin::Recorded)
        .unwrap()
        .with_in_focus(false);
    assert_eq!(odd.scaled_to(odd.frame()), Ok(odd));
    let corner = Focus::new(size(7, 3), point(7, 3), FocusOrigin::Recorded).unwrap();
    assert_eq!(corner.scaled_to(corner.frame()), Ok(corner));
}

#[test]
fn a_focus_scaled_to_one_pixel_is_on_it_without_an_area() {
    let pixel = z9_focus().scaled_to(size(1, 1)).unwrap();
    assert_eq!(pixel.frame(), size(1, 1));
    // (4905 + 4128) / 8256 rounds to 1, on the right edge, and
    // (2461 + 2752) / 5504 to 0, on the top edge: no room for an area.
    assert_eq!(pixel.center(), point(1, 0));
    assert_eq!(pixel.size(), None);
    assert_eq!(pixel.in_focus(), Some(true));
}

#[test]
fn a_scaled_focus_keeps_its_origin() {
    for origin in all_origins() {
        let focus = z9_focus_from(origin);
        let preview = focus.scaled_to(size(1_920, 1_280)).unwrap();
        assert_eq!(preview.origin(), origin, "{origin:?}");
        assert_eq!(focus.scaled_to(focus.frame()), Ok(focus));
        // A point without an area or a confirmation keeps it too.
        let bare = Focus::new(size(7, 3), point(6, 0), origin).unwrap();
        assert_eq!(bare.scaled_to(size(14, 6)).unwrap().origin(), origin);
    }
}

#[test]
fn a_focus_scales_to_no_frame_with_a_zero_side() {
    let z9 = z9_focus();
    assert_eq!(z9.scaled_to(size(0, 1_280)), Err(ValueError::ZeroFrameSide));
    assert_eq!(z9.scaled_to(size(1_920, 0)), Err(ValueError::ZeroFrameSide));
    assert_eq!(z9.scaled_to(size(0, 0)), Err(ValueError::ZeroFrameSide));
}

#[test]
fn a_scaled_focus_rounds_to_the_nearest_pixel_a_half_up() {
    let scaled = |frame, center, area, to| {
        let focus = built(frame, center, area, None).unwrap();
        let scaled = focus.scaled_to(to).unwrap();
        (scaled.center(), scaled.size())
    };
    // 1 × 2 / 4 = 0.5 rounds up to 1, on both axes.
    assert_eq!(
        scaled(size(4, 4), point(1, 1), None, size(2, 2)),
        (point(1, 1), None)
    );
    // 2 × 4 / 3 = 2.67 rounds up to 3, where cutting off the fraction
    // would give 2.
    assert_eq!(
        scaled(size(3, 3), point(2, 2), None, size(4, 4)),
        (point(3, 3), None)
    );
    // 1 × 4 / 10 = 0.4 rounds down to 0.
    assert_eq!(
        scaled(size(10, 10), point(1, 1), None, size(4, 4)),
        (point(0, 0), None)
    );
    // An area of 3 × 4 / 8 = 1.5 rounds up to 2.
    assert_eq!(
        scaled(size(8, 8), point(4, 4), Some(size(3, 3)), size(4, 4)),
        (point(2, 2), Some(size(2, 2)))
    );
}

#[test]
fn a_scaled_focus_keeps_its_center_and_trims_its_area_to_fit() {
    // The area rounds to 3, and the center to 2, which an area of 3
    // (half 2) would overflow in a frame of 3: the area is trimmed to 2.
    let focus = built(size(4, 4), point(2, 2), Some(size(4, 4)), None).unwrap();
    let scaled = focus.scaled_to(size(3, 3)).unwrap();
    assert_eq!(scaled.center(), point(2, 2));
    assert_eq!(scaled.size(), Some(size(2, 2)));

    // Only the axis that needs it is trimmed.
    let focus = built(size(4, 8), point(2, 4), Some(size(4, 4)), None).unwrap();
    let scaled = focus.scaled_to(size(3, 8)).unwrap();
    assert_eq!(scaled.center(), point(2, 4));
    assert_eq!(scaled.size(), Some(size(2, 4)));
}

#[test]
fn a_focus_scales_up_and_between_the_largest_frames() {
    const MAX: u32 = u32::MAX;
    let small = built(size(2, 2), point(1, 1), Some(size(2, 2)), None).unwrap();
    let large = small.scaled_to(size(2_000, 2_000)).unwrap();
    assert_eq!(large.center(), point(1_000, 1_000));
    assert_eq!(large.size(), Some(size(2_000, 2_000)));

    // 1 × MAX / 2 rounds up to 2^31; the area of MAX that 2 × MAX / 2
    // gives is trimmed to MAX - 1 to fit around it.
    let largest = small.scaled_to(size(MAX, MAX)).unwrap();
    assert_eq!(largest.center(), point(1 << 31, 1 << 31));
    assert_eq!(largest.size(), Some(size(MAX - 1, MAX - 1)));

    let corner = built(
        size(MAX, MAX),
        point(MAX - 1, MAX - 1),
        Some(size(2, 2)),
        None,
    )
    .unwrap();
    assert_eq!(corner.scaled_to(size(MAX, MAX)), Ok(corner));
    // (MAX - 1)² / MAX is MAX - 2 and a sliver; 2 × (MAX - 1) / MAX
    // is just under 2.
    let shrunk = corner.scaled_to(size(MAX - 1, MAX - 1)).unwrap();
    assert_eq!(shrunk.center(), point(MAX - 2, MAX - 2));
    assert_eq!(shrunk.size(), Some(size(2, 2)));

    let half = (MAX - 1) / 2;
    let widest = built(
        size(MAX, MAX),
        point(half, half),
        Some(size(MAX - 1, MAX - 1)),
        None,
    )
    .unwrap();
    let down = widest.scaled_to(size(1_000, 1_000)).unwrap();
    assert_eq!(down.center(), point(500, 500));
    assert_eq!(down.size(), Some(size(1_000, 1_000)));
}

#[test]
fn a_scaled_focus_always_satisfies_the_rules_of_its_builders() {
    // On one axis, every frame from 1 to 12 pixels, every center on it,
    // edges included, no area and every area `with_size` accepts around
    // it, scaled to every frame from 1 to 12 pixels. The other axis
    // stays a frame of 3 with the center at 1 and an area of 1.
    let mut checked = 0;
    for vertical in [false, true] {
        let on_axis = |frame: u32, center: u32, area: Option<u32>| {
            if vertical {
                (
                    size(3, frame),
                    point(1, center),
                    area.map(|side| size(1, side)),
                )
            } else {
                (
                    size(frame, 3),
                    point(center, 1),
                    area.map(|side| size(side, 1)),
                )
            }
        };
        let axis = |focus: Focus| {
            let size = focus.size();
            if vertical {
                (
                    focus.center().y,
                    size.map(|size| size.height),
                    focus.center().x,
                )
            } else {
                (
                    focus.center().x,
                    size.map(|size| size.width),
                    focus.center().y,
                )
            }
        };
        for old in 1..=12_u32 {
            for center in 0..=old {
                for area in std::iter::once(None).chain((1..=old).map(Some)) {
                    let (frame, at, area_size) = on_axis(old, center, area);
                    let Ok(focus) = built(frame, at, area_size, Some(false)) else {
                        continue;
                    };
                    for new in 1..=12_u32 {
                        let (target, _, _) = on_axis(new, 0, None);
                        let context = format!("{focus:?} to {target:?}");
                        let scaled = focus.scaled_to(target).expect(&context);
                        assert_eq!(scaled.frame(), target, "{context}");
                        assert_eq!(scaled.in_focus(), Some(false), "{context}");
                        // Built again a step at a time, it is the same.
                        assert_eq!(
                            built(
                                scaled.frame(),
                                scaled.center(),
                                scaled.size(),
                                scaled.in_focus()
                            ),
                            Ok(scaled),
                            "{context}"
                        );

                        // The nearest whole number, a half up, which is
                        // on the new frame: never moved by the trimming
                        // of the area.
                        let (got_center, got_area, other) = axis(scaled);
                        let nearest = |value: u32| (2 * value * new + old) / (2 * old);
                        assert_eq!(got_center, nearest(center), "{context}");
                        assert!(got_center <= new, "{context}");
                        assert_eq!(other, 1, "{context}");

                        // The area, at least 1, trimmed only as far as
                        // it must be to fit, and dropped only for a
                        // center on an edge.
                        match (area, got_area) {
                            (None, got) => assert_eq!(got, None, "{context}"),
                            (Some(side), Some(got)) => {
                                let rounded = nearest(side).max(1);
                                assert!(got <= rounded, "{context}");
                                let one_more = fits(got_center, got + 1, new);
                                assert!(got == rounded || !one_more, "{context}");
                            }
                            (Some(_), None) => {
                                assert!(got_center == 0 || got_center == new, "{context}");
                            }
                        }
                        checked += 1;
                    }
                }
            }
        }
    }
    // Every case was reached: 412 starting focuses on each axis, each
    // scaled 12 ways.
    assert_eq!(checked, 9_888);
}

#[test]
fn focus_equality_is_by_every_value_and_collects_in_a_set() {
    let z9 = z9_focus();
    assert_eq!(z9, z9_focus());
    let frame = size(8_256, 5_504);
    let center = point(4_905, 2_461);
    let area = Some(size(291, 323));
    let others = [
        built(size(8_257, 5_504), center, area, Some(true)),
        built(size(8_256, 5_505), center, area, Some(true)),
        built(frame, point(4_906, 2_461), area, Some(true)),
        built(frame, point(4_905, 2_462), area, Some(true)),
        built(frame, center, Some(size(292, 323)), Some(true)),
        built(frame, center, Some(size(291, 324)), Some(true)),
        built(frame, center, None, Some(true)),
        built(frame, center, area, Some(false)),
        built(frame, center, area, None),
        // The same point, placed from a table.
        built_from(FocusOrigin::Table, frame, center, area, Some(true)),
    ];
    let others: Vec<Focus> = others.into_iter().map(Result::unwrap).collect();
    for (place, other) in others.iter().enumerate() {
        assert_ne!(&z9, other, "value {place}");
    }

    let mut all = others.clone();
    all.extend([z9, z9_focus()]);
    all.extend(others.iter().copied());
    let set: std::collections::HashSet<Focus> = all.into_iter().collect();
    assert_eq!(set.len(), others.len() + 1);
}

// Every origin, in the order of its declaration. The `match` has no
// wildcard arm, so a variant added later does not compile until it is
// named here, beside the list it belongs in. Once it is in the list, the
// test below fails until its name is listed there.
fn all_origins() -> [FocusOrigin; 2] {
    let all = [FocusOrigin::Recorded, FocusOrigin::Table];
    for origin in all {
        match origin {
            FocusOrigin::Recorded | FocusOrigin::Table => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_origins(),
        FocusOrigin::name,
        &["Recorded", "Placed from a table"],
    );
}

#[test]
fn origins_order_as_their_variants_are_listed() {
    // A program may key a sorted map by the origin, and the order is a
    // promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_origins());
}

/// The list in `frame`, which came from `origin`, of `points`, each
/// added in turn; the error of the first step that refuses one.
fn list_of(
    frame: Size,
    origin: FocusOrigin,
    points: &[FocusPoint],
) -> Result<FocusPoints, ValueError> {
    points
        .iter()
        .try_fold(FocusPoints::new(frame, origin)?, |list, &point| {
            list.with_point(point)
        })
}

/// The point `focus` describes: its center, its area and whether focus
/// was confirmed, with no number. Built field by field, apart from the
/// `From` that turns a focus into a list.
fn point_of(focus: Focus) -> FocusPoint {
    FocusPoint {
        number: None,
        center: focus.center(),
        size: focus.size(),
        in_focus: focus.in_focus(),
    }
}

#[test]
fn a_list_needs_a_frame_with_no_zero_side() {
    for origin in all_origins() {
        let refused = Err(ValueError::ZeroFrameSide);
        assert_eq!(FocusPoints::new(size(0, 100), origin), refused);
        assert_eq!(FocusPoints::new(size(100, 0), origin), refused);
        assert_eq!(FocusPoints::new(size(0, 0), origin), refused);
        // A new list is empty, with no primary.
        let list = FocusPoints::new(size(1, 1), origin).unwrap();
        assert_eq!(list.frame(), size(1, 1));
        assert_eq!(list.origin(), origin);
        assert!(list.points().is_empty());
        assert_eq!(list.primary(), None);
    }
}

#[test]
fn a_point_off_the_frame_or_with_an_area_that_does_not_fit_is_refused() {
    let list = || FocusPoints::new(size(100, 50), FocusOrigin::Recorded).unwrap();
    // The far edges are on the frame; one pixel past them is not.
    let off = Err(ValueError::CenterOffFrame);
    assert!(list().with_point(FocusPoint::new(point(100, 50))).is_ok());
    assert_eq!(list().with_point(FocusPoint::new(point(101, 0))), off);
    assert_eq!(list().with_point(FocusPoint::new(point(0, 51))), off);
    // An area needs no zero side, and must fit around its center: at
    // (50, 25), 100 by 50 just fits, and a pixel more on either side
    // does not.
    let middle = FocusPoint::new(point(50, 25));
    let (empty, too_big) = (Err(ValueError::ZeroAreaSide), Err(ValueError::AreaOffFrame));
    assert_eq!(list().with_point(middle.with_size(size(0, 10))), empty);
    assert_eq!(list().with_point(middle.with_size(size(10, 0))), empty);
    assert!(list().with_point(middle.with_size(size(100, 50))).is_ok());
    assert_eq!(list().with_point(middle.with_size(size(101, 50))), too_big);
    assert_eq!(list().with_point(middle.with_size(size(100, 51))), too_big);
    // Each rule after the one broken first, broken too: the center,
    // then the area's zero side, then its fit.
    let off_and_empty = FocusPoint::new(point(101, 0)).with_size(size(0, 101));
    assert_eq!(list().with_point(off_and_empty), off);
    assert_eq!(list().with_point(middle.with_size(size(0, 101))), empty);
    // A refused point costs the list it was offered to; a clone made
    // before keeps the points added so far.
    let one = list().with_point(middle).unwrap();
    assert_eq!(one.clone().with_point(FocusPoint::new(point(101, 0))), off);
    assert_eq!(one.points(), [middle]);
    // Near the largest `u32`, as for a focus: every center is on the
    // frame, and no area fits around one on its far edges.
    const MAX: u32 = u32::MAX;
    let largest = FocusPoints::new(size(MAX, MAX), FocusOrigin::Recorded).unwrap();
    let corner = FocusPoint::new(point(MAX, MAX));
    assert!(largest.clone().with_point(corner).is_ok());
    assert_eq!(
        largest.with_point(corner.with_size(size(1, 1))),
        Err(ValueError::AreaOffFrame)
    );
}

#[test]
fn a_point_is_added_exactly_when_a_focus_of_it_could_be_built() {
    // On one axis, every frame from 1 to 8 pixels, every center from 0
    // to one past the frame, and no area or every area from 0 to two
    // more than the frame; the other axis a frame of 3, the center at
    // 1 and an area of 1. A point is added exactly when `Focus::new`
    // and `Focus::with_size` accept the same values.
    let (mut checked, mut added) = (0, 0);
    for vertical in [false, true] {
        for side in 1..=8_u32 {
            for at in 0..=side + 1 {
                for area in std::iter::once(None).chain((0..=side + 1).map(Some)) {
                    let (frame, center, area) = if vertical {
                        (size(3, side), point(1, at), area.map(|area| size(1, area)))
                    } else {
                        (size(side, 3), point(at, 1), area.map(|area| size(area, 1)))
                    };
                    let mut offered = FocusPoint::new(center).with_in_focus(true);
                    if let Some(area) = area {
                        offered = offered.with_size(area);
                    }
                    let list = list_of(frame, FocusOrigin::Recorded, &[offered]);
                    let focus = built(frame, center, area, Some(true));
                    let context = format!("{frame:?}, {center:?}, {area:?}");
                    assert_eq!(list.as_ref().err(), focus.as_ref().err(), "{context}");
                    if let Ok(list) = list {
                        assert_eq!(list.points(), [offered], "{context}");
                        added += 1;
                    }
                    checked += 1;
                }
            }
        }
    }
    // Every case was reached, on both axes, and some of each kind.
    assert_eq!(checked, 864);
    assert!(added > 0 && added < checked, "{added} of {checked}");
}

#[test]
fn the_primary_is_the_index_of_a_point_added_so_far() {
    let first = FocusPoint::new(point(10, 10));
    let second = FocusPoint::new(point(20, 20)).with_number(2);
    let empty = FocusPoints::new(size(100, 100), FocusOrigin::Recorded).unwrap();
    let refused = Err(ValueError::PointIndexOutOfRange);
    assert_eq!(empty.clone().with_primary_index(0), refused);
    let list = list_of(size(100, 100), FocusOrigin::Recorded, &[first, second]).unwrap();
    assert_eq!(list.primary(), None);
    assert_eq!(list.clone().with_primary_index(2), refused);
    assert_eq!(list.clone().with_primary_index(usize::MAX), refused);
    assert_eq!(
        list.clone().with_primary_index(0).unwrap().primary(),
        Some(first)
    );
    let marked = list.with_primary_index(1).unwrap();
    assert_eq!(marked.primary(), Some(second));
    // A later primary replaces the earlier one, and a point added
    // after it leaves it as it was.
    assert_eq!(
        marked.clone().with_primary_index(0).unwrap().primary(),
        Some(first)
    );
    let longer = marked.with_point(FocusPoint::new(point(30, 30))).unwrap();
    assert_eq!(longer.primary(), Some(second));
    assert_eq!(longer.points().len(), 3);
}

#[test]
fn the_primary_index_tells_the_primary_apart_from_equal_points() {
    let twin = FocusPoint::new(point(10, 10)).with_number(1);
    let list = list_of(size(100, 100), FocusOrigin::Table, &[twin, twin, twin]).unwrap();
    assert_eq!(list.primary_index(), None);
    for index in 0..3 {
        let marked = list.clone().with_primary_index(index).unwrap();
        assert_eq!(marked.primary_index(), Some(index), "{index}");
        // Every point equals the primary, so only the index says which
        // of them it is.
        assert_eq!(marked.primary(), Some(twin), "{index}");
        let scaled = marked.scaled_to(size(50, 50)).unwrap();
        assert_eq!(scaled.primary_index(), Some(index), "{index}");
    }
    // A later primary replaces the earlier one.
    let remarked = list
        .with_primary_index(2)
        .unwrap()
        .with_primary_index(0)
        .unwrap();
    assert_eq!(remarked.primary_index(), Some(0));
}

#[test]
fn a_point_reads_back_what_was_built_and_a_later_value_replaces_an_earlier_one() {
    let bare = FocusPoint::new(point(3_008, 2_008));
    assert_eq!(bare.number(), None);
    assert_eq!(bare.center(), point(3_008, 2_008));
    assert_eq!(bare.size(), None);
    assert_eq!(bare.in_focus(), None);
    let full = bare
        .with_number(1)
        .with_size(size(1, 1))
        .with_in_focus(false)
        .with_number(21)
        .with_size(size(164, 164))
        .with_in_focus(true);
    assert_eq!(full.number(), Some(21));
    assert_eq!(full.center(), point(3_008, 2_008));
    assert_eq!(full.size(), Some(size(164, 164)));
    assert_eq!(full.in_focus(), Some(true));
    // A size is stored as given, even one no frame takes: a list
    // checks it when the point is added.
    assert_eq!(
        bare.with_size(size(0, u32::MAX)).size(),
        Some(size(0, u32::MAX))
    );
}

#[test]
fn a_focus_is_a_list_of_one_point_its_primary() {
    let bare = Focus::new(size(7, 3), point(6, 0), FocusOrigin::Recorded).unwrap();
    for origin in all_origins() {
        for focus in [z9_focus(), z9_focus().with_in_focus(false), bare] {
            let focus = again_from(origin, focus);
            let list = FocusPoints::from(focus);
            let only = point_of(focus);
            assert_eq!(list.frame(), focus.frame(), "{focus:?}");
            assert_eq!(list.origin(), origin, "{focus:?}");
            assert_eq!(list.points(), [only], "{focus:?}");
            assert_eq!(list.primary(), Some(only), "{focus:?}");
            // The same list as the builders make, and its primary is
            // the focus given.
            let built = list_of(focus.frame(), origin, &[only])
                .and_then(|built| built.with_primary_index(0));
            assert_eq!(built.as_ref(), Ok(&list), "{focus:?}");
            assert_eq!(list.primary_focus(), Some(focus), "{focus:?}");
        }
    }
}

#[test]
fn the_primary_focus_is_the_primary_point_in_the_lists_frame_with_its_origin() {
    let first = FocusPoint::new(point(100, 100)).with_number(1);
    let second = FocusPoint::new(point(4_905, 2_461))
        .with_number(2)
        .with_size(size(291, 323))
        .with_in_focus(true);
    for origin in all_origins() {
        let list = list_of(size(8_256, 5_504), origin, &[first, second]).unwrap();
        // No primary, no focus.
        assert_eq!(list.primary_focus(), None, "{origin:?}");
        let on_second = list.clone().with_primary_index(1).unwrap().primary_focus();
        assert_eq!(on_second, Some(z9_focus_from(origin)), "{origin:?}");
        let on_first = list.with_primary_index(0).unwrap().primary_focus().unwrap();
        assert_eq!(on_first.frame(), size(8_256, 5_504), "{origin:?}");
        assert_eq!(on_first.center(), point(100, 100), "{origin:?}");
        assert_eq!(on_first.size(), None, "{origin:?}");
        assert_eq!(on_first.in_focus(), None, "{origin:?}");
        assert_eq!(on_first.origin(), origin, "{origin:?}");
    }
}

#[test]
fn a_list_scales_onto_a_preview() {
    // The Z 9's point, as `a_z9_focus_scales_onto_its_preview` scales
    // it, and a second point at the frame's middle with no area.
    let list = list_of(
        size(8_256, 5_504),
        FocusOrigin::Recorded,
        &[
            FocusPoint::new(point(4_128, 2_752)).with_number(5),
            point_of(z9_focus()),
        ],
    )
    .and_then(|list| list.with_primary_index(1))
    .unwrap();
    let preview = list.scaled_to(size(1_920, 1_280)).unwrap();
    assert_eq!(preview.frame(), size(1_920, 1_280));
    assert_eq!(
        preview.points(),
        [
            FocusPoint::new(point(960, 640)).with_number(5),
            FocusPoint::new(point(1_141, 572))
                .with_size(size(68, 75))
                .with_in_focus(true),
        ]
    );
    assert_eq!(preview.primary(), preview.points().get(1).copied());
    assert_eq!(preview.origin(), FocusOrigin::Recorded);
}

#[test]
fn a_list_scaled_to_its_own_frame_is_unchanged_and_to_a_zero_side_is_none() {
    for origin in all_origins() {
        let list = FocusPoints::from(z9_focus_from(origin))
            .with_point(FocusPoint::new(point(8_256, 0)).with_number(3))
            .unwrap();
        assert_eq!(list.scaled_to(list.frame()), Ok(list.clone()), "{origin:?}");
        let refused = Err(ValueError::ZeroFrameSide);
        assert_eq!(list.scaled_to(size(0, 1_280)), refused, "{origin:?}");
        assert_eq!(list.scaled_to(size(1_920, 0)), refused, "{origin:?}");
        assert_eq!(list.scaled_to(size(0, 0)), refused, "{origin:?}");
    }
    // A list without points or a primary scales too.
    let empty = FocusPoints::new(size(7, 3), FocusOrigin::Recorded).unwrap();
    let scaled = empty.scaled_to(size(14, 6)).unwrap();
    assert!(scaled.points().is_empty());
    assert_eq!(scaled.primary(), None);
    assert_eq!(scaled.frame(), size(14, 6));
}

#[test]
fn a_list_scales_each_point_as_a_focus_is_scaled() {
    // Across, every frame from 1 to 8 pixels and every focus that can be
    // built on it, every center and no area or every area that fits,
    // down a frame of 3 with the center at 1 and an area of 1. Each is
    // the primary of a list beside a numbered point without an area,
    // and the list is scaled to frames from 1 by 8 to 8 by 1: each of
    // its points is the focus it describes, scaled.
    let mut checked = 0;
    for old in 1..=8_u32 {
        for center in 0..=old {
            for area in std::iter::once(None).chain((1..=old).map(Some)) {
                let frame = size(old, 3);
                let area = area.map(|side| size(side, 1));
                let Ok(focus) = built(frame, point(center, 1), area, Some(true)) else {
                    continue;
                };
                let points = [
                    FocusPoint::new(point(old - center, 2)).with_number(9),
                    point_of(focus).with_number(7),
                ];
                let list = list_of(frame, FocusOrigin::Table, &points)
                    .and_then(|list| list.with_primary_index(1))
                    .unwrap();
                for new in 1..=8_u32 {
                    let target = size(new, 9 - new);
                    let context = format!("{list:?} to {target:?}");
                    let scaled = list.scaled_to(target).expect(&context);
                    assert_eq!(scaled.frame(), target, "{context}");
                    assert_eq!(scaled.origin(), FocusOrigin::Table, "{context}");
                    assert_eq!(scaled.points().len(), 2, "{context}");
                    assert_eq!(
                        scaled.primary(),
                        scaled.points().get(1).copied(),
                        "{context}"
                    );
                    for (got, was) in scaled.points().iter().zip(&points) {
                        let as_focus = built(frame, was.center(), was.size(), was.in_focus())
                            .and_then(|focus| focus.scaled_to(target))
                            .expect(&context);
                        let number = was.number().expect("numbered");
                        assert_eq!(*got, point_of(as_focus).with_number(number), "{context}");
                    }
                    assert_eq!(
                        scaled.primary_focus(),
                        again_from(FocusOrigin::Table, focus).scaled_to(target).ok(),
                        "{context}"
                    );
                    checked += 1;
                }
            }
        }
    }
    // Every case was reached: 144 starting focuses, each scaled 8
    // ways.
    assert_eq!(checked, 1_152);
}

#[test]
fn focus_points_equality_is_by_every_value_and_collects_in_a_set() {
    use FocusOrigin::{Recorded, Table};
    let (a, b) = (
        FocusPoint::new(point(10, 10)),
        FocusPoint::new(point(20, 20)),
    );
    let list = |frame, origin, points: &[FocusPoint], primary| {
        let mut list = list_of(frame, origin, points).unwrap();
        if let Some(primary) = primary {
            list = list.with_primary_index(primary).unwrap();
        }
        list
    };
    let frame = size(100, 100);
    let base = list(frame, Recorded, &[a, b], Some(0));
    assert_eq!(base, list(frame, Recorded, &[a, b], Some(0)));
    let others = [
        list(size(101, 100), Recorded, &[a, b], Some(0)),
        list(size(100, 101), Recorded, &[a, b], Some(0)),
        list(frame, Table, &[a, b], Some(0)),
        // The same points in the other order.
        list(frame, Recorded, &[b, a], Some(0)),
        list(frame, Recorded, &[a], Some(0)),
        list(frame, Recorded, &[a, b, a], Some(0)),
        list(frame, Recorded, &[a, b], Some(1)),
        list(frame, Recorded, &[a, b], None),
        // A point that differs in one value.
        list(frame, Recorded, &[a.with_number(1), b], Some(0)),
        list(
            frame,
            Recorded,
            &[a, FocusPoint::new(point(20, 21))],
            Some(0),
        ),
        list(frame, Recorded, &[a.with_size(size(2, 2)), b], Some(0)),
        list(frame, Recorded, &[a.with_in_focus(false), b], Some(0)),
    ];
    for (place, other) in others.iter().enumerate() {
        assert_ne!(&base, other, "value {place}");
    }

    let mut all = others.to_vec();
    all.extend([base.clone(), base.clone()]);
    all.extend(others.iter().cloned());
    let set: std::collections::HashSet<FocusPoints> = all.into_iter().collect();
    assert_eq!(set.len(), others.len() + 1);
}

/// The D600's frame, its full-size output, and the box of every one of
/// its points, as the record of my D600 in the NEF format notes
/// gives them.
const D600_FRAME: Size = Size {
    width: 6_016,
    height: 4_016,
};
const D600_BOX: Size = Size {
    width: 164,
    height: 164,
};

/// The D600's point `number`, centered at (x, y), with the D600's box.
const fn d600(number: u16, x: u32, y: u32) -> FocusLayoutPoint {
    FocusLayoutPoint::new(number, Point { x, y }, D600_BOX)
}

/// Point 1, centered at (x, y), with a box `width` by `height`.
const fn first(x: u32, y: u32, width: u32, height: u32) -> FocusLayoutPoint {
    FocusLayoutPoint::new(1, Point { x, y }, Size { width, height })
}

/// Three points of the D600's layout, from the same record: the center
/// point, 1; the top point of the left one of the three middle columns,
/// 13; and the top point of the leftmost column, 38.
static D600_THREE: [FocusLayoutPoint; 3] = [
    d600(1, 3_008, 2_007),
    d600(13, 2_768, 1_503),
    d600(38, 1_812, 1_705),
];

/// The layout of [`D600_THREE`] in the D600's frame.
fn d600_three() -> FocusLayout {
    FocusLayout::new("NIKON D600", D600_FRAME, &D600_THREE).unwrap()
}

#[test]
fn a_layout_needs_a_frame_with_no_zero_side() {
    // A point in the middle of a 2 by 2 frame, with a box of 2 by 2,
    // fits it. No box fits a frame with a zero side either, so the
    // frame's rule and the box's both refuse these.
    static MIDDLE: [FocusLayoutPoint; 1] = [first(1, 1, 2, 2)];
    let refused = Err(ValueError::ZeroFrameSide);
    assert_eq!(FocusLayout::new("A", size(0, 2), &MIDDLE), refused);
    assert_eq!(FocusLayout::new("A", size(2, 0), &MIDDLE), refused);
    assert_eq!(FocusLayout::new("A", size(0, 0), &MIDDLE), refused);
    assert!(FocusLayout::new("A", size(2, 2), &MIDDLE).is_ok());
    for frame in [size(0, 4_016), size(6_016, 0)] {
        let layout = FocusLayout::new("NIKON D600", frame, &D600_THREE);
        assert_eq!(layout, refused, "{frame:?}");
    }
    // A zero side and no points: the frame is checked first.
    assert_eq!(FocusLayout::new("A", size(0, 2), &[]), refused);
}

#[test]
fn a_layout_needs_at_least_one_point() {
    assert_eq!(
        FocusLayout::new("NIKON D600", D600_FRAME, &[]),
        Err(ValueError::NoPoints)
    );
    static CENTER: [FocusLayoutPoint; 1] = [d600(1, 3_008, 2_007)];
    let one = FocusLayout::new("NIKON D600", D600_FRAME, &CENTER).unwrap();
    assert_eq!(one.points(), CENTER);
}

#[test]
fn a_layout_point_needs_a_number_above_zero_that_no_other_has() {
    let new =
        |points: &'static [FocusLayoutPoint]| FocusLayout::new("NIKON D600", D600_FRAME, points);
    // Nikon writes 0 for no point: refused alone, or after a good
    // point.
    static ZERO: [FocusLayoutPoint; 1] = [d600(0, 3_008, 2_007)];
    static ZERO_LAST: [FocusLayoutPoint; 2] = [d600(1, 3_008, 2_007), d600(0, 2_768, 1_503)];
    let refused = Err(ValueError::PointNumbersNotRising);
    assert_eq!(new(&ZERO), refused);
    assert_eq!(new(&ZERO_LAST), refused);
    // A number given twice, at two places apart in the list, or as the
    // same point twice in a row.
    static APART: [FocusLayoutPoint; 3] = [
        d600(1, 3_008, 2_007),
        d600(13, 2_768, 1_503),
        d600(1, 1_812, 1_705),
    ];
    static TWICE: [FocusLayoutPoint; 2] = [d600(38, 1_812, 1_705), d600(38, 1_812, 1_705)];
    assert_eq!(new(&APART), refused);
    assert_eq!(new(&TWICE), refused);
    // Any other rising numbers, with gaps, the largest included, and
    // numbers past a byte: 257 is not 1, though their low bytes agree,
    // and is refused when given twice.
    static ANY: [FocusLayoutPoint; 4] = [
        d600(1, 1_812, 1_705),
        d600(2, 2_768, 1_503),
        d600(257, 2_768, 1_503),
        d600(u16::MAX, 3_008, 2_007),
    ];
    assert_eq!(new(&ANY).map(|layout| layout.points()), Ok(&ANY[..]));
    static TWICE_PAST_A_BYTE: [FocusLayoutPoint; 3] = [
        d600(1, 3_008, 2_007),
        d600(257, 2_768, 1_503),
        d600(257, 1_812, 1_705),
    ];
    assert_eq!(new(&TWICE_PAST_A_BYTE), refused);
    assert!(new(&D600_THREE).is_ok());
}

#[test]
fn a_layout_lists_its_points_in_rising_number_order() {
    let new =
        |points: &'static [FocusLayoutPoint]| FocusLayout::new("NIKON D600", D600_FRAME, points);
    // Two points the wrong way round, one out of place among three,
    // and the largest number before a small one.
    static FALLING: [FocusLayoutPoint; 2] = [d600(2, 3_008, 2_007), d600(1, 2_768, 1_503)];
    static ONE_OUT: [FocusLayoutPoint; 3] = [
        d600(13, 2_768, 1_503),
        d600(1, 3_008, 2_007),
        d600(38, 1_812, 1_705),
    ];
    static LARGEST_FIRST: [FocusLayoutPoint; 2] =
        [d600(u16::MAX, 3_008, 2_007), d600(257, 2_768, 1_503)];
    let refused = Err(ValueError::PointNumbersNotRising);
    assert_eq!(new(&FALLING), refused);
    assert_eq!(new(&ONE_OUT), refused);
    assert_eq!(new(&LARGEST_FIRST), refused);
    // The same points in rising order.
    static RISING: [FocusLayoutPoint; 2] = [d600(1, 2_768, 1_503), d600(2, 3_008, 2_007)];
    assert!(new(&RISING).is_ok());
}

#[test]
fn a_layout_reports_the_first_rule_broken_in_its_documented_order() {
    let frame = size(100, 50);
    // In one point: a number of 0 off the frame, a center off the frame
    // with a box of zero width, and a box of zero width too tall to fit.
    static ZERO_AND_OFF: [FocusLayoutPoint; 1] = [FocusLayoutPoint::new(
        0,
        Point { x: 101, y: 25 },
        Size {
            width: 2,
            height: 2,
        },
    )];
    static OFF_AND_EMPTY: [FocusLayoutPoint; 1] = [first(101, 25, 0, 2)];
    static EMPTY_AND_TALL: [FocusLayoutPoint; 1] = [first(50, 25, 0, 51)];
    let new = |points| FocusLayout::new("A", frame, points);
    assert_eq!(new(&ZERO_AND_OFF), Err(ValueError::PointNumbersNotRising));
    assert_eq!(new(&OFF_AND_EMPTY), Err(ValueError::CenterOffFrame));
    assert_eq!(new(&EMPTY_AND_TALL), Err(ValueError::ZeroAreaSide));
    // Across points, the first point that breaks a rule: here the
    // first, whose box does not fit, before the second, numbered 1
    // again.
    static TALL_THEN_TWICE: [FocusLayoutPoint; 2] = [
        first(50, 25, 2, 51),
        FocusLayoutPoint::new(
            1,
            Point { x: 50, y: 25 },
            Size {
                width: 2,
                height: 2,
            },
        ),
    ];
    assert_eq!(new(&TALL_THEN_TWICE), Err(ValueError::AreaOffFrame));
}

#[test]
fn a_layout_point_lies_inside_the_frame_by_the_rules_of_a_focus() {
    // In a frame of 100 by 50: a center off the frame, a box with a
    // zero side, and a box that does not fit around its center, each
    // refused; at (50, 25), a box of 100 by 50 just fits, and one a
    // pixel larger either way does not.
    static OFF_ACROSS: [FocusLayoutPoint; 1] = [first(101, 25, 2, 2)];
    static OFF_DOWN: [FocusLayoutPoint; 1] = [first(50, 51, 2, 2)];
    static NO_WIDTH: [FocusLayoutPoint; 1] = [first(50, 25, 0, 10)];
    static NO_HEIGHT: [FocusLayoutPoint; 1] = [first(50, 25, 10, 0)];
    static TOO_WIDE: [FocusLayoutPoint; 1] = [first(50, 25, 101, 50)];
    static TOO_TALL: [FocusLayoutPoint; 1] = [first(50, 25, 100, 51)];
    static WHOLE: [FocusLayoutPoint; 1] = [first(50, 25, 100, 50)];
    let frame = size(100, 50);
    for (refused, err) in [
        (&OFF_ACROSS, ValueError::CenterOffFrame),
        (&OFF_DOWN, ValueError::CenterOffFrame),
        (&NO_WIDTH, ValueError::ZeroAreaSide),
        (&NO_HEIGHT, ValueError::ZeroAreaSide),
        (&TOO_WIDE, ValueError::AreaOffFrame),
        (&TOO_TALL, ValueError::AreaOffFrame),
    ] {
        assert_eq!(
            FocusLayout::new("A", frame, refused),
            Err(err),
            "{refused:?}"
        );
    }
    assert!(FocusLayout::new("A", frame, &WHOLE).is_ok());

    // A point that does not fit costs the layout wherever it is in the
    // list: here the last, one pixel past the D600's frame.
    static LAST_OFF: [FocusLayoutPoint; 3] = [
        d600(1, 3_008, 2_007),
        d600(13, 2_768, 1_503),
        d600(38, 6_017, 1_705),
    ];
    assert_eq!(
        FocusLayout::new("NIKON D600", D600_FRAME, &LAST_OFF),
        Err(ValueError::CenterOffFrame)
    );

    // On one axis, every frame from 1 to 8 pixels, every center from 0
    // to one past the frame and every box from 0 to two more than the
    // frame; the other axis a frame of 3, the center at 1 and a box of
    // 2. A one-point layout is built exactly when `Focus::new` and
    // `Focus::with_size` accept the same values: the edges are on the
    // frame, and a box fits by half its side rounded up. Each point is
    // leaked, to make the `'static` slice a layout borrows.
    let (mut checked, mut built) = (0, 0);
    for vertical in [false, true] {
        for side in 1..=8_u32 {
            for at in 0..=side + 1 {
                for area in 0..=side + 1 {
                    let (frame, point) = if vertical {
                        (size(3, side), first(1, at, 2, area))
                    } else {
                        (size(side, 3), first(at, 1, area, 2))
                    };
                    let points: &'static [FocusLayoutPoint] = vec![point].leak();
                    let layout = FocusLayout::new("A", frame, points);
                    let focus = Focus::new(frame, point.center(), FocusOrigin::Recorded)
                        .and_then(|focus| focus.with_size(point.size()));
                    let context = format!("{frame:?}, {point:?}");
                    assert_eq!(layout.err(), focus.err(), "{context}");
                    built += usize::from(layout.is_ok());
                    checked += 1;
                }
            }
        }
    }
    // Every case was reached, on both axes, and some of each kind:
    // (side + 2)² cases for each side, 380 on each axis.
    assert_eq!(checked, 760);
    assert!(built > 0 && built < checked, "{built} of {checked}");
}

#[test]
fn layout_getters_return_what_was_built() {
    let layout = d600_three();
    assert_eq!(layout.recorded_model(), "NIKON D600");
    assert_eq!(layout.frame(), D600_FRAME);
    assert_eq!(layout.points(), D600_THREE);
    // The points are borrowed as given, in their order, not copied.
    assert_eq!(layout.points().as_ptr(), D600_THREE.as_ptr());
    let read: Vec<(u16, Point, Size)> = layout
        .points()
        .iter()
        .map(|point| (point.number(), point.center(), point.size()))
        .collect();
    assert_eq!(
        read,
        [
            (1, point(3_008, 2_007), size(164, 164)),
            (13, point(2_768, 1_503), size(164, 164)),
            (38, point(1_812, 1_705), size(164, 164)),
        ]
    );
    // A point keeps what it was built with, even values no layout
    // takes: a layout checks them.
    let any = FocusLayoutPoint::new(0, point(u32::MAX, 0), size(0, u32::MAX));
    assert_eq!(
        (any.number(), any.center(), any.size()),
        (0, point(u32::MAX, 0), size(0, u32::MAX))
    );
}

#[test]
fn a_layout_point_is_found_by_its_number() {
    let layout = d600_three();
    for (number, x, y) in [(1, 3_008, 2_007), (13, 2_768, 1_503), (38, 1_812, 1_705)] {
        let found = layout.point(number);
        assert_eq!(found, Some(d600(number, x, y)), "{number}");
    }
    // No point is numbered 0, and these three leave out 2, 39 and
    // every number past the D600's, 257 among them, whose low byte is
    // 1's.
    for number in [0, 2, 39, 255, 257, u16::MAX] {
        assert_eq!(layout.point(number), None, "{number}");
    }

    // Every layout of the first one to seven of these points, so that
    // the point asked for is first, last and between, in layouts of
    // an odd and an even count: each of its points is found, with its
    // own center, and no other number is, those before the first,
    // between two points and past the last among them.
    static SPREAD: [FocusLayoutPoint; 7] = [
        d600(1, 3_008, 2_007),
        d600(2, 2_768, 1_503),
        d600(13, 1_812, 1_705),
        d600(38, 3_008, 1_503),
        d600(255, 2_768, 2_007),
        d600(257, 1_812, 1_503),
        d600(u16::MAX, 3_008, 1_705),
    ];
    let absent = [0, 3, 12, 14, 39, 254, 256, 258, u16::MAX - 1];
    for count in 1..=SPREAD.len() {
        let points = &SPREAD[..count];
        let layout = FocusLayout::new("NIKON D600", D600_FRAME, points).unwrap();
        for point in points {
            let number = point.number();
            assert_eq!(layout.point(number), Some(*point), "{number} of {count}");
        }
        for point in &SPREAD[count..] {
            let number = point.number();
            assert_eq!(layout.point(number), None, "{number} past {count}");
        }
        for number in absent {
            assert_eq!(layout.point(number), None, "{number} in {count}");
        }
    }
}

#[test]
fn layout_equality_is_by_every_value() {
    // The same three points in another array: equal, for the points
    // are compared by their values, not by where they are stored.
    static AGAIN: [FocusLayoutPoint; 3] = [
        d600(1, 3_008, 2_007),
        d600(13, 2_768, 1_503),
        d600(38, 1_812, 1_705),
    ];
    let base = d600_three();
    let again = FocusLayout::new("NIKON D600", D600_FRAME, &AGAIN).unwrap();
    assert_ne!(AGAIN.as_ptr(), D600_THREE.as_ptr());
    assert_eq!(base, again);

    // One point's center moved by a pixel, its number changed, its box
    // changed; one point fewer.
    static MOVED: [FocusLayoutPoint; 3] = [
        d600(1, 3_008, 2_007),
        d600(13, 2_768, 1_503),
        d600(38, 1_813, 1_705),
    ];
    static RENUMBERED: [FocusLayoutPoint; 3] = [
        d600(1, 3_008, 2_007),
        d600(13, 2_768, 1_503),
        d600(39, 1_812, 1_705),
    ];
    static RESIZED: [FocusLayoutPoint; 3] = [
        d600(1, 3_008, 2_007),
        d600(13, 2_768, 1_503),
        FocusLayoutPoint::new(
            38,
            Point { x: 1_812, y: 1_705 },
            Size {
                width: 164,
                height: 166,
            },
        ),
    ];
    let others = [
        FocusLayout::new("NIKON D610", D600_FRAME, &D600_THREE),
        FocusLayout::new("NIKON D600", size(6_017, 4_016), &D600_THREE),
        FocusLayout::new("NIKON D600", size(6_016, 4_017), &D600_THREE),
        FocusLayout::new("NIKON D600", D600_FRAME, &MOVED),
        FocusLayout::new("NIKON D600", D600_FRAME, &RENUMBERED),
        FocusLayout::new("NIKON D600", D600_FRAME, &RESIZED),
        FocusLayout::new("NIKON D600", D600_FRAME, &D600_THREE[..2]),
    ];
    let others: Vec<FocusLayout> = others.into_iter().map(Result::unwrap).collect();
    for (place, other) in others.iter().enumerate() {
        assert_ne!(&base, other, "value {place}");
    }

    let mut all = others.clone();
    all.extend([base, again]);
    all.extend(others.iter().copied());
    let set: std::collections::HashSet<FocusLayout> = all.into_iter().collect();
    assert_eq!(set.len(), others.len() + 1);
}

/// The D600's DX window: the centered 3936 by 2624 window of its
/// frame, at the origin (1040, 696).
const D600_DX: Size = Size {
    width: 3_936,
    height: 2_624,
};

/// [`D600_THREE`] placed on the DX window: each center less the
/// window's origin.
fn d600_three_on_dx() -> PlacedFocusLayout {
    PlacedFocusLayout::new(
        D600_DX,
        vec![
            d600(1, 1_968, 1_311),
            d600(13, 1_728, 807),
            d600(38, 772, 1_009),
        ],
    )
    .unwrap()
}

#[test]
fn a_placed_layout_checks_its_points_by_the_rules_of_a_layout() {
    // Arrays the layout tests refuse, and two they take, give the
    // placed layout the same answer: the two check their points by one
    // function.
    static ZERO: [FocusLayoutPoint; 1] = [d600(0, 3_008, 2_007)];
    static FALLING: [FocusLayoutPoint; 2] = [d600(2, 3_008, 2_007), d600(1, 2_768, 1_503)];
    static TWICE: [FocusLayoutPoint; 2] = [d600(38, 1_812, 1_705), d600(38, 1_812, 1_705)];
    static OFF_ACROSS: [FocusLayoutPoint; 1] = [first(6_017, 25, 2, 2)];
    static NO_HEIGHT: [FocusLayoutPoint; 1] = [first(50, 25, 10, 0)];
    static TOO_TALL: [FocusLayoutPoint; 1] = [first(50, 25, 2, 51)];
    static FITS: [FocusLayoutPoint; 1] = [first(50, 25, 100, 50)];
    let cases: [(&'static [FocusLayoutPoint], Result<(), ValueError>); 8] = [
        (&ZERO, Err(ValueError::PointNumbersNotRising)),
        (&FALLING, Err(ValueError::PointNumbersNotRising)),
        (&TWICE, Err(ValueError::PointNumbersNotRising)),
        (&OFF_ACROSS, Err(ValueError::CenterOffFrame)),
        (&NO_HEIGHT, Err(ValueError::ZeroAreaSide)),
        (&TOO_TALL, Err(ValueError::AreaOffFrame)),
        (&FITS, Ok(())),
        (&D600_THREE, Ok(())),
    ];
    for (points, expected) in cases {
        let layout = FocusLayout::new("NIKON D600", D600_FRAME, points).map(|_| ());
        let placed = PlacedFocusLayout::new(D600_FRAME, points.to_vec()).map(|_| ());
        assert_eq!(layout, expected, "layout {points:?}");
        assert_eq!(placed, expected, "placed {points:?}");
    }
}

#[test]
fn a_placed_layout_reports_the_first_rule_broken_in_its_documented_order() {
    let frame = size(100, 50);
    let new = |points: &[FocusLayoutPoint]| PlacedFocusLayout::new(frame, points.to_vec());
    // A zero side before any point: this point breaks every rule.
    let broken = FocusLayoutPoint::new(0, point(101, 25), size(0, 2));
    for side in [size(0, 50), size(100, 0), size(0, 0)] {
        for points in [vec![broken], Vec::new()] {
            assert_eq!(
                PlacedFocusLayout::new(side, points),
                Err(ValueError::ZeroFrameSide),
                "{side:?}"
            );
        }
    }
    // In one point: a number of 0 off the frame, a center off the frame
    // with a box of zero width, a box of zero width too tall to fit,
    // and a box too tall to fit.
    assert_eq!(new(&[broken]), Err(ValueError::PointNumbersNotRising));
    let checks = [
        (first(101, 25, 0, 2), ValueError::CenterOffFrame),
        (first(50, 25, 0, 51), ValueError::ZeroAreaSide),
        (first(50, 25, 2, 51), ValueError::AreaOffFrame),
    ];
    for (point, err) in checks {
        assert_eq!(new(&[point]), Err(err), "{point:?}");
    }
    // Across points, the first point that breaks a rule: the first,
    // whose box does not fit, before the second, numbered 1 again;
    // then a good point before one numbered 1 again.
    let good = first(50, 25, 2, 2);
    assert_eq!(
        new(&[first(50, 25, 2, 51), good]),
        Err(ValueError::AreaOffFrame)
    );
    assert_eq!(new(&[good, good]), Err(ValueError::PointNumbersNotRising));
}

#[test]
fn a_placed_layout_may_hold_no_points() {
    let empty = PlacedFocusLayout::new(D600_DX, Vec::new()).unwrap();
    assert_eq!(empty.frame(), D600_DX);
    assert!(empty.points().is_empty());
    assert_eq!(empty.point(1), None);
    let scaled = empty.scaled_to(size(984, 656)).unwrap();
    assert_eq!(scaled.frame(), size(984, 656));
    assert!(scaled.points().is_empty());
}

#[test]
fn placed_layout_getters_return_what_was_built() {
    let layout = d600_three_on_dx();
    assert_eq!(layout.frame(), D600_DX);
    assert_eq!(
        layout.points(),
        [
            d600(1, 1_968, 1_311),
            d600(13, 1_728, 807),
            d600(38, 772, 1_009)
        ]
    );
    for point in layout.points() {
        assert_eq!(layout.point(point.number()), Some(*point));
    }
    // The body has points 2, 12, 37 and 39, and no point 0 or 40: none
    // of them is among these three.
    for number in [0, 2, 12, 14, 37, 39, 40, u16::MAX] {
        assert_eq!(layout.point(number), None, "{number}");
    }
}

#[test]
fn a_placed_layout_scaled_to_its_own_frame_is_unchanged_and_to_a_zero_side_is_refused() {
    let layout = d600_three_on_dx();
    assert_eq!(layout.scaled_to(D600_DX), Ok(layout.clone()));
    let refused = Err(ValueError::ZeroFrameSide);
    assert_eq!(layout.scaled_to(size(0, 656)), refused);
    assert_eq!(layout.scaled_to(size(984, 0)), refused);
    assert_eq!(layout.scaled_to(size(0, 0)), refused);
}

#[test]
fn a_placed_layout_scales_each_point_as_a_list_scales_it() {
    // The three D600 points on the DX window, and on every frame of 1
    // to 6 by 1 to 4 every point that fits it with a box 2 high, each
    // scaled to frames of 1 to 9 by 1 to 9 and to three larger sizes:
    // each point is the point a list of the same points gives, scaled,
    // and the points left out are exactly the list's that keep no
    // area.
    let mut layouts = vec![d600_three_on_dx()];
    for width in 1..=6_u32 {
        for height in 1..=4_u32 {
            let frame = size(width, height);
            let mut points = Vec::new();
            for x in 0..=width {
                for y in 0..=height {
                    for side in 1..=width {
                        if check_point(frame, point(x, y), Some(size(side, 2))).is_ok() {
                            let number = u16::try_from(points.len() + 1).unwrap();
                            let center = point(x, y);
                            points.push(FocusLayoutPoint::new(number, center, size(side, 2)));
                        }
                    }
                }
            }
            layouts.push(PlacedFocusLayout::new(frame, points).unwrap());
        }
    }
    let targets: Vec<Size> = (1..=9_u32)
        .flat_map(|width| (1..=9_u32).map(move |height| size(width, height)))
        .chain([size(984, 656), size(1_968, 1_312), size(6_016, 4_016)])
        .collect();
    let (mut kept, mut left_out) = (0, 0);
    for layout in &layouts {
        let mut list = FocusPoints::new(layout.frame(), FocusOrigin::Table).unwrap();
        for point in layout.points() {
            let point = FocusPoint::new(point.center())
                .with_number(point.number())
                .with_size(point.size());
            list = list.with_point(point).unwrap();
        }
        for &target in &targets {
            let context = format!("{layout:?} to {target:?}");
            let scaled = layout.scaled_to(target).expect(&context);
            assert_eq!(scaled.frame(), target, "{context}");
            let expected: Vec<FocusLayoutPoint> = list
                .scaled_to(target)
                .expect(&context)
                .points()
                .iter()
                .filter_map(|point| {
                    let (number, size) = (point.number()?, point.size()?);
                    Some(FocusLayoutPoint::new(number, point.center(), size))
                })
                .collect();
            assert_eq!(scaled.points(), expected, "{context}");
            kept += scaled.points().len();
            left_out += layout.points().len() - scaled.points().len();
        }
    }
    // Points were kept and left out, so both cases are exercised.
    assert!(kept > 0 && left_out > 0, "{kept} kept, {left_out} left out");
}

#[test]
fn a_placed_layout_on_a_frame_of_two_pixels_leaves_out_a_point_on_its_edge() {
    // On a frame 2 pixels wide, point 38's center, 772 of the DX
    // window's 3936, rounds to 0, the left edge, where no box fits:
    // it is left out. Points 1 and 13 round to 1, with a box of 1 by
    // 1, kept from rounding to nothing.
    let layout = d600_three_on_dx();
    let scaled = layout.scaled_to(size(2, 2)).unwrap();
    assert_eq!(
        scaled.points(),
        [
            FocusLayoutPoint::new(1, point(1, 1), size(1, 1)),
            FocusLayoutPoint::new(13, point(1, 1), size(1, 1)),
        ]
    );
    // One pixel wide: every center rounds to 0 or 1, both edges.
    assert!(layout.scaled_to(size(1, 1)).unwrap().points().is_empty());
    // Three pixels wide keeps all three.
    assert_eq!(layout.scaled_to(size(3, 3)).unwrap().points().len(), 3);
}

#[test]
fn placed_layout_equality_is_by_every_value() {
    let base = d600_three_on_dx();
    let moved = vec![
        d600(1, 1_968, 1_311),
        d600(13, 1_728, 807),
        d600(38, 773, 1_009),
    ];
    let others = [
        PlacedFocusLayout::new(size(3_937, 2_624), base.points().to_vec()),
        PlacedFocusLayout::new(D600_FRAME, base.points().to_vec()),
        PlacedFocusLayout::new(D600_DX, base.points()[..2].to_vec()),
        PlacedFocusLayout::new(D600_DX, moved),
        PlacedFocusLayout::new(D600_DX, Vec::new()),
    ];
    let others: Vec<PlacedFocusLayout> = others.into_iter().map(Result::unwrap).collect();
    for (place, other) in others.iter().enumerate() {
        assert_ne!(&base, other, "value {place}");
    }
    assert_eq!(base, d600_three_on_dx());
    let mut all = others.clone();
    all.extend([base, d600_three_on_dx()]);
    all.extend(others.iter().cloned());
    let set: std::collections::HashSet<PlacedFocusLayout> = all.into_iter().collect();
    assert_eq!(set.len(), others.len() + 1);
}

/// The eight orientations, in the order of their Exif numbers.
fn orientations() -> impl Iterator<Item = Orientation> {
    (1..=8).map(|number| Orientation::from_exif(number).unwrap())
}

/// The orientation that undoes `orientation`: a turn of 90 degrees
/// clockwise and one of 270 undo each other, and each of the other six, a
/// half turn or a mirror after a turn, undoes itself.
fn inverse(orientation: Orientation) -> Orientation {
    match orientation {
        Orientation::Rotate90 => Orientation::Rotate270,
        Orientation::Rotate270 => Orientation::Rotate90,
        other => other,
    }
}

/// A list of points on a frame of odd sides and one on a frame of even
/// sides. Each has a point on each corner and on each edge, with no area,
/// since none fits there; then, inside, a point with an odd area, one with
/// an even area, and two whose areas reach two edges each, one of each
/// side odd and one even. The points are numbered from 1 in that order,
/// the first with an area is the primary, and every other one with an
/// area has focus confirmed.
fn turning_lists() -> [FocusPoints; 2] {
    [size(61, 41), size(60, 40)].map(|frame| {
        let (w, h) = (frame.width, frame.height);
        let bare = [
            (0, 0),
            (w, 0),
            (0, h),
            (w, h),
            (w / 2, 0),
            (0, h / 2),
            (w, h / 2),
            (w / 2, h),
        ];
        let mut list = FocusPoints::new(frame, FocusOrigin::Table).unwrap();
        for (number, (x, y)) in (1..).zip(bare) {
            let bare = FocusPoint::new(point(x, y)).with_number(number);
            list = list.with_point(bare).unwrap();
        }
        let boxed = [
            (point(10, 12), size(7, 9)),
            (point(w - 10, h - 12), size(8, 6)),
            // From the left edge, 0, to 10, and from h - 12 to the bottom
            // edge, h, the half pixel of 11 on the center's side.
            (point(5, h - 6), size(10, 11)),
            // From w - 12 to the right edge, and from the top edge to 10.
            (point(w - 6, 5), size(11, 10)),
        ];
        for (number, (center, area)) in (9..).zip(boxed) {
            let boxed = FocusPoint::new(center)
                .with_number(number)
                .with_size(area)
                .with_in_focus(number % 2 == 0);
            list = list.with_point(boxed).unwrap();
        }
        list.with_primary_index(8).unwrap()
    })
}

/// Each point of `list` as a focus of its own, in the list's frame.
fn each_as_a_focus(list: &FocusPoints) -> Vec<Focus> {
    let frame = list.frame();
    let point_as_focus =
        |point: &FocusPoint| built(frame, point.center(), point.size(), point.in_focus()).unwrap();
    list.points().iter().map(point_as_focus).collect()
}

/// The points of `list` that have an area, as a placed layout of them.
fn as_a_layout(list: &FocusPoints) -> PlacedFocusLayout {
    let points = list
        .points()
        .iter()
        .filter_map(|point| {
            let area = point.size()?;
            Some(FocusLayoutPoint::new(point.number()?, point.center(), area))
        })
        .collect();
    PlacedFocusLayout::new(list.frame(), points).unwrap()
}

#[test]
fn a_center_turns_as_the_example_of_orientation_asserts() {
    let focus = Focus::new(size(60, 40), point(10, 5), FocusOrigin::Recorded).unwrap();
    let expected = [
        (Orientation::NoTransforms, size(60, 40), point(10, 5)),
        (Orientation::FlipHorizontal, size(60, 40), point(50, 5)),
        (Orientation::Rotate180, size(60, 40), point(50, 35)),
        (Orientation::FlipVertical, size(60, 40), point(10, 35)),
        (Orientation::Rotate90FlipH, size(40, 60), point(5, 10)),
        (Orientation::Rotate90, size(40, 60), point(35, 10)),
        (Orientation::Rotate270FlipH, size(40, 60), point(35, 50)),
        (Orientation::Rotate270, size(40, 60), point(5, 50)),
    ];
    for (orientation, frame, center) in expected {
        let turned = focus.turned_by(orientation);
        assert_eq!(turned.frame(), frame, "{orientation:?}");
        assert_eq!(turned.center(), center, "{orientation:?}");
    }
}

#[test]
fn an_area_turns_with_its_center_and_swaps_its_sides_with_the_frame() {
    let focus = built(size(60, 40), point(10, 12), Some(size(7, 9)), None).unwrap();
    let upright = focus.turned_by(Orientation::Rotate90);
    assert_eq!(upright.frame(), size(40, 60));
    assert_eq!(upright.center(), point(28, 10));
    assert_eq!(upright.size(), Some(size(9, 7)));
    let mirrored = focus.turned_by(Orientation::FlipHorizontal);
    assert_eq!(mirrored.frame(), size(60, 40));
    assert_eq!(mirrored.center(), point(50, 12));
    assert_eq!(mirrored.size(), Some(size(7, 9)));
}

#[test]
fn an_orientation_then_its_inverse_gives_the_value_back() {
    for list in turning_lists() {
        let layout = as_a_layout(&list);
        for orientation in orientations() {
            let back = inverse(orientation);
            let case = format!("{orientation:?} on {}", list.frame());
            assert_eq!(list.turned_by(orientation).turned_by(back), list, "{case}");
            assert_eq!(
                layout.turned_by(orientation).turned_by(back),
                layout,
                "{case}"
            );
            for focus in each_as_a_focus(&list) {
                let turned = focus.turned_by(orientation);
                assert_eq!(turned.turned_by(back), focus, "{case}, {focus:?}");
            }
        }
    }
}

#[test]
fn four_quarter_turns_give_the_value_back() {
    let four = Orientation::Rotate90;
    for list in turning_lists() {
        let turned = list.turned_by(four).turned_by(four);
        assert_eq!(turned.turned_by(four).turned_by(four), list);
        let layout = as_a_layout(&list);
        let turned = layout.turned_by(four).turned_by(four);
        assert_eq!(turned.turned_by(four).turned_by(four), layout);
        for focus in each_as_a_focus(&list) {
            let turned = focus.turned_by(four).turned_by(four);
            assert_eq!(turned.turned_by(four).turned_by(four), focus);
        }
    }
}

#[test]
fn every_turned_value_passes_the_checks_of_its_constructors() {
    for list in turning_lists() {
        for orientation in orientations() {
            let case = format!("{orientation:?} on {}", list.frame());
            let turned = list.turned_by(orientation);
            let mut rebuilt = FocusPoints::new(turned.frame(), turned.origin()).unwrap();
            for point in turned.points() {
                rebuilt = rebuilt.with_point(*point).expect(&case);
            }
            let primary = turned.primary_index().unwrap();
            let rebuilt = rebuilt.with_primary_index(primary).unwrap();
            assert_eq!(rebuilt, turned, "{case}");

            let turned = as_a_layout(&list).turned_by(orientation);
            let rebuilt = PlacedFocusLayout::new(turned.frame(), turned.points().to_vec());
            assert_eq!(rebuilt, Ok(turned), "{case}");

            for focus in each_as_a_focus(&list) {
                let turned = focus.turned_by(orientation);
                let (frame, center) = (turned.frame(), turned.center());
                let rebuilt = built(frame, center, turned.size(), turned.in_focus());
                assert_eq!(rebuilt, Ok(turned), "{case}, {focus:?}");
            }
        }
    }
}

#[test]
fn a_turned_value_keeps_everything_but_its_places() {
    let numbers = |list: &FocusPoints| -> Vec<Option<u16>> {
        list.points().iter().map(FocusPoint::number).collect()
    };
    let confirmed = |list: &FocusPoints| -> Vec<Option<bool>> {
        list.points().iter().map(FocusPoint::in_focus).collect()
    };
    let layout_numbers = |layout: &PlacedFocusLayout| -> Vec<u16> {
        layout
            .points()
            .iter()
            .map(FocusLayoutPoint::number)
            .collect()
    };
    for list in turning_lists() {
        let layout = as_a_layout(&list);
        for orientation in orientations() {
            let turned = list.turned_by(orientation);
            assert_eq!(numbers(&turned), numbers(&list), "{orientation:?}");
            assert_eq!(confirmed(&turned), confirmed(&list), "{orientation:?}");
            assert_eq!(
                turned.primary_index(),
                list.primary_index(),
                "{orientation:?}"
            );
            assert_eq!(turned.origin(), list.origin(), "{orientation:?}");
            let turned = layout.turned_by(orientation);
            assert_eq!(
                layout_numbers(&turned),
                layout_numbers(&layout),
                "{orientation:?}"
            );
        }
    }
    let focus = z9_focus_from(FocusOrigin::Table);
    for orientation in orientations() {
        let turned = focus.turned_by(orientation);
        assert_eq!(turned.in_focus(), Some(true), "{orientation:?}");
        assert_eq!(turned.origin(), FocusOrigin::Table, "{orientation:?}");
    }
}

#[test]
fn the_corner_of_an_area_moves_half_of_each_side_toward_the_center() {
    // Odd sides: the half pixel goes toward the center.
    assert_eq!(z9_focus().top_left(), Some(point(4_760, 2_300)));
    // Even sides, and an area that reaches the left and top edges.
    let even = built(
        size(6_016, 4_016),
        point(3_008, 2_007),
        Some(size(164, 164)),
        None,
    );
    assert_eq!(even.unwrap().top_left(), Some(point(2_926, 1_925)));
    let on_edges = built(size(60, 40), point(5, 6), Some(size(10, 12)), None);
    assert_eq!(on_edges.unwrap().top_left(), Some(point(0, 0)));
    // No area, no corner.
    let bare = Focus::new(size(60, 40), point(10, 5), FocusOrigin::Recorded).unwrap();
    assert_eq!(bare.top_left(), None);
    assert_eq!(FocusPoint::new(point(10, 5)).top_left(), None);
    // The list's points and the layout's give the same corner.
    let point_of_list = FocusPoint::new(point(4_905, 2_461)).with_size(size(291, 323));
    assert_eq!(point_of_list.top_left(), Some(point(4_760, 2_300)));
    let point_of_layout = FocusLayoutPoint::new(1, point(4_905, 2_461), size(291, 323));
    assert_eq!(point_of_layout.top_left(), point(4_760, 2_300));
}

#[test]
fn a_point_built_alone_gives_a_corner_of_0_where_its_area_reaches_past_zero() {
    // 30 pixels wide at x = 10 would start at -5, and 20 high at y = 4 at
    // -6; the other axis keeps its corner.
    let wide = FocusPoint::new(point(10, 50)).with_size(size(30, 20));
    assert_eq!(wide.top_left(), Some(point(0, 40)));
    let high = FocusLayoutPoint::new(1, point(50, 4), size(30, 20));
    assert_eq!(high.top_left(), point(35, 0));
    let largest = FocusPoint::new(point(0, 0)).with_size(size(u32::MAX, u32::MAX));
    assert_eq!(largest.top_left(), Some(point(0, 0)));
}

#[test]
fn a_checked_area_spans_from_its_corner_inside_the_frame_however_turned() {
    for list in turning_lists() {
        for orientation in orientations() {
            let turned = list.turned_by(orientation);
            let frame = turned.frame();
            for point in turned.points() {
                let (Some(corner), Some(area)) = (point.top_left(), point.size()) else {
                    continue;
                };
                let case = format!("{orientation:?} on {}, {point:?}", list.frame());
                assert!(corner.x + area.width <= frame.width, "{case}");
                assert!(corner.y + area.height <= frame.height, "{case}");
            }
        }
    }
}
