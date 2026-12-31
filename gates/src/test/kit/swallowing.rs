//! What the tests of ERR-3 share.

use crate::checks::domain::product::product;
use crate::kit::banned::{DOMAIN, Written};
use gate::checks::domain::product::swallowing;

/// The rule of each fault of a unit at this path with this text.
pub fn faults(found: Written<'_>) -> Vec<&'static str> {
    let report = swallowing(&product(&[(found.path, found.text)]));
    report
        .violations
        .into_iter()
        .map(|found| found.rule)
        .collect()
}

/// The faults of a domain unit with this text.
pub fn judged(text: &str) -> Vec<&'static str> {
    faults(Written { path: DOMAIN, text })
}

/// An adapter of in/ that says this.
pub const INBOUND: &str = "src/main/a/infrastructure/in/cli/run.rs";

fn told(said: &str) -> Vec<&'static str> {
    let text = format!("fn read() {{\n    {said};\n}}\n");
    faults(Written {
        path: INBOUND,
        text: &text,
    })
}

/// The statements of an adapter of in/ that pass.
pub fn unreported(said: &[&'static str]) -> Vec<&'static str> {
    let found = said.iter().copied();
    found.filter(|said| told(said).is_empty()).collect()
}

/// The statements of an adapter of in/ that are reported.
pub fn reported(said: &[&'static str]) -> Vec<&'static str> {
    let found = said.iter().copied();
    found.filter(|said| !told(said).is_empty()).collect()
}

/// The macros that format and are not reported.
pub fn silent(names: &[&'static str]) -> Vec<&'static str> {
    let found = names.iter().copied();
    let quiet = found.filter(|name| {
        let said = format!("load().map_err(|fault| {name}!(\"{{fault}}\"))");
        told(&said).is_empty()
    });
    quiet.collect()
}
