//! What relaxes a check, skips a test or hides a number, by the adapter.

use super::attributes::said;
use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::syntax::{Source, text};
use crate::checks::domain::product::{Mark, Marks};
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/marks.scm");
/// Where a number has a name: a constant or an attribute.
const NAMED: &[&str] = &[
    "const_item",
    "static_item",
    "const_parameter",
    "attribute_item",
    "inner_attribute_item",
];
/// Code that runs: a number there is not the value being named.
const RUNS: &[&str] = &["closure_expression", "function_item"];
const UNNAMED_VALUES: &[u128] = &[0, 1];
const RADIXES: &[(&str, u32)] = &[("0x", 16), ("0o", 8), ("0b", 2)];

#[derive(Default)]
pub(super) struct Marked {
    pub marks: Marks,
    /// The titles that parameterised tests give their cases.
    pub cases: Vec<String>,
}

pub(super) fn marks(fragments: &[Fragment]) -> Result<Marked, ReadError> {
    let mut found = Marked::default();
    for capture in captures(fragments)? {
        let mark = || mark(&capture);
        match capture.name.as_str() {
            "silenced" => found.marks.suppressions.push(mark()),
            "skipped" => found.marks.skips.push(mark()),
            "attribute" => {
                let said = said(text(capture.source()));
                found.marks.suppressions.extend(said.relaxes.then(mark));
                found.marks.skips.extend(said.skips.then(mark));
                found.cases.extend(said.case);
            }
            _ if is_unnamed(capture.source()) => found.marks.literals.push(mark()),
            _ => (),
        }
    }
    Ok(found)
}

fn captures(fragments: &[Fragment]) -> Result<Vec<Captured<'_>>, ReadError> {
    captured(Searched {
        written: QUERY,
        fragments,
    })
}

fn mark(capture: &Captured<'_>) -> Mark {
    Mark {
        line: capture.line(),
        text: text(capture.source()).to_string(),
    }
}

/// A number other than 0 and 1 that no name holds: `held.2` is not one.
fn is_unnamed(source: Source<'_>) -> bool {
    let Source { node, code: _ } = source;
    !is_index(node) && !is_named(node) && !is_unit_value(text(source))
}

fn is_index(node: Node<'_>) -> bool {
    let after_dot = node.prev_sibling().is_some_and(|prev| prev.kind() == ".");
    after_dot
        && node
            .parent()
            .is_some_and(|parent| parent.kind() != "range_expression")
}

/// A constant or an attribute holds it, or it is the value of a discriminant.
fn is_named(node: Node<'_>) -> bool {
    let mut at = node;
    while let Some(parent) = at.parent() {
        let discriminant =
            parent.kind() == "enum_variant" && parent.child_by_field_name("value") == Some(at);
        if discriminant || NAMED.contains(&parent.kind()) {
            return true;
        }
        if RUNS.contains(&parent.kind()) {
            return false;
        }
        at = parent;
    }
    false
}

fn is_unit_value(written: &str) -> bool {
    let plain = written.replace('_', "").to_lowercase();
    for &(prefix, radix) in RADIXES {
        if let Some(digits) = plain.strip_prefix(prefix) {
            let digits = digits.split(['u', 'i']).next().unwrap_or_default();
            let value = u128::from_str_radix(digits, radix);
            return value.is_ok_and(|value| UNNAMED_VALUES.contains(&value));
        }
    }
    let number = plain.split(['u', 'i', 'f']).next().unwrap_or_default();
    let value: Result<f64, _> = number.parse();
    value.is_ok_and(|value| value == 0.0 || value == 1.0)
}
