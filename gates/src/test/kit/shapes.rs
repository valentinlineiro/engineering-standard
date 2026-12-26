//! What the tests of the shape rules share.

use crate::checks::domain::product::product;
use gate::checks::domain::product::shapes;

/// The rule and path of each finding on these units.
pub fn said(files: &[(&str, &str)]) -> Vec<String> {
    let violations = shapes(&product(files)).violations.into_iter();
    violations
        .map(|found| format!("{} {}", found.rule, found.path))
        .collect()
}

pub fn production(text: &str) -> Vec<String> {
    said(&[("src/main/a.rs", text)])
}
