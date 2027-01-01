use gate::checks::domain::cost::times::Assessed;
use gate::checks::domain::cost::times::{Lap, Times};
use gate::checks::domain::coverage::Rule;
use gate::checks::domain::coverage::assess::{Line, Status};
use gate::checks::infrastructure::r#in::cli::assessment_mapper::{asked, printed};
use std::time::Duration;

fn line(status: Status) -> Line {
    Line {
        status,
        rule: Rule {
            id: "ARC-1".to_string(),
            class: "A".to_string(),
            phase: "hook".to_string(),
        },
        detail: String::new(),
    }
}

/// A run of those lines that took no reading of the clock.
fn assessed(lines: Vec<Line>) -> Assessed {
    let times = Times {
        laps: Vec::new(),
        hook: None,
        run: None,
    };
    Assessed { lines, times }
}

fn exit(statuses: [Status; 2]) -> u8 {
    printed(Ok(assessed(statuses.map(line).into()))).status
}

#[test]
fn shouldExitOneWhenALineFails() {
    let expected = 1;
    let result = exit([Status::NotAssessed, Status::Fail]);
    assert_eq!(result, expected);
}

#[test]
fn shouldExitTwoWhenARuleIsNotAssessed() {
    let expected = 2;
    let result = exit([Status::Pass, Status::NotAssessed]);
    assert_eq!(result, expected);
}

#[test]
fn shouldExitZeroWhenRestArePendingOrEscalated() {
    let expected = 0;
    let result = exit([Status::Pending, Status::Escalate]);
    assert_eq!(result, expected);
}

#[test]
fn shouldPrintLineAndSummaryWhenARuleIsPending() {
    let expected = vec![
        "pending ARC-1 A hook".to_string(),
        "0 pass, 0 fail, 0 escalate, 1 pending, 0 not-assessed".to_string(),
    ];
    let result = printed(Ok(assessed(vec![line(Status::Pending)]))).lines;
    assert_eq!(result, expected);
}

#[test]
fn shouldAskNothingWhenPhaseIsUnknown() {
    let expected = true;
    let result = asked(&["run", "--phase", "someday"]).is_none();
    assert_eq!(result, expected);
}

#[test]
fn shouldAskTheRunWhenPhaseIsMain() {
    let expected = Some("main".to_string());
    let result = asked(&["run", "--phase", "main"]).map(|found| found.phase);
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepBaseWhenBaseIsGiven() {
    let expected = Some(Some("main".to_string()));
    let result = asked(&["run", "--phase", "pr", "--base", "main"]).map(|found| found.base);
    assert_eq!(result, expected);
}

#[test]
fn shouldCountRuleOnceWhenItHasSeveralFailures() {
    let expected = Some("0 pass, 1 fail, 0 escalate, 0 pending, 0 not-assessed".to_string());
    let result = printed(Ok(assessed(vec![line(Status::Fail), line(Status::Fail)])))
        .lines
        .pop();
    assert_eq!(result, expected);
}

fn triggered(words: &[&str]) -> Option<Option<u64>> {
    asked(words).map(|asked| asked.triggered)
}

#[test]
fn shouldReadTheTriggerTimeWhenItFollowsTheBase() {
    let expected = Some(Some(5));
    let result = triggered(&["run", "--phase", "pr", "--base", "main", "--triggered", "5"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldAskNothingWhenTheTriggerTimeIsNotANumber() {
    let expected = None;
    let result = triggered(&[
        "run",
        "--phase",
        "pr",
        "--base",
        "main",
        "--triggered",
        "now",
    ]);
    assert_eq!(result, expected);
}

fn timed() -> Times {
    let grouped = Lap {
        rules: vec!["DOC-1", "DOC-2", "SEC-1"],
        taken: Duration::from_millis(120),
    };
    let alone = Lap {
        rules: vec!["ERR-3"],
        taken: Duration::from_millis(3412),
    };
    Times {
        laps: vec![grouped, alone],
        hook: Some(Duration::from_millis(5912)),
        run: Some(Duration::from_secs(36)),
    }
}

#[test]
fn shouldPrintEachTimeBeforeTheSummaryWhenTheRunWasTimed() {
    let expected = vec![
        "time DOC-1 (and 2 more) 0.120 s",
        "time ERR-3 3.412 s",
        "time hook 5.912 s, limit 10 s",
        "time run 36.000 s, limit 600 s",
        "0 pass, 0 fail, 0 escalate, 0 pending, 0 not-assessed",
    ];
    let result = printed(Ok(Assessed {
        lines: Vec::new(),
        times: timed(),
    }))
    .lines;
    assert_eq!(result, expected);
}
