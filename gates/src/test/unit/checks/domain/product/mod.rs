mod adapters;
mod architecture;
mod assembly;
mod bans;
mod body;
mod boundaries;
mod branching;
mod coded;
mod comments;
mod complexity;
mod contracts;
mod crates;
mod cycles;
mod delivery;
mod doubles;
mod duplication;
mod encoding;
mod format;
mod isolation;
mod layout;
mod marks;
mod naming;
mod parameters;
mod placement;
mod products;
mod raising;
mod reach;
mod resolution;
mod shapes;
mod swallowing;
mod tested;
mod titles;
mod unrun;
mod use_cases;
mod wiring;

use crate::kit::told::told;
use gate::checks::application::parser::Parser;
use gate::checks::domain::contents::Tracked;
use gate::checks::domain::product::{Unit, units};
use gate::checks::domain::shared::Report;
use gate::checks::infrastructure::out::language::Rust;

pub const CODE: &str = "pub fn a() {}\n";
pub const TEST: &str = "#[test]\nfn shouldAWhenB() {}\n";

pub struct Staged<'held> {
    pub path: &'held str,
    pub text: &'held str,
}

pub fn file(found: Staged<'_>) -> Tracked {
    Tracked {
        path: found.path.to_string(),
        blob: "0123".to_string(),
        link: false,
        bytes: found.text.as_bytes().to_vec(),
    }
}

/// The units of a product at the root that holds these files.
pub fn product(files: &[(&str, &str)]) -> Vec<Unit> {
    let manifest = file(Staged {
        path: "Cargo.toml",
        text: "edition = \"2024\"\n",
    });
    let others = files
        .iter()
        .map(|&(path, text)| file(Staged { path, text }));
    let tracked: Vec<Tracked> = std::iter::once(manifest).chain(others).collect();
    let found = units(&tracked).expect("units").units.into_iter();
    let language = Rust;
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

fn found(files: &[(&str, &str)]) -> Result<Vec<String>, String> {
    let tracked: Vec<Tracked> = files
        .iter()
        .map(|&(path, text)| file(Staged { path, text }))
        .collect();
    let found = told(units(&tracked));
    found.map(|found| {
        let units = found.units.iter();
        units.map(|unit| unit.name().to_string()).collect()
    })
}

#[test]
fn shouldNameUnitsFromTheDeepestRootWhenProductsNest() {
    let expected = Ok(vec!["src/a.rs".to_string()]);
    let result = found(&[
        ("Cargo.toml", ""),
        ("in/Cargo.toml", ""),
        ("in/src/a.rs", CODE),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenSourceOfAnotherLanguageHasNoAdapter() {
    let expected = Err("web/src/main.ts: no adapter for its language".to_string());
    let result = found(&[("web/src/main.ts", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNoUnitWhenTheFileIsAFixture() {
    let expected = Ok(Vec::new());
    let result = found(&[("gates/fixtures/a/src/b.ts", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenAFileUnderSrcIsOfNoKnownKind() {
    let expected = Err("src/main/run.sh: no adapter for its language".to_string());
    let result = found(&[("src/main/run.sh", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldNotAssessWhenCodeOfAnotherLanguageIsAnywhere() {
    let expected = Err("tools/test_a.PY: no adapter for its language".to_string());
    let result = found(&[("tools/test_a.PY", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldFindNoUnitWhenTheFileIsDataOrBelongsToThePlatform() {
    let expected = Ok(Vec::new());
    let result = found(&[("src/main/catalogs/en.ftl", ""), (".github/probe.sh", "")]);
    assert_eq!(result, expected);
}

#[test]
fn shouldKeepTheOuterRootWhenAManifestSitsUnderSrc() {
    let expected = Ok(vec!["src/main/a/mod.rs".to_string()]);
    let result = found(&[
        ("Cargo.toml", ""),
        ("src/main/a/Cargo.toml", ""),
        ("src/main/a/mod.rs", CODE),
    ]);
    assert_eq!(result, expected);
}

fn workspace() -> [Tracked; 3] {
    [
        file(Staged {
            path: "Cargo.toml",
            text: "[workspace.package]\nedition = '2021'\n",
        }),
        file(Staged {
            path: "p/Cargo.toml",
            text: "[package]\nedition.workspace = true\n",
        }),
        file(Staged {
            path: "p/src/main/main.rs",
            text: CODE,
        }),
    ]
}

#[test]
fn shouldInheritTheEditionWhenTheWorkspaceNamesIt() {
    let expected = Some("2021".to_string());
    let result = units(&workspace())
        .expect("units")
        .units
        .into_iter()
        .next()
        .and_then(|unit| unit.source.edition);
    assert_eq!(result, expected);
}
