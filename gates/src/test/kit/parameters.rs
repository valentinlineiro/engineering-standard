//! What the tests of the parameter rules share.

use crate::checks::domain::product::product;
use gate::checks::domain::product::parameters;

/// What each finding on these units says of its parameter.
pub fn said(files: &[(&str, &str)]) -> Vec<String> {
    let violations = parameters(&product(files)).violations.into_iter();
    let fault = |message: &str| message.rsplit("` ").next().unwrap_or_default().to_string();
    violations.map(|found| fault(&found.message)).collect()
}

pub fn counted(written: &[&str]) -> Vec<usize> {
    let found = written.iter().map(|text| said(&[("src/main/a.rs", text)]));
    found.map(|faults| faults.len()).collect()
}
