//! The names a source declares, by the query of the Rust adapter.

use super::queries::captured;
use super::syntax::{Source, children, descendants, text};
use crate::checks::domain::product::{Name, Role};
use crate::checks::domain::shared::ReadError;
use std::collections::BTreeMap;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/names.scm");
/// What declares the word after it, in a macro body.
const KEYWORDS: [&str; 8] = [
    "let", "fn", "struct", "enum", "trait", "mod", "type", "const",
];

pub(super) fn names(tree: Source<'_>) -> Result<Vec<Name>, ReadError> {
    let code = tree.1;
    let mut found = BTreeMap::new();
    for (capture, node) in captured((QUERY, tree))? {
        let role = match capture.as_str() {
            "grouping" => Role::Grouping,
            _ => Role::Other,
        };
        let declared = match capture.as_str() {
            "pattern" => bound((node, code)),
            "body" => written((node, code)),
            _ => vec![(node, role)],
        };
        for (node, role) in declared {
            found.insert(node.start_byte(), name(((node, code), role)));
        }
    }
    Ok(found.into_values().collect())
}

fn name(asked: (Source<'_>, Role)) -> Name {
    let (source, role) = asked;
    Name {
        text: text(source).to_string(),
        line: source.0.start_position().row + 1,
        role,
    }
}

/// The identifiers a pattern binds: not a path, a constructor or a guard.
fn bound(source: Source<'_>) -> Vec<(Node<'_>, Role)> {
    let (pattern, code) = source;
    let identifiers = descendants(pattern).into_iter().filter(|node| {
        let starts = text((*node, code)).chars().next();
        node.kind() == "identifier" && !starts.is_some_and(char::is_uppercase) && binds(*node)
    });
    identifiers.map(|node| (node, role(node))).collect()
}

fn binds(node: Node<'_>) -> bool {
    let mut at = node;
    while let Some(parent) = at.parent() {
        let is = |field: &str| parent.child_by_field_name(field) == Some(at);
        if parent.kind() == "scoped_identifier" || is("type") || is("condition") {
            return false;
        }
        at = parent;
        if parent.kind().ends_with("_declaration") || parent.kind().ends_with("_expression") {
            break;
        }
    }
    true
}

/// A loop index, a parameter of a one-expression closure, or neither.
fn role(node: Node<'_>) -> Role {
    let mut at = node;
    while let Some(parent) = at.parent() {
        match parent.kind() {
            "for_expression" if parent.child_by_field_name("pattern") == Some(at) => {
                return Role::Index;
            }
            "closure_parameters" => return closure_role(parent),
            _ => at = parent,
        }
    }
    Role::Other
}

fn closure_role(parameters: Node<'_>) -> Role {
    let closure = parameters.parent();
    let body = closure.and_then(|closure| closure.child_by_field_name("body"));
    match body.map(|body| body.kind()) {
        Some("block") | None => Role::Other,
        Some(_) => Role::Index,
    }
}

fn written(source: Source<'_>) -> Vec<(Node<'_>, Role)> {
    let (body, code) = source;
    let parts = children(body);
    let keywords = parts.iter().enumerate();
    let keywords = keywords.filter(|(_, part)| KEYWORDS.contains(&text((**part, code))));
    let declared = keywords.filter_map(|(at, _)| {
        let mut after = parts.iter().skip(at + 1);
        let next = after.find(|part| text((**part, code)) != "mut")?;
        (next.kind() == "identifier").then_some((*next, Role::Other))
    });
    declared.collect()
}
