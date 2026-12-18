// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_raw_image_sizes() -> [RawImageSize; 3] {
    let all = [
        RawImageSize::Large,
        RawImageSize::Medium,
        RawImageSize::Small,
    ];
    for size in all {
        match size {
            RawImageSize::Large | RawImageSize::Medium | RawImageSize::Small => {}
        }
    }
    all
}

fn all_color_spaces() -> [ColorSpace; 2] {
    let all = [ColorSpace::Srgb, ColorSpace::AdobeRgb];
    for color_space in all {
        match color_space {
            ColorSpace::Srgb | ColorSpace::AdobeRgb => {}
        }
    }
    all
}

fn all_raw_compressions() -> [RawCompression; 5] {
    use RawCompression::*;
    let all = [
        Uncompressed,
        Lossless,
        Lossy,
        HighEfficiency,
        HighEfficiencyStar,
    ];
    for compression in all {
        match compression {
            Uncompressed | Lossless | Lossy | HighEfficiency | HighEfficiencyStar => {}
        }
    }
    all
}

fn all_jpeg_qualities() -> [JpegQuality; 8] {
    use JpegQuality::*;
    let all = [
        Economy, Light, Basic, Standard, Normal, Fine, SuperFine, ExtraFine,
    ];
    for quality in all {
        match quality {
            Economy | Light | Basic | Standard | Normal | Fine | SuperFine | ExtraFine => {}
        }
    }
    all
}

fn all_jpeg_compressions() -> [JpegCompression; 2] {
    use JpegCompression::*;
    let all = [SizePriority, OptimalQuality];
    for compression in all {
        match compression {
            SizePriority | OptimalQuality => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_raw_image_sizes(),
        RawImageSize::name,
        &["Large", "Medium", "Small"],
    );
    assert_names(
        &all_color_spaces(),
        ColorSpace::name,
        &["sRGB", "Adobe RGB"],
    );
    assert_names(
        &all_raw_compressions(),
        RawCompression::name,
        &[
            "Uncompressed",
            "Lossless compressed",
            "Lossy compressed",
            "High efficiency",
            "High efficiency*",
        ],
    );
    assert_names(
        &all_jpeg_qualities(),
        JpegQuality::name,
        &[
            "Economy",
            "Light",
            "Basic",
            "Standard",
            "Normal",
            "Fine",
            "Super fine",
            "Extra fine",
        ],
    );
    assert_names(
        &all_jpeg_compressions(),
        JpegCompression::name,
        &["Size priority", "Optimal quality"],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_raw_image_sizes());
    assert_ordered(&all_color_spaces());
    assert_ordered(&all_raw_compressions());
    assert_ordered(&all_jpeg_qualities());
    assert_ordered(&all_jpeg_compressions());
}
