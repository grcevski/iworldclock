use std::time::Duration;

use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

pub const MAX_CODE_LENGTH: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct City {
    pub code: String, 
    pub timezone: TimeZone,
}

impl City {
    pub fn local_time(&self, now: Timestamp) -> ZonedDateTime {
        return now.to_zoned_datetime(self.timezone.clone());
    }
}

pub fn parse_city(spec: &str) -> Result<City, String> {
    let (code, timezone) = spec
        .split_once("=")
        .ok_or_else(|| {
            return format!("city must be CODE=ZONE, got {spec:?}");
        })?;

    let code = code.trim().to_uppercase();
    let timezone = timezone.trim();

    if code.is_empty() || timezone.is_empty() {
        return Err(format!("city must be CODE=ZONE, got {spec:?}"));
    }
    
    if code.chars().count() > MAX_CODE_LENGTH {
        return Err(format!("city code must be at most {MAX_CODE_LENGTH} characters, got {code:?}"))        
    }

    let timezone = TimeZone::get(timezone)
        .map_err(|_| {
            return format!("unknown timezone {timezone:?}");
        })?;
    
    return Ok(City {code, timezone});
}

pub fn seconds_until_next_minute() -> Duration {
    let now = Timestamp::now();
    let second = now.as_second().rem_euclid(60) as u64;
    let nanos = now.subsec_nanosecond() as u64;
    return Duration::from_secs(60 - second) - Duration::from_nanos(nanos);
}