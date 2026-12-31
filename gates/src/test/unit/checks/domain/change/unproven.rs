use crate::kit::messages;
use gate::checks::domain::change::{Change, Parts, Records};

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
