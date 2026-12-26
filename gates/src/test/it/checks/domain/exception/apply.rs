use crate::clock::FixedClock;
use gate::checks::application::clock::Clock;
use gate::checks::application::repository::Repository;
use gate::checks::domain::contents::binaries;
use gate::checks::domain::coverage::assess::Ran;
use gate::checks::domain::exception::{Applying, applied};
use gate::checks::infrastructure::out::persistence::GitRepository;
use std::path::Path;

/// The rules SEC-14 and the exception rules fail on a fixture.
fn failed_rules(fixture: &str) -> Vec<&'static str> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let repository = GitRepository::new(root.join(fixture));
    let files = repository.tracked();
    let contents = Ran {
        rules: &["SEC-14"],
        outcome: files.map(|files| binaries(&files)),
    };
    let exceptions = repository.exceptions();
    let after = applied(Applying {
        lines: exceptions,
        ran: vec![contents],
        window: &FixedClock.window(),
    });
    let reports = after.into_iter().map(|ran| ran.outcome.expect("assessed"));
    let violations = reports.flat_map(|report| report.violations);
    violations.map(|violation| violation.rule).collect()
}

#[test]
fn shouldFailNoRuleWhenFixtureIsSec14Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("SEC-14.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailSec14WhenFixtureIsSec14Fail() {
    let expected = vec!["SEC-14"];
    let result = failed_rules("SEC-14.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsExc1Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("EXC-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailExc1WhenFixtureIsExc1Fail() {
    let expected = vec!["EXC-1"];
    let result = failed_rules("EXC-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsExc2Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("EXC-2.pass");
    assert_eq!(result, expected);
}

/// SEC-14 takes no date, so a passed one is also malformed.
#[test]
fn shouldFailExc2WhenFixtureIsExc2Fail() {
    let expected = vec!["EXC-1", "EXC-2"];
    let result = failed_rules("EXC-2.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsExc3Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("EXC-3.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailExc3WhenFixtureIsExc3Fail() {
    let expected = vec!["EXC-3"];
    let result = failed_rules("EXC-3.fail");
    assert_eq!(result, expected);
}
