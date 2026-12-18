// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// The date and time every test starts from, with a NUL as in a file.
const DATE: &[u8] = b"2022:01:31 10:20:30\0";

#[test]
fn each_form_of_an_xmp_date_gives_a_time_to_the_second_or_none() {
    let base = DateTime::new(2026, 11, 27, 10, 20, 30).expect("a time");
    let cases: [(&str, Option<DateTime>); 8] = [
        ("2026", None),
        ("2026-11", None),
        ("2026-11-27", None),
        ("2026-11-27T10:20", None),
        ("2026-11-27T10:20:30", Some(base)),
        (
            "2026-11-27T10:20:30.25",
            base.with_subseconds(250_000_000, 2).ok(),
        ),
        ("2026-11-27T10:20:30Z", base.with_offset_minutes(0).ok()),
        (
            "2026-11-27T10:20:30+01:00",
            base.with_offset_minutes(60).ok(),
        ),
    ];
    for (text, time) in cases {
        assert_eq!(DateTime::from_xmp(text), time, "{text}");
    }
}

#[test]
fn an_xmp_date_keeps_its_fraction_digits_and_its_offset_together() {
    let time = DateTime::from_xmp("\n  2026-11-27T10:20:30.250-05:30\t\r\n").expect("a time");
    assert_eq!(time.to_string(), "2026-11-27T10:20:30.250-05:30");
    assert_eq!(time.subsecond_digits(), 3);
    let long = DateTime::from_xmp("2026-11-27T10:20:30.1234567891Z").expect("a time");
    assert_eq!(
        (long.nanosecond(), long.subsecond_digits()),
        (123_456_789, 9)
    );
    assert_eq!(long.offset_minutes(), Some(0));
}

#[test]
fn an_xmp_date_in_another_form_or_not_real_gives_none() {
    for text in [
        "2026-11-27T10:20Z",
        "2026-11-27T10:20+01:00",
        "2026-11-27 10:20:30",
        "2026-11-27t10:20:30",
        "2026:11:27T10:20:30",
        "2026-11-27T10:20:30.",
        "2026-11-27T10:20:30.5x",
        "2026-11-27T10:20:30 +01:00",
        "2026-11-27T10:20:30+0100",
        "2026-11-27T10:20:30+15:00",
        "2026-11-27T10:20:30+01:60",
        "2026-11-27T10:20:30z",
        "2026-13-27T10:20:30",
        "2026-02-30T10:20:30",
        "2026-11-27T24:00:00",
        "2026-11-27T10:20:60",
        "",
    ] {
        assert_eq!(DateTime::from_xmp(text), None, "{text:?}");
    }
}

#[test]
fn an_iim_date_and_time_give_a_time_with_or_without_an_offset() {
    let base = DateTime::new(1990, 1, 27, 13, 30, 15).expect("a time");
    assert_eq!(DateTime::from_iim(b"19900127", b"133015"), Some(base));
    // IIM's own example: Frankfurt time, an hour ahead of UTC.
    let frankfurt = DateTime::from_iim(b"19900127", b"133015+0100").expect("a time");
    assert_eq!(frankfurt, base.with_offset_minutes(60).unwrap());
    assert_eq!(frankfurt.to_string(), "1990-01-27T13:30:15+01:00");
    let west = DateTime::from_iim(b"19900127", b"133015-0530").expect("a time");
    assert_eq!(west.offset_minutes(), Some(-330));
    // Padding is cut, as in every text of a file.
    assert_eq!(
        DateTime::from_iim(b" 19900127\0", b"133015+0100 \0\0"),
        Some(frankfurt)
    );
}

#[test]
fn an_iim_date_or_time_in_another_form_or_not_real_gives_none() {
    let good_date: &[u8] = b"19900127";
    let good_time: &[u8] = b"133015";
    for date in [
        &b"1990-1-27"[..],
        b"1990-01-27",
        b"199001270",
        b"1990012",
        b"19900027",
        b"19900100",
        b"00000000",
        b"19900230",
        b"1990O127",
        b"",
    ] {
        assert_eq!(
            DateTime::from_iim(date, good_time),
            None,
            "{:?}",
            String::from_utf8_lossy(date)
        );
    }
    for time in [
        &b"13:30:15-05:00"[..],
        b"13:30:15",
        b"1330",
        b"13301",
        b"133015+01",
        b"133015+01:00",
        b"133015 0100",
        b"133015+0160",
        b"133015+1500",
        b"133015Z",
        b"240000",
        b"133060",
        b"",
    ] {
        assert_eq!(
            DateTime::from_iim(good_date, time),
            None,
            "{:?}",
            String::from_utf8_lossy(time)
        );
    }
}

/// The time read from the three texts, which the test expects to be
/// accepted.
fn read(date: &[u8], subsec: Option<&[u8]>, offset: Option<&[u8]>) -> DateTime {
    DateTime::from_exif(date, subsec, offset).unwrap_or_else(|| {
        panic!(
            "{:?} {:?} {:?} refused",
            String::from_utf8_lossy(date),
            subsec.map(String::from_utf8_lossy),
            offset.map(String::from_utf8_lossy),
        )
    })
}

/// Checks every getter of `time`, the date and time as one tuple, and
/// its [`Display`](fmt::Display) form.
fn check(
    time: DateTime,
    fields: (u16, u8, u8, u8, u8, u8),
    nanosecond: u32,
    offset: Option<i16>,
    display: &str,
) {
    assert_eq!(
        (
            time.year(),
            time.month(),
            time.day(),
            time.hour(),
            time.minute(),
            time.second(),
        ),
        fields,
        "{display}"
    );
    assert_eq!(time.nanosecond(), nanosecond, "{display}");
    assert_eq!(time.offset_minutes(), offset, "{display}");
    assert_eq!(time.to_string(), display);
}

/// Checks that `date` is refused, whatever the fraction and offset.
fn refused(date: &[u8]) {
    assert_eq!(
        DateTime::from_exif(date, Some(b"85\0"), Some(b"+01:00\0")),
        None,
        "{:?}",
        String::from_utf8_lossy(date)
    );
}

const FIELDS: (u16, u8, u8, u8, u8, u8) = (2022, 1, 31, 10, 20, 30);

#[test]
fn the_z9_form() {
    let time = read(DATE, Some(b"85\0"), Some(b"-05:00\0"));
    check(
        time,
        FIELDS,
        850_000_000,
        Some(-300),
        "2022-01-31T10:20:30.85-05:00",
    );
}

#[test]
fn without_subseconds_or_offset() {
    check(
        read(DATE, None, None),
        FIELDS,
        0,
        None,
        "2022-01-31T10:20:30",
    );
}

#[test]
fn one_to_nine_subsecond_digits_are_kept_as_recorded() {
    let cases: [(&[u8], u32, &str); 4] = [
        (b"5", 500_000_000, "2022-01-31T10:20:30.5"),
        (b"050", 50_000_000, "2022-01-31T10:20:30.050"),
        (b"000000001", 1, "2022-01-31T10:20:30.000000001"),
        (b"123456789", 123_456_789, "2022-01-31T10:20:30.123456789"),
    ];
    for (subsec, nanosecond, display) in cases {
        check(
            read(DATE, Some(subsec), None),
            FIELDS,
            nanosecond,
            None,
            display,
        );
    }
}

#[test]
fn subsecond_digits_past_nine_are_cut_not_rounded() {
    let cases: [(&[u8], u32, &str); 2] = [
        (b"1234567890", 123_456_789, "2022-01-31T10:20:30.123456789"),
        (b"1234567899", 123_456_789, "2022-01-31T10:20:30.123456789"),
    ];
    for (subsec, nanosecond, display) in cases {
        check(
            read(DATE, Some(subsec), None),
            FIELDS,
            nanosecond,
            None,
            display,
        );
    }
}

#[test]
fn equality_counts_the_subsecond_digits() {
    let half = read(DATE, Some(b"5"), None);
    let fifty = read(DATE, Some(b"50"), None);
    assert_eq!(half.nanosecond(), fifty.nanosecond());
    assert_ne!(half, fifty);
    assert_eq!(half, read(DATE, Some(b"5\0"), None));
    assert_ne!(read(DATE, Some(b"0"), None), read(DATE, None, None));
}

#[test]
fn subseconds_padded_with_spaces() {
    let cases: [&[u8]; 4] = [b"85  \0", b" 85", b"85 ", b" 85 "];
    for subsec in cases {
        check(
            read(DATE, Some(subsec), None),
            FIELDS,
            850_000_000,
            None,
            "2022-01-31T10:20:30.85",
        );
    }
}

#[test]
fn malformed_subseconds_leave_the_time_without_them() {
    let cases: [&[u8]; 8] = [b"8 5", b"", b"\0", b"   ", b"ab", b"\t85", b"85\t", b"-5"];
    for subsec in cases {
        check(
            read(DATE, Some(subsec), Some(b"+01:00")),
            FIELDS,
            0,
            Some(60),
            "2022-01-31T10:20:30+01:00",
        );
        // The time alone cannot tell an empty fraction from a refused
        // one, since both leave it without sub-seconds; the reader of
        // the fraction can.
        assert_eq!(parse_subsec(subsec), None, "{subsec:?}");
    }
}

#[test]
fn offsets_accepted() {
    let cases: [(&[u8], i16, &str); 8] = [
        (b"+00:00", 0, "2022-01-31T10:20:30+00:00"),
        (b"-00:00", 0, "2022-01-31T10:20:30+00:00"),
        (b"+14:00", 840, "2022-01-31T10:20:30+14:00"),
        (b"-14:00", -840, "2022-01-31T10:20:30-14:00"),
        (b"-12:00", -720, "2022-01-31T10:20:30-12:00"),
        (b"+05:30\0", 330, "2022-01-31T10:20:30+05:30"),
        (b"-09:30", -570, "2022-01-31T10:20:30-09:30"),
        (b" -05:00 \0", -300, "2022-01-31T10:20:30-05:00"),
    ];
    for (offset, minutes, display) in cases {
        check(
            read(DATE, None, Some(offset)),
            FIELDS,
            0,
            Some(minutes),
            display,
        );
    }
}

#[test]
fn malformed_offsets_leave_the_time_without_one() {
    let cases: [&[u8]; 12] = [
        b"+5:00",
        b"05:00",
        b"+05:60",
        b"Z",
        b"+0500",
        b"+05:000",
        b" 05:00",
        b"+05 :00",
        b"\t+05:00",
        b"+05-00",
        b"",
        b"\0",
    ];
    for offset in cases {
        check(
            read(DATE, Some(b"85"), Some(offset)),
            FIELDS,
            850_000_000,
            None,
            "2022-01-31T10:20:30.85",
        );
    }
}

#[test]
fn offsets_beyond_fourteen_hours_leave_the_time_without_one() {
    let cases: [&[u8]; 5] = [b"+14:01", b"-14:30", b"+15:00", b"+23:30", b"+24:00"];
    for offset in cases {
        check(
            read(DATE, Some(b"85"), Some(offset)),
            FIELDS,
            850_000_000,
            None,
            "2022-01-31T10:20:30.85",
        );
    }
}

#[test]
fn an_offset_given_apart_is_taken_up_to_fourteen_hours() {
    let cases: [(i16, &str); 5] = [
        (60, "2022-01-31T10:20:30.85+01:00"),
        (0, "2022-01-31T10:20:30.85+00:00"),
        (-420, "2022-01-31T10:20:30.85-07:00"),
        (840, "2022-01-31T10:20:30.85+14:00"),
        (-840, "2022-01-31T10:20:30.85-14:00"),
    ];
    for (minutes, display) in cases {
        // On a time without an offset, and in place of an Exif one.
        for offset in [None, Some(&b"-05:00"[..])] {
            let time = read(DATE, Some(b"85"), offset).with_offset_minutes(minutes);
            check(
                time.expect("an offset in range"),
                FIELDS,
                850_000_000,
                Some(minutes),
                display,
            );
        }
    }
}

#[test]
fn an_offset_given_apart_beyond_fourteen_hours_is_refused() {
    for minutes in [841, -841, 15360, i16::MAX, i16::MIN] {
        let time = read(DATE, Some(b"85"), None);
        assert_eq!(
            time.with_offset_minutes(minutes),
            Err(ValueError::OffsetOutOfRange),
            "{minutes}"
        );
    }
}

#[test]
fn unset_clocks_are_none() {
    refused(b"                   \0");
    refused(b"    :  :     :  :  \0");
    refused(b"0000:00:00 00:00:00\0");
    refused(b"\0");
    refused(b"");
}

#[test]
fn leap_years_follow_the_gregorian_rule() {
    let accepted: [(&[u8], u16, &str); 2] = [
        (b"2024:02:29 00:00:00", 2024, "2024-02-29T00:00:00"),
        (b"2000:02:29 00:00:00", 2000, "2000-02-29T00:00:00"),
    ];
    for (date, year, display) in accepted {
        check(
            read(date, None, None),
            (year, 2, 29, 0, 0, 0),
            0,
            None,
            display,
        );
    }
    refused(b"2023:02:29 00:00:00");
    refused(b"1900:02:29 00:00:00");
    refused(b"2024:02:30 00:00:00");
}

#[test]
fn each_field_is_checked_against_its_range() {
    check(
        read(b"2022:12:31 23:59:59", None, None),
        (2022, 12, 31, 23, 59, 59),
        0,
        None,
        "2022-12-31T23:59:59",
    );
    check(
        read(b"2022:04:30 00:00:00", None, None),
        (2022, 4, 30, 0, 0, 0),
        0,
        None,
        "2022-04-30T00:00:00",
    );
    refused(b"2022:04:31 00:00:00");
    refused(b"2022:01:32 00:00:00");
    refused(b"2022:13:01 00:00:00");
    refused(b"2022:00:01 00:00:00");
    refused(b"2022:01:00 00:00:00");
    refused(b"2022:01:31 24:00:00");
    refused(b"2022:01:31 10:60:00");
    refused(b"2022:01:31 10:20:60");
}

#[test]
fn wrong_separators_are_none() {
    refused(b"2022-01-31 10:20:30");
    refused(b"2022:01:31T10:20:30");
    refused(b"2022:01:31 10-20-30");
    refused(b"2022:01:31:10:20:30");
    // Each separator on its own, so that none goes unchecked.
    for place in [4, 7, 10, 13, 16] {
        let mut date = *b"2022:01:31 10:20:30";
        date[place] = b'/';
        refused(&date);
    }
}

#[test]
fn wrong_lengths_are_none() {
    refused(b"2022:01:31 10:20:3");
    refused(b"2022:01:31 10:20:300");
    refused(b"2022:01:31  10:20:30");
    refused(b"2022:01:31 10:20:30\t");
    refused(b"2022:1:31 10:20:30\0");
}

#[test]
fn a_date_padded_with_spaces_is_read() {
    let cases: [&[u8]; 3] = [
        b" 2022:01:31 10:20:30",
        b"2022:01:31 10:20:30 ",
        b"  2022:01:31 10:20:30  \0",
    ];
    for date in cases {
        check(
            read(date, None, None),
            FIELDS,
            0,
            None,
            "2022-01-31T10:20:30",
        );
    }
}

#[test]
fn non_digits_in_digit_places_are_none() {
    // U+0662, an Arabic-Indic two, takes two bytes in UTF-8 and here
    // stands for "20", so the length is still 19.
    refused("\u{662}22:01:31 10:20:30".as_bytes());
    refused(b"2022:01:31 10:20:3\xff");
    refused(b"\xb2022:01:31 10:20:30");
    refused(b"2022:01:31 1 :20:30");
    refused(b"2022:01:31  1:20:30");
    refused(b"2022:0a:31 10:20:30");
}

#[test]
fn bytes_after_the_first_nul_are_ignored() {
    check(
        read(
            b"2022:01:31 10:20:30\0garbage",
            Some(b"85\09"),
            Some(b"-05:00\0+01:00"),
        ),
        FIELDS,
        850_000_000,
        Some(-300),
        "2022-01-31T10:20:30.85-05:00",
    );
}

#[test]
fn subsecond_digits_count_what_was_recorded() {
    assert_eq!(read(DATE, None, None).subsecond_digits(), 0);
    assert_eq!(read(DATE, Some(b"5"), None).subsecond_digits(), 1);
    assert_eq!(read(DATE, Some(b"50"), None).subsecond_digits(), 2);
    assert_eq!(read(DATE, Some(b"00"), None).subsecond_digits(), 2);
    assert_eq!(read(DATE, Some(b"1234567890"), None).subsecond_digits(), 9);
}

/// The time `new` builds from these fields, which the test expects to
/// be accepted.
fn built(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> DateTime {
    DateTime::new(year, month, day, hour, minute, second).unwrap_or_else(|err| {
        panic!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} refused: {err}")
    })
}

#[test]
fn new_takes_29_february_only_in_a_gregorian_leap_year() {
    assert_eq!(built(2024, 2, 29, 0, 0, 0).day(), 29);
    let refused = Err(ValueError::DayOutOfRange);
    assert_eq!(DateTime::new(2023, 2, 29, 0, 0, 0), refused);
    // The century rule: 400 divides 2000, not 1900.
    assert_eq!(built(2000, 2, 29, 0, 0, 0).day(), 29);
    assert_eq!(DateTime::new(1900, 2, 29, 0, 0, 0), refused);
    assert_eq!(DateTime::new(2024, 2, 30, 0, 0, 0), refused);
}

#[test]
fn new_checks_each_field_against_its_range() {
    assert_eq!(built(2022, 4, 30, 0, 0, 0).day(), 30);
    let new = DateTime::new;
    assert_eq!(new(2022, 4, 31, 0, 0, 0), Err(ValueError::DayOutOfRange));
    assert_eq!(new(2022, 0, 1, 0, 0, 0), Err(ValueError::MonthOutOfRange));
    assert_eq!(new(2022, 13, 1, 0, 0, 0), Err(ValueError::MonthOutOfRange));
    assert_eq!(new(2022, 1, 0, 0, 0, 0), Err(ValueError::DayOutOfRange));
    let last = built(2022, 12, 31, 23, 59, 59);
    assert_eq!(last.to_string(), "2022-12-31T23:59:59");
    assert_eq!(new(2022, 1, 31, 24, 0, 0), Err(ValueError::HourOutOfRange));
    assert_eq!(
        new(2022, 1, 31, 10, 60, 0),
        Err(ValueError::MinuteOutOfRange)
    );
    assert_eq!(
        new(2022, 1, 31, 10, 20, 60),
        Err(ValueError::SecondOutOfRange)
    );
}

#[test]
fn new_reports_the_first_rule_broken_in_its_documented_order() {
    let new = DateTime::new;
    // Every field out of range: the year is checked first.
    assert_eq!(
        new(10000, 13, 0, 24, 60, 60),
        Err(ValueError::YearOutOfRange)
    );
    assert_eq!(
        new(2022, 13, 0, 24, 60, 60),
        Err(ValueError::MonthOutOfRange)
    );
    assert_eq!(new(2022, 1, 0, 24, 60, 60), Err(ValueError::DayOutOfRange));
    assert_eq!(new(2022, 1, 1, 24, 60, 60), Err(ValueError::HourOutOfRange));
    assert_eq!(
        new(2022, 1, 1, 23, 60, 60),
        Err(ValueError::MinuteOutOfRange)
    );
}

#[test]
fn new_takes_the_years_four_digits_can_show() {
    assert_eq!(built(0, 1, 1, 0, 0, 0).to_string(), "0000-01-01T00:00:00");
    assert_eq!(
        built(9999, 12, 31, 0, 0, 0).to_string(),
        "9999-12-31T00:00:00"
    );
    let refused = Err(ValueError::YearOutOfRange);
    assert_eq!(DateTime::new(10000, 1, 1, 0, 0, 0), refused);
    assert_eq!(DateTime::new(u16::MAX, 1, 1, 0, 0, 0), refused);
}

#[test]
fn new_builds_a_time_without_subseconds_or_offset_as_a_file_gives_it() {
    let time = built(2022, 1, 31, 10, 20, 30);
    check(time, FIELDS, 0, None, "2022-01-31T10:20:30");
    assert_eq!(time.subsecond_digits(), 0);
    assert_eq!(time, read(DATE, None, None));
}

#[test]
fn with_subseconds_takes_one_to_nine_digits() {
    let time = built(2022, 1, 31, 10, 20, 30);
    let refused = Err(ValueError::SubsecondDigitsOutOfRange);
    assert_eq!(time.with_subseconds(0, 0), refused);
    assert_eq!(time.with_subseconds(500_000_000, 0), refused);
    assert_eq!(time.with_subseconds(0, 10), refused);
    assert_eq!(time.with_subseconds(500_000_000, 10), refused);
    let nine = time.with_subseconds(999_999_999, 9).unwrap();
    assert_eq!(nine.to_string(), "2022-01-31T10:20:30.999999999");
    assert_eq!(nine.subsecond_digits(), 9);
}

#[test]
fn with_subseconds_refuses_a_whole_second() {
    let time = built(2022, 1, 31, 10, 20, 30);
    let refused = Err(ValueError::NanosecondOutOfRange);
    assert_eq!(time.with_subseconds(1_000_000_000, 9), refused);
    assert_eq!(time.with_subseconds(1_000_000_000, 1), refused);
    assert_eq!(time.with_subseconds(u32::MAX, 9), refused);
}

#[test]
fn with_subseconds_reports_the_first_rule_broken_in_its_documented_order() {
    let time = built(2022, 1, 31, 10, 20, 30);
    // A whole second that two digits cannot hold either, with no digits:
    // the digits are checked first, then the whole second.
    assert_eq!(
        time.with_subseconds(1_000_000_001, 0),
        Err(ValueError::SubsecondDigitsOutOfRange)
    );
    assert_eq!(
        time.with_subseconds(1_000_000_001, 2),
        Err(ValueError::NanosecondOutOfRange)
    );
}

#[test]
fn with_subseconds_refuses_what_its_digits_cannot_hold() {
    let time = built(2022, 1, 31, 10, 20, 30);
    let hundredths = time.with_subseconds(850_000_000, 2).unwrap();
    check(
        hundredths,
        FIELDS,
        850_000_000,
        None,
        "2022-01-31T10:20:30.85",
    );
    let refused = Err(ValueError::NanosecondFinerThanDigits);
    assert_eq!(time.with_subseconds(855_000_000, 2), refused);
    assert_eq!(time.with_subseconds(1, 8), refused);
    assert_eq!(
        time.with_subseconds(1, 9).unwrap().to_string(),
        "2022-01-31T10:20:30.000000001"
    );
}

#[test]
fn with_subseconds_of_zero_differs_from_none() {
    let time = built(2022, 1, 31, 10, 20, 30);
    let zero = time.with_subseconds(0, 1).unwrap();
    assert_eq!(zero.to_string(), "2022-01-31T10:20:30.0");
    assert_eq!((zero.nanosecond(), zero.subsecond_digits()), (0, 1));
    assert_ne!(zero, time);
}

#[test]
fn with_subseconds_replaces_earlier_ones_as_a_file_gives_them() {
    let time = built(2022, 1, 31, 10, 20, 30);
    let hundredths = time.with_subseconds(850_000_000, 2).unwrap();
    assert_eq!(hundredths, read(DATE, Some(b"85"), None));
    let tenths = hundredths.with_subseconds(500_000_000, 1).unwrap();
    assert_eq!(tenths, read(DATE, Some(b"5"), None));
    assert_eq!(tenths.subsecond_digits(), 1);
}

#[test]
fn with_offset_minutes_takes_fourteen_hours_either_way() {
    let time = built(2022, 1, 31, 10, 20, 30);
    let east = time.with_offset_minutes(840).unwrap();
    assert_eq!(east.to_string(), "2022-01-31T10:20:30+14:00");
    let west = time.with_offset_minutes(-840).unwrap();
    assert_eq!(west.to_string(), "2022-01-31T10:20:30-14:00");
    let refused = Err(ValueError::OffsetOutOfRange);
    assert_eq!(time.with_offset_minutes(841), refused);
    assert_eq!(time.with_offset_minutes(-841), refused);
}

#[test]
fn with_offset_minutes_replaces_an_earlier_one_as_a_file_gives_it() {
    let time = built(2022, 1, 31, 10, 20, 30)
        .with_subseconds(850_000_000, 2)
        .and_then(|time| time.with_offset_minutes(60))
        .and_then(|time| time.with_offset_minutes(-300))
        .unwrap();
    assert_eq!(time.offset_minutes(), Some(-300));
    assert_eq!(time, read(DATE, Some(b"85"), Some(b"-05:00")));
}

/// The nanoseconds in a second, for the expected values.
const SECOND: i128 = 1_000_000_000;

/// The nanoseconds in a day.
const DAY: i128 = 86_400 * SECOND;

#[test]
fn the_local_count_starts_at_1970_and_counts_the_fraction() {
    assert_eq!(built(1970, 1, 1, 0, 0, 0).to_local_nanoseconds(), 0);
    let and_a_half = built(1970, 1, 1, 0, 0, 1)
        .with_subseconds(500_000_000, 1)
        .unwrap();
    assert_eq!(and_a_half.to_local_nanoseconds(), 1_500_000_000);
    assert_eq!(
        built(1969, 12, 31, 23, 59, 59).to_local_nanoseconds(),
        -SECOND
    );
}

#[test]
fn the_local_count_matches_the_date_program() {
    // The seconds that GNU date 9.11 prints for these times in UTC,
    // with `date -u -d 2000-03-01T00:00:00Z +%s`; run only to compare.
    let cases = [
        (built(2000, 3, 1, 0, 0, 0), 951_868_800),
        (built(2024, 2, 29, 12, 0, 0), 1_709_208_000),
        (built(0, 1, 1, 0, 0, 0), -62_167_219_200),
        (built(9999, 12, 31, 23, 59, 59), 253_402_300_799),
    ];
    for (time, seconds) in cases {
        assert_eq!(time.to_local_nanoseconds(), seconds * SECOND, "{time}");
    }
}

#[test]
fn the_first_and_last_moments_a_time_holds_count_without_overflow() {
    let first = built(0, 1, 1, 0, 0, 0).with_offset_minutes(840).unwrap();
    let first_local = -62_167_219_200 * SECOND;
    assert_eq!(first.to_local_nanoseconds(), first_local);
    assert_eq!(
        first.to_unix_nanoseconds(),
        Some(first_local - 14 * 3600 * SECOND)
    );
    let last = built(9999, 12, 31, 23, 59, 59)
        .with_subseconds(999_999_999, 9)
        .and_then(|time| time.with_offset_minutes(-840))
        .unwrap();
    let last_local = 253_402_300_799 * SECOND + 999_999_999;
    assert_eq!(last.to_local_nanoseconds(), last_local);
    assert_eq!(
        last.to_unix_nanoseconds(),
        Some(last_local + 14 * 3600 * SECOND)
    );
}

#[test]
fn every_day_from_the_year_0_to_9999_adds_one_day() {
    // Each next day is the one `new` accepts: the next in the month,
    // else the first of the next month, else of the next year.
    let mut time = built(0, 1, 1, 0, 0, 0);
    let first = time.to_local_nanoseconds();
    let mut steps: i128 = 0;
    while time != built(9999, 12, 31, 0, 0, 0) {
        let (year, month, day) = (time.year(), time.month(), time.day());
        let next = DateTime::new(year, month, day + 1, 0, 0, 0)
            .or_else(|_| DateTime::new(year, month + 1, 1, 0, 0, 0))
            .or_else(|_| DateTime::new(year + 1, 1, 1, 0, 0, 0))
            .unwrap();
        assert_eq!(
            next.to_local_nanoseconds() - time.to_local_nanoseconds(),
            DAY,
            "{time} to {next}"
        );
        time = next;
        steps += 1;
    }
    // The rule repeats every 400 years, of 365 days each and 97 leap
    // days; 10 000 years are 25 such cycles, so their days less one
    // are the steps from the first day to the last.
    let days = 25 * (400 * 365 + 97);
    assert_eq!(steps, days - 1);
    assert_eq!(time.to_local_nanoseconds() - first, steps * DAY);
}

#[test]
fn the_unix_count_takes_the_offset_away() {
    let time = built(2024, 5, 1, 10, 20, 30);
    let local = time.to_local_nanoseconds();
    assert_eq!(time.to_unix_nanoseconds(), None);
    let ahead = time.with_offset_minutes(120).unwrap();
    assert_eq!(ahead.to_unix_nanoseconds(), Some(local - 2 * 3600 * SECOND));
    let behind = time.with_offset_minutes(-300).unwrap();
    assert_eq!(
        behind.to_unix_nanoseconds(),
        Some(local + 5 * 3600 * SECOND)
    );
    // The offset changes the Unix count only.
    assert_eq!(ahead.to_local_nanoseconds(), local);
}

#[test]
fn one_moment_in_two_offsets_has_one_unix_count_and_two_local_ones() {
    // Paris and New York in May, on summer time.
    let paris = built(2024, 5, 1, 12, 0, 0)
        .with_offset_minutes(120)
        .unwrap();
    let new_york = built(2024, 5, 1, 6, 0, 0)
        .with_offset_minutes(-240)
        .unwrap();
    assert_eq!(paris.to_unix_nanoseconds(), new_york.to_unix_nanoseconds());
    assert_ne!(
        paris.to_local_nanoseconds(),
        new_york.to_local_nanoseconds()
    );
}

#[test]
fn the_frames_of_a_burst_order_by_their_fraction() {
    let second = built(2024, 5, 1, 10, 20, 30);
    let earlier = second.with_subseconds(250_000_000, 2).unwrap();
    let later = second.with_subseconds(750_000_000, 2).unwrap();
    assert!(second.to_local_nanoseconds() < earlier.to_local_nanoseconds());
    assert!(earlier.to_local_nanoseconds() < later.to_local_nanoseconds());
    // `.5` and `.50` name one moment, though they are not equal.
    let half = second.with_subseconds(500_000_000, 1).unwrap();
    let fifty = second.with_subseconds(500_000_000, 2).unwrap();
    assert_ne!(half, fifty);
    assert_eq!(half.to_local_nanoseconds(), fifty.to_local_nanoseconds());
}
