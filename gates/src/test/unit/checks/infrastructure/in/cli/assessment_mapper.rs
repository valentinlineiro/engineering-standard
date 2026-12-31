use gate::checks::domain::coverage::Rule;
use gate::checks::domain::coverage::assess::{Line, Status};
use gate::checks::infrastructure::r#in::cli::assessment_mapper::{asked, printed};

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

fn exit(statuses: [Status; 2]) -> u8 {
    printed(Ok(statuses.map(line).into())).status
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
    let result = printed(Ok(vec![line(Status::Pending)])).lines;
    assert_eq!(result, expected);
}

#[test]
fn shouldAskNothingWhenPhaseIsUnknown() {
    let expected = true;
    let result = asked(&["run", "--phase", "someday"]).is_none();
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
    let result = printed(Ok(vec![line(Status::Fail), line(Status::Fail)]))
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
