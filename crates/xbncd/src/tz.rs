//! Time zones (IANA names such as `Europe/Madrid`), with daylight saving
//! time. The time zone database is built into the binary, so this works the
//! same on systems without `tzdata` (containers).

use jiff::tz::TimeZone;

/// A time zone chosen by a user; `UTC` when none is set.
#[derive(Debug, Clone)]
pub struct Zone {
    name: String,
    tz: TimeZone,
}

impl Default for Zone {
    fn default() -> Self {
        Zone {
            name: String::new(),
            tz: TimeZone::UTC,
        }
    }
}

impl Zone {
    /// Parses an IANA name. Empty means UTC; unknown names are an error.
    pub fn parse(name: &str) -> Result<Zone, String> {
        let name = name.trim();
        if name.is_empty() {
            return Ok(Zone::default());
        }
        if name.len() > 64
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "/_-+".contains(c))
        {
            return Err(format!("unknown time zone {name:?}"));
        }
        let tz = jiff::tz::db()
            .get(name)
            .map_err(|_| format!("unknown time zone {name:?}"))?;
        Ok(Zone {
            name: name.to_string(),
            tz,
        })
    }

    /// Like `parse`, but falls back to UTC.
    pub fn parse_or_utc(name: &str) -> Zone {
        Zone::parse(name).unwrap_or_default()
    }

    pub fn name(&self) -> &str {
        if self.name.is_empty() {
            "UTC"
        } else {
            &self.name
        }
    }

    /// Offset from UTC in seconds at `ts_ms` (milliseconds since 1970).
    pub fn offset_secs(&self, ts_ms: i64) -> i32 {
        jiff::Timestamp::from_millisecond(ts_ms)
            .map(|t| self.tz.to_offset(t).seconds())
            .unwrap_or(0)
    }

    /// Local wall-clock parts at `ts_ms`: (year, month, day, hour, minute,
    /// second, weekday with Monday = 1).
    pub fn local(&self, ts_ms: i64) -> (i32, u8, u8, u8, u8, u8, u8) {
        let t = jiff::Timestamp::from_millisecond(ts_ms).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        let z = t.to_zoned(self.tz.clone());
        (
            z.year() as i32,
            z.month() as u8,
            z.day() as u8,
            z.hour() as u8,
            z.minute() as u8,
            z.second() as u8,
            z.weekday().to_monday_one_offset() as u8,
        )
    }

    /// Short name of the zone at `ts_ms` (CET, CEST, EST…), or the offset
    /// (+03) where the zone has no abbreviation.
    pub fn abbreviation(&self, ts_ms: i64) -> String {
        let t = jiff::Timestamp::from_millisecond(ts_ms).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
        self.tz.to_offset_info(t).abbreviation().to_string()
    }

    /// UTC milliseconds of a local date and time. In the hour skipped when
    /// clocks go forward the later offset is used; in the repeated hour, the
    /// first one.
    pub fn to_utc_ms(&self, y: i32, mo: u8, d: u8, h: u8, mi: u8, s: u8) -> Option<i64> {
        let dt =
            jiff::civil::DateTime::new(y as i16, mo as i8, d as i8, h as i8, mi as i8, s as i8, 0)
                .ok()?;
        let z = self.tz.to_ambiguous_zoned(dt).compatible().ok()?;
        Some(z.timestamp().as_millisecond())
    }
}

/// Date, time and zone of `ts_ms` for an away message: month first with a
/// 12-hour clock (12/03/2026 6:25 PM CET), or day first with a 24-hour
/// clock (03/12/2026 18:25 CET).
pub fn away_date(zone: &Zone, ts_ms: i64, day_first: bool) -> String {
    let (y, mo, d, h, mi, _, _) = zone.local(ts_ms);
    let abbr = zone.abbreviation(ts_ms);
    if day_first {
        format!("{d:02}/{mo:02}/{y} {h:02}:{mi:02} {abbr}")
    } else {
        let (h12, ampm) = match h {
            0 => (12, "AM"),
            1..=11 => (h, "AM"),
            12 => (12, "PM"),
            _ => (h - 12, "PM"),
        };
        format!("{mo:02}/{d:02}/{y} {h12}:{mi:02} {ampm} {abbr}")
    }
}

/// True if `name` is empty or a known time zone.
pub fn valid(name: &str) -> bool {
    Zone::parse(name).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn madrid_summer_and_winter() {
        let z = Zone::parse("Europe/Madrid").unwrap();
        // 2026-07-01 12:00 UTC → 14:00 local (CEST, +2).
        assert_eq!(z.offset_secs(1_782_907_200_000), 7200);
        // 2026-01-15 12:00 UTC → 13:00 local (CET, +1).
        assert_eq!(z.offset_secs(1_768_478_400_000), 3600);
        let (y, mo, d, h, mi, _, _) = z.local(1_782_907_200_000);
        assert_eq!((y, mo, d, h, mi), (2026, 7, 1, 14, 0));
        assert_eq!(z.to_utc_ms(2026, 7, 1, 14, 0, 0), Some(1_782_907_200_000));
        // The day clocks change: 2026-03-29 01:30 is +1, 03:30 is +2.
        let a = z.to_utc_ms(2026, 3, 29, 1, 30, 0).unwrap();
        let b = z.to_utc_ms(2026, 3, 29, 3, 30, 0).unwrap();
        assert_eq!(b - a, 3600 * 1000);
    }

    #[test]
    fn away_dates() {
        let z = Zone::parse("Europe/Madrid").unwrap();
        // 2026-12-03 17:25 UTC → 18:25 in Madrid (CET).
        let ts = 1_796_318_700_000;
        assert_eq!(away_date(&z, ts, false), "12/03/2026 6:25 PM CET");
        assert_eq!(away_date(&z, ts, true), "03/12/2026 18:25 CET");
        // Summer time, midnight and noon.
        assert_eq!(
            away_date(&z, 1_782_907_200_000, false),
            "07/01/2026 2:00 PM CEST"
        );
        let utc = Zone::default();
        assert_eq!(
            away_date(&utc, 1_796_256_000_000, false),
            "12/03/2026 12:00 AM UTC"
        );
        assert_eq!(
            away_date(&utc, 1_796_299_200_000, false),
            "12/03/2026 12:00 PM UTC"
        );
        assert_eq!(
            away_date(&utc, 1_796_299_200_000, true),
            "03/12/2026 12:00 UTC"
        );
    }

    #[test]
    fn names() {
        assert!(valid("") && valid("America/New_York") && valid("UTC"));
        assert!(!valid("Mars/Olympus") && !valid("../etc/passwd"));
        assert_eq!(Zone::default().name(), "UTC");
        assert_eq!(Zone::parse_or_utc("nope").offset_secs(0), 0);
    }
}
