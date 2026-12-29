//! Dates in UTC as times (docs/simulation/00-foundations.md, section 3).
//!
//! As NASA's SPICE toolkit does it with its file `naif0012.tls`, whose numbers these are: the leap seconds, none
//! after the last, and TAI minus UTC held at 9 s before 1972.

use helio_math::sin;

use crate::{SimTime, TICKS_PER_SECOND};

/// Since when TAI minus UTC has been this many seconds. It began at 9 s.
const LEAP_SECONDS: [(i64, i64, i64); 28] = [
    (1972, 1, 10),
    (1972, 7, 11),
    (1973, 1, 12),
    (1974, 1, 13),
    (1975, 1, 14),
    (1976, 1, 15),
    (1977, 1, 16),
    (1978, 1, 17),
    (1979, 1, 18),
    (1980, 1, 19),
    (1981, 7, 20),
    (1982, 7, 21),
    (1983, 7, 22),
    (1985, 7, 23),
    (1988, 1, 24),
    (1990, 1, 25),
    (1991, 1, 26),
    (1992, 7, 27),
    (1993, 7, 28),
    (1994, 7, 29),
    (1996, 1, 30),
    (1997, 7, 31),
    (1999, 1, 32),
    (2006, 1, 33),
    (2009, 1, 34),
    (2012, 7, 35),
    (2015, 7, 36),
    (2017, 1, 37),
];
/// Terrestrial time minus TAI, ticks.
const TT_MINUS_TAI: i64 = 321_840_000;
/// TDB minus TT swings by this many seconds over a year, because the Earth's orbit isn't round.
const SWING: f64 = 1.657e-3;
const ECCENTRICITY: f64 = 1.671e-2;
/// The Earth's mean anomaly at J2000 and its rate, radians and radians a second.
const ANOMALY: f64 = 6.239996;
const ANOMALY_RATE: f64 = 1.99096871e-7;

const SECONDS_PER_DAY: i64 = 86_400;
const DAYS_BEFORE_MONTH: [i64; 13] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, 365];

fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in(year: i64, month: i64) -> i64 {
    let month = month as usize;
    DAYS_BEFORE_MONTH[month] - DAYS_BEFORE_MONTH[month - 1] + i64::from(month == 2 && is_leap(year))
}

/// Days from 1 January 2000 in the Gregorian calendar.
fn day_number(year: i64, month: i64, day: i64) -> i64 {
    let before = year - 1;
    let years = 365 * year + before.div_euclid(4) - before.div_euclid(100) + before.div_euclid(400);
    let in_2000 = 365 * 2000 + 1999 / 4 - 1999 / 100 + 1999 / 400;
    years - in_2000 + DAYS_BEFORE_MONTH[month as usize - 1] + i64::from(month > 2 && is_leap(year)) + day - 1
}

/// TAI minus UTC on a day, seconds.
fn tai_minus_utc(day: i64) -> i64 {
    LEAP_SECONDS.iter().rfind(|(year, month, _)| day_number(*year, *month, 1) <= day).map_or(9, |(_, _, seconds)| *seconds)
}

/// The time of a date such as `1977-09-05T12:56:00Z` or `1999-01-01T00:00:00.250Z`. The last second of a day may be
/// `23:59:60` where there was a leap second. `None` if the text has another form or the date never was.
pub fn from_utc(text: &str) -> Option<SimTime> {
    let (date, time) = text.strip_suffix('Z')?.split_once('T')?;
    let mut date = date.split('-');
    let [year, month, day] = [whole(date.next()?, 4)?, whole(date.next()?, 2)?, whole(date.next()?, 2)?];
    let (time, part) = time.split_once('.').map_or((time, Some(0)), |(time, part)| (time, fraction(part)));
    let mut time = time.split(':');
    let [hour, minute, second] = [whole(time.next()?, 2)?, whole(time.next()?, 2)?, whole(time.next()?, 2)?];
    let is_a_day = date.next().is_none() && (1..=12).contains(&month) && (1..=days_in(year, month)).contains(&day);
    if !is_a_day || time.next().is_some() || hour > 23 || minute > 59 {
        return None;
    }
    let day = day_number(year, month, day);
    let seconds = (hour * 60 + minute) * 60 + second;
    let is_leap_second = seconds == SECONDS_PER_DAY && tai_minus_utc(day + 1) > tai_minus_utc(day);
    if second > 59 && !is_leap_second {
        return None;
    }
    // J2000 is noon.
    let tai = day * SECONDS_PER_DAY - SECONDS_PER_DAY / 2 + seconds + tai_minus_utc(day);
    let tt = tai * TICKS_PER_SECOND + part? + TT_MINUS_TAI;
    Some(SimTime(tt + tdb_minus_tt(tt)))
}

/// In ticks, for a time in ticks of TT.
fn tdb_minus_tt(tt: i64) -> i64 {
    let mean = ANOMALY + ANOMALY_RATE * (tt as f64 / TICKS_PER_SECOND as f64);
    let ticks = SWING * sin(mean + ECCENTRICITY * sin(mean)) * TICKS_PER_SECOND as f64;
    // To the nearest one.
    helio_math::floor(ticks + 0.5) as i64
}

fn whole(text: &str, digits: usize) -> Option<i64> {
    let is_number = text.len() == digits && text.bytes().all(|b| b.is_ascii_digit());
    if is_number { text.parse().ok() } else { None }
}

/// The digits after the point of a second, as ticks rounded to the nearest one.
fn fraction(digits: &str) -> Option<i64> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let digit = |n: usize| digits.as_bytes().get(n).map_or(0, |b| i64::from(b - b'0'));
    Some((0..7).fold(0, |ticks, n| ticks * 10 + digit(n)) + i64::from(digit(7) >= 5))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_days_across_centuries() {
        assert_eq!([day_number(2000, 1, 1), day_number(2000, 3, 1), day_number(1999, 12, 31)], [0, 60, -1]);
        // 2100 is no leap year, 2000 is one.
        assert_eq!([day_number(2100, 1, 1), day_number(2150, 1, 1), day_number(1951, 1, 1)], [36_525, 54_787, -17_897]);
    }

    /// The first two are from SPICE. J2000 is noon in TDB, and UTC was 32 + 32.184 s behind TT.
    #[test]
    fn agrees_with_spice() {
        assert_eq!(from_utc("1951-01-01T00:00:00Z"), Some(SimTime(-15_463_439_588_160_663)));
        assert_eq!(from_utc("1951-10-22T23:08:19.833Z"), Some(SimTime(-15_208_590_589_845_798)));
        let j2000 = from_utc("2000-01-01T11:58:55.816Z").map(|t| t.0.abs());
        // The swing is 73 µs then.
        assert!(j2000.is_some_and(|t| t < 1000));
    }

    #[test]
    fn a_leap_second_lasts_as_long_as_any_other() {
        let times = ["1998-12-31T23:59:59Z", "1998-12-31T23:59:60Z", "1999-01-01T00:00:00Z"].map(|t| from_utc(t).map_or(0, |t| t.0));
        // The swing moves by a tick or none meanwhile.
        assert!(times.windows(2).all(|pair| (pair[1] - pair[0] - TICKS_PER_SECOND).abs() <= 1));
    }

    #[test]
    fn refuses_dates_that_never_were() {
        let wrong = [
            "1999-02-29T00:00:00Z",
            "1999-13-01T00:00:00Z",
            "1999-00-10T00:00:00Z",
            "1999-12-31T23:59:60Z",
            "1998-12-31T22:59:60Z",
            "1999-01-01T24:00:00Z",
            "1999-01-01T00:60:00Z",
            "1999-01-01T00:00:00",
            "1999-01-01T00:00:00.Z",
            "1999-1-1T00:00:00Z",
            "+999-01-01T00:00:00Z",
            "1999-01-01T00:00:00:00Z",
            "tomorrow",
            "",
        ];
        assert_eq!(wrong.map(from_utc), [None; 14]);
        assert!(from_utc("2000-02-29T00:00:00Z").is_some());
    }

    #[test]
    fn rounds_fractions_to_a_tick() {
        assert_eq!(["250", "00000004", "00000005", "9999999"].map(fraction), [Some(2_500_000), Some(0), Some(1), Some(9_999_999)]);
    }
}
