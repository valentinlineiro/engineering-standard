mod contents;

mod history;
mod standard;

use gate::checks::application::check_documentation::CheckDocumentation;
use gate::checks::domain::snapshot::{Parts, Snapshot, Violation};
use gate::checks::infrastructure::out::persistence::GitRepository;
use gate::checks::infrastructure::out::persistence::markdown::{Source, parse};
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

const TEMPLATES: [(&str, &str); 5] = [
    (
        "README.md",
        include_str!("../../../../../../../../templates/README.md"),
    ),
    (
        "docs/development.md",
        include_str!("../../../../../../../../templates/development.md"),
    ),
    (
        "docs/product.md",
        include_str!("../../../../../../../../templates/product.md"),
    ),
    (
        "docs/roadmap.md",
        include_str!("../../../../../../../../templates/roadmap.md"),
    ),
    (
        "docs/decisions/0001-x.md",
        include_str!("../../../../../../../../templates/decision.md"),
    ),
];

fn filled(text: &str) -> String {
    let mut parts = text.split("{{fill:");
    let first = parts.next().unwrap_or_default().to_string();
    let rest = parts.map(|part| part.split_once("}}").map_or(part, |found| found.1));
    rest.fold(first, |done, after| done + "1" + after)
}

fn violations(fill: fn(&str) -> String) -> Vec<Violation> {
    let documents = TEMPLATES.map(|(path, text)| {
        parse(Source {
            path: path.to_string(),
            text: fill(text),
        })
    });
    let parts = Parts {
        documents: documents.to_vec(),
        paths: TEMPLATES.map(|template| template.0.to_string()).to_vec(),
        journeys: vec!["J-1 1".to_string()],
    };
    Snapshot::new(parts).check().violations
}

#[test]
fn shouldPassEveryRuleWhenTemplatesAreFilledIn() {
    let expected = Vec::new();
    let result = violations(filled);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTemplateTextWhenTemplatesAreUntouched() {
    let expected = TEMPLATES.map(|template| template.0.to_string()).to_vec();
    let result: Vec<String> = violations(str::to_string)
        .into_iter()
        .filter(|found| found.message == "template text")
        .map(|found| found.path)
        .collect();
    assert_eq!(result, expected);
}
