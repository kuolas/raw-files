// SPDX-License-Identifier: GPL-3.0-or-later

//! What the unit tests of `camera_settings.rs` and of the files of its
//! folder share: a white balance with every part set.

use super::white_balance::{FluorescentLamp, WhiteBalance, WhiteBalanceFineTune, WhiteBalanceMode};
use crate::testing::signed_fraction;

/// A white balance with every part set: Nikon's auto, the temperature
/// it chose, a shift in quarter steps along both axes, each value
/// different from the others, and a preset slot and a lamp, which no
/// camera records beside an auto setting.
pub(super) fn nikon_white_balance() -> WhiteBalance {
    WhiteBalance {
        mode: Some(WhiteBalanceMode::Auto),
        color_temperature: Some(5_200),
        fine_tune: Some(WhiteBalanceFineTune {
            amber_blue: signed_fraction(-24, 4),
            green_magenta: signed_fraction(4, 4),
        }),
        preset_slot: Some(2),
        fluorescent_lamp: Some(FluorescentLamp::CoolWhite),
    }
}
