//! The rules on how long a run takes.

use crate::checks::domain::cost::{hook_time, run_time};
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::shared::{ReadError, Report, unreadable};
use std::time::Duration;

const HOOK_TIME: &[&str] = &["COST-7"];
const RUN_TIME: &[&str] = &["COST-8"];

/// The clock before and after the checks of `hook`.
pub(super) struct Span {
    pub(super) started: Duration,
    pub(super) ended: Duration,
}

/// When the run was triggered, if its environment says, and its verdict's time.
pub(super) struct Triggered {
    pub(super) at: Option<u64>,
    pub(super) verdict: Duration,
}

pub(super) fn hook_timed(span: Span) -> Ran {
    let taken = span.ended.checked_sub(span.started);
    let taken = taken.ok_or_else(|| unreadable("the clock went backwards"));
    Ran {
        rules: HOOK_TIME,
        outcome: taken.map(hook_time),
    }
}

fn judged(run: Triggered) -> Result<Report, ReadError> {
    let at = run.at.ok_or_else(|| unreadable("no trigger time given"))?;
    let taken = run.verdict.checked_sub(Duration::from_secs(at));
    let taken = taken.ok_or_else(|| unreadable("the trigger time is after the verdict"))?;
    Ok(run_time(taken))
}

pub(super) fn run_timed(run: Triggered) -> Ran {
    Ran {
        rules: RUN_TIME,
        outcome: judged(run),
    }
}
