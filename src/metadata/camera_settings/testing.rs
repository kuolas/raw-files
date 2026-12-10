// SPDX-License-Identifier: GPL-3.0-or-later

//! What the unit tests of `camera_settings.rs` and of the files of its
//! folder share: a white balance, an HDR and a Picture Control with every
//! part set, and a Picture Control value in steps.

use super::high_dynamic_range::{Hdr, HdrExposureDifferential, HdrSmoothing, HdrStrength};
use super::picture_style::{
    PictureControl, PictureControlAdjustment, PictureControlFilterEffect, PictureControlToning,
    PictureControlValue,
};
use super::white_balance::{FluorescentLamp, WhiteBalance, WhiteBalanceFineTune, WhiteBalanceMode};
use crate::rational::Rational;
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

/// Nikon's HDR on, with every part set, each different from what the
/// builders set in the tests that use it. No record holds a strength
/// beside the other two.
pub(super) fn full_hdr() -> Hdr {
    Hdr {
        on: true,
        strength: Some(HdrStrength::ExtraHigh),
        exposure_differential: Some(HdrExposureDifferential::Ev(Rational {
            numerator: 2,
            denominator: 1,
        })),
        smoothing: Some(HdrSmoothing::High),
    }
}

/// `numerator` over `denominator` steps of a Picture Control value.
pub(super) fn steps(numerator: i32, denominator: i32) -> PictureControlValue {
    PictureControlValue::Steps(signed_fraction(numerator, denominator))
}

/// A Picture Control with every part set, each value different from
/// the others and from what the builders set in the tests that use it.
/// No record holds quick adjust beside Quick sharp, nor a toning beside
/// a color control's saturation.
pub(super) fn full_control() -> PictureControl {
    PictureControl {
        name: Some("VIVID-KR".into()),
        base: Some("VIVID".into()),
        adjustment: Some(PictureControlAdjustment::FullControl),
        quick_adjust: Some(steps(1, 1)),
        quick_sharp: Some(steps(2, 1)),
        sharpening: Some(steps(20, 4)),
        mid_range_sharpening: Some(steps(14, 4)),
        clarity: Some(steps(8, 4)),
        contrast: Some(PictureControlValue::Auto),
        brightness: Some(steps(-4, 4)),
        saturation: Some(steps(3, 4)),
        hue: Some(steps(-1, 4)),
        filter_effect: Some(PictureControlFilterEffect::Red),
        toning: Some(PictureControlToning::Sepia),
        toning_saturation: Some(steps(5, 4)),
    }
}
