use crate::kit::{self, Page, Repo, violation};

const RECORD: &str = "docs/decisions/0001-x.md";

#[test]
fn shouldReportDocumentWhenRoadmapIsAbsent() {
    let expected = vec![violation(("DOC-2", "docs/roadmap.md", "missing document"))];
    let result = Repo::conformant().without("docs/roadmap.md").violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportEmptySectionWhenHeadingHasNoText() {
    let expected = vec![violation((
        "DOC-2",
        "docs/development.md",
        "empty section Deployment View",
    ))];
    let result = without_deployment().violations();
    assert_eq!(result, expected);
}

fn without_deployment() -> Repo {
    let page = Page {
        path: "docs/development.md",
        text: kit::DEVELOPMENT.replace("B.\n", ""),
    };
    Repo::conformant().with(page)
}

fn bare_record() -> Repo {
    let page = Page {
        path: RECORD,
        text: "# X\n".to_string(),
    };
    Repo::conformant().with(page)
}

#[test]
fn shouldReportMissingPartsWhenRecordHasOnlyATitle() {
    let expected = vec![
        violation((
            "DOC-2",
            RECORD,
            "missing heading Context and Problem Statement",
        )),
        violation(("DOC-2", RECORD, "missing heading Considered Options")),
        violation(("DOC-2", RECORD, "missing heading Decision Outcome")),
        violation(("DOC-2", RECORD, "record without status")),
    ];
    let result = bare_record().violations();
    assert_eq!(result, expected);
}
