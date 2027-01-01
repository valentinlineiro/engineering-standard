use gate::checks::domain::cost::timed::{Span, Triggered};
use gate::checks::domain::cost::times::{Taken, Times};
use std::time::Duration;

fn totals(triggered: Triggered) -> [Option<Duration>; 2] {
    let span = Span {
        started: Duration::from_secs(5),
        ended: Duration::from_secs(9),
    };
    let times = Times::of(Taken {
        laps: Vec::new(),
        span,
        triggered,
    });
    [times.hook, times.run]
}

fn verdict() -> Duration {
    Duration::from_secs(40)
}

#[test]
fn shouldTimeTheHookRulesAndTheRunWhenTheTriggerIsKnown() {
    let expected = [4, 40].map(|seconds| Some(Duration::from_secs(seconds)));
    let result = totals(Triggered {
        at: Some(0),
        verdict: verdict(),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldLeaveOutTheRunTimeWhenNoTriggerTimeIsGiven() {
    let expected = [Some(Duration::from_secs(4)), None];
    let result = totals(Triggered {
        at: None,
        verdict: verdict(),
    });
    assert_eq!(result, expected);
}
