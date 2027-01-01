//! What the tests of the mark rules share.

use crate::checks::domain::product::product;
use gate::checks::domain::product::marks;

pub struct Written<'held> {
    pub path: &'held str,
    pub text: &'held str,
}

/// The rule and line of each mark of a unit at this path with this text.
pub fn said(found: Written<'_>) -> Vec<String> {
    let Written { path: _, text: _ } = found;
    let violations = marks(&product(&[(found.path, found.text)]))
        .violations
        .into_iter();
    let line = |message: &str| message.split(':').next().unwrap_or_default().to_string();
    violations
        .map(|found| format!("{} {}", found.rule, line(&found.message)))
        .collect()
}

pub fn production(text: &str) -> Vec<String> {
    said(Written {
        path: "src/main/a.rs",
        text,
    })
}

pub fn tested(text: &str) -> Vec<String> {
    said(Written {
        path: "src/test/unit/a.rs",
        text,
    })
}

/// The marks of a unit test whose only test has this body.
pub fn body(text: &str) -> Vec<String> {
    tested(&format!("#[test]\nfn shouldAWhenB() {{\n{text}\n}}\n"))
}

/// How many marks each of these production units has.
pub fn counted(written: &[&str]) -> Vec<usize> {
    written.iter().map(|text| production(text).len()).collect()
}
