use crate::kit::{self, Line, Page, Repo, conformant, messages, violation};

fn readme(text: String) -> Repo {
    let page = Page {
        path: "README.md",
        text,
    };
    conformant().with(page)
}

#[test]
fn shouldReportNothingWhenRepositoryConforms() {
    let expected = Vec::new();
    let result = conformant().violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMissingSectionWhenContributingIsAbsent() {
    let expected = vec![violation(Line {
        rule: "DOC-1",
        path: "README.md",
        message: "missing section Contributing",
    })];
    let result = readme(kit::README.replace("## Contributing", "## Helping")).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLongDescriptionWhenItReaches120Characters() {
    let expected = vec![violation(Line {
        rule: "DOC-1",
        path: "README.md",
        message: "short description of 120 characters or more",
    })];
    let result = readme(kit::README.replace("Does things.", &"a".repeat(120))).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportOwnerWhenLicenseHasOnlyAnIdentifier() {
    let expected = vec![violation(Line {
        rule: "DOC-1",
        path: "README.md",
        message: "License lacks an identifier or an owner",
    })];
    let result = readme(kit::README.replace("MIT © Ada", "MIT")).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportOrderWhenLicenseIsNotLast() {
    let expected = vec![violation(Line {
        rule: "DOC-1",
        path: "README.md",
        message: "License is not last",
    })];
    let result = readme(format!("{}\n## Extra\n\nText.\n", kit::README)).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldRequireInstallAndUsageWhenRepositoryHasCode() {
    let expected = vec![
        violation(Line {
            rule: "DOC-1",
            path: "README.md",
            message: "missing section Install",
        }),
        violation(Line {
            rule: "DOC-1",
            path: "README.md",
            message: "missing section Usage",
        }),
    ];
    let result = conformant().with_path("app/src/main.rs").violations();
    assert_eq!(result, expected);
}

fn long_readme() -> String {
    let long = "Does things.\n\n## Background\n\n".to_string() + &"line\n".repeat(100);
    kit::README.replace("Does things.\n", &long)
}

#[test]
fn shouldRequireTableOfContentsWhenReadmeReaches100Lines() {
    let expected = vec![violation(Line {
        rule: "DOC-1",
        path: "README.md",
        message: "missing table of contents",
    })];
    let result = readme(long_readme()).violations();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportSectionWhenContributingIsLevelThree() {
    let expected: Vec<&str> = vec!["missing section Contributing"];
    let result =
        messages(readme(kit::README.replace("## Contributing", "### Contributing")).violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportOrderWhenAnAppendixFollowsLicense() {
    let expected: Vec<&str> = vec!["License is not last"];
    let result = messages(readme(format!("{}\n# Appendix\n", kit::README)).violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportDescriptionWhenItIsAComment() {
    let expected: Vec<&str> = vec!["missing short description"];
    let result =
        messages(readme(kit::README.replace("Does things.", "<!-- later -->")).violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTitleWhenTextComesFirst() {
    let expected: Vec<&str> = vec!["missing title"];
    let result = messages(readme(format!("Hello.\n\n{}", kit::README)).violations());
    assert_eq!(result, expected);
}

#[test]
fn shouldReportLicenseFileWhenItIsNotTracked() {
    let expected: Vec<&str> = vec!["License lacks an identifier or an owner"];
    let result =
        messages(readme(kit::README.replace("MIT", "SEE LICENSE IN nothing")).violations());
    assert_eq!(result, expected);
}
