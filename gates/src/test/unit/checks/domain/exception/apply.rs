use super::BINARY;
use crate::doubles::clock::FixedClock;
use gate::checks::application::clock::Clock;
use gate::checks::domain::coverage::assess::Ran;
use gate::checks::domain::exception::{Applying, applied};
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

struct Applied<'held> {
    rule: &'held str,
    lines: Vec<String>,
    standing: Vec<String>,
    ran: Vec<Ran>,
}

/// The messages left under a rule once the lines are applied.
fn left(asked: Applied<'_>) -> Vec<String> {
    let Applied {
        rule,
        lines,
        standing,
        ran,
    } = asked;
    let after = applied(Applying {
        lines: Ok(lines),
        standing,
        ran,
        window: &FixedClock.window(),
    });
    let reports = after.into_iter().filter_map(|ran| ran.outcome.ok());
    let violations = reports.flat_map(|report| report.violations);
    let kept = violations.filter(|violation| violation.rule == rule);
    kept.map(|violation| violation.message).collect()
}

#[test]
fn shouldDropFindingWhenLineNamesItsRuleAndSubject() {
    let expected: Vec<String> = Vec::new();
    let result = left(Applied {
        rule: "SEC-14",
        lines: vec![excepting(BINARY)],
        standing: Vec::new(),
        ran: one_binary(),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepFindingWhenLineIsExpired() {
    let expected = vec!["not text".to_string()];
    let result = left(Applied {
        rule: "SEC-14",
        lines: vec![["SEC-14", BINARY, "2026-12-31", "needed"].join("\t")],
        standing: Vec::new(),
        ran: one_binary(),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepFindingWhenSubjectDiffers() {
    let expected = vec!["not text".to_string()];
    let result = left(Applied {
        rule: "SEC-14",
        lines: vec![excepting("b.bin 0123456789012345678901234567890123456789")],
        standing: Vec::new(),
        ran: one_binary(),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportUnusedLineWhenNoFindingMatches() {
    let expected = vec!["line 1: excepts nothing".to_string()];
    let result = left(Applied {
        rule: "EXC-3",
        lines: vec![excepting(BINARY)],
        standing: Vec::new(),
        ran: contents(Ok(Report {
            violations: Vec::new(),
        })),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSecondLineWhenTwoAreIdentical() {
    let expected = vec!["line 2: excepts nothing".to_string()];
    let result = left(Applied {
        rule: "EXC-3",
        lines: vec![excepting(BINARY), excepting(BINARY)],
        standing: Vec::new(),
        ran: one_binary(),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNotReportUnusedWhenItsRuleCouldNotRun() {
    let expected: Vec<String> = Vec::new();
    let result = left(Applied {
        rule: "EXC-3",
        lines: vec![excepting(BINARY)],
        standing: Vec::new(),
        ran: contents(Err(ReadError {
            message: "boom".to_string(),
        })),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldFailExc1WhenLineIsMalformed() {
    let expected = vec!["line 1: not four fields".to_string()];
    let result = left(Applied {
        rule: "EXC-1",
        lines: vec!["SEC-14".to_string()],
        standing: Vec::new(),
        ran: one_binary(),
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessEveryExceptionRuleWhenTheFileCannotBeRead() {
    let expected = vec!["EXC-1", "EXC-2", "EXC-3"];
    let result: Vec<&str> = applied(Applying {
        lines: Err(ReadError {
            message: "boom".to_string(),
        }),
        standing: Vec::new(),
        ran: Vec::new(),
        window: &FixedClock.window(),
    })
    .into_iter()
    .filter(|ran| ran.outcome.is_err())
    .flat_map(|ran| ran.rules.to_vec())
    .collect();
    assert_eq!(result, expected);
}

/// What EXC-3 says of a line of LOOP-5 that finds nothing.
fn idle(standing: Vec<String>) -> Vec<String> {
    let line = ["LOOP-5", "changes/1.json", "-", "a secret"].join("\t");
    let violations = Vec::new();
    let after = applied(Applying {
        lines: Ok(vec![line]),
        standing,
        ran: vec![Ran {
            rules: &["LOOP-5"],
            outcome: Ok(Report { violations }),
        }],
        window: &FixedClock.window(),
    });
    let reports = after.into_iter().filter_map(|ran| ran.outcome.ok());
    let violations = reports.flat_map(|report| report.violations);
    violations.map(|violation| violation.message).collect()
}

#[test]
fn shouldReportUnusedWhenTheChangeAddsTheLine() {
    let expected = vec!["line 1: excepts nothing".to_string()];
    let result = idle(Vec::new());
    assert_eq!(result, expected);
}

#[test]
fn shouldNotReportUnusedWhenTheBaseHeldTheLine() {
    let expected: Vec<String> = Vec::new();
    let result = idle(vec!["LOOP-5\tchanges/1.json\t-\ta secret".to_string()]);
    assert_eq!(result, expected);
}

/// What LOOP-5 still says once a line has been applied to its finding.
fn after_the_line(standing: Vec<String>) -> Vec<String> {
    let line = "LOOP-5\tchanges/1.json\t-\ta secret".to_string();
    let violations = vec![Violation {
        rule: "LOOP-5",
        path: "changes/1.json".to_string(),
        message: "edited".to_string(),
        subject: "changes/1.json".to_string(),
    }];
    let after = applied(Applying {
        lines: Ok(vec![line]),
        standing,
        ran: vec![Ran {
            rules: &["LOOP-5"],
            outcome: Ok(Report { violations }),
        }],
        window: &FixedClock.window(),
    });
    let reports = after.into_iter().filter_map(|ran| ran.outcome.ok());
    let violations = reports.flat_map(|report| report.violations);
    violations.map(|violation| violation.message).collect()
}

#[test]
fn shouldExceptTheRecordWhenTheChangeAddsTheLine() {
    let expected: Vec<String> = Vec::new();
    let result = after_the_line(Vec::new());
    assert_eq!(result, expected);
}

#[test]
fn shouldExceptNothingWhenTheBaseHeldTheLine() {
    let expected = vec!["edited".to_string()];
    let result = after_the_line(vec!["LOOP-5\tchanges/1.json\t-\ta secret".to_string()]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportAStandingLineWhenItsRuleJudgesTheWholeRepository() {
    let expected = vec!["line 1: excepts nothing".to_string()];
    let violations = Vec::new();
    let result = left(Applied {
        rule: "EXC-3",
        lines: vec![excepting(BINARY)],
        standing: vec![excepting(BINARY)],
        ran: contents(Ok(Report { violations })),
    });
    assert_eq!(result, expected);
}
