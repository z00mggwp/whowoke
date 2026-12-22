//! Just enough of a calendar: seconds since 1970, without a time zone.

/// Days since 1970-01-01 of a date in the Gregorian calendar.
pub fn days(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// (year, month, day) of a number of days since 1970-01-01.
pub fn date(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, doy - (153 * mp + 2) / 5 + 1)
}

/// Reads `2026-12-22T03:00:12.345678900Z`. The fraction is left out.
pub fn parse(text: &str) -> Option<i64> {
    let part = |from: usize, to: usize| text.get(from..to)?.parse::<i64>().ok();
    let bytes = text.as_bytes();
    if bytes.len() < 19 || bytes[4] != b'-' || bytes[7] != b'-' || bytes[13] != b':' {
        return None;
    }
    let (month, day) = (part(5, 7)?, part(8, 10)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let clock = part(11, 13)? * 3600 + part(14, 16)? * 60 + part(17, 19)?;
    Some(days(part(0, 4)?, month, day) * 86_400 + clock)
}

/// `03:00`
pub fn clock(seconds: i64) -> String {
    let s = seconds.rem_euclid(86_400);
    format!("{:02}:{:02}", s / 3600, s % 3600 / 60)
}

/// `22.12.2026` or `2026-12-22`
pub fn day(seconds: i64, dotted_date: bool) -> String {
    let (y, m, d) = date(seconds.div_euclid(86_400));
    if dotted_date {
        format!("{d:02}.{m:02}.{y}")
    } else {
        format!("{y}-{m:02}-{d:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_go_there_and_back() {
        assert_eq!(days(1970, 1, 1), 0);
        assert_eq!(days(2000, 3, 1), 11_017);
        for n in (-200_000..200_000).step_by(37) {
            let (y, m, d) = date(n);
            assert_eq!(days(y, m, d), n);
        }
    }

    #[test]
    fn reads_the_time_of_an_event() {
        assert_eq!(parse("1970-01-02T00:00:01.000Z"), Some(86_401));
        assert_eq!(parse("2026-12-22T03:04:05Z").map(clock).as_deref(), Some("03:04"));
        for bad in ["", "soon", "2026-13-01T00:00:00Z", "2026-1-1T00:00:00Z", "ééééééééééééééé"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
