use super::product;
use crate::kit::messages;
use gate::checks::domain::product::tested;

const USE_CASE: (&str, &str) = ("src/main/a/application/run.rs", "pub struct Run;\n");
const PORT: (&str, &str) = ("src/main/a/application/port.rs", "pub trait Port {}\n");
const ENTRY: (&str, &str) = (
    "src/main/a/application/pay/mod.rs",
    "pub struct Pay;\npub fn pay() {}\n",
);
const HIDING: (&str, &str) = (
    "src/main/a/application/run.rs",
    "pub struct Run;\nfn other() {}\n",
);
const NAMING_HIDDEN: &str = "#[test]\nfn a() {\n    assert!(other());\n}\n";
const WRAPPED: &str = "#[test]\nfn a() {\n    within!({ assert_eq!(1, 1); });\n}\n";
const PROPERTY: &str = "#[test]\nfn a() {\n    prop_assert!(run());\n}\n";
const CASED: &str = "#[test_case(1 => 2)]\nfn a(x: u8) -> u8 {\n    run(x)\n}\n";
const MENTIONING: &str = "#[test]\n#[doc = \"should_panic\"]\nfn a() {\n    run();\n}\n";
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

#[test]
fn shouldReportNothingWhenAnotherMacroHoldsTheAssertion() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[("src/test/it/a.rs", WRAPPED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAPropertyIsAsserted() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[("src/test/it/a.rs", PROPERTY)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenACaseStatesItsResult() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[("src/test/it/a.rs", CASED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheTestWhenAnAttributeOnlyMentionsAPanic() {
    let expected = vec!["`a` asserts nothing"];
    let result = told(&[("src/test/it/a.rs", MENTIONING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheUseCaseWhenItsTestNamesAPrivateItem() {
    let expected = vec!["a use case with no unit test"];
    let result = told(&[HIDING, (PATH, NAMING_HIDDEN)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheModuleEntryWhenItHoldsAUseCase() {
    let expected = vec!["a use case with no unit test"];
    let result = told(&[ENTRY]);
    assert_eq!(result, expected);
}
