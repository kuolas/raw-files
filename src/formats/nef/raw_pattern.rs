// SPDX-License-Identifier: GPL-3.0-or-later

//! The color filter array's pattern of the two bodies whose CFAPattern tag is
//! not that of their samples.
//!
//! Each tag is one row off. The samples show it, and so does the picture in the
//! file (`docs/formats/nef/raw-data.md`, "CFA pattern").

use crate::geometry::Size;
use crate::raw_image::cfa_pattern::CfaColor::{self, Blue, Cyan, Green, Magenta, Red, Yellow};
use crate::raw_image::cfa_pattern::CfaPattern;

/// The tile of both patterns, tag and samples alike.
const TILE: Size = Size {
    width: 2,
    height: 2,
};

/// A body by its Model, the colors its tag gives and those of its samples, in
/// rows from the top.
type Row = (&'static str, [CfaColor; 4], [CfaColor; 4]);

/// The two bodies, each with one public file: samples 651 and 4456.
const ONE_ROW_OFF: [Row; 2] = [
    (
        "COOLPIX P6000",
        [Green, Blue, Red, Green],
        [Red, Green, Green, Blue],
    ),
    (
        "E5700",
        [Yellow, Cyan, Green, Magenta],
        [Green, Magenta, Yellow, Cyan],
    ),
];

/// The pattern of the samples of a file whose Model is `model`, where it is not
/// `recorded`, the one its tag gives. `None` unless both are those of a body
/// whose tag is wrong: a tag that a program has put right is left as it is.
pub(in crate::formats) fn of_samples(
    model: Option<&str>,
    recorded: &CfaPattern,
) -> Option<CfaPattern> {
    ONE_ROW_OFF
        .iter()
        .find(|(body, tag, _)| {
            model == Some(body) && recorded.size() == TILE && recorded.colors() == tag
        })
        .and_then(|(_, _, samples)| CfaPattern::new(TILE, samples).ok())
}
