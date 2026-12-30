use crate::checks::application::clock::Clock;
use crate::checks::domain::coverage::assess::Window;
use std::time::{SystemTime, UNIX_EPOCH};
use time::{Date, Duration, OffsetDateTime};

const EXPIRY_DAYS: i64 = 180;

pub struct SystemClock;

impl Clock for SystemClock {
    fn window(&self) -> Window {
        window_from(OffsetDateTime::now_utc().date())
    }

    fn now(&self) -> std::time::Duration {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
    }
}

pub fn window_from(day: Date) -> Window {
    let latest = day.saturating_add(Duration::days(EXPIRY_DAYS));
    Window {
        today: day.to_string(),
        latest: latest.to_string(),
    }
}
