//! What the tests of the name rules share.

use crate::checks::domain::product::product;
use gate::checks::domain::product::{Products, naming};

pub struct Written<'held> {
    pub path: &'held str,
    pub text: &'held str,
}

/// What the names rules say of a unit at this path with this text.
pub fn said(found: Written<'_>) -> Vec<String> {
    let Written { path: _, text: _ } = found;
    let products = Products {
        units: product(&[(found.path, found.text)]),
        strays: Vec::new(),
        packages: Vec::new(),
        allowed: Vec::new(),
    };
    messages(&products)
}

pub fn messages(products: &Products) -> Vec<String> {
    let violations = naming(products).violations.into_iter();
    violations
        .map(|found| format!("{} {}", found.rule, found.message))
        .collect()
}

pub fn judged(text: &str) -> Vec<String> {
    said(Written {
        path: "src/a_b.rs",
        text,
    })
}

pub struct Flagged<'held> {
    pub line: usize,
    pub name: &'held str,
}

pub fn letter(found: Flagged<'_>) -> String {
    let Flagged { line, name } = found;
    format!("NAME-1 line {}: `{}` is a single letter", line, name)
}

pub fn empty_word(found: Flagged<'_>) -> String {
    let Flagged { line, name } = found;
    format!("NAME-2 line {}: `{}` names nothing", line, name)
}
