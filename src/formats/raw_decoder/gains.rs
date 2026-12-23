// SPDX-License-Identifier: GPL-3.0-or-later

//! The gains of the white balance as shot, from the levels a file records:
//! one rule for every maker.

use crate::raw_image::cfa_pattern::CfaColor;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::white_balance_gains::WhiteBalanceGains;

/// Sets the gains of `mosaic` whose ratios are those of the three levels
/// `red`, `green` and `blue`, green's 1.
///
/// The mosaic goes without gains when a level is not above zero or not
/// finite, and when its pattern has a color other than the three.
pub(in crate::formats) fn set_gains_over_green(mosaic: &mut Mosaic, levels: [f64; 3]) {
    if let Some(gains) = over_green(levels) {
        // The one refusal is of gains that lack a color of the pattern.
        let _ = mosaic.set_white_balance_gains(gains);
    }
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
