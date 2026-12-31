mod agents;
mod contents;
mod declarations;

mod history;
mod sizes;
mod standard;

use crate::scratch::history;
use gate::checks::domain::snapshot::{Parts, Snapshot, Violation};
use gate::checks::infrastructure::out::persistence::markdown::{Source, parse};
use std::path::Path;
use std::process::Command;

const TEMPLATES: [(&str, &str); 6] = [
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
    (
        "SECURITY.md",
        include_str!("../../../../../../../../templates/security.md"),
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

fn answered(root: &Path) -> Option<i32> {
    let mut gate = Command::new(env!("CARGO_BIN_EXE_gate"));
    gate.current_dir(root).args(["change", "--base", "base"]);
    gate.output().expect("the gate runs").status.code()
}

/// A forge hook judges a change in a repository without a work tree.
#[test]
fn shouldAnswerAsTheWorkTreeDoesWhenTheRepositoryIsBare() {
    let root = history("CTL-1.pass");
    let bare = root.with_extension("bare");
    let mut clone = Command::new("git");
    clone.args(["clone", "-q", "--bare"]).arg(&root).arg(&bare);
    assert!(clone.status().expect("git runs").success());
    let expected = answered(&root);
    let result = answered(&bare);
    assert_eq!(result, expected);
}
