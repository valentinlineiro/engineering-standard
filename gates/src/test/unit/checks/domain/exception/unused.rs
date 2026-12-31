use super::BINARY;
use crate::doubles::clock::FixedClock;
use gate::checks::application::clock::Clock;
use gate::checks::domain::coverage::assess::Ran;
use gate::checks::domain::exception::{Applying, applied};
use gate::checks::domain::shared::{ReadError, Report, Violation};

const RECORD: &str = "LOOP-5\tchanges/1.json\t-\ta secret";

fn violation(rule: &'static str) -> Violation {
    Violation {
        rule,
        path: "changes/1.json".to_string(),
        message: "edited".to_string(),
        subject: "changes/1.json".to_string(),
    }
}

/// A line, whether the base held it and what its rule found.
struct Judged {
    line: String,
    standing: Result<Vec<String>, ReadError>,
    ran: Ran,
}

/// Every run once the line is applied.
fn after(judged: Judged) -> Vec<Ran> {
    let Judged {
        line,
        standing,
        ran,
    } = judged;
    applied(Applying {
        lines: Ok(vec![line]),
        standing,
        ran: vec![ran],
        window: &FixedClock.window(),
    })
}

/// The messages left once the line is applied.
fn left(judged: Judged) -> Vec<String> {
    let reports = after(judged)
        .into_iter()
        .map(|ran| ran.outcome.expect("judged"));
    let violations = reports.flat_map(|report| report.violations);
    violations.map(|violation| violation.message).collect()
}

/// The line of LOOP-5, with what LOOP-5 found.
fn of_the_record(violations: Vec<Violation>) -> Judged {
    Judged {
        line: RECORD.to_string(),
        standing: Ok(Vec::new()),
        ran: Ran {
            rules: &["LOOP-5"],
            outcome: Ok(Report { violations }),
        },
    }
}

fn merged(violations: Vec<Violation>) -> Judged {
    Judged {
        standing: Ok(vec![RECORD.to_string()]),
        ..of_the_record(violations)
    }
}

fn of_a_file_the_base_excepted() -> Judged {
    let line = ["SEC-14", BINARY, "-", "needed"].join("\t");
    Judged {
        standing: Ok(vec![line.clone()]),
        line,
        ran: Ran {
            rules: &["SEC-14"],
            outcome: Ok(Report {
                violations: Vec::new(),
            }),
        },
    }
}

#[test]
fn shouldReportUnusedWhenTheChangeAddsTheLine() {
    let expected = vec!["line 1: excepts nothing".to_string()];
    let result = left(of_the_record(Vec::new()));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotReportUnusedWhenTheBaseHeldTheLine() {
    let expected: Vec<String> = Vec::new();
    let result = left(merged(Vec::new()));
    assert_eq!(result, expected);
}

#[test]
fn shouldExceptTheRecordWhenTheChangeAddsTheLine() {
    let expected: Vec<String> = Vec::new();
    let result = left(of_the_record(vec![violation("LOOP-5")]));
    assert_eq!(result, expected);
}

#[test]
fn shouldExceptNothingWhenTheBaseHeldTheLine() {
    let expected = vec!["edited".to_string()];
    let result = left(merged(vec![violation("LOOP-5")]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportAStandingLineWhenItsRuleJudgesTheWholeRepository() {
    let expected = vec!["line 1: excepts nothing".to_string()];
    let result = left(of_a_file_the_base_excepted());
    assert_eq!(result, expected);
}

fn without_the_base_lines(judged: Judged) -> Judged {
    let fault = ReadError {
        message: "boom".to_string(),
    };
    Judged {
        standing: Err(fault),
        ..judged
    }
}

/// Why each rule that was not assessed was not.
fn unread(judged: Judged) -> Vec<String> {
    let ran = after(judged).into_iter();
    let faults = ran.filter_map(|ran| ran.outcome.err());
    faults.map(|fault| fault.message).collect()
}

#[test]
fn shouldNotAssessExc3WhenTheBaseCannotTellWhetherARecordLineIsNew() {
    let expected = vec!["boom".to_string()];
    let result = unread(without_the_base_lines(of_the_record(Vec::new())));
    assert_eq!(result, expected);
}

#[test]
fn shouldAssessEveryRuleWhenNoLineNeedsTheBase() {
    let expected: Vec<String> = Vec::new();
    let result = unread(without_the_base_lines(of_a_file_the_base_excepted()));
    assert_eq!(result, expected);
}
