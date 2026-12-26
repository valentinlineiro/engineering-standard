use crate::kit::{Line, Page, Repo, conformant, messages, violation};

fn linking(target: &str) -> Repo {
    let page = Page {
        path: "docs/notes.md",
        text: format!("# Notes\n\n[see]({target})\n"),
    };
    conformant().with(page)
}

#[test]
fn shouldReportLinkWhenTargetIsAbsent() {
    let expected = vec![violation(Line {
        rule: "DOC-3",
        path: "docs/notes.md",
        message: "broken link gone.md",
    })];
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
    conformant().with(page)
}

#[test]
fn shouldReportNothingWhenBrokenLinkIsInAnAcceptedRecord() {
    let expected = Vec::new();
    let result = accepted_record().violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLinkWhenItIsHtml() {
    let expected: Vec<&str> = vec!["broken link gone.md"];
    let result = messages(linking_text("<a href=\"gone.md\">x</a>").violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLinkWhenNameHasAColon() {
    let expected: Vec<&str> = vec!["broken link ./gone:x.md"];
    let result = messages(linking("./gone:x.md").violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTargetIsEncodedOrHasAQuery() {
    let expected: Vec<&str> = Vec::new();
    let result = messages(linking("../%52EADME.md?plain=1").violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTargetIsProtocolRelative() {
    let expected: Vec<&str> = Vec::new();
    let result = messages(linking("//example.com/x").violations());
    assert_eq!(result, expected);
}

fn linking_text(body: &str) -> Repo {
    let page = Page {
        path: "docs/notes.md",
        text: format!("# Notes\n\n{body}\n"),
    };
    conformant().with(page)
}

#[test]
fn shouldReportLinkWhenDecisionFileIsNotARecord() {
    let expected: Vec<&str> = vec!["broken link gone.md"];
    let result = messages(guide().violations());
    assert_eq!(result, expected);
}

fn guide() -> Repo {
    let page = Page {
        path: "docs/decisions/guide.md",
        text: "---\nstatus: accepted\n---\n[x](gone.md)\n".to_string(),
    };
    conformant().with(page)
}
