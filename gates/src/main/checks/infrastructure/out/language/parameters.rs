//! The parameters of a source that PAR-1 could stop, by the adapter's query.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::syntax::{Source, children, descendants, last_segment, text};
use super::written::{implemented, is_tuple_type, named, referred};
use crate::checks::domain::product::{Fault, Parameter};
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/parameters.scm");
/// What stands in a parameter list and is no parameter.
const SELF: &str = "Self";
const OTHERS: &[&str] = &[
    "self_parameter",
    "attribute_item",
    "line_comment",
    "block_comment",
];

pub(super) fn parameters(fragments: &[Fragment]) -> Result<Vec<Parameter>, ReadError> {
    let mut found = Vec::new();
    for capture in captured(Searched {
        written: QUERY,
        fragments,
    })? {
        let faults = match capture.name.as_str() {
            "variadic" => vec![Fault::Variadic],
            _ => faults(&capture),
        };
        found.extend(faults.into_iter().map(|fault| Parameter {
            line: capture.line(),
            text: text(capture.source()).to_string(),
            fault,
            imposed: imposed(capture.source()),
        }));
    }
    Ok(found)
}

fn faults(capture: &Captured<'_>) -> Vec<Fault> {
    let Source { node, code } = capture.source();
    let typed = node.child_by_field_name("type");
    let Some(written) = typed.filter(|_| !is_receiver(node)) else {
        return Vec::new();
    };
    let plain = referred(written);
    let optional = optional(Source { node: plain, code });
    let mut held = [Some(plain), optional].into_iter().flatten();
    let boolean = held.any(|node| is_boolean(Source { node, code }));
    let mutated = is_bound_mutably(Source { node, code });
    let object = object(Source { node: plain, code }).filter(|_| is_sole(node));
    let found = [
        boolean.then_some(Fault::Boolean),
        optional.map(|_| Fault::Optional),
        mutated.then_some(Fault::Mutated),
        object,
    ];
    found.into_iter().flatten().collect()
}

/// What an `Option` holds.
fn optional(written: Source<'_>) -> Option<Node<'_>> {
    let Source { node, code } = written;
    generic(Generic {
        written: node,
        code,
        name: "Option",
    })
}

/// A `mut` binding, or a type that is a `&mut` reference.
fn is_bound_mutably(parameter: Source<'_>) -> bool {
    let node = parameter.node;
    let pattern = node.child_by_field_name("pattern").into_iter();
    let written = node.child_by_field_name("type");
    let mut bound = pattern.flat_map(descendants).chain(written).chain([node]);
    bound.any(is_mutable)
}

struct Generic<'tree, 'held> {
    written: Node<'tree>,
    code: &'held str,
    name: &'held str,
}

/// What the generic type of this name holds first.
fn generic<'tree>(asked: Generic<'tree, '_>) -> Option<Node<'tree>> {
    let Generic {
        written,
        code,
        name,
    } = asked;
    let base = written.child_by_field_name("type")?;
    let is_it =
        written.kind() == "generic_type" && last_segment(text(Source { node: base, code })) == name;
    let arguments = written.child_by_field_name("type_arguments");
    arguments
        .filter(|_| is_it)
        .and_then(|arguments| arguments.named_child(0))
}

fn is_boolean(written: Source<'_>) -> bool {
    written.node.kind() == "primitive_type" && text(written) == "bool"
}

/// A `mut` of its own: of a binding or of a reference.
fn is_mutable(node: Node<'_>) -> bool {
    let own = children(node).into_iter();
    let mut own = own.filter(|child| child.kind() == "mutable_specifier");
    node.kind() != "pointer_type" && own.next().is_some()
}

/// A tuple written out, or a name that may stand for one.
fn object(written: Source<'_>) -> Option<Fault> {
    let Source { node, code } = written;
    if is_tuple_type(node) {
        return Some(Fault::Inline);
    }
    let name = named(Source { node, code })?;
    if name != SELF {
        return Some(Fault::Named(name));
    }
    let mut above = std::iter::successors(node.parent(), Node::parent);
    let block = above.find(|parent| parent.kind() == "impl_item")?;
    let node = implemented(block)?;
    named(Source { node, code }).map(Fault::Named)
}

/// A receiver written with its type is no parameter.
fn is_receiver(parameter: Node<'_>) -> bool {
    let pattern = parameter.child_by_field_name("pattern");
    pattern.is_some_and(|pattern| pattern.kind() == "self")
}

fn is_sole(parameter: Node<'_>) -> bool {
    let list = parameter.parent().map(children).unwrap_or_default();
    let listed = list.into_iter().filter(|node| node.is_named());
    let taken = listed.filter(|node| !OTHERS.contains(&node.kind()) && !is_receiver(*node));
    taken.count() == 1
}

/// The interface of the implementation block that declares the function.
fn imposed(source: Source<'_>) -> Option<String> {
    let Source { node, code } = source;
    let function = node.parent()?.parent()?;
    let block = function.parent()?.parent()?;
    let named = block.child_by_field_name("trait")?;
    let base = named.child_by_field_name("type").unwrap_or(named);
    let declares = function.kind() == "function_item" && block.kind() == "impl_item";
    declares.then(|| last_segment(text(Source { node: base, code })).to_string())
}
