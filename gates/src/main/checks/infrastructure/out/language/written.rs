//! How a written type reads: what it refers to and what it names.

use super::syntax::{Source, children, last_segment, text};
use tree_sitter::Node;

/// What stands around the name of an implemented type.
const WRAPPERS: &[&str] = &["generic_type", "reference_type"];
/// What names a type a product can declare.
const NAMES: &[&str] = &["type_identifier", "scoped_type_identifier"];
/// Paths of the standard library.
const FOREIGN: &[&str] = &["std::", "core::", "alloc::", "::"];

/// What a reference refers to, else the type itself.
pub(super) fn referred(written: Node<'_>) -> Node<'_> {
    match written.child_by_field_name("type") {
        Some(inner) if written.kind() == "reference_type" => referred(inner),
        _ => written,
    }
}

/// A tuple written out: parentheses around one type are no tuple.
pub(super) fn is_tuple_type(node: Node<'_>) -> bool {
    node.kind() == "tuple_type" && children(node).iter().any(|part| part.kind() == ",")
}

/// The name of a type the product may declare.
pub(super) fn named(written: Source<'_>) -> Option<String> {
    let Source { node, code } = written;
    let base = node.child_by_field_name("type");
    let base = base
        .filter(|_| node.kind() == "generic_type")
        .unwrap_or(node);
    let path = text(Source { node: base, code });
    let foreign = FOREIGN.iter().any(|start| path.starts_with(start));
    let declarable = NAMES.contains(&base.kind()) && !foreign;
    declarable.then(|| last_segment(path).to_string())
}

/// The type a block implements, out of its wrappers.
pub(super) fn implemented(block: Node<'_>) -> Option<Node<'_>> {
    let mut named = block.child_by_field_name("type")?;
    while WRAPPERS.contains(&named.kind()) {
        named = named.child_by_field_name("type")?;
    }
    Some(named)
}

/// Whether the implemented type is one of the block's own type parameters.
pub(super) fn is_parameter_of(block: Source<'_>) -> bool {
    let Source { node, code } = block;
    let target = implemented(node).map(|node| text(Source { node, code }));
    let parameters = node.child_by_field_name("type_parameters");
    let mut parameters = parameters.map(children).unwrap_or_default().into_iter();
    parameters.any(|parameter| {
        let name = parameter.child_by_field_name("name");
        let name = name.or_else(|| parameter.child_by_field_name("left"));
        let node = name.unwrap_or(parameter);
        target == Some(text(Source { node, code }))
    })
}
