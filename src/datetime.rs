// SPDX-License-Identifier: GPL-3.0-or-later

//! Dates and times as a camera's clock records them.
//!
//! A camera stamps each picture with the time its clock showed when the
//! picture was taken: local time, in whatever zone the clock was set to.
//! Many cameras also record the fraction of a second and the offset of
//! that clock from UTC. [`DateTime`] holds such a time as it was recorded,
//! checked to be a real date and time, and shows it in ISO 8601 form.
//! It has no order of its own: [`DateTime::to_local_nanoseconds`] and
//! [`DateTime::to_unix_nanoseconds`] give the numbers to sort by.
//!
//! Exif stores the three parts as separate ASCII texts: the date and time
//! as `YYYY:MM:DD HH:MM:SS`, the fraction of a second as its digits alone,
//! and the offset as `+HH:MM` or `-HH:MM`. [`DateTime::from_exif`] reads
//! them.
//!
//! Each rule a time is held to lives in one public constructor:
//! [`DateTime::new`] for the date and time, [`DateTime::with_subseconds`]
//! for the fraction of a second and [`DateTime::with_offset_minutes`] for
//! the offset. The reader builds every time it returns through them, and a
//! caller builds one through them for its tests, so the two cannot differ.

use std::fmt;

use crate::text::{XML_WHITE_SPACE, trim};
use crate::value_error::ValueError;

/// The latest year a `DateTime` may have: the last that the four digits of
/// its ISO 8601 form can show, and the last that the four digits of an Exif
/// date can hold.
const MAX_YEAR: u16 = 9999;

/// The farthest an offset from UTC may lie from it, in minutes: 14 hours,
/// since no offset from UTC in use lies outside -14:00 to +14:00. An offset
/// beyond it is refused; from a file, it is taken for damage.
const MAX_OFFSET_MINUTES: i16 = 14 * 60;

/// The nanoseconds in a second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// A date and time as a camera's clock recorded it: local time, with the
/// fraction of a second and the offset from UTC when the file records them.
///
/// The date and time are always real ones: the year is 0 to 9999, the
/// month 1 to 12, the day exists in its month (29 February only in a leap
/// year), the hour is 0 to 23, and the minute and second are 0 to 59. A
/// clock that was never set, or an impossible date, gives no `DateTime` at
/// all rather than a wrong one.
///
/// A `DateTime` comes from a file, or a caller builds one with
/// [`new`](Self::new), adding a fraction of a second with
/// [`with_subseconds`](Self::with_subseconds) and an offset with
/// [`with_offset_minutes`](Self::with_offset_minutes), for its tests. The
/// same rules apply either way: the reader builds every time it returns
/// through those three.
///
/// Without an offset, the time is local to a zone the file does not name,
/// so it cannot be compared with times from other clocks.
///
/// # Equality and order
///
/// Two values are equal when they were recorded the same way: the same
/// date and time, the same offset or the same lack of one, and the same
/// number of sub-second digits. So `10:20:30.5` and `10:20:30.50` are not
/// equal, although they name the same moment.
///
/// `DateTime` has no ordering, because local times do not order by their
/// fields
/// ([the decision on the shape of the API](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr009-public-api-shape.md)).
/// Two methods each give a number to sort by:
///
/// - [`to_local_nanoseconds`](Self::to_local_nanoseconds) orders the times
///   of one camera's clock;
/// - [`to_unix_nanoseconds`](Self::to_unix_nanoseconds) orders times from
///   any clocks, when each time has an offset from UTC.
///
/// Three frames of one camera, sorted as its clock recorded them:
///
/// ```
/// use raw_files::{DateTime, ValueError};
///
/// # fn main() -> Result<(), ValueError> {
/// let evening = DateTime::new(2024, 5, 1, 19, 5, 0)?;
/// let morning = DateTime::new(2024, 5, 1, 9, 30, 0)?;
/// let burst = morning.with_subseconds(500_000_000, 1)?;
/// let mut times = [evening, burst, morning];
/// times.sort_by_key(|time| time.to_local_nanoseconds());
/// assert_eq!(times, [morning, burst, evening]);
/// # Ok(())
/// # }
/// ```
///
/// Two cameras on one trip, one clock set two hours ahead of UTC and one
/// set to UTC: 10:00 on the first came before 09:00 on the second. A time
/// without an offset gives `None`, which `Option`'s order puts first,
/// whenever it was taken. Leave such times out of this sort, or sort them
/// apart by the local number.
///
/// ```
/// use raw_files::{DateTime, ValueError};
///
/// # fn main() -> Result<(), ValueError> {
/// let ahead = DateTime::new(2024, 5, 1, 10, 0, 0)?.with_offset_minutes(120)?;
/// let utc = DateTime::new(2024, 5, 1, 9, 0, 0)?.with_offset_minutes(0)?;
/// let mut times = [utc, ahead];
/// times.sort_by_key(|time| time.to_unix_nanoseconds());
/// assert_eq!(times, [ahead, utc]);
/// # Ok(())
/// # }
/// ```
///
/// # Display
///
/// Its [`Display`](fmt::Display) form is ISO 8601: the date and time as
/// `YYYY-MM-DDTHH:MM:SS`; then a `.` and the sub-second digits as recorded,
/// when there are any, up to nine of them (digits past the ninth are not
/// kept); then the offset as `+HH:MM` or `-HH:MM`, when it is known, never
/// as `Z`. A time taken at 10:20:30 and 85 hundredths, five hours behind
/// UTC, shows as `2022-01-31T10:20:30.85-05:00`.
///
/// # Examples
///
/// A file's capture time: print it, or take its parts to name the file by
/// the moment it was taken, milliseconds included, since the frames of a
/// burst share their second:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// if let Some(time) = file.metadata().capture_time() {
///     println!("taken {time}");
///     let name = format!(
///         "{:04}{:02}{:02}-{:02}{:02}{:02}.{:03}.nef",
///         time.year(),
///         time.month(),
///         time.day(),
///         time.hour(),
///         time.minute(),
///         time.second(),
///         time.nanosecond() / 1_000_000,
///     );
///     println!("could be renamed to {name}");
/// }
/// # Ok(())
/// # }
/// ```
///
/// A time built for a test, as a camera would record 85 hundredths of a
/// second past 10:20:30 on 1 May 2024, two hours ahead of UTC; a date that
/// does not exist is refused:
///
/// ```
/// use raw_files::{DateTime, ValueError};
///
/// # fn main() -> Result<(), ValueError> {
/// let time = DateTime::new(2024, 5, 1, 10, 20, 30)?
///     .with_subseconds(850_000_000, 2)?
///     .with_offset_minutes(120)?;
/// assert_eq!(time.to_string(), "2024-05-01T10:20:30.85+02:00");
///
/// // 2023 was not a leap year.
/// assert_eq!(DateTime::new(2023, 2, 29, 0, 0, 0), Err(ValueError::DayOutOfRange));
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DateTime {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
    nanosecond: u32,
    /// How many sub-second digits were recorded, from 1 to 9; 0 when none
    /// were. `.5` and `.50` give the same `nanosecond` and differ here.
    subsecond_digits: u8,
    /// Minutes east of UTC.
    offset: Option<i16>,
}

impl DateTime {
    /// The date and time `year`-`month`-`day` `hour`:`minute`:`second`,
    /// with no fraction of a second and no offset from UTC.
    ///
    /// This is how the reader builds every time it returns, and how a
    /// caller builds one for its tests. Add a fraction of a second with
    /// [`with_subseconds`](Self::with_subseconds) and an offset with
    /// [`with_offset_minutes`](Self::with_offset_minutes).
    ///
    /// # Errors
    ///
    /// In the order they are checked:
    ///
    /// - [`YearOutOfRange`](ValueError::YearOutOfRange) when `year` is
    ///   above 9999, which the four digits of the
    ///   [`Display`](fmt::Display) form cannot show;
    /// - [`MonthOutOfRange`](ValueError::MonthOutOfRange) when `month` is
    ///   not 1 to 12;
    /// - [`DayOutOfRange`](ValueError::DayOutOfRange) when `day` is 0, or
    ///   past the last day of its month. 29 February exists only in a leap
    ///   year, by the Gregorian rule: every fourth year, except the
    ///   centuries that 400 does not divide, so 2000 was a leap year and
    ///   1900 was not;
    /// - [`HourOutOfRange`](ValueError::HourOutOfRange) when `hour` is
    ///   above 23;
    /// - [`MinuteOutOfRange`](ValueError::MinuteOutOfRange) when `minute`
    ///   is above 59;
    /// - [`SecondOutOfRange`](ValueError::SecondOutOfRange) when `second`
    ///   is above 59. A leap second is not accepted.
    pub fn new(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, ValueError> {
        if year > MAX_YEAR {
            return Err(ValueError::YearOutOfRange);
        }
        if !(1..=12).contains(&month) {
            return Err(ValueError::MonthOutOfRange);
        }
        // The month is a real one, so it has a last day.
        if day == 0 || day > days_in_month(year, month) {
            return Err(ValueError::DayOutOfRange);
        }
        if hour > 23 {
            return Err(ValueError::HourOutOfRange);
        }
        if minute > 59 {
            return Err(ValueError::MinuteOutOfRange);
        }
        if second > 59 {
            return Err(ValueError::SecondOutOfRange);
        }
        Ok(Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            nanosecond: 0,
            subsecond_digits: 0,
            offset: None,
        })
    }

    /// This time with the fraction of a second `nanosecond`, in
    /// nanoseconds, recorded with `digits` digits, in place of the one it
    /// has, if any. A time recorded as `.85` is
    /// `with_subseconds(850_000_000, 2)`, and one recorded as `.850` is
    /// `with_subseconds(850_000_000, 3)`: they name the same moment, but
    /// differ in equality and in the [`Display`](fmt::Display) form, as
    /// they would from a file.
    ///
    /// # Errors
    ///
    /// In the order they are checked:
    ///
    /// - [`SubsecondDigitsOutOfRange`](ValueError::SubsecondDigitsOutOfRange)
    ///   when `digits` is 0 or above 9: a fraction of a second is recorded
    ///   with 1 to 9 digits, the ninth being the nanosecond, and a time
    ///   without one is simply built without this;
    /// - [`NanosecondOutOfRange`](ValueError::NanosecondOutOfRange) when
    ///   `nanosecond` is 1 000 000 000 or more, a whole second;
    /// - [`NanosecondFinerThanDigits`](ValueError::NanosecondFinerThanDigits)
    ///   when `nanosecond` does not fit in `digits` digits: it must be a
    ///   multiple of 10 to the power of 9 minus `digits`, so that the
    ///   digits recorded hold all of it. 855 000 000 with 2 digits is
    ///   refused, since `.85` would lose its last 5.
    pub fn with_subseconds(self, nanosecond: u32, digits: u8) -> Result<Self, ValueError> {
        if !(1..=9).contains(&digits) {
            return Err(ValueError::SubsecondDigitsOutOfRange);
        }
        if nanosecond >= 1_000_000_000 {
            return Err(ValueError::NanosecondOutOfRange);
        }
        // The value of one unit of the last digit recorded: 1 for nine
        // digits, 100 000 000 for one.
        let unit = 10_u32.pow(9 - u32::from(digits));
        if !nanosecond.is_multiple_of(unit) {
            return Err(ValueError::NanosecondFinerThanDigits);
        }
        Ok(Self {
            nanosecond,
            subsecond_digits: digits,
            ..self
        })
    }

    /// This time with the offset from UTC `minutes`, in minutes east of
    /// UTC, in place of the one it has, if any: -300 for a clock five hours
    /// behind UTC (`-05:00`), 60 for one an hour ahead (`+01:00`).
    ///
    /// This is how the reader gives a time the offset its Exif text
    /// records, or one a file records apart from the Exif texts, such as
    /// the time-zone setting of a Nikon or Canon camera's clock; and how a caller
    /// gives one to a time for its tests.
    ///
    /// # Errors
    ///
    /// [`OffsetOutOfRange`](ValueError::OffsetOutOfRange) when `minutes`
    /// lies more than 14 hours from UTC, beyond `-14:00` to `+14:00`,
    /// since no offset from UTC in use lies outside that.
    pub fn with_offset_minutes(self, minutes: i16) -> Result<Self, ValueError> {
        if !(-MAX_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&minutes) {
            return Err(ValueError::OffsetOutOfRange);
        }
        Ok(Self {
            offset: Some(minutes),
            ..self
        })
    }

    /// The time read from the three Exif texts that record it: the date
    /// and time, such as DateTimeOriginal; the fraction of a second, such
    /// as SubSecTimeOriginal; and the offset from UTC, such as
    /// OffsetTimeOriginal. The last two are `None` when the file lacks
    /// them.
    ///
    /// Each text may still end in a NUL, or in several, and is cut at its
    /// first NUL. Spaces at either end of what remains are padding and are
    /// dropped; any other space, beyond the one between the date and the
    /// time, or any other blank such as a tab, is kept and makes the text
    /// malformed.
    ///
    /// Returns `None` when the date and time are not exactly
    /// `YYYY:MM:DD HH:MM:SS`, with digits in every digit place and those
    /// separators, or do not name a real date and time, by the rules of
    /// [`new`](Self::new). That covers a clock that was never set, which
    /// cameras record as spaces, as spaces between the separators, or as
    /// zeros.
    ///
    /// The fraction of a second is one or more ASCII digits; digits past the
    /// ninth are cut, not rounded. The offset is exactly `+HH:MM` or
    /// `-HH:MM`, with the minutes from 00 to 59, and is then held to the
    /// bound of [`with_offset_minutes`](Self::with_offset_minutes), at
    /// most 14 hours from UTC. A fraction or offset in any other form is
    /// left out, and the time stands without it.
    pub(crate) fn from_exif(
        date: &[u8],
        subsec: Option<&[u8]>,
        offset: Option<&[u8]>,
    ) -> Option<Self> {
        // The 19 bytes of `YYYY:MM:DD HH:MM:SS`, with the separators matched
        // in place.
        let &[
            y0,
            y1,
            y2,
            y3,
            b':',
            mo0,
            mo1,
            b':',
            d0,
            d1,
            b' ',
            h0,
            h1,
            b':',
            mi0,
            mi1,
            b':',
            s0,
            s1,
        ] = trim(date)
        else {
            return None;
        };
        let time = Self::new(
            u16::from(two_digits(y0, y1)?) * 100 + u16::from(two_digits(y2, y3)?),
            two_digits(mo0, mo1)?,
            two_digits(d0, d1)?,
            two_digits(h0, h1)?,
            two_digits(mi0, mi1)?,
            two_digits(s0, s1)?,
        )
        .ok()?;
        // A fraction or offset that its parser or its constructor refuses
        // is left out, and the time stands without it. The parser never
        // gives a fraction the constructor refuses.
        let time = subsec
            .and_then(parse_subsec)
            .and_then(|(nanosecond, digits)| time.with_subseconds(nanosecond, digits).ok())
            .unwrap_or(time);
        let time = offset
            .and_then(parse_offset)
            .and_then(|minutes| time.with_offset_minutes(minutes).ok())
            .unwrap_or(time);
        Some(time)
    }

    /// The GPS time read from Exif's GPSDateStamp `date`, the text
    /// `YYYY:MM:DD`, and GPSTimeStamp `time`, the hours, minutes and
    /// seconds as fractions, numerator first, as stored: one time in UTC,
    /// with an offset of zero.
    ///
    /// The date is cut at its first NUL and trimmed of the spaces at
    /// either end, as [`from_exif`](Self::from_exif) does, and must then be
    /// exactly `YYYY:MM:DD`. The hours and the minutes must be whole, of
    /// denominator 1. The seconds' denominator must be a power of ten from
    /// 1 to 10⁹, and its zeros are the digits of the fraction of a second
    /// kept: none for 1, two for 100, as Nikon writes them, three for 1000,
    /// as Sony does, so that `3045/100` is 30.45 seconds. Returns `None`
    /// otherwise, or when the date and time are not real, by the rules of
    /// [`new`](Self::new): an hour of 24 or a second of 60 is refused, as
    /// is any value too large for its field.
    pub(crate) fn from_gps(date: &[u8], time: [(u32, u32); 3]) -> Option<Self> {
        let &[y0, y1, y2, y3, b':', mo0, mo1, b':', d0, d1] = trim(date) else {
            return None;
        };
        let [hours, minutes, (numerator, denominator)] = time;
        let whole = |(numerator, denominator): (u32, u32)| {
            (denominator == 1)
                .then(|| u8::try_from(numerator).ok())
                .flatten()
        };
        // 10⁹ is the largest power of ten a u32 holds.
        let digits = (0..=9_u8).find(|&digits| 10_u32.pow(u32::from(digits)) == denominator)?;
        let second = u8::try_from(numerator / denominator).ok()?;
        let time = Self::new(
            u16::from(two_digits(y0, y1)?) * 100 + u16::from(two_digits(y2, y3)?),
            two_digits(mo0, mo1)?,
            two_digits(d0, d1)?,
            whole(hours)?,
            whole(minutes)?,
            second,
        )
        .ok()?;
        let time = if digits == 0 {
            time
        } else {
            // The remainder is below 10^digits, so the nanoseconds are below
            // 10⁹, and `with_subseconds` always accepts them.
            let nanosecond = (numerator % denominator) * 10_u32.pow(9 - u32::from(digits));
            time.with_subseconds(nanosecond, digits).ok()?
        };
        time.with_offset_minutes(0).ok()
    }

    /// The time an XMP date gives (XMP Part 1, §8.2.1.2), when it holds a
    /// date and a time to the second: `YYYY-MM-DDThh:mm:ss`, then a `.`
    /// and one or more digits of a fraction of a second, or none, then `Z`
    /// for UTC, `+hh:mm` or `-hh:mm`, or none.
    ///
    /// The text is trimmed of XML's white space at either end (spaces,
    /// tabs and line breaks, which XML Schema ignores around a date), and
    /// cut at its first NUL as [`from_exif`](Self::from_exif) cuts. The
    /// fraction's
    /// digits past the ninth are cut, not rounded. Returns `None` for a
    /// truncated date, which XMP allows: a year alone, a year and a month,
    /// a date alone, or a time to the minute. It returns `None` too for a
    /// text in any other form, for a date and time that are not real by
    /// the rules of [`new`](Self::new), and for an offset beyond the bound
    /// of [`with_offset_minutes`](Self::with_offset_minutes): the text is
    /// one value, and a part of it that cannot be read costs all of it.
    pub(crate) fn from_xmp(text: &str) -> Option<Self> {
        let text = text.trim_matches(XML_WHITE_SPACE);
        let (head, rest) = trim(text.as_bytes()).split_first_chunk::<19>()?;
        // The 19 bytes of `YYYY-MM-DDThh:mm:ss`, with the separators
        // matched in place.
        let &[
            y0,
            y1,
            y2,
            y3,
            b'-',
            mo0,
            mo1,
            b'-',
            d0,
            d1,
            b'T',
            h0,
            h1,
            b':',
            mi0,
            mi1,
            b':',
            s0,
            s1,
        ] = head
        else {
            return None;
        };
        let time = Self::new(
            u16::from(two_digits(y0, y1)?) * 100 + u16::from(two_digits(y2, y3)?),
            two_digits(mo0, mo1)?,
            two_digits(d0, d1)?,
            two_digits(h0, h1)?,
            two_digits(mi0, mi1)?,
            two_digits(s0, s1)?,
        )
        .ok()?;
        let (time, zone) = match rest.strip_prefix(b".") {
            Some(fraction) => {
                let digits = fraction
                    .iter()
                    .position(|b| !b.is_ascii_digit())
                    .unwrap_or(fraction.len());
                let (digits, zone) = fraction.split_at(digits);
                let (nanosecond, count) = parse_subsec(digits)?;
                (time.with_subseconds(nanosecond, count).ok()?, zone)
            }
            None => (time, rest),
        };
        match zone {
            [] => Some(time),
            b"Z" => time.with_offset_minutes(0).ok(),
            // Six bytes exactly, so that no space inside is trimmed away.
            offset if offset.len() == 6 => time.with_offset_minutes(parse_offset(offset)?).ok(),
            _ => None,
        }
    }

    /// The time IIM's datasets 2:55, Date Created, and 2:60, Time Created,
    /// give together (IIM 4.2, pp. 34 to 35): the date `CCYYMMDD`, and the
    /// time `HHMMSS`, then `+HHMM` or `-HHMM`, or no offset.
    ///
    /// Each is cut at its first NUL and trimmed of the spaces at either
    /// end, as [`from_exif`](Self::from_exif) does. Returns `None` for a
    /// date or time in any other form, such as the `CCYY-M-DD` and
    /// `HH:MM:SS-HH:MM` some editors write, for a month or day of `00`, which
    /// IIM writes where it cannot be determined, for a date and time that
    /// are not real by the rules of [`new`](Self::new), and for an offset
    /// with minutes above 59 or beyond the bound of
    /// [`with_offset_minutes`](Self::with_offset_minutes). The two are one
    /// value, and a part that cannot be read costs all of it, as for an
    /// XMP date.
    pub(crate) fn from_iim(date: &[u8], time: &[u8]) -> Option<Self> {
        let &[y0, y1, y2, y3, mo0, mo1, d0, d1] = trim(date) else {
            return None;
        };
        let (clock, zone) = trim(time).split_first_chunk::<6>()?;
        let &[h0, h1, mi0, mi1, s0, s1] = clock;
        let time = Self::new(
            u16::from(two_digits(y0, y1)?) * 100 + u16::from(two_digits(y2, y3)?),
            two_digits(mo0, mo1)?,
            two_digits(d0, d1)?,
            two_digits(h0, h1)?,
            two_digits(mi0, mi1)?,
            two_digits(s0, s1)?,
        )
        .ok()?;
        match *zone {
            [] => Some(time),
            [sign, oh0, oh1, om0, om1] => {
                let sign = match sign {
                    b'+' => 1,
                    b'-' => -1,
                    _ => return None,
                };
                let minutes = two_digits(om0, om1)?;
                if minutes > 59 {
                    return None;
                }
                let total = i16::from(two_digits(oh0, oh1)?) * 60 + i16::from(minutes);
                time.with_offset_minutes(sign * total).ok()
            }
            _ => None,
        }
    }

    /// The year, from 0 to 9999.
    #[must_use]
    pub fn year(&self) -> u16 {
        self.year
    }

    /// The month, from 1 (January) to 12 (December).
    #[must_use]
    pub fn month(&self) -> u8 {
        self.month
    }

    /// The day of the month, from 1 to the month's last day.
    #[must_use]
    pub fn day(&self) -> u8 {
        self.day
    }

    /// The hour, from 0 to 23.
    #[must_use]
    pub fn hour(&self) -> u8 {
        self.hour
    }

    /// The minute, from 0 to 59.
    #[must_use]
    pub fn minute(&self) -> u8 {
        self.minute
    }

    /// The second, from 0 to 59. A leap second is not accepted.
    #[must_use]
    pub fn second(&self) -> u8 {
        self.second
    }

    /// The fraction of the second, in nanoseconds: the recorded sub-second
    /// digits read as a decimal fraction, so `.85` gives 850 000 000.
    ///
    /// 0 when the file records no sub-seconds, as when it records `.0`;
    /// the two differ in equality and in the [`Display`](fmt::Display)
    /// form.
    #[must_use]
    pub fn nanosecond(&self) -> u32 {
        self.nanosecond
    }

    /// How many sub-second digits the file recorded, up to the nine the
    /// library keeps; 0 when it recorded none. A time recorded as `.5` and
    /// one recorded as `.50` give the same [`nanosecond`](Self::nanosecond)
    /// and differ here, as they do in equality and in the
    /// [`Display`](fmt::Display) form; so do a time without sub-seconds and
    /// one whose recorded digits are zeros.
    #[must_use]
    pub fn subsecond_digits(&self) -> u8 {
        self.subsecond_digits
    }

    /// The offset of the camera's clock from UTC, in minutes east of UTC:
    /// -300 for a clock five hours behind UTC (`-05:00`), 60 for one an
    /// hour ahead (`+01:00`).
    ///
    /// `None` when the file records no offset; the time is then local to a
    /// zone the file does not name.
    #[must_use]
    pub fn offset_minutes(&self) -> Option<i16> {
        self.offset
    }

    /// The nanoseconds from 1970-01-01T00:00:00 to this time, both read
    /// on the clock that recorded it; negative before 1970.
    ///
    /// The number orders the times of one camera's clock, such as the
    /// pictures of one card. It reads the date, the time and the fraction
    /// of a second, never the offset from UTC. So it does not order times
    /// from clocks set to different zones:
    /// [`to_unix_nanoseconds`](Self::to_unix_nanoseconds) does.
    ///
    /// `.5` and `.50` give the same number, though the two values are not
    /// equal. Every day counts 86 400 seconds, and the days follow the
    /// calendar [`new`](Self::new) checks dates by.
    ///
    /// The number is an `i128`, since the nanoseconds of the years 0 to
    /// 9999 do not fit in an `i64`. Euclidean division by 10⁹ gives the
    /// whole seconds and the nanoseconds left, before 1970 too:
    ///
    /// ```
    /// use raw_files::{DateTime, ValueError};
    ///
    /// # fn main() -> Result<(), ValueError> {
    /// let time = DateTime::new(1969, 12, 31, 23, 59, 59)?.with_subseconds(250_000_000, 2)?;
    /// let nanoseconds = time.to_local_nanoseconds();
    /// assert_eq!(nanoseconds, -750_000_000);
    /// assert_eq!(nanoseconds.div_euclid(1_000_000_000), -1);
    /// assert_eq!(nanoseconds.rem_euclid(1_000_000_000), 250_000_000);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn to_local_nanoseconds(self) -> i128 {
        let days = i128::from(days_from_year_zero(self.year, self.month, self.day))
            - i128::from(days_from_year_zero(1970, 1, 1));
        // Days of 24 hours, since a `DateTime` never holds a leap second.
        let hours = days * 24 + i128::from(self.hour);
        let minutes = hours * 60 + i128::from(self.minute);
        let seconds = minutes * 60 + i128::from(self.second);
        seconds * NANOSECONDS_PER_SECOND + i128::from(self.nanosecond)
    }

    /// The nanoseconds from the Unix epoch, 1970-01-01T00:00:00 UTC, to
    /// this time; negative before it. `None` when the time has no offset
    /// from UTC.
    ///
    /// The number is the [local one](Self::to_local_nanoseconds) less the
    /// offset, so it names the moment whatever zone the clock was set to.
    /// It orders times from any clocks, such as two cameras on one trip.
    /// A time without an offset cannot be placed against them.
    ///
    /// ```
    /// use raw_files::{DateTime, ValueError};
    ///
    /// # fn main() -> Result<(), ValueError> {
    /// let time = DateTime::new(1970, 1, 1, 2, 0, 0)?;
    /// assert_eq!(time.to_unix_nanoseconds(), None);
    /// let two_hours_ahead = time.with_offset_minutes(120)?;
    /// assert_eq!(two_hours_ahead.to_unix_nanoseconds(), Some(0));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn to_unix_nanoseconds(self) -> Option<i128> {
        let offset = i128::from(self.offset?);
        Some(self.to_local_nanoseconds() - offset * 60 * NANOSECONDS_PER_SECOND)
    }
}

impl fmt::Display for DateTime {
    /// Writes the time in ISO 8601 form, such as
    /// `2022-01-31T10:20:30.85-05:00`, with the sub-second digits as
    /// recorded and the offset only when it is known.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second,
        )?;
        if self.subsecond_digits > 0 {
            // The recorded digits are the leading ones of the nine; the
            // rest are zeros the reader added.
            let dropped = 9 - u32::from(self.subsecond_digits);
            let digits = self.nanosecond / 10_u32.pow(dropped);
            let width = usize::from(self.subsecond_digits);
            write!(f, ".{digits:0width$}")?;
        }
        if let Some(offset) = self.offset {
            let sign = if offset < 0 { '-' } else { '+' };
            let minutes = offset.unsigned_abs();
            write!(f, "{sign}{:02}:{:02}", minutes / 60, minutes % 60)?;
        }
        Ok(())
    }
}

/// The number written by two ASCII digits, from 0 to 99; `None` when
/// either byte is not an ASCII digit.
fn two_digits(tens: u8, ones: u8) -> Option<u8> {
    Some(digit(tens)? * 10 + digit(ones)?)
}

/// The value of one ASCII digit; `None` for any other byte.
fn digit(byte: u8) -> Option<u8> {
    byte.is_ascii_digit().then(|| byte - b'0')
}

/// How many days month `month` (1 to 12) of year `year` has.
fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Whether `year` has a 29 February, by the Gregorian rule: every fourth
/// year, except the centuries that 400 does not divide, so 2000 was a leap
/// year and 1900 was not.
fn is_leap_year(year: u16) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// How many days lie from 1 January of the year 0 to `year`-`month`-`day`,
/// a real date, by the rule of [`is_leap_year`] carried back to the year 0,
/// as `DateTime` holds dates.
fn days_from_year_zero(year: u16, month: u8, day: u8) -> u32 {
    let whole_years = u32::from(year);
    // The leap years before `year`, by the rule: the years from 0 that 4
    // divides, less those that 100 divides, plus those that 400 divides.
    // Of the years 0 to n - 1, `n.div_ceil(k)` are multiples of k, the
    // year 0 among them.
    let leap_years =
        whole_years.div_ceil(4) - whole_years.div_ceil(100) + whole_years.div_ceil(400);
    let before_month: u32 = (1..month)
        .map(|earlier| u32::from(days_in_month(year, earlier)))
        .sum();
    365 * whole_years + leap_years + before_month + u32::from(day) - 1
}

/// The fraction of a second from its Exif text, as nanoseconds and the
/// number of digits kept; `None` when the text, cut at its first NUL and
/// without the spaces at either end, is not one or more ASCII digits.
fn parse_subsec(text: &[u8]) -> Option<(u32, u8)> {
    let digits = trim(text);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    // Nanoseconds have nine places; further digits are cut, not rounded.
    let kept = digits.get(..9).unwrap_or(digits);
    let value = kept
        .iter()
        .fold(0_u32, |value, &b| value * 10 + u32::from(b - b'0'));
    // `kept` holds 1 to 9 digits, so both conversions are exact.
    let count = u8::try_from(kept.len()).ok()?;
    Some((value * 10_u32.pow(9 - u32::from(count)), count))
}

/// The offset from UTC, in minutes east of UTC, from its Exif text; `None`
/// when the text, cut at its first NUL and without the spaces at either
/// end, is not exactly `+HH:MM` or `-HH:MM` with the minutes from 00 to 59.
///
/// Any hours from 00 to 99 are read: the bound of 14 hours from UTC is
/// [`DateTime::with_offset_minutes`]'s, which the offset is given through.
fn parse_offset(text: &[u8]) -> Option<i16> {
    let &[sign, h0, h1, b':', m0, m1] = trim(text) else {
        return None;
    };
    let sign = match sign {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let hours = two_digits(h0, h1)?;
    let minutes = two_digits(m0, m1)?;
    // At most 99 hours and 99 minutes, so this cannot overflow.
    let total = i16::from(hours) * 60 + i16::from(minutes);
    (minutes <= 59).then_some(sign * total)
}

#[cfg(test)]
mod tests;
