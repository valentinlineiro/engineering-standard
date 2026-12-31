//! Whether the `code` of a type only gives literals (ERR-1).

use super::parameters::is_receiver;
use super::queries::Captured;
use super::syntax::{Source, children, last_segment, text};
use super::written::implemented;
use crate::checks::domain::product::Coded;
use tree_sitter::Node;

const LITERALS: [&str; 2] = ["string_literal", "raw_string_literal"];
/// What holds an expression without changing what it gives.
const HOLDERS: [&str; 4] = [
    "block",
    "expression_statement",
    "return_expression",
    "parenthesized_expression",
];
/// What may stand beside the one expression of a body.
const ASIDE: [&str; 4] = [
    "line_comment",
    "block_comment",
    "attribute_item",
    "use_declaration",
];

/// The type whose `code` this is, and whether it only gives literals.
pub(super) fn coded(capture: &Captured<'_>) -> Option<Coded> {
    let Source { node, code } = capture.source();
    let function = node.parent()?;
    let first = function.child_by_field_name("parameters")?.named_child(0)?;
    let block = function.parent()?.parent()?;
    let written = implemented(block)?;
    let method =
        (first.kind() == "self_parameter" || is_receiver(first)) && block.kind() == "impl_item";
    let node = written;
    let name = text(Source { node, code });
    let body = function.child_by_field_name("body")?;
    method.then(|| Coded {
        name: last_segment(name).to_string(),
        line: capture.line(),
        literal: is_literal(body),
    })
}

fn is_literal(node: Node<'_>) -> bool {
    let kind = node.kind();
    if kind == "match_expression" {
        return arms_are_literal(node);
    }
    if kind == "if_expression" {
        return branches_are_literal(node);
    }
    if !HOLDERS.contains(&kind) && kind != "else_clause" {
        return LITERALS.contains(&kind);
    }
    let mut held = children(node)
        .into_iter()
        .filter(|child| child.is_named() && !ASIDE.contains(&child.kind()));
    let first = held.next();
    held.next().is_none() && first.is_some_and(is_literal)
}

fn branches_are_literal(node: Node<'_>) -> bool {
    let fields = ["consequence", "alternative"];
    let mut branches = fields
        .into_iter()
        .map(|field| node.child_by_field_name(field));
    branches.all(|branch| branch.is_some_and(is_literal))
}

fn arms_are_literal(node: Node<'_>) -> bool {
    let body = node.child_by_field_name("body");
    let arms = body.map(children).unwrap_or_default().into_iter();
    let mut values = arms.filter_map(|arm| arm.child_by_field_name("value"));
    values.all(is_literal)
}
