//! How long a run took, and each group of rules it read together.

use super::timed::{Span, Triggered};
use std::time::Duration;

pub struct Lap {
    pub rules: Vec<&'static str>,
    pub taken: Duration,
}

/// A time the clock could not give is absent, never zero.
pub struct Times {
    pub laps: Vec<Lap>,
    /// What COST-7 judges.
    pub hook: Option<Duration>,
    /// What COST-8 judges.
    pub run: Option<Duration>,
}

/// The laps of a run and the readings its totals come from.
pub struct Taken {
    pub laps: Vec<Lap>,
    pub span: Span,
    pub triggered: Triggered,
}

impl Times {
    pub fn of(taken: Taken) -> Self {
        let Taken {
            laps,
            span,
            triggered,
        } = taken;
        let hook = span.ended.checked_sub(span.started);
        let at = triggered.at.map(Duration::from_secs);
        let run = at.and_then(|at| triggered.verdict.checked_sub(at));
        Self { laps, hook, run }
    }
}
