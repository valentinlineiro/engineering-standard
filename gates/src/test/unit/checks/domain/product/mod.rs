mod format;
mod layout;
mod marks;
mod naming;
mod placement;
mod shapes;
mod titles;

use gate::checks::application::language::Language;
use gate::checks::domain::contents::Tracked;
use gate::checks::domain::product::{Unit, units};
use gate::checks::domain::shared::Report;
use gate::checks::infrastructure::out::language::Rust;

pub const CODE: &str = "pub fn a() {}\n";
pub const TEST: &str = "#[test]\nfn shouldAWhenB() {}\n";

pub fn file(found: (&str, &str)) -> Tracked {
    Tracked {
        path: found.0.to_string(),
        blob: "0123".to_string(),
        link: false,
        bytes: found.1.as_bytes().to_vec(),
    }
}

/// The units of a product at the root that holds these files.
pub fn product(files: &[(&str, &str)]) -> Vec<Unit> {
    let manifest = file(("Cargo.toml", "edition = \"2024\"\n"));
    let others = files.iter().map(|found| file(*found));
    let tracked: Vec<Tracked> = std::iter::once(manifest).chain(others).collect();
    let found = units(&tracked).expect("units").units.into_iter();
    let language = Rust::new(std::path::PathBuf::new());
    let read = found.map(|unit| {
        let facts = language.facts(&unit.source.text).expect("facts");
        Unit { facts, ..unit }
    });
    read.collect()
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
    Some(
        units
            .units
            .iter()
            .map(|unit| unit.name().to_string())
            .collect(),
    )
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

#[test]
fn shouldNotAssessWhenAFileUnderSrcIsOfNoKnownKind() {
    let expected = None;
    let result = found(&[("src/main/run.sh", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenCodeOfAnotherLanguageIsAnywhere() {
    let expected = None;
    let result = found(&[("tools/test_a.PY", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNoUnitWhenTheFileIsDataOrBelongsToThePlatform() {
    let expected = Some(Vec::new());
    let result = found(&[("src/main/catalogs/en.ftl", ""), (".github/probe.sh", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepTheOuterRootWhenAManifestSitsUnderSrc() {
    let expected = Some(vec!["src/main/a/mod.rs".to_string()]);
    let result = found(&[
        ("Cargo.toml", ""),
        ("src/main/a/Cargo.toml", ""),
        ("src/main/a/mod.rs", CODE),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldInheritTheEditionWhenTheWorkspaceNamesIt() {
    let expected = Some("2021".to_string());
    let tracked = [
        file(("Cargo.toml", "[workspace.package]\nedition = '2021'\n")),
        file(("p/Cargo.toml", "[package]\nedition.workspace = true\n")),
        file(("p/src/main/main.rs", CODE)),
    ];
    let mut found = units(&tracked).expect("units").units;
    let result = found.remove(0).source.edition;
    assert_eq!(result, expected);
}
