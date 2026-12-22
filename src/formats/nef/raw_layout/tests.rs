// SPDX-License-Identifier: GPL-3.0-or-later

//! The size rules, on the sizes of public files, each cited by its number
//! on raw.pixls.us.

use super::*;

/// The layout of `len` bytes for a grid of `width` by `height`.
fn sized(width: u32, height: u32, len: u64) -> Layout {
    by_size(Size { width, height }, len)
}

#[test]
fn each_measured_size_fits_its_row_alone() {
    use Layout::*;
    for (width, height, len, layout, sample) in [
        // The D100's row is wider than its samples: 10 to 16 bytes.
        (3034, 2024, 9_844_736, NikonPacked12Padded, "2996"),
        // The D810's rows of 11,070 bytes are no multiple of 16.
        (7380, 4928, 54_552_960, NikonPacked12, "2035"),
        (2464, 1640, 12_122_880, NikonSmall, "2227"),
        (5584, 3728, 31_255_552, NikonPacked12Rows, "4724"),
        (5584, 3728, 36_444_928, NikonPacked14, "4717"),
        (8288, 5520, 80_106_240, NikonPacked14, "2788"),
        (4936, 3288, 32_459_136, NikonWords, "2224"),
        (4992, 3280, 32_747_520, NikonWords, "1598"),
    ] {
        assert_eq!(sized(width, height, len), layout, "sample {sample}");
    }
}

#[test]
fn padded_rows_are_told_by_their_padding() {
    // 100 samples of 12 bits take 150 bytes, padded to 160; of 14 bits,
    // 175 bytes, padded to 176.
    assert_eq!(sized(100, 3, 150 * 3), Layout::NikonPacked12);
    // Rows of 48 bytes need no padding: they are one layout, not two.
    assert_eq!(sized(32, 3, 48 * 3), Layout::NikonPacked12);
    // 100 samples also fill ten groups of 16 bytes: two rows fit.
    assert_eq!(sized(100, 3, 160 * 3), Layout::Several);
    assert_eq!(sized(104, 3, 160 * 3), Layout::NikonPacked12Rows);
    assert_eq!(sized(100, 3, 176 * 3), Layout::NikonPacked14);
    assert_eq!(sized(100, 3, 176 * 9), Layout::NikonPacked14Frames);
}

#[test]
fn a_size_one_byte_off_fits_no_row() {
    for len in [32_459_135, 32_459_137, 0, u64::MAX] {
        assert_eq!(sized(4936, 3288, len), Layout::Unknown, "{len}");
    }
}

#[test]
fn the_largest_sides_overflow_nothing() {
    assert_eq!(sized(u32::MAX, u32::MAX, u64::MAX), Layout::Unknown);
}
