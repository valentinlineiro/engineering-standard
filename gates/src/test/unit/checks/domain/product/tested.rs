use super::product;
use crate::kit::messages;
use gate::checks::domain::product::tested;

const USE_CASE: (&str, &str) = ("src/main/a/application/run.rs", "pub struct Run;\n");
const PORT: (&str, &str) = ("src/main/a/application/port.rs", "pub trait Port {}\n");
const MODULE: (&str, &str) = ("src/main/a/application/mod.rs", "pub struct Run;\n");
const PATH: &str = "src/test/unit/a/application/run.rs";
const NOT_NAMING: &str = "#[test]\nfn a() {\n    assert!(true);\n}\n";
const NAMING: &str = "#[test]\nfn a() {\n    assert!(Run);\n}\n";
const IDLE: &str = "#[test]\nfn a() {\n    run();\n}\n";
const COMPARING: &str = "#[test]\nfn a() {\n    std::assert_ne!(1, 2);\n}\n";
const PANICKING: &str = "#[test]\n#[should_panic]\nfn a() {\n    run();\n}\n";

fn told(files: &[(&str, &str)]) -> Vec<String> {
    messages(tested(&product(files)).violations)
}

#[test]
fn shouldReportTheUseCaseWhenNoTestMirrorsIt() {
    let expected = vec!["a use case with no unit test"];
    let result = told(&[USE_CASE]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUseCaseWhenItsTestDoesNotNameIt() {
    let expected = vec!["a use case with no unit test"];
    let result = told(&[USE_CASE, (PATH, NOT_NAMING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenItsTestNamesIt() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[USE_CASE, (PATH, NAMING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheUnitsOfApplicationAreNoUseCases() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[PORT, MODULE]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheTestWhenItAssertsNothing() {
    let expected = vec!["`a` asserts nothing"];
    let result = told(&[("src/test/it/a.rs", IDLE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheTestAsserts() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[("src/test/it/a.rs", COMPARING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheTestShouldPanic() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[("src/test/it/a.rs", PANICKING)]);
    assert_eq!(result, expected);
}
