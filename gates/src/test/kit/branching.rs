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
