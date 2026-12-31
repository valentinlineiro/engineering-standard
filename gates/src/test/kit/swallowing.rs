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
