use crate::checks::domain::coverage::assess::Window;
use std::time::Duration;

/// Today, the latest date a new pending entry may carry, and the time.
pub trait Clock {
    fn window(&self) -> Window;

    /// The time since the epoch.
    fn now(&self) -> Duration;
}
