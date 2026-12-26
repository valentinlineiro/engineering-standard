//! The names a source declares, by the query of the Rust adapter.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::syntax::{Source, descendants, text};
use crate::checks::domain::product::{Name, Role};
use crate::checks::domain::shared::ReadError;
use std::collections::BTreeMap;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/names.scm");

pub(super) fn names(fragments: &[Fragment]) -> Result<Vec<Name>, ReadError> {
    let mut found = BTreeMap::new();
    for capture in captured(Searched {
        written: QUERY,
        fragments,
    })? {
        for name in declared(&capture) {
            found.insert(name.0, name.1);
        }
    }
    Ok(found.into_values().collect())
}

/// The names of a capture, each under its place in the source.
fn declared(capture: &Captured<'_>) -> Vec<(usize, Name)> {
    let Source { node, code } = capture.source();
    let bound = match capture.name.as_str() {
        "pattern" => bound(Source { node, code }),
        "grouping" => vec![(node, Role::Grouping)],
        _ => vec![(node, Role::Other)],
    };
    let names = bound.into_iter().map(|(at, role)| {
        let name = Name {
            text: text(Source { node: at, code }).to_string(),
            line: capture.fragment.row + at.start_position().row + 1,
            role,
        };
        (capture.fragment.byte + at.start_byte(), name)
    });
    names.collect()
}

/// The identifiers a pattern binds: not a path, a constructor or a guard.
fn bound(source: Source<'_>) -> Vec<(Node<'_>, Role)> {
    let Source {
        node: pattern,
        code,
    } = source;
    let irrefutable = is_irrefutable(pattern);
    let identifiers = descendants(pattern).into_iter().filter(|node| {
        let starts = text(Source { node: *node, code }).chars().next();
        let constant = !irrefutable && starts.is_some_and(char::is_uppercase);
        node.kind() == "identifier"
            && !constant
            && binds(Binding {
                node: *node,
                pattern,
            })
    });
    identifiers
        .map(|node| (node, role(Source { node, code })))
        .collect()
}

/// Where only a binding can stand, so a capital is no constant.
fn is_irrefutable(pattern: Node<'_>) -> bool {
    let parent = pattern.parent();
    parent.is_some_and(|parent| match parent.kind() {
        "parameter" | "closure_parameters" => true,
        "let_declaration" => parent.child_by_field_name("alternative").is_none(),
        _ => false,
    })
}

struct Binding<'held> {
    node: Node<'held>,
    pattern: Node<'held>,
}

fn binds(asked: Binding<'_>) -> bool {
    let Binding { node, pattern } = asked;
    let above = std::iter::successors(Some(node), Node::parent);
    let mut inside = above.take_while(|at| *at != pattern);
    inside.all(|at| {
        at.parent().is_none_or(|parent| {
            let is = |field: &str| parent.child_by_field_name(field) == Some(at);
            parent.kind() != "scoped_identifier" && !is("type") && !is("condition")
        })
    })
}

/// A loop index, a parameter of a one-expression closure, or neither.
fn role(source: Source<'_>) -> Role {
    let mut at = source.node;
    while let Some(parent) = at.parent() {
        let is_pattern = parent.child_by_field_name("pattern") == Some(at);
        match parent.kind() {
            "for_expression" if is_pattern => return Role::Index,
            "let_declaration"
                if is_pattern
                    && counts(Counted {
                        declaration: parent,
                        bound: source,
                    }) =>
            {
                return Role::Index;
            }
            "closure_parameters" => return closure_role(parent),
            _ => at = parent,
        }
    }
    Role::Other
}

struct Counted<'held> {
    declaration: Node<'held>,
    bound: Source<'held>,
}

/// Whether a `while` after the declaration asks for the name.
fn counts(asked: Counted<'_>) -> bool {
    let Counted { declaration, bound } = asked;
    let Source { node, code } = bound;
    let after = std::iter::successors(declaration.next_named_sibling(), Node::next_named_sibling);
    let loops = after.map(|next| match next.kind() {
        "expression_statement" => next.named_child(0).unwrap_or(next),
        _ => next,
    });
    let mut conditions = loops
        .filter(|next| next.kind() == "while_expression")
        .filter_map(|next| next.child_by_field_name("condition"));
    conditions.any(|condition| {
        let mut asked = descendants(condition).into_iter();
        asked.any(|part| text(Source { node: part, code }) == text(Source { node, code }))
    })
}

fn closure_role(parameters: Node<'_>) -> Role {
    let closure = parameters.parent();
    let body = closure.and_then(|closure| closure.child_by_field_name("body"));
    match body.map(|body| body.kind()) {
        Some("block") | None => Role::Other,
        Some(_) => Role::Index,
    }
}
