use crate::kit::{Page, Repo, violation};

fn linking(target: &str) -> Repo {
    let page = Page {
        path: "docs/notes.md",
        text: format!("# Notes\n\n[see]({target})\n"),
    };
    Repo::conformant().with(page)
}

#[test]
fn shouldReportLinkWhenTargetIsAbsent() {
    let expected = vec![violation(("DOC-3", "docs/notes.md", "broken link gone.md"))];
    let result = linking("gone.md").violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTargetIsAParentPathWithAnchor() {
    let expected = Vec::new();
    let result = linking("../README.md#license").violations();
    assert_eq!(result, expected);
}

fn accepted_record() -> Repo {
    let page = Page {
        path: "docs/decisions/0001-x.md",
        text: "---\nstatus: accepted\ndate: 2026-01-01\n---\n# X\n\n## Context and Problem Statement\n\n[old](gone.md)\n\n## Considered Options\n\nA.\n\n## Decision Outcome\n\nA.\n".to_string(),
    };
    Repo::conformant().with(page)
}

#[test]
fn shouldReportNothingWhenBrokenLinkIsInAnAcceptedRecord() {
    let expected = Vec::new();
    let result = accepted_record().violations();
    assert_eq!(result, expected);
}
