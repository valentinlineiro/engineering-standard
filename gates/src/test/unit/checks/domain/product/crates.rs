use super::{Staged, file};
use crate::kit::messages;
use gate::checks::application::parser::Parser;
use gate::checks::domain::product::{architecture, units};
use gate::checks::infrastructure::out::language::Rust;

const DOMAIN: &str = "src/main/a/domain/order/order.rs";
const INBOUND: &str = "src/main/a/infrastructure/in/web/serve.rs";
const SHADOWING: &str = "mod percent_encoding;\nuse percent_encoding::go;\n";
const COMMENTED: &str =
    "[package]\nname = \"sample\"\n\n[ dependencies ] # used\n\"percent-encoding\" = \"2\"\n";
const TARGETED: &str = "[package]\nname = \"sample\"\n\n[target.'cfg(unix)'.dependencies.percent-encoding] # used\nversion = \"2\"\n";
const MEMBER: (&str, &str) = ("other/Cargo.toml", "[package]\nname = \"other\"\n");
const DEPENDING: &str =
    "[package]\nname = \"sample\"\n\n[dependencies]\nother = { path = \"other\" }\n";
const FOREIGN: &str = "use other::a::infrastructure::out::db::Db;\n";
const DERIVED: &str = "#[derive(percent_encoding::Thing)]\nstruct Order;\n";
const EXTERNAL: &str = "use percent_encoding::percent_decode_str;\n";
const MANIFEST: &str = "[package]\nname = \"sample\"\nedition = \"2024\"\n\n[dependencies]\npercent-encoding = \"2\"\n";

fn told(files: &[(&str, &str)]) -> Vec<String> {
    let own = files.iter().any(|(path, _)| *path == "Cargo.toml");
    let manifest = (!own).then_some(("Cargo.toml", MANIFEST));
    let tracked: Vec<_> = manifest
        .iter()
        .chain(files)
        .map(|&(path, text)| file(Staged { path, text }))
        .collect();
    let found = units(&tracked).expect("units");
    let found = found.described(|text| Rust.facts(text)).expect("facts");
    messages(architecture(&found).violations)
}

#[test]
fn shouldReportTheCrateWhenTheLayerDoesNotListIt() {
    let expected = vec!["domain does not list the crate `percent_encoding`"];
    let result = told(&[
        (DOMAIN, EXTERNAL),
        ("dependencies", "application percent_encoding\n"),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheLayerListsTheCrate() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[
        (DOMAIN, EXTERNAL),
        ("dependencies", "domain percent_encoding\n"),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenALocalModuleHidesACrate() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(DOMAIN, SHADOWING)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCrateWhenItsTableIsCommented() {
    let expected = vec!["domain does not list the crate `percent_encoding`"];
    let result = told(&[("Cargo.toml", COMMENTED), (DOMAIN, EXTERNAL)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCrateWhenItIsOfOneTarget() {
    let expected = vec!["domain does not list the crate `percent_encoding`"];
    let result = told(&[("Cargo.toml", TARGETED), (DOMAIN, EXTERNAL)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheInboundSideWhenItReachesAnotherCrateOfTheWorkspace() {
    let expected = vec!["in/ may not depend on `crate::a::infrastructure::out::db::Db`"];
    let result = told(&[("Cargo.toml", DEPENDING), MEMBER, (INBOUND, FOREIGN)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheListWritesTheCrateWithAHyphen() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[
        (DOMAIN, EXTERNAL),
        ("dependencies", "domain percent-encoding \n"),
    ]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheCrateWhenADeriveNamesIt() {
    let expected = vec!["domain does not list the crate `percent_encoding`"];
    let result = told(&[(DOMAIN, DERIVED)]);
    assert_eq!(result, expected);
}
