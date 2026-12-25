mod format;
mod layout;
mod placement;

use gate::checks::domain::contents::Tracked;
use gate::checks::domain::product::{Unit, units};
use gate::checks::domain::shared::Report;

pub const CODE: &str = "pub fn a() {}\n";
pub const TEST: &str = "#[test]\nfn shouldAWhenB() {}\n";

pub fn file(found: (&str, &str)) -> Tracked {
    Tracked {
        path: found.0.to_string(),
        blob: "0123".to_string(),
        bytes: found.1.as_bytes().to_vec(),
    }
}

/// The units of a product at the root that holds these files.
pub fn product(files: &[(&str, &str)]) -> Vec<Unit> {
    let manifest = file(("Cargo.toml", "edition = \"2024\"\n"));
    let others = files.iter().map(|found| file(*found));
    let tracked: Vec<Tracked> = std::iter::once(manifest).chain(others).collect();
    units(&tracked).expect("units")
}

pub fn paths(report: Report) -> Vec<String> {
    report
        .violations
        .into_iter()
        .map(|found| found.path)
        .collect()
}

fn found(files: &[(&str, &str)]) -> Option<Vec<String>> {
    let tracked: Vec<Tracked> = files.iter().map(|found| file(*found)).collect();
    let units = units(&tracked).ok()?;
    Some(units.into_iter().map(|unit| unit.name).collect())
}

#[test]
fn shouldNameUnitsFromTheDeepestRootWhenProductsNest() {
    let expected = Some(vec!["src/a.rs".to_string()]);
    let result = found(&[
        ("Cargo.toml", ""),
        ("in/Cargo.toml", ""),
        ("in/src/a.rs", CODE),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenSourceOfAnotherLanguageHasNoAdapter() {
    let expected = None;
    let result = found(&[("web/src/main.ts", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNoUnitWhenTheFileIsAFixture() {
    let expected = Some(Vec::new());
    let result = found(&[("gates/fixtures/a/src/b.ts", "")]);
    assert_eq!(result, expected);
}
