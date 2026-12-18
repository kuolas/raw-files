// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered, fraction};

/// The Eiffel Tower's latitude as Nikon writes a position: degrees,
/// minutes with four decimals, no seconds.
fn tower_latitude() -> Latitude {
    Latitude::north(fraction(48, 1), fraction(514_933, 10_000), fraction(0, 1)).unwrap()
}

fn tower_longitude() -> Longitude {
    Longitude::east(fraction(2, 1), fraction(176_700, 10_000), fraction(0, 1)).unwrap()
}

#[test]
fn a_coordinate_keeps_its_fractions_as_recorded() {
    let latitude = tower_latitude();
    assert_eq!(latitude.degrees(), fraction(48, 1));
    assert_eq!(latitude.minutes(), fraction(514_933, 10_000));
    assert_eq!(latitude.seconds(), fraction(0, 1));
    assert!(!latitude.is_south());
    let longitude =
        Longitude::west(fraction(74, 1), fraction(2, 1), fraction(40_002, 1000)).unwrap();
    assert_eq!(longitude.degrees(), fraction(74, 1));
    assert_eq!(longitude.minutes(), fraction(2, 1));
    assert_eq!(longitude.seconds(), fraction(40_002, 1000));
    assert!(longitude.is_west());
}

#[test]
fn a_coordinate_with_a_zero_denominator_is_refused() {
    for (d, m, s) in [
        (fraction(48, 0), fraction(0, 1), fraction(0, 1)),
        // 0/0 degrees would pass the range test on its own.
        (fraction(0, 0), fraction(0, 1), fraction(0, 1)),
        (fraction(48, 1), fraction(0, 0), fraction(0, 1)),
        (fraction(48, 1), fraction(0, 1), fraction(0, 0)),
        (fraction(0, 0), fraction(0, 0), fraction(0, 0)),
    ] {
        let refused = ValueError::ZeroDenominator;
        assert_eq!(Latitude::north(d, m, s), Err(refused), "{d} {m} {s}");
        assert_eq!(Latitude::south(d, m, s), Err(refused), "{d} {m} {s}");
        assert_eq!(Longitude::east(d, m, s), Err(refused), "{d} {m} {s}");
        assert_eq!(Longitude::west(d, m, s), Err(refused), "{d} {m} {s}");
    }
}

#[test]
fn minutes_and_seconds_must_be_below_60() {
    // 59.9999 minutes and 59.999 seconds are the most there are.
    assert!(Latitude::north(fraction(10, 1), fraction(599_999, 10_000), fraction(0, 1)).is_ok());
    assert!(Latitude::north(fraction(10, 1), fraction(0, 1), fraction(59_999, 1000)).is_ok());
    assert!(Longitude::east(fraction(10, 1), fraction(59, 1), fraction(59_999, 1000)).is_ok());
    let minutes = ValueError::ArcMinutesOutOfRange;
    let seconds = ValueError::ArcSecondsOutOfRange;
    for (m, s, err) in [
        (fraction(60, 1), fraction(0, 1), minutes),
        (fraction(600_000, 10_000), fraction(0, 1), minutes),
        (fraction(0, 1), fraction(60, 1), seconds),
        (fraction(0, 1), fraction(60_000, 1000), seconds),
        (fraction(u32::MAX, 1), fraction(0, 1), minutes),
    ] {
        assert_eq!(Latitude::north(fraction(10, 1), m, s), Err(err), "{m} {s}");
        assert_eq!(Longitude::west(fraction(10, 1), m, s), Err(err), "{m} {s}");
    }
}

#[test]
fn a_coordinate_reports_the_first_rule_broken_in_its_documented_order() {
    // Every rule broken, then one rule fewer each time: the
    // denominators, the minutes, the seconds, the whole angle.
    let cases = [
        (
            fraction(500, 1),
            fraction(60, 1),
            fraction(60, 0),
            ValueError::ZeroDenominator,
        ),
        (
            fraction(500, 1),
            fraction(60, 1),
            fraction(60, 1),
            ValueError::ArcMinutesOutOfRange,
        ),
        (
            fraction(500, 1),
            fraction(0, 1),
            fraction(60, 1),
            ValueError::ArcSecondsOutOfRange,
        ),
    ];
    for (d, m, s, err) in cases {
        assert_eq!(Latitude::north(d, m, s), Err(err), "{d} {m} {s}");
        assert_eq!(Latitude::south(d, m, s), Err(err), "{d} {m} {s}");
        assert_eq!(Longitude::east(d, m, s), Err(err), "{d} {m} {s}");
        assert_eq!(Longitude::west(d, m, s), Err(err), "{d} {m} {s}");
    }
    assert_eq!(
        Latitude::south(fraction(500, 1), fraction(0, 1), fraction(0, 1)),
        Err(ValueError::LatitudeOutOfRange)
    );
    assert_eq!(
        Longitude::west(fraction(500, 1), fraction(0, 1), fraction(0, 1)),
        Err(ValueError::LongitudeOutOfRange)
    );
}

#[test]
fn a_latitude_goes_up_to_90_degrees() {
    assert!(Latitude::north(fraction(90, 1), fraction(0, 1), fraction(0, 1)).is_ok());
    assert!(Latitude::south(fraction(900_000, 10_000), fraction(0, 1), fraction(0, 1)).is_ok());
    assert!(Latitude::north(fraction(89, 1), fraction(59, 1), fraction(60_000, 1001)).is_ok());
    let refused = Err(ValueError::LatitudeOutOfRange);
    assert_eq!(
        Latitude::north(fraction(90, 1), fraction(0, 1), fraction(1, 1)),
        refused
    );
    assert_eq!(
        Latitude::south(fraction(90, 1), fraction(1, 10_000), fraction(0, 1)),
        refused
    );
    assert_eq!(
        Latitude::north(fraction(900_001, 10_000), fraction(0, 1), fraction(0, 1)),
        refused
    );
    assert_eq!(
        Latitude::north(fraction(91, 1), fraction(0, 1), fraction(0, 1)),
        refused
    );
    assert_eq!(
        Latitude::north(fraction(u32::MAX, 1), fraction(0, 1), fraction(0, 1)),
        refused
    );
    // 180 degrees is a longitude, not a latitude.
    assert_eq!(
        Latitude::north(fraction(180, 1), fraction(0, 1), fraction(0, 1)),
        refused
    );
}

#[test]
fn a_longitude_goes_up_to_180_degrees() {
    assert!(Longitude::east(fraction(180, 1), fraction(0, 1), fraction(0, 1)).is_ok());
    assert!(Longitude::west(fraction(179, 1), fraction(599_999, 10_000), fraction(0, 1)).is_ok());
    let refused = Err(ValueError::LongitudeOutOfRange);
    assert_eq!(
        Longitude::east(fraction(180, 1), fraction(0, 1), fraction(1, 1000)),
        refused
    );
    assert_eq!(
        Longitude::west(fraction(180, 1), fraction(1, 1), fraction(0, 1)),
        refused
    );
    assert_eq!(
        Longitude::east(fraction(181, 1), fraction(0, 1), fraction(0, 1)),
        refused
    );
    // The largest fractions: the products stay exact.
    assert_eq!(
        Longitude::east(
            fraction(u32::MAX, u32::MAX),
            fraction(59, 1),
            fraction(59, 1)
        ),
        Ok(Longitude {
            angle: Angle {
                degrees: fraction(u32::MAX, u32::MAX),
                minutes: fraction(59, 1),
                seconds: fraction(59, 1),
            },
            west: false,
        })
    );
    assert_eq!(
        Longitude::east(fraction(u32::MAX, 1), fraction(0, 1), fraction(0, 1)),
        refused
    );
}

#[test]
fn zero_is_a_real_coordinate() {
    let equator = Latitude::north(fraction(0, 1), fraction(0, 1), fraction(0, 1)).unwrap();
    assert_eq!(equator.to_decimal_degrees(), 0.0);
    let meridian = Longitude::west(fraction(0, 1), fraction(0, 1), fraction(0, 1)).unwrap();
    assert_eq!(meridian.to_decimal_degrees(), 0.0);
    // Zero to the south or west, or below, is no negative zero: it
    // prints without a minus sign.
    let south = Latitude::south(fraction(0, 1), fraction(0, 1), fraction(0, 1)).unwrap();
    for zero in [
        south.to_decimal_degrees(),
        meridian.to_decimal_degrees(),
        Altitude::below(fraction(0, 1)).unwrap().to_meters(),
    ] {
        assert!(zero.is_sign_positive(), "{zero}");
        assert_eq!(format!("{zero:.5}"), "0.00000");
    }
    // Recorded with another hemisphere, it is another value.
    assert_ne!(
        Latitude::south(fraction(0, 1), fraction(0, 1), fraction(0, 1)),
        Ok(equator)
    );
}

#[test]
fn decimal_degrees_are_negative_to_the_south_and_west() {
    let north = tower_latitude().to_decimal_degrees();
    assert!((north - 48.858_221_666).abs() < 1e-9, "{north}");
    let south = Latitude::south(fraction(33, 1), fraction(51, 1), fraction(31_000, 1000)).unwrap();
    assert!((south.to_decimal_degrees() + 33.858_611_111).abs() < 1e-9);
    let east = tower_longitude().to_decimal_degrees();
    assert!((east - 2.294_5).abs() < 1e-9, "{east}");
    let west = Longitude::west(fraction(74, 1), fraction(2, 1), fraction(40_002, 1000)).unwrap();
    assert!((west.to_decimal_degrees() + 74.044_445).abs() < 1e-9);
}

#[test]
fn equality_is_of_what_is_recorded() {
    let thirty = Latitude::north(fraction(10, 1), fraction(30, 1), fraction(0, 1)).unwrap();
    let decimals =
        Latitude::north(fraction(10, 1), fraction(300_000, 10_000), fraction(0, 1)).unwrap();
    assert_eq!(thirty.to_decimal_degrees(), decimals.to_decimal_degrees());
    assert_ne!(thirty, decimals);
    assert_ne!(
        Latitude::north(fraction(10, 1), fraction(30, 1), fraction(0, 1)),
        Latitude::south(fraction(10, 1), fraction(30, 1), fraction(0, 1))
    );
    assert_ne!(
        Altitude::above(fraction(10, 1)),
        Altitude::above(fraction(100, 10)),
        "meters as recorded"
    );
}

#[test]
fn an_altitude_keeps_its_side() {
    let above = Altitude::above(fraction(3505, 100)).unwrap();
    assert_eq!(above.meters(), fraction(3505, 100));
    assert!(!above.is_below());
    assert_eq!(above.to_meters(), 35.05);
    let below = Altitude::below(fraction(4305, 100)).unwrap();
    assert!(below.is_below());
    assert_eq!(below.to_meters(), -43.05);
    // Zero meters is a real altitude, on either side.
    assert_eq!(Altitude::above(fraction(0, 1)).unwrap().to_meters(), 0.0);
    assert!(Altitude::below(fraction(0, 1)).is_ok());
    assert_eq!(
        Altitude::above(fraction(35, 0)),
        Err(ValueError::ZeroDenominator)
    );
    assert_eq!(
        Altitude::below(fraction(0, 0)),
        Err(ValueError::ZeroDenominator)
    );
}

#[test]
fn a_direction_is_below_360_degrees() {
    let facing = Direction::new(fraction(35_999, 100), North::True).unwrap();
    assert_eq!(facing.degrees(), fraction(35_999, 100));
    assert_eq!(facing.north(), North::True);
    assert!(Direction::new(fraction(0, 1), North::Magnetic).is_ok());
    let refused = Err(ValueError::DirectionOutOfRange);
    assert_eq!(Direction::new(fraction(360, 1), North::True), refused);
    assert_eq!(
        Direction::new(fraction(36_000, 100), North::Magnetic),
        refused
    );
    assert_eq!(Direction::new(fraction(u32::MAX, 1), North::True), refused);
    assert_eq!(
        Direction::new(fraction(90, 0), North::True),
        Err(ValueError::ZeroDenominator)
    );
    // 360/0 breaks both rules: the denominator is checked first.
    assert_eq!(
        Direction::new(fraction(360, 0), North::True),
        Err(ValueError::ZeroDenominator)
    );
}

#[test]
fn every_north_name_is_the_one_documented_and_display_writes_it() {
    // The match has no wildcard arm, so a variant added later does not
    // compile until it is named here, beside the list it belongs in.
    // Once it is in the list, the names fail until its name is listed.
    let all = [North::True, North::Magnetic];
    for north in all {
        match north {
            North::True | North::Magnetic => {}
        }
    }
    assert_names(&all, North::name, &["True north", "Magnetic north"]);
    assert_ordered(&all);
}

#[test]
fn a_location_starts_from_its_position() {
    let location = Location::new(tower_latitude(), tower_longitude());
    assert_eq!(location.latitude(), tower_latitude());
    assert_eq!(location.longitude(), tower_longitude());
    assert_eq!(location.altitude(), None);
    assert_eq!(location.time(), None);
    assert_eq!(location.image_direction(), None);
    assert_eq!(location.map_datum(), None);
}

#[test]
fn each_builder_sets_its_part() {
    let altitude = Altitude::above(fraction(35, 1)).unwrap();
    let time = DateTime::new(2026, 6, 21, 10, 15, 30)
        .unwrap()
        .with_offset_minutes(0)
        .unwrap();
    let direction = Direction::new(fraction(275, 1), North::Magnetic).unwrap();
    let location = Location::new(tower_latitude(), tower_longitude())
        .with_altitude(altitude)
        .with_time(time)
        .with_image_direction(direction)
        .with_map_datum("WGS-84");
    assert_eq!(location.altitude(), Some(altitude));
    assert_eq!(location.time(), Some(time));
    assert_eq!(location.image_direction(), Some(direction));
    assert_eq!(location.map_datum(), Some("WGS-84"));
    // A later value replaces an earlier one, and a text is stored as
    // given.
    let below = Altitude::below(fraction(2, 1)).unwrap();
    let location = location.with_altitude(below).with_map_datum(" TOKYO ");
    assert_eq!(location.altitude(), Some(below));
    assert_eq!(location.map_datum(), Some(" TOKYO "));
}
