// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers shared by the integration tests: the modules below, and the
//! small conversions that tests of every format use.
//!
//! Cargo compiles this module only into an integration test that declares
//! `mod support;`, as most of them do. Each test uses only part of the
//! helpers, so unused ones are not warnings.

#![allow(dead_code)]

pub mod arw;
pub mod built_raw;
pub mod canon;
pub mod canon_files;
pub mod cr2;
pub mod cr3;
pub mod dng;
pub mod far;
pub mod fixtures;
pub mod high_efficiency;
pub mod iim_blocks;
pub mod jpeg_builder;
pub mod jpeg_files;
pub mod jpeg_stub;
pub mod lossless_jpeg;
pub mod nef;
pub mod nikon_codes;
pub mod nikon_tiff;
pub mod packed;
pub mod raw_dng;
pub mod samples;
pub mod sony_arw1;
pub mod sony_blocks;
pub mod sony_private;
pub mod tiff_builder;
pub mod tiff_picture;
pub mod xmp_packets;

use raw_files::{Rational, Size};

/// A `(width, height)` pair of `u16`s, as the builders take a size, as a
/// [`Size`].
pub fn size_of((width, height): (u16, u16)) -> Size {
    Size {
        width: u32::from(width),
        height: u32::from(height),
    }
}

/// The fraction `numerator`/`denominator`, as built for an expected
/// value.
///
/// Panics on a zero denominator, which no expected value of the
/// integration tests holds: a mistake in the test.
pub fn fraction(numerator: u32, denominator: u32) -> Rational {
    Rational::new(numerator, denominator).expect("a nonzero denominator")
}
