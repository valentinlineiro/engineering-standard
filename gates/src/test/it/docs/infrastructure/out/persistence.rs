use gate::docs::application::check_documentation::CheckDocumentation;
use gate::docs::infrastructure::out::persistence::GitRepository;
use std::path::PathBuf;

fn failed_rules(fixture: &str) -> Vec<&'static str> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(fixture);
    let check = CheckDocumentation::new(Box::new(GitRepository::new(root)));
    let report = check.run().expect("fixture is readable");
    let mut rules: Vec<_> = report.violations.iter().map(|found| found.rule).collect();
    rules.dedup();
    rules
}

#[test]
fn shouldFailNoRuleWhenFixtureIsDoc1Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("DOC-1.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailDoc1WhenFixtureIsDoc1Fail() {
    let expected = vec!["DOC-1"];
    let result = failed_rules("DOC-1.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsDoc2Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("DOC-2.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailDoc2WhenFixtureIsDoc2Fail() {
    let expected = vec!["DOC-2"];
    let result = failed_rules("DOC-2.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsDoc3Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("DOC-3.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailDoc3WhenFixtureIsDoc3Fail() {
    let expected = vec!["DOC-3"];
    let result = failed_rules("DOC-3.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsDoc7Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("DOC-7.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailDoc7WhenFixtureIsDoc7Fail() {
    let expected = vec!["DOC-7"];
    let result = failed_rules("DOC-7.fail");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailNoRuleWhenFixtureIsDoc9Pass() {
    let expected: Vec<&str> = Vec::new();
    let result = failed_rules("DOC-9.pass");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailDoc9WhenFixtureIsDoc9Fail() {
    let expected = vec!["DOC-9"];
    let result = failed_rules("DOC-9.fail");
    assert_eq!(result, expected);
}
