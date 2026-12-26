use crate::kit::{self, Line, Page, Repo, conformant, messages, violation};

const RECORD: &str = "docs/decisions/0001-x.md";

#[test]
fn shouldReportDocumentWhenRoadmapIsAbsent() {
    let expected = vec![violation(Line {
        rule: "DOC-2",
        path: "docs/roadmap.md",
        message: "missing document",
    })];
    let result = conformant().without("docs/roadmap.md").violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEmptySectionWhenHeadingHasNoText() {
    let expected = vec![violation(Line {
        rule: "DOC-2",
        path: "docs/development.md",
        message: "empty section Deployment View",
    })];
    let result = without_deployment().violations();
    assert_eq!(result, expected);
}

fn without_deployment() -> Repo {
    let page = Page {
        path: "docs/development.md",
        text: kit::DEVELOPMENT.replace("B.\n", ""),
    };
    conformant().with(page)
}

fn bare_record() -> Repo {
    let page = Page {
        path: RECORD,
        text: "# X\n".to_string(),
    };
    conformant().with(page)
}

#[test]
fn shouldReportMissingPartsWhenRecordHasOnlyATitle() {
    let expected = vec![
        violation(Line {
            rule: "DOC-2",
            path: RECORD,
            message: "missing heading Context and Problem Statement",
        }),
        violation(Line {
            rule: "DOC-2",
            path: RECORD,
            message: "missing heading Considered Options",
        }),
        violation(Line {
            rule: "DOC-2",
            path: RECORD,
            message: "missing heading Decision Outcome",
        }),
        violation(Line {
            rule: "DOC-2",
            path: RECORD,
            message: "record without status",
        }),
    ];
    let result = bare_record().violations();
    assert_eq!(result, expected);
}

fn development(text: String) -> Repo {
    let page = Page {
        path: "docs/development.md",
        text,
    };
    conformant().with(page)
}

#[test]
fn shouldReportEmptySectionWhenItHoldsOnlyAComment() {
    let expected: Vec<&str> = vec!["empty section Deployment View"];
    let result =
        messages(development(kit::DEVELOPMENT.replace("B.", "<!-- later -->")).violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEmptySectionWhenItHoldsOnlyASubheading() {
    let expected: Vec<&str> = vec!["empty section Deployment View"];
    let result = messages(development(kit::DEVELOPMENT.replace("B.", "### Later")).violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportHeadingWhenItIsQuoted() {
    let expected: Vec<&str> = vec!["missing heading Deployment View"];
    let result = messages(
        development(kit::DEVELOPMENT.replace("## Deployment View", "> ## Deployment View"))
            .violations(),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTemplateTextWhenAPlaceholderRemains() {
    let expected = vec![violation(Line {
        rule: "DOC-2",
        path: "docs/development.md",
        message: "template text",
    })];
    let result = development(kit::DEVELOPMENT.replace("B.", "{{fill: where}}")).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTemplateTextWhenReadmeKeepsAPlaceholder() {
    let expected = vec![violation(Line {
        rule: "DOC-2",
        path: "README.md",
        message: "template text",
    })];
    let result = readme_with_placeholder().violations();
    assert_eq!(result, expected);
}

fn readme_with_placeholder() -> Repo {
    let page = Page {
        path: "README.md",
        text: kit::README.replace("Ask", "{{fill: where}} Ask"),
    };
    conformant().with(page)
}

#[test]
fn shouldReportNothingWhenPlaceholderIsQuotedAsCode() {
    let expected = Vec::new();
    let result =
        development(kit::DEVELOPMENT.replace("B.", "Blanks are `{{fill: ...}}`.")).violations();
    assert_eq!(result, expected);
}
