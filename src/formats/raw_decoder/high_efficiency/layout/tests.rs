// SPDX-License-Identifier: GPL-3.0-or-later

//! The layout of a stream against the numbers of the format notes, for the sizes
//! that files have.

use super::*;
use crate::error::ErrorKind;

/// The layout of an image of `width` by `height`.
fn layout(width: u32, height: u32) -> Result<StreamLayout> {
    StreamLayout::new(Size { width, height })
}

/// A width of the image, and the widths of LL5, HL5, HL4, HL3, HL2 and HL1, LH1
/// and HH1: the table of the notes (`docs/formats/nef/high-efficiency.md`, section
/// 5).
const WIDTHS: [(u32, [u32; 6]); 8] = [
    (8280, [130, 129, 259, 517, 1035, 2070]),
    (6064, [95, 95, 189, 379, 758, 1516]),
    (5600, [88, 87, 175, 350, 700, 1400]),
    (5520, [87, 86, 172, 345, 690, 1380]),
    (5408, [85, 84, 169, 338, 676, 1352]),
    (4048, [64, 63, 126, 253, 506, 1012]),
    (4000, [63, 62, 125, 250, 500, 1000]),
    (3728, [59, 58, 116, 233, 466, 932]),
];

#[test]
fn the_bands_are_as_wide_as_in_the_notes() {
    for (width, first_line) in WIDTHS {
        let widths = layout(width, 8).unwrap().widths;
        let second_line = [first_line[5]; 2];
        for start in [0, 6, 13] {
            assert_eq!(widths[start..start + 6], first_line, "{width}, {start}");
        }
        assert_eq!(widths[12], width / 2, "{width}");
        for start in [19, 21, 23] {
            assert_eq!(widths[start..start + 2], second_line, "{width}, {start}");
        }
    }
}

#[test]
fn a_slice_has_16_precincts_and_the_last_one_what_is_left() {
    for (height, count, last) in [(8, 1, 2), (64, 1, 16), (72, 2, 2), (5520, 87, 4)] {
        let slices: Vec<u32> = layout(40, height).unwrap().slices().collect();
        let (left, whole) = slices.split_last().unwrap();
        assert_eq!((slices.len(), *left), (count, last), "{height}");
        assert!(whole.iter().all(|&precincts| precincts == 16), "{height}");
    }
}

#[test]
fn a_size_of_a_kind_no_file_has_is_unsupported() {
    let multiple = "a width or a height that is no multiple of 8";
    for (width, height, name) in [
        (44, 8, multiple),
        (40, 12, multiple),
        (39, 8, multiple),
        (32, 8, "a width under 40"),
    ] {
        let error = layout(width, height).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported, "{width}x{height}");
        assert_eq!(
            error.to_string(),
            format!(
                "the raw data is compressed as High Efficiency, of {name}, which this \
                 version does not decode"
            )
        );
    }
    // The smallest: no band is empty.
    assert!(layout(40, 8).unwrap().widths.iter().all(|&width| width > 0));
}
