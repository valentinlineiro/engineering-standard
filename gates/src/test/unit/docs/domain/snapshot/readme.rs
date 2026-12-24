use crate::kit::{self, Page, Repo, violation};

fn readme(text: String) -> Repo {
    let page = Page {
        path: "README.md",
        text,
    };
    Repo::conformant().with(page)
}

#[test]
fn shouldReportNothingWhenRepositoryConforms() {
    let expected = Vec::new();
    let result = Repo::conformant().violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMissingSectionWhenContributingIsAbsent() {
    let expected = vec![violation((
        "DOC-1",
        "README.md",
        "missing section Contributing",
    ))];
    let result = readme(kit::README.replace("## Contributing", "## Helping")).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLongDescriptionWhenItReaches120Characters() {
    let expected = vec![violation((
        "DOC-1",
        "README.md",
        "short description of 120 characters or more",
    ))];
    let result = readme(kit::README.replace("Does things.", &"a".repeat(120))).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportOwnerWhenLicenseHasOnlyAnIdentifier() {
    let expected = vec![violation((
        "DOC-1",
        "README.md",
        "License lacks an identifier or an owner",
    ))];
    let result = readme(kit::README.replace("MIT © Ada", "MIT")).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportOrderWhenLicenseIsNotLast() {
    let expected = vec![violation(("DOC-1", "README.md", "License is not last"))];
    let result = readme(format!("{}\n## Extra\n\nText.\n", kit::README)).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldRequireInstallAndUsageWhenRepositoryHasCode() {
    let expected = vec![
        violation(("DOC-1", "README.md", "missing section Install")),
        violation(("DOC-1", "README.md", "missing section Usage")),
    ];
    let result = Repo::conformant().with_path("app/src/main.rs").violations();
    assert_eq!(result, expected);
}

fn long_readme() -> String {
    let long = "Does things.\n\n## Background\n\n".to_string() + &"line\n".repeat(100);
    kit::README.replace("Does things.\n", &long)
}

#[test]
fn shouldRequireTableOfContentsWhenReadmeReaches100Lines() {
    let expected = vec![violation((
        "DOC-1",
        "README.md",
        "missing table of contents",
    ))];
    let result = readme(long_readme()).violations();
    assert_eq!(result, expected);
}
