//! The types and interfaces a source declares, by the query of the adapter.

use super::builds::builds;
use super::errors::raising;
use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::scopes::scope;
use super::syntax::{Source, children, descendants, text};
use super::written::{implemented, is_parameter_of, is_tuple_type, named, referred};
use crate::checks::domain::product::{Interface, Kind, Part, Place, Types, Weight};
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/shapes.scm");
const METHODS: &[&str] = &["function_item", "function_signature_item"];
/// What a metavariable reads as once its `$` is replaced.
const METAVARIABLE: char = '_';

pub(super) fn declarations(fragments: &[Fragment]) -> Result<Types, ReadError> {
    let mut found = Types::default();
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
    found.builds = builds(fragments)?;
    found.raising = raising(fragments)?;
    Ok(found)
}

fn declared(capture: &Captured<'_>) -> Option<Part> {
    let source = capture.source();
    let Source { node, code } = source;
    let name = node.child_by_field_name("name")?;
    let name = text(Source { node: name, code }).to_string();
    let mut place = place(capture);
    if name.starts_with(METAVARIABLE) {
        place.scope = format!("{}@{}", place.scope, place.line);
    }
    Some(Part {
        name,
        place,
        kind: kind(node),
        weight: Weight {
            fields: fields(node),
            methods: 0,
            lines: lines(node),
        },
    })
}

fn place(capture: &Captured<'_>) -> Place {
    Place {
        line: capture.line(),
        scope: scope(capture.source()),
    }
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
    let aliased = referred(node.child_by_field_name("type")?);
    let name = node.child_by_field_name("name")?;
    let kind = if is_tuple_type(aliased) {
        Kind::Tuple
    } else {
        Kind::Renaming(named(Source {
            node: aliased,
            code,
        })?)
    };
    Some(Part {
        name: text(Source { node: name, code }).to_string(),
        place: place(capture),
        kind,
        weight: Weight::default(),
    })
}

fn block(capture: &Captured<'_>) -> Option<Part> {
    let node = capture.node;
    let Target { name, apart } = target(capture.source())?;
    let mut place = place(capture);
    let mut kind = Kind::Block;
    if apart {
        place.scope = format!("{}@{}", place.scope, place.line);
        kind = Kind::Apart;
    }
    Some(Part {
        name,
        place,
        kind,
        weight: Weight {
            fields: 0,
            methods: public_methods(node),
            lines: lines(node),
        },
    })
}

/// What a block implements, and whether it counts apart from any declaration.
struct Target {
    name: String,
    apart: bool,
}

fn target(block: Source<'_>) -> Option<Target> {
    let Source { node, code } = block;
    let written = implemented(node)?;
    let name = named(Source {
        node: written,
        code,
    })
    .filter(|name| !name.starts_with(METAVARIABLE))
    .filter(|_| !is_parameter_of(block));
    let apart = name.is_none();
    let written = || {
        text(Source {
            node: written,
            code,
        })
        .to_string()
    };
    let name = name.unwrap_or_else(written);
    Some(Target { name, apart })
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
