use super::BINARY;
use crate::doubles::clock::FixedClock;
use gate::checks::application::clock::Clock;
use gate::checks::domain::coverage::assess::Ran;
use gate::checks::domain::exception::{Applying, applied};
use gate::checks::domain::shared::{Report, Violation};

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
    standing: Vec<String>,
    ran: Ran,
}

/// The messages left once the line is applied.
fn left(judged: Judged) -> Vec<String> {
    let Judged {
        line,
        standing,
        ran,
    } = judged;
    let after = applied(Applying {
        lines: Ok(vec![line]),
        standing,
        ran: vec![ran],
        window: &FixedClock.window(),
    });
    let reports = after.into_iter().filter_map(|ran| ran.outcome.ok());
    let violations = reports.flat_map(|report| report.violations);
    violations.map(|violation| violation.message).collect()
}

/// The line of LOOP-5, with what LOOP-5 found.
fn of_the_record(violations: Vec<Violation>) -> Judged {
    Judged {
        line: RECORD.to_string(),
        standing: Vec::new(),
        ran: Ran {
            rules: &["LOOP-5"],
            outcome: Ok(Report { violations }),
        },
    }
}

fn merged(violations: Vec<Violation>) -> Judged {
    Judged {
        standing: vec![RECORD.to_string()],
        ..of_the_record(violations)
    }
}

fn of_a_file_the_base_excepted() -> Judged {
    let line = ["SEC-14", BINARY, "-", "needed"].join("\t");
    Judged {
        standing: vec![line.clone()],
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
