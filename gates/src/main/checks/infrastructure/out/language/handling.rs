//! The functions that handle an error and do more.

use super::branching::Found;
use super::syntax::{Source, children, descendants, last_segment, text};
use crate::checks::domain::product::Mark;
use tree_sitter::Node;

const FUNCTION: &str = "function_item";
const BLOCK: &str = "block";
const TRANSLATION: &str = "map_err";
const OUTCOMES: [&str; 2] = ["Ok", "Err"];
const RESULT: &str = "Result";
/// What a block holds that is no statement.
const ASIDES: [&str; 5] = [
    "line_comment",
    "block_comment",
    "attribute_item",
    "inner_attribute_item",
    "empty_statement",
];

pub(super) fn handling(found: Found<'_>) -> Option<Mark> {
    let body = found.node.child_by_field_name("body");
    let body = body.filter(|_| found.node.kind() == FUNCTION)?;
    let code = found.source().code;
    let crowded = crowded(Source { node: body, code });
    let name = found.node.child_by_field_name("name")?;
    let marked = crowded.then_some(name);
    marked.map(|node| found.mark(text(Source { node, code })))
}

#[derive(Clone, Copy)]
struct Visit<'held> {
    node: Node<'held>,
    /// Whether a block on the way here holds more than one statement.
    crowded: bool,
}

/// Whether handling stands in a crowded block, inner functions aside.
fn crowded(body: Source<'_>) -> bool {
    let mut pending = vec![Visit {
        node: body.node,
        crowded: false,
    }];
    while let Some(visit) = pending.pop() {
        let node = visit.node;
        let source = Source { node, ..body };
        let crowded = visit.crowded || (node.kind() == BLOCK && statements(node) > 1);
        if crowded && (takes_a_result(source) || translates(source)) {
            return true;
        }
        let inner = children(node).into_iter();
        let inner = inner.filter(|child| child.kind() != FUNCTION);
        pending.extend(inner.map(|node| Visit { node, crowded }));
    }
    false
}

fn statements(block: Node<'_>) -> usize {
    let mut cursor = block.walk();
    let inside = block.named_children(&mut cursor);
    inside.filter(|node| !ASIDES.contains(&node.kind())).count()
}

/// A `match` arm, `if let`, `while let` or `let else` on `Ok` or `Err`.
fn takes_a_result(said: Source<'_>) -> bool {
    let node = said.node;
    let branches = match node.kind() {
        "match_arm" | "let_condition" => true,
        "let_declaration" => node.child_by_field_name("alternative").is_some(),
        _ => false,
    };
    let pattern = node.child_by_field_name("pattern").filter(|_| branches);
    let parts = pattern.map(descendants).unwrap_or_default();
    let mut named = parts.into_iter().filter_map(|part| {
        let name = part.child_by_field_name("type")?;
        (part.kind() == "tuple_struct_pattern").then_some(name)
    });
    named.any(|node| is_outcome(text(Source { node, ..said })))
}

/// Bare, or of `Result`: an own enumeration may use the names.
pub(super) fn is_outcome(path: &str) -> bool {
    let mut parts = path.rsplit("::").map(str::trim);
    let name = parts.next().unwrap_or_default();
    let holder = parts.next();
    OUTCOMES.contains(&name) && holder.is_none_or(|holder| holder == RESULT)
}

fn translates(said: Source<'_>) -> bool {
    let kind = said.node.kind();
    let named = matches!(kind, "field_identifier" | "scoped_identifier");
    named && last_segment(text(said)) == TRANSLATION
}
