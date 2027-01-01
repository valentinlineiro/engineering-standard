//! How the times of a run are written.

use crate::checks::domain::cost::times::{Lap, Times};
use crate::checks::domain::cost::{HOOK, RUN};
use std::time::Duration;

pub(super) fn written(times: &Times) -> Vec<String> {
    let mut lines: Vec<String> = times.laps.iter().map(lap).collect();
    lines.extend(times.hook.map(hook));
    lines.extend(times.run.map(run));
    lines
}

/// A group is named by its first rule, as an escalation names one of many.
fn lap(lap: &Lap) -> String {
    let first = lap.rules.first().copied().unwrap_or_default();
    let others = lap.rules.len().saturating_sub(1);
    let more = (others > 0).then(|| format!(" (and {others} more)"));
    let more = more.unwrap_or_default();
    format!("time {first}{more} {}", seconds(lap.taken))
}

fn hook(taken: Duration) -> String {
    format!("time hook {}, limit {} s", seconds(taken), HOOK.as_secs())
}

fn run(taken: Duration) -> String {
    format!("time run {}, limit {} s", seconds(taken), RUN.as_secs())
}

fn seconds(taken: Duration) -> String {
    format!("{:.3} s", taken.as_secs_f64())
}
