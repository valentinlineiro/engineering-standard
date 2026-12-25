use super::exception::BINARY;
use crate::doubles::clock::FixedClock;
use gate::checks::application::clock::Clock;
use gate::checks::domain::coverage::assess::Ran;
use gate::checks::domain::exception::applied;
use gate::checks::domain::shared::{ReadError, Report, Violation};

fn found(subject: &str) -> Violation {
    Violation {
        rule: "SEC-14",
        path: "a.bin".to_string(),
        message: "not text".to_string(),
        subject: subject.to_string(),
    }
}

fn contents(outcome: Result<Report, ReadError>) -> Vec<Ran> {
    vec![Ran {
        rules: &["SEC-14"],
        outcome,
    }]
}

fn one_binary() -> Vec<Ran> {
    let violations = vec![found(BINARY)];
    contents(Ok(Report { violations }))
}

fn excepting(subject: &str) -> String {
    ["SEC-14", subject, "-", "needed"].join("\t")
}

/// The messages left under a rule once the lines are applied.
fn left(asked: (&str, Vec<String>, Vec<Ran>)) -> Vec<String> {
    let (rule, lines, ran) = asked;
    let after = applied((Ok(lines), ran, &FixedClock.window()));
    let reports = after.into_iter().filter_map(|ran| ran.outcome.ok());
    let violations = reports.flat_map(|report| report.violations);
    let kept = violations.filter(|violation| violation.rule == rule);
    kept.map(|violation| violation.message).collect()
}

#[test]
fn shouldDropFindingWhenLineNamesItsRuleAndSubject() {
    let expected: Vec<String> = Vec::new();
    let result = left(("SEC-14", vec![excepting(BINARY)], one_binary()));
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepFindingWhenLineIsExpired() {
    let expected = vec!["not text".to_string()];
    let line = ["SEC-14", BINARY, "2026-12-31", "needed"].join("\t");
    let result = left(("SEC-14", vec![line], one_binary()));
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepFindingWhenSubjectDiffers() {
    let expected = vec!["not text".to_string()];
    let other = "b.bin 0123456789012345678901234567890123456789";
    let result = left(("SEC-14", vec![excepting(other)], one_binary()));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnusedLineWhenNoFindingMatches() {
    let expected = vec!["line 1: excepts nothing".to_string()];
    let clean = contents(Ok(Report {
        violations: Vec::new(),
    }));
    let result = left(("EXC-3", vec![excepting(BINARY)], clean));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSecondLineWhenTwoAreIdentical() {
    let expected = vec!["line 2: excepts nothing".to_string()];
    let lines = vec![excepting(BINARY), excepting(BINARY)];
    let result = left(("EXC-3", lines, one_binary()));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotReportUnusedWhenItsRuleCouldNotRun() {
    let expected: Vec<String> = Vec::new();
    let unread = contents(Err(ReadError {
        message: "boom".to_string(),
    }));
    let result = left(("EXC-3", vec![excepting(BINARY)], unread));
    assert_eq!(result, expected);
}

#[test]
fn shouldFailExc1WhenLineIsMalformed() {
    let expected = vec!["line 1: not four fields".to_string()];
    let result = left(("EXC-1", vec!["SEC-14".to_string()], one_binary()));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessEveryExceptionRuleWhenTheFileCannotBeRead() {
    let expected = vec!["EXC-1", "EXC-2", "EXC-3"];
    let unread = Err(ReadError {
        message: "boom".to_string(),
    });
    let after = applied((unread, Vec::new(), &FixedClock.window()));
    let failed = after.into_iter().filter(|ran| ran.outcome.is_err());
    let result: Vec<&str> = failed.flat_map(|ran| ran.rules.to_vec()).collect();
    assert_eq!(result, expected);
}
