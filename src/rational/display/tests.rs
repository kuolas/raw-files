// SPDX-License-Identifier: GPL-3.0-or-later

use crate::testing::{fraction, signed_fraction};

fn time(numerator: u32, denominator: u32) -> String {
    fraction(numerator, denominator)
        .display_exposure_time()
        .to_string()
}

fn ev(numerator: i32, denominator: i32) -> String {
    signed_fraction(numerator, denominator)
        .display_ev()
        .to_string()
}

fn unsigned_ev(numerator: u32, denominator: u32) -> String {
    fraction(numerator, denominator).display_ev().to_string()
}

#[test]
fn an_exposure_time_prints_as_a_camera_shows_it() {
    let cases = [
        // A tenth of a second or shorter.
        ((10, 3200), "1/320 s"),
        ((5, 2183), "1/437 s"),
        ((1, 250), "1/250 s"),
        ((33333, 1_000_000), "1/30 s"),
        // Shorter than a second, longer than a tenth.
        ((10, 13), "1/1.3 s"),
        ((10, 16), "1/1.6 s"),
        ((1, 3), "1/3 s"),
        ((10, 25), "1/2.5 s"),
        // A second or more.
        ((10, 10), "1 s"),
        ((8, 1), "8 s"),
        ((13, 10), "1.3 s"),
        ((461, 1), "461 s"),
    ];
    for ((numerator, denominator), text) in cases {
        assert_eq!(
            time(numerator, denominator),
            text,
            "{numerator}/{denominator}"
        );
    }
}

#[test]
fn an_exposure_time_rounds_at_its_boundaries() {
    // N of 9.96 rounds to a whole 10; N of 9.94 keeps its tenth.
    assert_eq!(time(100, 996), "1/10 s");
    assert_eq!(time(100, 994), "1/9.9 s");
    // N of 1.04 rounds to 1, and so does 0.96 s: each is a second.
    assert_eq!(time(100, 104), "1 s");
    assert_eq!(time(96, 100), "1 s");
    // N of 1.05 is the first that does not.
    assert_eq!(time(100, 105), "1/1.1 s");
    // A half rounds up: N of 2.25, and 2.45 s.
    assert_eq!(time(4, 9), "1/2.3 s");
    assert_eq!(time(49, 20), "2.5 s");
    // The largest and smallest times give a text, not a panic.
    assert_eq!(time(u32::MAX, 1), "4294967295 s");
    assert_eq!(time(1, u32::MAX), "1/4294967295 s");
    assert_eq!(time(u32::MAX, u32::MAX), "1 s");
}

#[test]
fn a_fraction_that_is_no_time_prints_as_stored() {
    assert_eq!(time(1, 0), "1/0");
    assert_eq!(time(0, 10), "0/10");
    assert_eq!(time(0, 0), "0/0");
}

#[test]
fn a_number_of_ev_prints_with_its_sign_to_a_tenth() {
    let cases = [
        ((0, 6), "0 EV"),
        // A third of a stop, as cameras store it.
        ((1, 3), "+0.3 EV"),
        ((33, 100), "+0.3 EV"),
        ((3, 10), "+0.3 EV"),
        // Two thirds under.
        ((-2, 3), "-0.7 EV"),
        ((-33, 50), "-0.7 EV"),
        ((-7, 10), "-0.7 EV"),
        ((-67, 100), "-0.7 EV"),
        // Whole stops and a half.
        ((6, 6), "+1 EV"),
        ((-6, 1), "-6 EV"),
        ((1, 2), "+0.5 EV"),
    ];
    for ((numerator, denominator), text) in cases {
        assert_eq!(
            ev(numerator, denominator),
            text,
            "{numerator}/{denominator}"
        );
    }
}

#[test]
fn a_number_of_ev_rounds_a_half_away_from_zero() {
    assert_eq!(ev(1, 4), "+0.3 EV");
    assert_eq!(ev(-1, 4), "-0.3 EV");
    assert_eq!(ev(1, -4), "-0.3 EV");
    assert_eq!(ev(-1, -4), "+0.3 EV");
    // A half that a decimal cannot hold exactly.
    assert_eq!(ev(15, 100), "+0.2 EV");
    assert_eq!(ev(-15, 100), "-0.2 EV");
    // What rounds to zero has no sign.
    assert_eq!(ev(4, 100), "0 EV");
    assert_eq!(ev(-4, 100), "0 EV");
    assert_eq!(ev(0, -6), "0 EV");
    assert_eq!(ev(5, 100), "+0.1 EV");
    // The sign on the denominator.
    assert_eq!(ev(1, -3), "-0.3 EV");
    // The largest numbers give a text, not a panic.
    assert_eq!(ev(i32::MIN, 1), "-2147483648 EV");
    assert_eq!(ev(i32::MAX, 1), "+2147483647 EV");
    assert_eq!(ev(1, i32::MIN), "0 EV");
    assert_eq!(ev(i32::MIN, -1), "+2147483648 EV");
}

#[test]
fn a_fraction_that_is_no_number_of_ev_prints_as_stored() {
    assert_eq!(ev(1, 0), "1/0");
    assert_eq!(ev(-1, 0), "-1/0");
    assert_eq!(ev(0, 0), "0/0");
}

#[test]
fn an_unsigned_number_of_ev_prints_with_no_sign() {
    let cases = [
        ((0, 1), "0 EV"),
        ((0, 6), "0 EV"),
        // A third of a stop, as a signed fraction would store it.
        ((1, 3), "0.3 EV"),
        ((33, 100), "0.3 EV"),
        ((3, 10), "0.3 EV"),
        ((2, 3), "0.7 EV"),
        // The steps of HDR: whole stops, and halves.
        ((2, 2), "1 EV"),
        ((5, 2), "2.5 EV"),
        ((3, 1), "3 EV"),
        ((12, 2), "6 EV"),
    ];
    for ((numerator, denominator), text) in cases {
        assert_eq!(
            unsigned_ev(numerator, denominator),
            text,
            "{numerator}/{denominator}"
        );
    }
}

#[test]
fn an_unsigned_number_of_ev_rounds_a_half_up() {
    assert_eq!(unsigned_ev(1, 4), "0.3 EV");
    // A half that a decimal cannot hold exactly.
    assert_eq!(unsigned_ev(15, 100), "0.2 EV");
    assert_eq!(unsigned_ev(4, 100), "0 EV");
    assert_eq!(unsigned_ev(5, 100), "0.1 EV");
    assert_eq!(unsigned_ev(49, 20), "2.5 EV");
    // The largest numbers give a text, not a panic, and are not cut to
    // what a signed fraction holds.
    assert_eq!(unsigned_ev(u32::MAX, 1), "4294967295 EV");
    assert_eq!(unsigned_ev(u32::MAX, 2), "2147483647.5 EV");
    assert_eq!(unsigned_ev(1, u32::MAX), "0 EV");
}

#[test]
fn an_unsigned_fraction_that_is_no_number_of_ev_prints_as_stored() {
    assert_eq!(unsigned_ev(1, 0), "1/0");
    assert_eq!(unsigned_ev(0, 0), "0/0");
}

#[test]
fn width_fill_alignment_and_precision_are_not_applied() {
    for (numerator, denominator) in [(10, 3200), (10, 13), (13, 10), (0, 10), (1, 0)] {
        let shown = fraction(numerator, denominator).display_exposure_time();
        let plain = shown.to_string();
        assert_eq!(format!("{shown:>12}"), plain);
        assert_eq!(format!("{shown:*<12}"), plain);
        assert_eq!(format!("{shown:.3}"), plain);
        assert_eq!(format!("{shown:>12.0}"), plain);
    }
    for (numerator, denominator) in [(-2, 3), (6, 6), (0, 6), (1, 0)] {
        let shown = signed_fraction(numerator, denominator).display_ev();
        let plain = shown.to_string();
        assert_eq!(format!("{shown:>12}"), plain);
        assert_eq!(format!("{shown:*<12}"), plain);
        assert_eq!(format!("{shown:.3}"), plain);
        assert_eq!(format!("{shown:>12.0}"), plain);
    }
    for (numerator, denominator) in [(5, 2), (3, 1), (0, 1), (1, 0)] {
        let shown = fraction(numerator, denominator).display_ev();
        let plain = shown.to_string();
        assert_eq!(format!("{shown:>12}"), plain);
        assert_eq!(format!("{shown:*<12}"), plain);
        assert_eq!(format!("{shown:.3}"), plain);
        assert_eq!(format!("{shown:>12.0}"), plain);
    }
}

#[test]
fn a_plus_flag_adds_no_sign() {
    for (numerator, denominator) in [(10, 3200), (8, 1), (0, 10), (1, 0)] {
        let shown = fraction(numerator, denominator).display_exposure_time();
        assert_eq!(format!("{shown:+}"), shown.to_string());
    }
    for (numerator, denominator) in [(-2, 3), (6, 6), (0, 6), (1, 0)] {
        let shown = signed_fraction(numerator, denominator).display_ev();
        assert_eq!(format!("{shown:+}"), shown.to_string());
    }
    for (numerator, denominator) in [(5, 2), (3, 1), (0, 1), (1, 0)] {
        let shown = fraction(numerator, denominator).display_ev();
        assert_eq!(format!("{shown:+}"), shown.to_string());
    }
}
