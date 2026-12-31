mod apply;
mod policy;
mod unused;

use crate::doubles::clock::FixedClock;
use gate::checks::application::clock::Clock;
use gate::checks::domain::exception::{Register, Review, expired, malformed, unassessed};

pub const BINARY: &str = "a.bin 0123456789012345678901234567890123456789";

fn register(line: String) -> Register {
    Register {
        lines: vec![line],
        checked: vec!["CTL-1", "LOOP-5", "SEC-14"],
        standing: Ok(Vec::new()),
    }
}

fn line(fields: [&str; 4]) -> Register {
    register(fields.join("\t"))
}

fn faults(register: Register) -> Vec<String> {
    let found = malformed(Review {
        register: &register,
        window: &FixedClock.window(),
    })
    .violations;
    found
        .into_iter()
        .map(|violation| violation.message)
        .collect()
}

fn overdue(register: Register) -> Vec<String> {
    let found = expired(Review {
        register: &register,
        window: &FixedClock.window(),
    })
    .violations;
    found
        .into_iter()
        .map(|violation| violation.message)
        .collect()
}

#[test]
fn shouldReportLineWhenItHasNotFourFields() {
    let expected = vec!["line 1: not four fields".to_string()];
    let result = faults(register("SEC-14 a.bin".to_string()));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenReasonIsBlank() {
    let expected = vec!["line 1: no reason".to_string()];
    let result = faults(line(["SEC-14", BINARY, "-", " "]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenDateHasAnotherShape() {
    let expected = vec!["line 1: the date is not YYYY-MM-DD or -".to_string()];
    let result = faults(line(["SEC-14", BINARY, "soon", "needed"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenDateIsTooFar() {
    let expected = vec!["line 1: more than 180 days ahead".to_string()];
    let result = faults(line(["SEC-14", BINARY, "2027-07-01", "needed"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenRuleAcceptsNoException() {
    let expected = vec!["line 1: CTL-1 accepts no exception".to_string()];
    let result = faults(line(["CTL-1", "a", "-", "needed"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenRuleTakesNoDate() {
    let expected = vec!["line 1: SEC-14 takes no date".to_string()];
    let result = faults(line(["SEC-14", BINARY, "2027-02-01", "needed"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenSubjectLacksTheDigest() {
    let expected = vec!["line 1: the subject is not written as its rule states".to_string()];
    let result = faults(line(["SEC-14", "a.bin", "-", "needed"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenDateHasPassed() {
    let expected = vec!["line 1: 2026-12-31 has passed".to_string()];
    let result = overdue(line(["SEC-14", BINARY, "2026-12-31", "needed"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenDateIsToday() {
    let expected: Vec<String> = Vec::new();
    let result = overdue(line(["SEC-14", BINARY, "2027-01-01", "needed"]));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenLineIsBlank() {
    let expected: Vec<String> = Vec::new();
    let result = faults(register("\r".to_string()));
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenRuleOfLineHasNoCheck() {
    let expected = Some("line 1: CAP-1 has no check yet".to_string());
    let result = unassessed(&line(["CAP-1", "a", "-", "needed"])).map(|error| error.message);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenItHoldsOnlySpaces() {
    let expected = vec!["line 1: not four fields".to_string()];
    let result = faults(register("  ".to_string()));
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLineWhenItHoldsOnlyTabs() {
    let expected = vec!["line 1: no reason".to_string()];
    let result = faults(register("\t\t\t".to_string()));
    assert_eq!(result, expected);
}
