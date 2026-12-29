//! What the tests of DEM-1, OCP-1 and FUN-1 share.

use crate::checks::domain::product::product;
use crate::kit::banned::{DOMAIN, Written};
use gate::checks::domain::product::branching;

/// The rule of each fault of a unit at this path with this text.
pub fn faults(found: Written<'_>) -> Vec<&'static str> {
    let report = branching(&product(&[(found.path, found.text)]));
    report
        .violations
        .into_iter()
        .map(|found| found.rule)
        .collect()
}

/// The faults of a domain unit with this text.
pub fn core(text: &str) -> Vec<&'static str> {
    faults(Written { path: DOMAIN, text })
}

/// The faults of a domain unit beside another product that holds this file.
pub fn elsewhere(other: Written<'_>) -> Vec<&'static str> {
    let text = "fn read(order: Ordering) -> bool {\n    order == Ordering::Less\n}\n";
    let files = [
        (DOMAIN, text),
        ("other/Cargo.toml", "edition = \"2024\"\n"),
        (other.path, other.text),
    ];
    let report = branching(&product(&files));
    report
        .violations
        .into_iter()
        .map(|found| found.rule)
        .collect()
}
