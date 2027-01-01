pub mod stopwatch;
pub mod timed;
pub mod times;

use super::shared::{Finding, Report};
use std::time::Duration;

pub const HOOK: Duration = Duration::from_secs(10);
pub const RUN: Duration = Duration::from_secs(600);

/// A measured time, what took it and its limit.
struct Timed {
    rule: &'static str,
    subject: &'static str,
    taken: Duration,
    limit: Duration,
}

fn judged(timed: Timed) -> Report {
    let Timed {
        rule,
        subject,
        taken,
        limit,
    } = timed;
    let message = format!(
        "{subject} {:.3} s, limit {} s",
        taken.as_secs_f64(),
        limit.as_secs()
    );
    let found = Finding { path: ".", message };
    let over = (taken > limit).then(|| found.under(rule));
    Report {
        violations: over.into_iter().collect(),
    }
}

/// COST-7: the time the `hook` rules took.
pub fn hook_time(taken: Duration) -> Report {
    let timed = Timed {
        rule: "COST-7",
        subject: "hook rules took",
        taken,
        limit: HOOK,
    };
    judged(timed)
}

/// COST-8: the time from the trigger of the run to its verdict.
pub fn run_time(taken: Duration) -> Report {
    let timed = Timed {
        rule: "COST-8",
        subject: "the run took",
        taken,
        limit: RUN,
    };
    judged(timed)
}
