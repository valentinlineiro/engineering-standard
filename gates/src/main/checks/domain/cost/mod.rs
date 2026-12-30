use super::shared::{Finding, Report};
use std::time::Duration;

const HOOK: Duration = Duration::from_secs(10);
const RUN: Duration = Duration::from_secs(600);

/// A measured time, its limit and what to say when it is over.
struct Timed {
    rule: &'static str,
    taken: Duration,
    limit: Duration,
}

fn judged(timed: Timed, subject: &str) -> Report {
    let Timed { rule, taken, limit } = timed;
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
        taken,
        limit: HOOK,
    };
    judged(timed, "hook rules took")
}

/// COST-8: the time from the trigger of the run to its verdict.
pub fn run_time(taken: Duration) -> Report {
    let timed = Timed {
        rule: "COST-8",
        taken,
        limit: RUN,
    };
    judged(timed, "the run took")
}
