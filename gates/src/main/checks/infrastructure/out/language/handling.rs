//! The functions that handle an error and do more.

use super::branching::Found;
use super::syntax::{Source, children, descendants, last_segment, text};
use crate::checks::domain::product::Mark;
use tree_sitter::Node;

const FUNCTION: &str = "function_item";
const TRANSLATION: &str = "map_err";
const OUTCOMES: [&str; 2] = ["Ok", "Err"];
/// What a body holds that is no statement.
const ASIDES: [&str; 3] = ["line_comment", "block_comment", "attribute_item"];

pub(super) fn handling(found: Found<'_>) -> Option<Mark> {
    let body = found.node.child_by_field_name("body");
    let body = body.filter(|_| found.node.kind() == FUNCTION)?;
    let code = found.source().code;
    let handles = own(body).into_iter().any(|node| {
        let source = Source { node, code };
        takes_a_result(source) || translates(source)
    });
    let name = found.node.child_by_field_name("name")?;
    let marked = (handles && statements(body) > 1).then_some(name);
    marked.map(|node| found.mark(text(Source { node, code })))
}

/// The nodes of a body, those of the functions inside it aside.
fn own(body: Node<'_>) -> Vec<Node<'_>> {
    let mut pending = vec![body];
    let mut found = Vec::new();
    while let Some(node) = pending.pop() {
        found.push(node);
        let inner = children(node).into_iter();
        pending.extend(inner.filter(|child| child.kind() != FUNCTION));
    }
    found
}

fn statements(body: Node<'_>) -> usize {
    let mut cursor = body.walk();
    let inside = body.named_children(&mut cursor);
    inside.filter(|node| !ASIDES.contains(&node.kind())).count()
}

/// A `match` arm, `if let` or `let else` on `Ok` or `Err`.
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
    named.any(|node| {
        let name = last_segment(text(Source { node, ..said }));
        OUTCOMES.contains(&name)
    })
}

fn translates(said: Source<'_>) -> bool {
    let kind = said.node.kind();
    let named = matches!(kind, "field_identifier" | "scoped_identifier");
    named && last_segment(text(said)) == TRANSLATION
}
