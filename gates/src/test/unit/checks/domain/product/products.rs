use super::{Staged, file};
use gate::checks::application::parser::Parser;
use gate::checks::domain::contents::Tracked;
use gate::checks::domain::product::folders;
use gate::checks::domain::product::{Facts, Products, units};
use gate::checks::domain::shared::{ReadError, unreadable};
use gate::checks::infrastructure::out::language::Rust;

/// More sources than a runner has cores, each with one more function.
fn sources() -> Vec<String> {
    let lengths = 1..=9;
    lengths.map(|length| "fn a() {}\n".repeat(length)).collect()
}

fn facts(text: &str) -> Result<Facts, ReadError> {
    Rust.facts(text)
}

fn refused(text: &str) -> Result<Facts, ReadError> {
    let long = text.lines().count();
    let read = (long != 2 && long != 8).then(|| facts(text));
    read.unwrap_or_else(|| Err(unreadable(long)))
}

fn found() -> Products {
    let texts = sources();
    let manifest = file(Staged {
        path: "Cargo.toml",
        text: "edition = \"2024\"\n",
    });
    let sources = texts.iter().enumerate().map(|(place, text)| {
        let path = format!("src/{place}.rs");
        file(Staged { path: &path, text })
    });
    let files: Vec<_> = std::iter::once(manifest).chain(sources).collect();
    units(&files).expect("units")
}

fn tokens(facts: &Facts) -> usize {
    facts.measured().tokens.len()
}

#[test]
fn shouldKeepTheFactsWithTheirUnitWhenThereAreMoreUnitsThanCores() {
    let expected: Vec<usize> = sources()
        .iter()
        .map(|text| tokens(&facts(text).expect("facts")))
        .collect();
    let result: Vec<usize> = found()
        .described(facts)
        .expect("described")
        .units
        .iter()
        .map(|unit| tokens(&unit.facts))
        .collect();
    assert_eq!(result, expected);
}

#[test]
fn shouldReportTheFirstUnreadSourceWhenSeveralFail() {
    let expected = Some("2".to_string());
    let result = found().described(refused).err().map(|error| error.message);
    assert_eq!(result, expected);
}

fn hidden(path: &str) -> Tracked {
    let text = "[ package ]\nname = \"held\"\n";
    file(Staged { path, text })
}

#[test]
fn shouldNameEveryProductWhenAManifestHidesItsPackage() {
    let expected = ["", "tool/"];
    let result = folders(
        &[
            "Cargo.toml",
            "tool/Cargo.toml",
            "src/main/Cargo.toml",
            "gates/fixtures/A.pass/Cargo.toml",
        ]
        .map(hidden),
    );
    assert_eq!(result, expected);
}
