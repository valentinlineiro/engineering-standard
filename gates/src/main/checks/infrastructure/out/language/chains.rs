//! The chains that read through too many fields.

use super::branching::Found;
use super::syntax::text;
use crate::checks::domain::product::Mark;
use tree_sitter::Node;

const LIMIT: usize = 4;
const FIELD: &str = "field_expression";
const CALL: &str = "call_expression";
/// What a chain goes through, from its end to where it starts.
const LINKS: [&str; 9] = [
    FIELD,
    CALL,
    "try_expression",
    "await_expression",
    "reference_expression",
    "parenthesized_expression",
    "index_expression",
    "unary_expression",
    "type_cast_expression",
];
const GENERIC: &str = "generic_function";

/// The chain that ends here, when it reads too many fields.
pub(super) fn chains(found: Found<'_>) -> Option<Mark> {
    let node = found.node;
    let ends = is_link(node) && !is_continued(node);
    (ends && fields(node) >= LIMIT).then(|| found.mark(text(found.source())))
}

fn is_link(node: Node<'_>) -> bool {
    LINKS.contains(&node.kind()) || node.kind() == GENERIC
}

fn is_continued(node: Node<'_>) -> bool {
    let above = node.parent().filter(|above| is_link(*above));
    above.and_then(inner) == Some(node)
}

/// What the link is taken from.
fn inner(link: Node<'_>) -> Option<Node<'_>> {
    let named = link.child_by_field_name("value");
    let called = named.or_else(|| link.child_by_field_name("function"));
    match link.kind() {
        "reference_expression" => named,
        _ => called.or_else(|| link.named_child(0)),
    }
}

/// The fields the chain reads: the name of a called method is none.
fn fields(node: Node<'_>) -> usize {
    let links = std::iter::successors(Some(node), |link| is_link(*link).then(|| inner(*link))?);
    let read = links.filter(|link| link.kind() == FIELD && !is_called(*link));
    read.count()
}

fn is_called(field: Node<'_>) -> bool {
    let above = field.parent();
    let above = above.and_then(|above| match above.kind() {
        GENERIC => above.parent(),
        _ => Some(above),
    });
    above.is_some_and(|above| above.kind() == CALL)
}
