use crate::kit::messages;
use gate::checks::domain::change::{Change, Parts, Records, Size};

const UNTOLD: &str = "changes with no test of its product";

fn changing(paths: &[&str]) -> Change {
    Change::new(Parts {
        paths: paths.iter().map(ToString::to_string).collect(),
        records: Records::default(),
        control: Vec::new(),
        sizes: Vec::new(),
    })
}

fn told(paths: &[&str]) -> Vec<String> {
    messages(changing(paths).check().violations)
}

struct Removed<'held> {
    changed: &'held [&'held str],
    gone: &'held [&'held str],
}

fn removing(asked: Removed<'_>) -> Vec<String> {
    let Removed { changed, gone } = asked;
    let paths = changed.iter().chain(gone).map(ToString::to_string);
    let sizes = gone.iter().map(|path| Size {
        path: path.to_string(),
        lines: 1,
        added: false,
        deleted: true,
    });
    let change = Change::new(Parts {
        paths: paths.collect(),
        records: Records::default(),
        control: Vec::new(),
        sizes: sizes.collect(),
    });
    messages(change.check().violations)
}

#[test]
fn shouldReportTheChangeWhenDomainChangesAlone() {
    let expected = vec![UNTOLD];
    let result = told(&["src/main/a/domain/a.rs"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheChangeWhenApplicationChangesWithADoubleOnly() {
    let expected = vec![UNTOLD];
    let result = told(&["src/main/a/application/a.rs", "src/test/doubles/a.rs"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheChangeWhenTheTestIsOfAnotherProduct() {
    let expected = vec![UNTOLD];
    let result = told(&["gates/src/main/a/domain/a.rs", "src/test/unit/a.rs"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenATestOfTheProductChanges() {
    let expected: Vec<String> = Vec::new();
    let result = told(&["gates/src/main/a/domain/a.rs", "gates/src/test/it/a.rs"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenInfrastructureChangesAlone() {
    let expected: Vec<String> = Vec::new();
    let result = told(&["src/main/a/infrastructure/out/domain.rs"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenAFixtureHoldsTheProduction() {
    let expected: Vec<String> = Vec::new();
    let result = told(&["gates/fixtures/a/src/main/a/domain/a.rs"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheChangeWhenItsOnlyTestIsDeleted() {
    let expected = vec![UNTOLD];
    let result = removing(Removed {
        changed: &["src/main/a/domain/a.rs"],
        gone: &["src/test/unit/a.rs"],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenProductionAndItsTestAreDeleted() {
    let expected: Vec<String> = Vec::new();
    let result = removing(Removed {
        changed: &[],
        gone: &["src/main/a/domain/a.rs", "src/test/unit/a.rs"],
    });
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheChangeWhenTheFileUnderTestIsNoSource() {
    let expected = vec![UNTOLD];
    let result = told(&["src/main/a/domain/a.rs", "src/test/unit/notes.txt"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenADocumentChangesInALayer() {
    let expected: Vec<String> = Vec::new();
    let result = told(&["src/main/a/domain/README.md"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenDomainIsAFolderOfInfrastructure() {
    let expected: Vec<String> = Vec::new();
    let result = told(&["src/main/a/infrastructure/out/domain/x.rs"]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheChangeWhenAFolderEndsInTheSourceMarker() {
    let expected = vec![UNTOLD];
    let result = told(&["mysrc/main/p/src/main/a/domain/a.rs"]);
    assert_eq!(result, expected);
}
