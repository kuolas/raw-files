// SPDX-License-Identifier: GPL-3.0-or-later

//! The gains of the white balance as shot, from the levels a file records:
//! one rule for every maker.

use crate::raw_image::cfa_pattern::CfaColor;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::white_balance_gains::WhiteBalanceGains;

/// Sets the gains of `mosaic` whose ratios are those of `levels`, red's,
/// green's and blue's, green's 1 ([`set_gains`]).
pub(in crate::formats) fn set_gains_over_green(mosaic: &mut Mosaic, levels: [f64; 3]) {
    let colors = [CfaColor::Red, CfaColor::Green, CfaColor::Blue];
    let levels: Vec<_> = colors.into_iter().zip(levels).collect();
    set_gains(mosaic, &levels);
}

/// Sets the gains of `mosaic` whose ratios are those of `levels`, one for each
/// color, green's 1.
///
/// The mosaic goes without gains when a level is not above zero or not
/// finite, when none is green's, and when its pattern has a color that has
/// none.
pub(in crate::formats) fn set_gains(mosaic: &mut Mosaic, levels: &[(CfaColor, f64)]) {
    if let Some(gains) = over_green(levels) {
        // The one refusal is of gains that lack a color of the pattern.
        let _ = mosaic.set_white_balance_gains(gains);
    }
}

/// The gains whose ratios are those of `levels`, green's 1. `None` when none is
/// green's, and when a level gives no gain above zero: one that is zero, below
/// zero, or a fraction over zero.
fn over_green(levels: &[(CfaColor, f64)]) -> Option<WhiteBalanceGains> {
    let &(_, green) = levels
        .iter()
        .find(|&&(color, _)| color == CfaColor::Green)?;
    // Two levels below zero would give a gain above it.
    if green <= 0.0 {
        return None;
    }
    let none = Ok(WhiteBalanceGains::default());
    let gains = levels.iter().fold(none, |gains, &(color, level)| {
        gains?.with_gain(color, (level / green) as f32)
    });
    gains.ok()
}
