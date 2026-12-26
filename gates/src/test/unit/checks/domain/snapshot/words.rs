use crate::kit::{Line, Page, Repo, conformant, messages, violation};

fn notes(words: usize) -> Repo {
    let page = Page {
        path: "docs/notes.md",
        text: "word ".repeat(words),
    };
    conformant().with(page)
}

#[test]
fn shouldReportLengthWhenDocumentHas2001Words() {
    let expected = vec![violation(Line {
        rule: "DOC-9",
        path: "docs/notes.md",
        message: "2001 words, over 2000",
    })];
    let result = notes(2001).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenDocumentHas2000Words() {
    let expected = Vec::new();
    let result = notes(2000).violations();
    assert_eq!(result, expected);
}
