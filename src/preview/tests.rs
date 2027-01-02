// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered, size};

/// A JPEG preview of `width` by `height` pixels, `length` bytes at
/// `offset`, upright.
fn preview(offset: u64, length: u64, width: u32, height: u32) -> Preview {
    Preview::new(
        offset,
        length,
        size(width, height),
        PreviewFormat::Jpeg,
        Orientation::NoTransforms,
    )
}

/// The offsets of `previews`, in order: each test gives its previews
/// distinct offsets, so these name them.
fn offsets(previews: &[Preview]) -> Vec<u64> {
    previews.iter().map(|preview| preview.offset).collect()
}

#[test]
fn getters_return_what_was_given() {
    let preview = Preview::new(
        100,
        2_000,
        size(640, 480),
        PreviewFormat::Jpeg,
        Orientation::Rotate90,
    );
    assert_eq!(preview.size(), size(640, 480));
    assert_eq!(preview.format(), PreviewFormat::Jpeg);
    assert_eq!(preview.orientation(), Orientation::Rotate90);
    assert_eq!(preview.byte_range(), 100..2_100);
    assert_eq!(preview.byte_len(), 2_000);
}

#[test]
fn every_preview_format_name_is_the_one_documented_and_display_writes_it() {
    // The match has no wildcard arm, so a variant added later does not
    // compile until it is named here, beside the list it belongs in.
    // Once it is in the list, the names fail until its name is listed.
    let all = [
        PreviewFormat::Jpeg,
        PreviewFormat::Rgb8,
        PreviewFormat::SensorRgb8,
        PreviewFormat::SensorRgb16,
    ];
    for format in all {
        match format {
            PreviewFormat::Jpeg
            | PreviewFormat::Rgb8
            | PreviewFormat::SensorRgb8
            | PreviewFormat::SensorRgb16 => {}
        }
    }
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all,
        PreviewFormat::name,
        &[
            "JPEG",
            "Uncompressed RGB",
            "Sensor RGB, 8 bits",
            "Sensor RGB, 16 bits",
        ],
    );
    assert_ordered(&all);
}

#[test]
fn jpeg_mime_type_and_extension() {
    assert_eq!(PreviewFormat::Jpeg.mime_type(), Some("image/jpeg"));
    assert_eq!(PreviewFormat::Jpeg.extension(), Some("jpg"));
}

#[test]
fn pixels_have_no_mime_type_or_extension() {
    for pixels in [
        PreviewFormat::Rgb8,
        PreviewFormat::SensorRgb8,
        PreviewFormat::SensorRgb16,
    ] {
        assert_eq!(pixels.mime_type(), None, "{pixels}");
        assert_eq!(pixels.extension(), None, "{pixels}");
    }
}

#[test]
fn the_sensors_own_values_are_not_ready_to_show() {
    assert!(PreviewFormat::Jpeg.is_ready_to_show());
    assert!(PreviewFormat::Rgb8.is_ready_to_show());
    assert!(!PreviewFormat::SensorRgb8.is_ready_to_show());
    assert!(!PreviewFormat::SensorRgb16.is_ready_to_show());
}

#[test]
fn sort_orders_by_area_ascending() {
    let mut previews = [
        preview(1, 10, 1_620, 1_080),
        preview(2, 10, 160, 120),
        preview(3, 10, 8_256, 5_504),
        preview(4, 10, 640, 480),
    ];
    sort(&mut previews);
    assert_eq!(offsets(&previews), [2, 4, 1, 3]);
}

#[test]
fn sort_breaks_an_area_tie_by_byte_length() {
    let mut previews = [preview(1, 900, 640, 480), preview(2, 500, 640, 480)];
    sort(&mut previews);
    assert_eq!(offsets(&previews), [2, 1]);
}

#[test]
fn sort_keeps_the_order_of_equal_previews() {
    // Two sizes, interleaved, and enough of them that an unstable sort
    // would reorder the equal ones; a handful would not show it.
    let mut previews: Vec<Preview> = (0..64)
        .map(|offset| match offset % 2 {
            0 => preview(offset, 500, 640, 480),
            _ => preview(offset, 100, 160, 120),
        })
        .collect();
    sort(&mut previews);
    let odd = (0..64).filter(|offset| offset % 2 == 1);
    let even = (0..64).filter(|offset| offset % 2 == 0);
    assert_eq!(offsets(&previews), odd.chain(even).collect::<Vec<_>>());
}

#[test]
fn sort_orders_equal_areas_by_byte_length_not_by_width() {
    // 1600 × 100 and 400 × 400 cover the same area. The wide one is the
    // smaller file, so it comes first, though ordering by width would
    // put it last.
    let mut previews = [preview(1, 900, 400, 400), preview(2, 500, 1_600, 100)];
    sort(&mut previews);
    assert_eq!(offsets(&previews), [2, 1]);
}

#[test]
fn sort_computes_areas_past_u32_without_overflow() {
    // 65535 × 65535 still fits in u32; 65537 × 65537 is past 2^32, and
    // computed in u32 would wrap to 131073, smaller than the former.
    let mut previews = [
        preview(1, 10, 65_537, 65_537),
        preview(2, 10, 65_535, 65_535),
        preview(3, 10, 160, 120),
    ];
    sort(&mut previews);
    assert_eq!(offsets(&previews), [3, 2, 1]);
}

/// Three previews, sorted, as a NEF commonly holds them.
fn sorted() -> [Preview; 3] {
    let mut previews = [
        preview(1, 10, 160, 120),
        preview(2, 20, 640, 480),
        preview(3, 30, 1_620, 1_080),
    ];
    sort(&mut previews);
    previews
}

#[test]
fn at_least_gives_the_smallest_that_fits() {
    // Both 640 × 480 and 1620 × 1080 fit; the smaller is chosen.
    assert_eq!(
        at_least(&sorted(), size(300, 200)).map(|p| p.offset),
        Some(2)
    );
}

#[test]
fn at_least_accepts_an_exact_fit() {
    assert_eq!(
        at_least(&sorted(), size(640, 480)).map(|p| p.offset),
        Some(2)
    );
}

#[test]
fn at_least_falls_back_to_the_largest() {
    assert_eq!(
        at_least(&sorted(), size(4_000, 3_000)).map(|p| p.offset),
        Some(3)
    );
}

#[test]
fn at_least_of_nothing_is_none() {
    assert_eq!(at_least(&[], size(0, 0)), None);
    assert_eq!(at_least(&[], size(640, 480)), None);
}

#[test]
fn at_least_zero_gives_the_smallest() {
    assert_eq!(at_least(&sorted(), size(0, 0)).map(|p| p.offset), Some(1));
}

#[test]
fn at_least_needs_the_height_as_well_as_the_width() {
    // 640 × 480 is wide enough for 300 × 1000 but not tall enough, so
    // 1620 × 1080 is chosen. Sizes ordered by width and then by height
    // would put 640 × 480 at or above 300 × 1000 and choose it.
    assert_eq!(
        at_least(&sorted(), size(300, 1_000)).map(|p| p.offset),
        Some(3)
    );
}

#[test]
fn at_least_compares_the_stored_size() {
    // Turned upright, 480 × 640 would be 640 × 480 and fit; as stored it
    // is too narrow, so the larger preview is chosen.
    let mut previews = [preview(1, 10, 480, 640), preview(2, 20, 1_620, 1_080)];
    sort(&mut previews);
    assert_eq!(
        at_least(&previews, size(640, 480)).map(|p| p.offset),
        Some(2)
    );
}

/// [`sorted`], with a preview of the sensor's values of each kind: one between
/// the first and the second, and one larger than them all.
fn sorted_with_sensor_values() -> Vec<Preview> {
    let mut previews = sorted().to_vec();
    for (offset, (width, height), format) in [
        (4, (668, 448), PreviewFormat::SensorRgb16),
        (5, (4_000, 3_000), PreviewFormat::SensorRgb8),
    ] {
        previews.push(Preview {
            format,
            ..preview(offset, 10, width, height)
        });
    }
    sort(&mut previews);
    previews
}

#[test]
fn sort_gives_the_sensors_values_the_place_of_their_size() {
    assert_eq!(offsets(&sorted_with_sensor_values()), [1, 4, 2, 3, 5]);
}

#[test]
fn largest_passes_over_the_sensors_values() {
    let previews = sorted_with_sensor_values();
    assert_eq!(largest(&previews).map(|p| p.offset), Some(3));
}

#[test]
fn at_least_passes_over_the_sensors_values() {
    let previews = sorted_with_sensor_values();
    let chosen = |width, height| at_least(&previews, size(width, height)).map(|p| p.offset);
    // The sensor's values of 668 × 448 are the smallest that fit.
    assert_eq!(chosen(200, 150), Some(2));
    // Those of 4000 × 3000 are the only ones that fit, and the largest.
    assert_eq!(chosen(3_000, 2_000), Some(3));
    assert_eq!(chosen(5_000, 4_000), Some(3));
}

#[test]
fn the_sensors_values_alone_are_nothing_to_show() {
    let previews: Vec<Preview> = sorted_with_sensor_values()
        .into_iter()
        .filter(|preview| !preview.format.is_ready_to_show())
        .collect();
    assert_eq!(previews.len(), 2);
    assert_eq!(largest(&previews), None);
    assert_eq!(at_least(&previews, size(0, 0)), None);
}
