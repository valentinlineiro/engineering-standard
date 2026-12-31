//! What the signature of a function or closure says.

use super::parameters::is_receiver;
use super::syntax::{Source, children, last_segment, text};
use crate::checks::domain::product::Imposer;
use tree_sitter::Node;

/// What stands between the delimiters and is no parameter.
const OTHERS: &[&str] = &[
    "self_parameter",
    "attribute_item",
    "line_comment",
    "block_comment",
];
/// What may stand between a closure and the call that takes it.
const WRAPPERS: &[&str] = &["reference_expression", "parenthesized_expression", "block"];
const METHODS: &[&str] = &["function_item", "function_signature_item"];
const DELIMITERS: &[&str] = &["(", ")", ",", "|"];

pub(super) fn parameters(function: Node<'_>) -> usize {
    let list = function.child_by_field_name("parameters");
    let listed = list.map(children).unwrap_or_default().into_iter();
    listed.filter(|node| is_parameter(*node)).count()
}

fn is_parameter(node: Node<'_>) -> bool {
    let kind = node.kind();
    !is_receiver(node) && !OTHERS.contains(&kind) && !DELIMITERS.contains(&kind)
}

pub(super) fn imposer(function: Source<'_>) -> Option<Imposer> {
    if function.node.kind() == "closure_expression" {
        return callee(function).map(Imposer::Callee);
    }
    implemented_trait(function).map(Imposer::Trait)
}

/// The trait whose implementation block declares the function.
pub(super) fn implemented_trait(function: Source<'_>) -> Option<String> {
    let Source { node, code } = function;
    let block = node.parent()?.parent()?;
    let written = block.child_by_field_name("trait")?;
    let base = written.child_by_field_name("type").unwrap_or(written);
    let declares = METHODS.contains(&node.kind()) && block.kind() == "impl_item";
    declares.then(|| last_segment(text(Source { node: base, code })).to_string())
}

/// The name of what the closure is a direct argument of.
fn callee(closure: Source<'_>) -> Option<String> {
    let Source { node, code } = closure;
    let mut above = std::iter::successors(node.parent(), Node::parent);
    let arguments = above.find(|parent| !WRAPPERS.contains(&parent.kind()))?;
    let call = arguments.parent()?;
    let given = arguments.kind() == "arguments" && call.kind() == "call_expression";
    let called = call.child_by_field_name("function").filter(|_| given)?;
    called_name(called).map(|node| text(Source { node, code }).to_string())
}

pub(super) fn called_name(called: Node<'_>) -> Option<Node<'_>> {
    match called.kind() {
        "identifier" => Some(called),
        "scoped_identifier" => called.child_by_field_name("name"),
        "field_expression" => called.child_by_field_name("field"),
        "generic_function" => called_name(called.child_by_field_name("function")?),
        _ => None,
    }
}
