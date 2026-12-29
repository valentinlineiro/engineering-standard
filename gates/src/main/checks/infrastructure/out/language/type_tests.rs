//! The runtime type tests: what asks a value or a type what it is.

use super::branching::Found;
use super::syntax::{Source, last_segment, text};
use tree_sitter::Node;

const METHODS: [&str; 4] = ["type_id", "downcast", "downcast_ref", "downcast_mut"];
/// `error.is::<Kind>()`: without its type it is another method.
const IS: &str = "is";
const NAMED: &str = "type_name";
const ANY: &str = "Any";
const IDENTITY: &str = "TypeId";
const OF: &str = "of";
/// Where `Any` is what a value is held as.
const HELD: [&str; 2] = ["dynamic_type", "trait_bounds"];

pub(super) fn is_type_test(found: Found<'_>) -> bool {
    let node = found.node;
    let code = found.source().code;
    match node.kind() {
        "call_expression" => {
            let called = node.child_by_field_name("function");
            called.is_some_and(|node| asks(Source { node, code }))
        }
        "type_identifier" => text(found.source()) == ANY && is_held(node),
        _ => false,
    }
}

fn is_held(node: Node<'_>) -> bool {
    let above = node.parent().and_then(|above| match above.kind() {
        "scoped_type_identifier" => above.parent(),
        _ => Some(above),
    });
    above.is_some_and(|above| HELD.contains(&above.kind()))
}

fn asks(called: Source<'_>) -> bool {
    let node = called.node;
    let inner = node.child_by_field_name("function");
    let generic = node.kind() == "generic_function";
    let node = inner.filter(|_| generic).unwrap_or(node);
    let name = node.child_by_field_name("field");
    let name = name.or_else(|| node.child_by_field_name("name"));
    let name = text(Source {
        node: name.unwrap_or(node),
        ..called
    });
    let method = node.kind() == "field_expression";
    METHODS.contains(&name)
        || name == NAMED
        || (method && generic && name == IS)
        || (name == OF && is_of_identity(Source { node, ..called }))
}

fn is_of_identity(path: Source<'_>) -> bool {
    let holder = path.node.child_by_field_name("path");
    holder.is_some_and(|node| last_segment(text(Source { node, ..path })) == IDENTITY)
}
