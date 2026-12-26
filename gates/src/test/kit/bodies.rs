//! What the tests of the body and path readers share.

use crate::checks::domain::product::product;
use gate::checks::application::parser::Parser;
use gate::checks::domain::product::{Wiring, bodies};
use gate::checks::infrastructure::out::language::Rust;

fn wiring(text: &str) -> Wiring {
    Rust.facts(text).expect("facts").declared.wiring
}

/// Whether each test with this body has the shape of a unit test.
pub fn body(text: &str) -> Vec<bool> {
    let found = wiring(&format!("#[test]\nfn shouldAWhenB() {{\n{text}\n}}\n"));
    found.tests.into_iter().map(|test| test.shaped).collect()
}

/// The same, of a body whose result has this value.
pub fn shaped(value: &str) -> Vec<bool> {
    body(&format!(
        "let expected = 1;\nlet result = {value};\nassert_eq!(result, expected);"
    ))
}

pub fn named_paths(text: &str) -> Vec<String> {
    wiring(text).reach.paths
}

pub fn io(text: &str) -> Option<usize> {
    wiring(text).reach.io
}

/// What UT-2 says of a unit at this path whose only test does nothing.
pub fn judged(path: &str) -> Vec<String> {
    let units = product(&[(path, "#[test]\nfn shouldAWhenB() {}\n")]);
    let found = bodies(&units).violations.into_iter();
    found.map(|violation| violation.message).collect()
}
