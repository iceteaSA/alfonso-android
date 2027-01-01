//! Moments and schedules as they stand in a row.

use phone_merge::Millis;

use crate::rows::{DurationBound, DurationUnit, Weekday};

/// The end of the year 9999. What is outside of 1970 to there is no moment but a mistake, and Kotlin couldn't write it.
const LAST: Millis = 253_402_300_799_999;

pub(crate) fn is_moment(at: Millis) -> bool {
    (0..=LAST).contains(&at)
}

/// Reads a moment such as `2026-05-01T00:30:00Z` or `2026-05-01T02:30:00.5+02:00`.
pub(crate) fn read_moment(text: &str) -> Option<Millis> {
    let text = text.trim();
    if !text.is_ascii() || text.len() < 20 {
        return None;
    }
    let part = |from: usize, to: usize| number(text.get(from..to)?);
    let sign = |at: usize, one: u8| text.as_bytes().get(at) == Some(&one);
    let is_dated = sign(4, b'-') && sign(7, b'-') && sign(13, b':') && sign(16, b':');
    if !is_dated || !matches!(text.as_bytes()[10], b'T' | b't' | b' ') {
        return None;
    }
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    let (hour, minute, second) = (part(11, 13)?, part(14, 16)?, part(17, 19)?);
    let is_real = (1..=12).contains(&month)
        && (1..=days_in(year, month)).contains(&day)
        && hour < 24
        && minute < 60
        // 60 is a leap second.
        && second <= 60;
    if !is_real {
        return None;
    }
    let mut rest = &text[19..];
    let mut millis = 0;
    if let Some(after) = rest.strip_prefix('.') {
        let length = after.bytes().take_while(u8::is_ascii_digit).count();
        if length == 0 {
            return None;
        }
        for place in 0..3 {
            let digit = after.as_bytes()[..length]
                .get(place)
                .map_or(0, |b| b - b'0');
            millis = millis * 10 + i64::from(digit);
        }
        rest = &after[length..];
    }
    let ahead = match rest.as_bytes() {
        b"Z" | b"z" => 0,
        [sign @ (b'+' | b'-'), _, _, b':', _, _] => {
            let (hours, minutes) = (number(&rest[1..3])?, number(&rest[4..6])?);
            if hours >= 24 || minutes >= 60 {
                return None;
            }
            let ahead = hours * 60 + minutes;
            if *sign == b'-' { -ahead } else { ahead }
        }
        _ => return None,
    };
    let minutes = (days_since_1970(year, month, day) * 24 + hour) * 60 + minute - ahead;
    let at = (minutes * 60 + second) * 1_000 + millis;
    is_moment(at).then_some(at)
}

fn number(digits: &str) -> Option<i64> {
    let is_plain = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    is_plain.then(|| digits.parse().ok()).flatten()
}

fn days_in(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// With years that begin in March, a leap day is the last day of its year, and no month needs a table.
fn days_since_1970(year: i64, month: i64, day: i64) -> i64 {
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let before = year * 365 + year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
    before + (month * 153 + 2) / 5 + day - 1 - 719_468
}

/// A cron expression that a person reads at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cron {
    /// So often, in seconds. It's the same in every zone.
    Every(u64),
    /// At one time of these days, the hour first and then the minute.
    At(Days, u8, u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Days {
    All,
    Weekdays,
    One(Weekday),
}

/// Reads `*/15 * * * *`, `0 * * * *`, `0 */6 * * *`, `30 9 * * *`, `30 9 * * 1-5` and `30 9 * * 1`: the forms that the app for
/// computers has words for, so both say the same of an automation. Any other expression stays one.
pub(crate) fn read_cron(cron: &str) -> Option<Cron> {
    let fields: Vec<&str> = cron.split_whitespace().collect();
    let [minute, hour, "*", "*", days] = fields[..] else {
        return None;
    };
    let below = |digits: &str, end: i64| {
        let number = number(digits).filter(|number| *number < end)?;
        u8::try_from(number).ok()
    };
    let step = |field: &str, end| {
        let step = below(field.strip_prefix("*/")?, end)?;
        (step > 0).then(|| u64::from(step))
    };
    let (minutes, hours) = (60, 60 * 60);
    if days == "*" {
        match (minute, hour) {
            ("*", "*") => return Some(Cron::Every(minutes)),
            (minute, "*") => {
                let each_hour = || below(minute, 60).map(|_| hours);
                let seconds = step(minute, 60).map(|step| step * minutes);
                return seconds.or_else(each_hour).map(Cron::Every);
            }
            (minute, hour) => {
                if let Some(step) = step(hour, 24) {
                    return below(minute, 60).map(|_| Cron::Every(step * hours));
                }
            }
        }
    }
    let days = match days {
        "*" => Days::All,
        "1-5" => Days::Weekdays,
        // Sunday is both 0 and 7.
        day => Days::One(Weekday::ALL[usize::from(below(day, 8)? + 6) % 7]),
    };
    Some(Cron::At(days, below(hour, 24)?, below(minute, 60)?))
}

/// An interval of one unit, such as `5m`, in seconds.
pub(crate) fn read_interval(text: &str) -> Option<u64> {
    let (digits, unit) = interval_parts(text)?;
    let count = u64::try_from(number(digits)?).ok()?;
    count
        .checked_mul(seconds_in(unit))
        .filter(|seconds| *seconds > 0)
}

/// Reads both inclusive endpoints without losing their units to the comparison in seconds.
pub(crate) fn read_duration_bounds(min: &str, max: &str) -> Option<(DurationBound, DurationBound)> {
    let bound = |text| {
        let (digits, unit) = interval_parts(text)?;
        if digits.len() > 9 {
            return None;
        }
        let count = u32::try_from(number(digits)?).ok()?;
        (count > 0).then_some(DurationBound { count, unit })
    };
    let (min, max) = (bound(min)?, bound(max)?);
    let seconds = |bound: DurationBound| u64::from(bound.count) * seconds_in(bound.unit);
    (seconds(min) >= 60 && seconds(max) >= seconds(min)).then_some((min, max))
}

fn interval_parts(text: &str) -> Option<(&str, DurationUnit)> {
    let (unit, digits) = text.as_bytes().split_last()?;
    let unit = match unit {
        b's' => DurationUnit::Seconds,
        b'm' => DurationUnit::Minutes,
        b'h' => DurationUnit::Hours,
        b'd' => DurationUnit::Days,
        _ => return None,
    };
    Some((&text[..digits.len()], unit))
}

fn seconds_in(unit: DurationUnit) -> u64 {
    match unit {
        DurationUnit::Seconds => 1,
        DurationUnit::Minutes => 60,
        DurationUnit::Hours => 3_600,
        DurationUnit::Days => 86_400,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moments_are_read_in_each_spelling() {
        for (text, at) in [
            ("1970-01-01T00:00:00Z", 0),
            ("2026-05-01T00:30:00Z", 1_777_595_400_000),
            ("2026-05-01 02:30:00.25+02:00", 1_777_595_400_250),
            ("2026-04-30T19:00:00-05:30", 1_777_595_400_000),
            ("2024-02-29T00:00:00Z", 1_709_164_800_000),
            ("2000-03-01T00:00:00Z", 951_868_800_000),
        ] {
            assert_eq!(read_moment(text), Some(at), "{text}");
        }
        for text in [
            "",
            "tomorrow",
            "2026-13-01T00:00:00Z",
            "2025-02-29T00:00:00Z",
            "2026-05-01T24:00:00Z",
            "2026-05-01T00:00:00",
            "2026-05-01T00:00:00.Z",
            "2026-05-01T00:00:00+2:00",
            "1969-12-31T23:59:59Z",
            "+026-05-01T00:30:00Z",
        ] {
            assert_eq!(read_moment(text), None, "{text}");
        }
    }

    #[test]
    fn only_plain_schedules_are_understood() {
        let at = |days, hour, minute| Cron::At(days, hour, minute);
        for (cron, read) in [
            ("30 9 * * 1-5", at(Days::Weekdays, 9, 30)),
            ("0 0 * * *", at(Days::All, 0, 0)),
            ("0 9 * * 1", at(Days::One(Weekday::Monday), 9, 0)),
            ("0 9 * * 6", at(Days::One(Weekday::Saturday), 9, 0)),
            ("0 9 * * 0", at(Days::One(Weekday::Sunday), 9, 0)),
            ("0 9 * * 7", at(Days::One(Weekday::Sunday), 9, 0)),
            ("* * * * *", Cron::Every(60)),
            ("*/15 * * * *", Cron::Every(900)),
            ("0 * * * *", Cron::Every(3_600)),
            ("15 * * * *", Cron::Every(3_600)),
            ("0 */6 * * *", Cron::Every(21_600)),
        ] {
            assert_eq!(read_cron(cron), Some(read), "{cron}");
        }
        for cron in [
            "0 24 * * *",
            "60 8 * * *",
            "0 9 1 * *",
            "0 9 * *",
            "0 9 * * 1,3",
            "0 9 * * 1-6",
            "0 9 * * 8",
            "0 9 * * MON",
            "0 8,20 * * *",
            "*/0 * * * *",
            "*/60 * * * *",
            "*/15 9 * * *",
            "*/15 * * * 1",
            "* 9 * * *",
        ] {
            assert_eq!(read_cron(cron), None, "{cron}");
        }
        assert_eq!(read_interval("90s"), Some(90));
        assert_eq!(read_interval("6h"), Some(21_600));
        for interval in ["", "m", "0m", "-5m", "1h30m", "5 m", "5w", "é"] {
            assert_eq!(read_interval(interval), None, "{interval}");
        }
    }
}
