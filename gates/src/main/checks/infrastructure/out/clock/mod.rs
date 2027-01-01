use crate::checks::application::clock::Clock;
use crate::checks::domain::coverage::assess::Window;
use std::time::Instant;
use time::{Date, Duration, OffsetDateTime};

const EXPIRY_DAYS: i64 = 180;

/// The time of day read once, and counted on from there: a step of the system
/// clock during a run does not change what the run takes.
pub struct SystemClock {
    anchor: std::time::Duration,
    started: Instant,
}

impl SystemClock {
    pub fn anchored(anchor: std::time::Duration) -> Self {
        let started = Instant::now();
        Self { anchor, started }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        let since = OffsetDateTime::now_utc() - OffsetDateTime::UNIX_EPOCH;
        Self::anchored(since.unsigned_abs())
    }
}

impl Clock for SystemClock {
    fn window(&self) -> Window {
        window_from(OffsetDateTime::now_utc().date())
    }

    fn now(&self) -> std::time::Duration {
        self.anchor.saturating_add(self.started.elapsed())
    }
}

pub fn window_from(day: Date) -> Window {
    let latest = day.saturating_add(Duration::days(EXPIRY_DAYS));
    Window {
        today: day.to_string(),
        latest: latest.to_string(),
    }
}
