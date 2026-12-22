// SPDX-License-Identifier: GPL-3.0-or-later

//! The gains of the white balance as shot, from the levels a file records:
//! one rule for every maker.

use crate::error::{Error, Result};
use crate::raw_image::cfa_pattern::CfaColor;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::white_balance_gains::WhiteBalanceGains;

/// `mosaic` with the gains whose ratios are those of the three levels `red`,
/// `green` and `blue`, green's 1. `offset` is that of the directory that
/// describes them, for the error.
///
/// The mosaic goes without gains when a level is not above zero or not
/// finite, and when its pattern has a color other than the three.
///
/// # Errors
///
/// `Malformed` when the mosaic refuses the gains, which no file is known to
/// reach.
pub(in crate::formats) fn with_gains_over_green(
    mosaic: Mosaic,
    levels: [f64; 3],
    offset: u64,
) -> Result<Mosaic> {
    let Some(gains) = over_green(levels) else {
        return Ok(mosaic);
    };
    // The mosaic refuses gains that lack a color of its pattern, and is lost
    // with them. So it is asked for its colors first.
    let pattern = mosaic.pattern();
    if pattern
        .colors()
        .iter()
        .any(|&color| gains.gain(color).is_none())
    {
        return Ok(mosaic);
    }
    mosaic
        .with_white_balance_gains(gains)
        .map_err(|refused| Error::malformed(refused.to_string(), offset))
}

/// The gains whose ratios are those of the three levels, green's 1. `None`
/// when a level gives no gain above zero: one that is zero, below zero, or a
/// fraction over zero.
fn over_green([red, green, blue]: [f64; 3]) -> Option<WhiteBalanceGains> {
    // Two levels below zero would give a gain above it.
    if green <= 0.0 {
        return None;
    }
    let gain = |level: f64| (level / green) as f32;
    WhiteBalanceGains::default()
        .with_gain(CfaColor::Red, gain(red))
        .and_then(|gains| gains.with_gain(CfaColor::Green, gain(green)))
        .and_then(|gains| gains.with_gain(CfaColor::Blue, gain(blue)))
        .ok()
}
