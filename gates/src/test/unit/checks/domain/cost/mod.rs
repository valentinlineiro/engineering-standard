mod stopwatch;
mod timed;
mod times;

use crate::kit::messages;
use gate::checks::domain::cost::{hook_time, run_time};
use std::time::Duration;

#[test]
fn shouldReportNothingWhenHookRulesTakeTheLimit() {
    let expected: Vec<String> = Vec::new();
    let result = messages(hook_time(Duration::from_secs(10)).violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheTimeWhenHookRulesAreOverTheLimit() {
    let expected = vec!["hook rules took 10.001 s, limit 10 s"];
    let result = messages(hook_time(Duration::from_millis(10_001)).violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheRunTakesTheLimit() {
    let expected: Vec<String> = Vec::new();
    let result = messages(run_time(Duration::from_secs(600)).violations);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheTimeWhenTheRunIsOverTheLimit() {
    let expected = vec!["the run took 601.000 s, limit 600 s"];
    let result = messages(run_time(Duration::from_secs(601)).violations);
    assert_eq!(result, expected);
}
