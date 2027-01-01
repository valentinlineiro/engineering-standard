//! Times each group of rules as it is read.

use super::times::Lap;
use crate::checks::domain::coverage::assess::Ran;
use std::time::Duration;

pub struct Stopwatch {
    last: Duration,
    laps: Vec<Lap>,
    /// What has run so far.
    pub ran: Vec<Ran>,
}

/// A group that ran and the reading of the clock once it had.
pub struct Group {
    pub ran: Vec<Ran>,
    pub at: Duration,
}

/// What ran and how long each group took.
pub struct Stopped {
    pub ran: Vec<Ran>,
    pub laps: Vec<Lap>,
}

impl Stopwatch {
    pub fn start(at: Duration) -> Self {
        Self {
            last: at,
            laps: Vec::new(),
            ran: Vec::new(),
        }
    }

    /// The last reading of the clock.
    pub fn last(&self) -> Duration {
        self.last
    }

    /// Takes what ran since the last reading.
    pub fn lap(mut self, group: Group) -> Self {
        let Group { ran, at } = group;
        let rules = ran.iter().flat_map(|found| found.rules).copied();
        let rules = rules.collect();
        let taken = at.checked_sub(self.last);
        self.laps.extend(taken.map(|taken| Lap { rules, taken }));
        self.last = at;
        self.ran.extend(ran);
        self
    }

    /// A rule judged on the readings themselves, which takes no lap.
    pub fn noted(mut self, ran: Ran) -> Self {
        self.ran.push(ran);
        self
    }

    pub fn stop(self) -> Stopped {
        Stopped {
            ran: self.ran,
            laps: self.laps,
        }
    }
}
