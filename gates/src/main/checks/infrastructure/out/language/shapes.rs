//! The types and interfaces a source declares, by the query of the adapter.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::syntax::{Source, children, descendants, last_segment, text};
use crate::checks::domain::product::{Declared, Interface, Kind, Part, Weight};
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/shapes.scm");
const METHODS: &[&str] = &["function_item", "function_signature_item"];
/// What stands around the name of an implemented type.
const WRAPPERS: &[&str] = &["generic_type", "reference_type"];

pub(super) fn declarations(fragments: &[Fragment]) -> Result<Declared, ReadError> {
    let mut found = Declared::default();
    for capture in captured(Searched {
        written: QUERY,
        fragments,
    })? {
        match capture.name.as_str() {
            "interface" => found.interfaces.push(interface(&capture)),
            "block" => found.parts.extend(block(&capture)),
            "alias" => found.parts.extend(alias(&capture)),
            _ => found.parts.extend(declared(&capture)),
        }
    }
    Ok(found)
}

fn declared(capture: &Captured<'_>) -> Option<Part> {
    let Source { node, code } = capture.source();
    let name = node.child_by_field_name("name")?;
    Some(Part {
        name: text(Source { node: name, code }).to_string(),
        line: capture.line(),
        kind: kind(node),
        weight: Weight {
            fields: fields(node),
            methods: 0,
            lines: lines(node),
        },
    })
}

fn kind(declaration: Node<'_>) -> Kind {
    let body = declaration.child_by_field_name("body");
    let ordered = body.is_some_and(|body| body.kind() == "ordered_field_declaration_list");
    let tuple = declaration.kind() == "struct_item" && ordered && fields(declaration) > 1;
    if tuple { Kind::Tuple } else { Kind::Type }
}

/// An alias counts only when what it names is a tuple.
fn alias(capture: &Captured<'_>) -> Option<Part> {
    let Source { node, code } = capture.source();
    let aliased = node.child_by_field_name("type")?;
    let name = node.child_by_field_name("name")?;
    (aliased.kind() == "tuple_type").then(|| Part {
        name: text(Source { node: name, code }).to_string(),
        line: capture.line(),
        kind: Kind::Tuple,
        weight: Weight::default(),
    })
}

fn block(capture: &Captured<'_>) -> Option<Part> {
    let Source { node, code } = capture.source();
    let mut named = node.child_by_field_name("type")?;
    while WRAPPERS.contains(&named.kind()) {
        named = named.child_by_field_name("type")?;
    }
    Some(Part {
        name: last_segment(text(Source { node: named, code })).to_string(),
        line: capture.line(),
        kind: Kind::Block,
        weight: Weight {
            fields: 0,
            methods: public_methods(node),
            lines: lines(node),
        },
    })
}

/// Every method of an implemented interface is public.
fn public_methods(block: Node<'_>) -> usize {
    let implemented = block.child_by_field_name("trait").is_some();
    let public = members(block).into_iter().filter(|method| {
        let mut parts = children(*method).into_iter();
        implemented || parts.any(|part| part.kind() == "visibility_modifier")
    });
    public.count()
}

fn interface(capture: &Captured<'_>) -> Interface {
    let Source { node, code } = capture.source();
    let name = node.child_by_field_name("name");
    Interface {
        name: name.map_or_else(String::new, |name| {
            text(Source { node: name, code }).to_string()
        }),
        line: capture.line(),
        methods: members(node).len(),
    }
}

fn members(node: Node<'_>) -> Vec<Node<'_>> {
    let body = node.child_by_field_name("body");
    let members = body.map(children).unwrap_or_default().into_iter();
    members
        .filter(|member| METHODS.contains(&member.kind()))
        .collect()
}

fn lines(node: Node<'_>) -> usize {
    node.end_position().row - node.start_position().row + 1
}

/// The instance fields of a struct or union, or of its largest variant.
fn fields(node: Node<'_>) -> usize {
    let lists = descendants(node).into_iter();
    lists.map(listed).max().unwrap_or_default()
}

fn listed(node: Node<'_>) -> usize {
    match node.kind() {
        "field_declaration_list" => {
            let fields = children(node).into_iter();
            fields
                .filter(|field| field.kind() == "field_declaration")
                .count()
        }
        "ordered_field_declaration_list" => {
            let mut cursor = node.walk();
            node.children_by_field_name("type", &mut cursor).count()
        }
        _ => 0,
    }
}
