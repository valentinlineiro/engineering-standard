use crate::kit::{self, Line, Page, Repo, conformant, messages, violation};

fn roadmap(text: String) -> Repo {
    let page = Page {
        path: "docs/roadmap.md",
        text,
    };
    conformant().with(page)
}

#[test]
fn shouldReportGoalWhenItemNamesAnUnknownGoal() {
    let expected = vec![violation(Line {
        rule: "DOC-2",
        path: "docs/roadmap.md",
        message: "item without an existing goal: Do it. Goal G-9. Work item: #2.",
    })];
    let result = roadmap(kit::ROADMAP.replace("G-1", "G-9")).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportWorkItemWhenItIsNotOpened() {
    let expected = vec![violation(Line {
        rule: "DOC-2",
        path: "docs/roadmap.md",
        message: "item without a work item: Do it. Goal G-1. Work item: not opened.",
    })];
    let result = roadmap(kit::ROADMAP.replace("#2", "not opened")).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportItemWhenMarkerIsAStar() {
    let expected: Vec<&str> = vec!["item without an existing goal: Do it. Work item: #2."];
    let result =
        messages(roadmap(kit::ROADMAP.replace("1. Do it. Goal G-1.", "* Do it.")).violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenItemIsWrapped() {
    let expected: Vec<&str> = Vec::new();
    let result =
        messages(roadmap(kit::ROADMAP.replace(" Work item", "\n   Work item")).violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNoItemWhenRoadmapIsProse() {
    let expected: Vec<&str> = vec!["roadmap without items"];
    let result = messages(
        roadmap(kit::ROADMAP.replace("1. Do it. Goal G-1. Work item: #2.", "Soon.")).violations(),
    );
    assert_eq!(result, expected);
}

#[test]
fn shouldReportWorkItemWhenItIsOnlyAYear() {
    let expected: Vec<&str> = vec!["item without a work item: Do it. Goal G-1. Work item: 2027."];
    let result = messages(roadmap(kit::ROADMAP.replace("#2", "2027")).violations());
    assert_eq!(result, expected);
}
