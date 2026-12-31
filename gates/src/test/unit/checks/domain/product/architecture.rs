use super::{Staged, file};
use crate::kit::messages;
use gate::checks::application::parser::Parser;
use gate::checks::domain::product::{architecture, units};
use gate::checks::infrastructure::out::language::Rust;

const DOMAIN: &str = "src/main/a/domain/order/order.rs";
const APPLICATION: &str = "src/main/a/application/pay.rs";
const INBOUND: &str = "src/main/a/infrastructure/in/web/serve.rs";
const OUTBOUND: &str = "src/main/a/infrastructure/out/db/db.rs";
const WIRING: &str = "src/main/composition/a/wire.rs";
const MAIN: &str = "src/main/main.rs";
const UPWARD: &str = "use crate::a::application::pay::Pay;\n";
const OUTWARD: &str = "use crate::a::infrastructure::out::db::Db;\n";
const INWARD: &str = "use crate::a::domain::order::Order;\n";
const ACROSS: &str = "use crate::a::infrastructure::r#in::web::Web;\n";
const BORROWED: &str = "#[path = \"../test/kit/mod.rs\"]\nmod kit;\n";
const LIBRARY: &str = "use sample::a::domain::order::Order;\n";
const WIRED: &str = "use crate::composition::a::wire;\n";
const FAKE: &str = "use crate::a::infrastructure::out::db::fakes::Fake;\n";
const CLOCKED: &str = "use std::time::SystemTime;\n";
const FILED: &str = "use std::fs::read;\n";
const EXTERNAL: &str = "use percent_encoding::percent_decode_str;\n";
const MANIFEST: &str = "[package]\nname = \"sample\"\nedition = \"2024\"\n\n[dependencies]\npercent-encoding = \"2\"\n";

fn told(files: &[(&str, &str)]) -> Vec<String> {
    let manifest = [("Cargo.toml", MANIFEST)];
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
fn shouldReportTheDomainWhenItDependsOnTheApplication() {
    let expected = vec!["domain may not depend on `crate::a::application::pay::Pay`"];
    let result = told(&[(DOMAIN, UPWARD)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheApplicationWhenItDependsOnInfrastructure() {
    let expected = vec!["application may not depend on `crate::a::infrastructure::out::db::Db`"];
    let result = told(&[(APPLICATION, OUTWARD)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenTheApplicationDependsOnTheDomain() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(APPLICATION, INWARD)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheOutboundSideWhenItDependsOnTheInbound() {
    let expected = vec!["out/ may not depend on `crate::a::infrastructure::in::web::Web`"];
    let result = told(&[(OUTBOUND, ACROSS)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheInboundSideWhenItDependsOnTheOutbound() {
    let expected = vec!["in/ may not depend on `crate::a::infrastructure::out::db::Db`"];
    let result = told(&[(INBOUND, OUTWARD)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheApplicationWhenItDependsOnTheWiring() {
    let expected = vec!["application may not depend on `crate::composition::a::wire`"];
    let result = told(&[(APPLICATION, WIRED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheWiringWhenItDependsOnAFake() {
    let expected =
        vec!["composition may not depend on `crate::a::infrastructure::out::db::fakes::Fake`"];
    let result = told(&[(WIRING, FAKE)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMainWhenItDependsOnMoreThanTheWiring() {
    let expected = vec!["main may not depend on `crate::a::domain::order::Order`"];
    let result = told(&[(MAIN, INWARD)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportNothingWhenMainDependsOnTheWiring() {
    let expected: Vec<String> = Vec::new();
    let result = told(&[(MAIN, WIRED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheDomainWhenItReadsTheTime() {
    let expected = vec!["domain may not depend on `std::time::SystemTime`"];
    let result = told(&[(DOMAIN, CLOCKED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheDomainWhenItDoesInputOrOutput() {
    let expected = vec!["domain may not do input or output"];
    let result = told(&[(DOMAIN, FILED)]);
    assert_eq!(result, expected);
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
fn shouldReportProductionWhenItTakesCodeFromTheTests() {
    let expected = vec!["production may not depend on src/test/"];
    let result = told(&[(MAIN, BORROWED)]);
    assert_eq!(result, expected);
}

#[test]
fn shouldReportMainWhenItDependsByTheNameOfItsLibrary() {
    let expected = vec!["main may not depend on `crate::a::domain::order::Order`"];
    let result = told(&[(MAIN, LIBRARY)]);
    assert_eq!(result, expected);
}
