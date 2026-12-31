mod agents;
mod contents;
mod declarations;

mod history;
mod sizes;
mod standard;

use gate::checks::domain::snapshot::{Parts, Snapshot, Violation};
use gate::checks::infrastructure::out::persistence::markdown::{Source, parse};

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
