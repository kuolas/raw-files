// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const fn assert_traits<T: Send + Sync + Copy + 'static>() {}
const _: () = assert_traits::<WhiteBalanceGains>();

#[test]
fn every_color_has_a_place_of_its_own() {
    let mut gains = WhiteBalanceGains::default();
    for color in CfaColor::ALL {
        assert_eq!(gains.gain(color), None, "{color}");
    }
    for (color, gain) in CfaColor::ALL
        .into_iter()
        .zip([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    {
        gains = gains.with_gain(color, gain).unwrap();
    }
    for (color, gain) in CfaColor::ALL
        .into_iter()
        .zip([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    {
        assert_eq!(gains.gain(color), Some(gain), "{color}");
    }
}

#[test]
fn a_gain_set_again_replaces_the_first() {
    let gains = WhiteBalanceGains::default()
        .with_gain(CfaColor::Red, 2.0)
        .and_then(|gains| gains.with_gain(CfaColor::Red, 2.5))
        .unwrap();
    assert_eq!(gains.gain(CfaColor::Red), Some(2.5));
}

#[test]
fn a_gain_not_above_zero_or_not_finite_is_refused() {
    for gain in [
        0.0,
        -0.0,
        -1.0,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        -f32::NAN,
    ] {
        assert_eq!(
            WhiteBalanceGains::default().with_gain(CfaColor::Green, gain),
            Err(ValueError::WhiteBalanceGainOutOfRange),
            "{gain}"
        );
    }
}

#[test]
fn debug_prints_the_gains_that_are_set() {
    let none = WhiteBalanceGains::default();
    assert_eq!(format!("{none:?}"), "WhiteBalanceGains {}");
    let two = none
        .with_gain(CfaColor::Blue, 1.5)
        .and_then(|gains| gains.with_gain(CfaColor::Red, 2.5))
        .unwrap();
    assert_eq!(
        format!("{two:?}"),
        "WhiteBalanceGains {Red: 2.5, Blue: 1.5}"
    );
}
