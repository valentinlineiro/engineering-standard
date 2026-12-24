use crate::kit::{self, Page, Repo, violation};

fn roadmap(text: String) -> Repo {
    let page = Page {
        path: "docs/roadmap.md",
        text,
    };
    Repo::conformant().with(page)
}

#[test]
fn shouldReportGoalWhenItemNamesAnUnknownGoal() {
    let expected = vec![violation((
        "DOC-2",
        "docs/roadmap.md",
        "item without an existing goal: Do it. Goal G-9. Work item: #2.",
    ))];
    let result = roadmap(kit::ROADMAP.replace("G-1", "G-9")).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportWorkItemWhenItIsNotOpened() {
    let expected = vec![violation((
        "DOC-2",
        "docs/roadmap.md",
        "item without a work item: Do it. Goal G-1. Work item: not opened.",
    ))];
    let result = roadmap(kit::ROADMAP.replace("#2", "not opened")).violations();
    assert_eq!(result, expected);
}
