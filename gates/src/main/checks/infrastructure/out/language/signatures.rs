//! What the signature of a function or closure says.

use super::syntax::{Source, children, last_segment, text};
use super::written::named;
use crate::checks::domain::product::Imposer;
use tree_sitter::Node;

/// What stands between the delimiters and is no parameter.
const OTHERS: &[&str] = &[
    "self_parameter",
    "attribute_item",
    "line_comment",
    "block_comment",
];
const DELIMITERS: &[&str] = &["(", ")", ",", "|"];

pub(super) fn parameters(function: Node<'_>) -> usize {
    let list = function.child_by_field_name("parameters");
    let listed = list.map(children).unwrap_or_default().into_iter();
    listed.filter(|node| is_parameter(*node)).count()
}

/// A receiver written with its type is no parameter.
fn is_parameter(node: Node<'_>) -> bool {
    let pattern = node.child_by_field_name("pattern");
    let receiver = pattern.is_some_and(|pattern| pattern.kind() == "self");
    let kind = node.kind();
    !receiver && !OTHERS.contains(&kind) && !DELIMITERS.contains(&kind)
}

pub(super) fn imposer(function: Source<'_>) -> Option<Imposer> {
    let Source { node, code } = function;
    if node.kind() == "closure_expression" {
        return callee(function).map(Imposer::Callee);
    }
    let block = node.parent()?.parent()?;
    let written = block.child_by_field_name("trait")?;
    named(Source {
        node: written,
        code,
    })
    .or_else(|| {
        Some(
            last_segment(text(Source {
                node: written,
                code,
            }))
            .to_string(),
        )
    })
    .map(Imposer::Trait)
}

/// The name of what the closure is a direct argument of.
fn callee(closure: Source<'_>) -> Option<String> {
    let Source { node, code } = closure;
    let arguments = node.parent()?;
    let call = arguments.parent()?;
    let given = arguments.kind() == "arguments" && call.kind() == "call_expression";
    let called = call.child_by_field_name("function").filter(|_| given)?;
    called_name(called).map(|node| text(Source { node, code }).to_string())
}

fn called_name(called: Node<'_>) -> Option<Node<'_>> {
    match called.kind() {
        "identifier" => Some(called),
        "scoped_identifier" => called.child_by_field_name("name"),
        "field_expression" => called.child_by_field_name("field"),
        "generic_function" => called_name(called.child_by_field_name("function")?),
        _ => None,
    }
}
