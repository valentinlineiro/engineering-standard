use gate::checks::domain::change::Outcome;
use gate::checks::domain::shared::ReadError;
use gate::checks::infrastructure::out::runner::junit::{Report, Root, outcomes};
use std::collections::BTreeMap;

const XML: &str = r#"<?xml version="1.0"?>
<testsuites>
  <testsuite name="gate::unit">
    <testcase name="checks::r#in::shouldPass"/>
    <testcase name="checks::r#in::shouldBeBroken"><failure type="x"/></testcase>
    <testcase name="shouldBeFlaky"><flakyFailure type="x"/></testcase>
  </testsuite>
  <testsuite name="gate">
    <testcase name="shouldBeSkipped"><skipped/></testcase>
  </testsuite>
</testsuites>
"#;

fn found(xml: &str) -> Result<Vec<Outcome>, ReadError> {
    let product = "gates/";
    let root = Root {
        level: "unit".to_string(),
        module: String::new(),
    };
    let roots = &BTreeMap::from([("unit".to_string(), root)]);
    outcomes(Report {
        product,
        xml,
        roots,
    })
}

fn read(xml: &str) -> Result<Vec<String>, ReadError> {
    let found = found(xml)?;
    let told = found.into_iter().map(|outcome| {
        let test = outcome.test;
        let passed = outcome.passed;
        format!("{} {} {} {passed}", test.product, test.level, test.name)
    });
    Ok(told.collect())
}

#[test]
fn shouldTellEachTestByLevelAndModuleWhenTheReportIsJunit() {
    let expected: Vec<String> = vec![
        "gates/ unit checks/in/shouldPass true".to_string(),
        "gates/ unit checks/in/shouldBeBroken false".to_string(),
        "gates/ unit shouldBeFlaky false".to_string(),
        "gates/  shouldBeSkipped false".to_string(),
    ];
    let result = read(XML).expect("a JUnit report");
    assert_eq!(result, expected);
}

#[test]
fn shouldFailWhenTheReportIsNotXml() {
    let expected = true;
    let result = read("<testsuites>").is_err();
    assert_eq!(result, expected);
}

const PANICS: &str = r#"<testsuites>
  <testsuite name="gate::unit">
    <testcase name="assertions::shouldPanic"><failure>thread 'assertions::shouldPanic' panicked at src/test/unit/assertions.rs:1:1:
called `Option::unwrap()` on a `None` value</failure></testcase>
    <testcase name="shouldAssert"><failure>thread 'shouldAssert' panicked at a.rs:1:1:
assertion `left == right` failed</failure></testcase>
  </testsuite>
</testsuites>
"#;

fn told_apart() -> Result<Vec<bool>, ReadError> {
    let found = found(PANICS)?;
    Ok(found.into_iter().map(|outcome| outcome.caught).collect())
}

const RAISED: &str = r#"<testsuites>
  <testsuite name="gate::unit">
    <testcase name="shouldRaiseInProduction"><failure>thread 'a' panicked at gates/src/main/a.rs:1:1:
index out of bounds</failure></testcase>
    <testcase name="shouldRaiseInATest"><failure>thread 'b' panicked at src/test/resources/src/main/a.rs:1:1:
boom</failure></testcase>
    <testcase name="shouldRaiseInADependency"><failure>thread 'c' panicked at /home/a/registry/dep/src/main/a.rs:1:1:
boom</failure></testcase>
  </testsuite>
</testsuites>
"#;

fn raised() -> Result<Vec<bool>, ReadError> {
    let found = found(RAISED)?;
    Ok(found.into_iter().map(|outcome| outcome.caught).collect())
}

#[test]
fn shouldCatchAPanicOnlyWhenItIsRaisedInProductionCode() {
    let expected: Vec<bool> = vec![true, false, false];
    let result = raised().expect("a JUnit report");
    assert_eq!(result, expected);
}

#[test]
fn shouldTellAnAssertionOnlyWhenThePanicStartsWithIt() {
    let expected: Vec<bool> = vec![false, true];
    let result = told_apart().expect("a JUnit report");
    assert_eq!(result, expected);
}
