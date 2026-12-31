//! What the tests of ERR-3 share.

use crate::checks::domain::product::product;
use crate::kit::banned::DOMAIN;
use gate::checks::domain::product::swallowing;

/// The rule of each fault of a domain unit with this text.
pub fn judged(text: &str) -> Vec<&'static str> {
    let report = swallowing(&product(&[(DOMAIN, text)]));
    report
        .violations
        .into_iter()
        .map(|found| found.rule)
        .collect()
}
