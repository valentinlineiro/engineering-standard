//! What relaxes a check, skips a test or hides a number, by the adapter.

use super::queries::captured;
use super::syntax::{Source, children, text};
use crate::checks::domain::product::Mark;
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/marks.scm");
/// Where a number has a name: a constant, a discriminant or an attribute.
const NAMED: [&str; 5] = [
    "const_item",
    "static_item",
    "enum_variant",
    "attribute_item",
    "inner_attribute_item",
];
const UNNAMED_VALUES: &[u128] = &[0, 1];
/// Outside and inside a string alternate between quotes.
const EVERY_OTHER: usize = 2;
const RADIXES: &[(&str, u32)] = &[("0x", 16), ("0o", 8), ("0b", 2)];
type Says = fn(&[&str]) -> bool;

#[derive(Default)]
pub(super) struct Marks {
    pub suppressions: Vec<Mark>,
    pub skips: Vec<Mark>,
    pub literals: Vec<Mark>,
}

pub(super) fn marks(tree: Source<'_>) -> Result<Marks, ReadError> {
    let code = tree.1;
    let mut found = Marks::default();
    for (capture, node) in captured((QUERY, tree))? {
        let mark = || mark((node, code));
        match capture.as_str() {
            "silenced" => found.suppressions.push(mark()),
            "skipped" => found.skips.push(mark()),
            "attribute" => judge((&mut found, (node, code))),
            "body" => written((&mut found, (node, code))),
            _ if is_unnamed((node, code)) => found.literals.push(mark()),
            _ => (),
        }
    }
    Ok(found)
}

fn mark(source: Source<'_>) -> Mark {
    Mark {
        line: source.0.start_position().row + 1,
        text: text(source).to_string(),
    }
}

fn judge(asked: (&mut Marks, Source<'_>)) {
    let (found, source) = asked;
    let words = words(text(source));
    if asks((&words, relaxes)) {
        found.suppressions.push(mark(source));
    }
    if asks((&words, ignores)) {
        found.skips.push(mark(source));
    }
}

/// The attribute says it, or a `cfg_attr` adds it.
fn asks(asked: (&[&str], Says)) -> bool {
    let (words, says) = asked;
    let added = words.first() == Some(&"cfg_attr");
    says(words) || (added && (1..words.len()).any(|at| says(&words[at..])))
}

fn relaxes(words: &[&str]) -> bool {
    matches!(
        words,
        ["allow" | "expect" | "rustfmt_skip", ..]
            | ["rustfmt" | "mutants", "skip", ..]
            | ["coverage", "off", ..]
    )
}

fn ignores(words: &[&str]) -> bool {
    words.first() == Some(&"ignore")
}

/// The words outside the quoted strings.
fn words(written: &str) -> Vec<&str> {
    let outside = written.split('"').step_by(EVERY_OTHER);
    let parts = outside.flat_map(|part| part.split(|letter: char| !is_of_a_word(letter)));
    parts.filter(|word| !word.is_empty()).collect()
}

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// A macro body is not parsed: `#[..]` and `todo!` are still written there.
fn written(asked: (&mut Marks, Source<'_>)) {
    let (found, (body, code)) = asked;
    let parts = children(body);
    for (first, second) in parts.iter().zip(parts.iter().skip(1)) {
        match (text((*first, code)), text((*second, code))) {
            ("#", inside) if inside.starts_with('[') => judge((found, (*second, code))),
            ("todo", "!") => found.skips.push(mark((*first, code))),
            _ => (),
        }
    }
}

/// A number other than 0 and 1 that no name holds: `held.2` is not one.
fn is_unnamed(source: Source<'_>) -> bool {
    let (node, _) = source;
    !is_index(node) && !is_named(node) && !is_unit_value(text(source))
}

fn is_index(node: Node<'_>) -> bool {
    let after_dot = node.prev_sibling().is_some_and(|prev| prev.kind() == ".");
    after_dot
        && node
            .parent()
            .is_some_and(|parent| parent.kind() != "range_expression")
}

fn is_named(node: Node<'_>) -> bool {
    let mut above = std::iter::successors(node.parent(), Node::parent);
    above.any(|parent| NAMED.contains(&parent.kind()))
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
