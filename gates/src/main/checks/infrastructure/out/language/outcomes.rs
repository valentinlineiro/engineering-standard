//! What an arm does with the error it takes.

use super::formatting::formats;
use super::gives::errs;
use super::handling::is_outcome;
use super::syntax::{Source, descendants, last_segment, text};
use tree_sitter::Node;

const NAME: &str = "identifier";
const FIELD: &str = "shorthand_field_identifier";
const DROP: &str = "drop";

/// An arm that takes the failure.
pub(super) struct Arm<'held> {
    /// Where it is told.
    pub at: Node<'held>,
    /// The pattern that names the error, if one does.
    pub bound: Option<Source<'held>>,
    pub guard: Vec<Source<'held>>,
    /// Nothing when the failure has nowhere to go.
    pub body: Option<Source<'held>>,
}

impl Arm<'_> {
    /// Whether the error is used, or an error is given instead.
    pub fn keeps(&self) -> bool {
        self.uses() || self.body.is_some_and(errs)
    }

    pub fn formats(&self) -> bool {
        self.said().any(formats)
    }

    /// The guard and the body.
    fn said(&self) -> impl Iterator<Item = Source<'_>> {
        self.guard.iter().copied().chain(self.body)
    }

    fn uses(&self) -> bool {
        let names = self.bound.map(names).unwrap_or_default();
        self.said().any(|source| {
            let mut nodes = descendants(source.node).into_iter();
            nodes.any(|node| {
                let part = Source { node, ..source };
                names.iter().any(|name| mentions(Mention { part, name }))
            })
        })
    }
}

/// The `Ok` and `Err` a pattern takes apart.
pub(super) fn outcomes(pattern: Source<'_>) -> Vec<&str> {
    let parts = descendants(pattern.node).into_iter();
    let found = parts.filter_map(|part| {
        let name = part.child_by_field_name("type")?;
        let path = text(Source {
            node: name,
            ..pattern
        });
        let outcome = part.kind() == "tuple_struct_pattern" && is_outcome(path);
        outcome.then(|| last_segment(path))
    });
    found.collect()
}

/// The names an `Err` pattern, or a catch-all, gives the error.
fn names(pattern: Source<'_>) -> Vec<&str> {
    let mut parts = descendants(pattern.node).into_iter();
    let failed = parts.find(|node| {
        let part = Source {
            node: *node,
            ..pattern
        };
        outcomes(part).first() == Some(&"Err")
    });
    let inside = descendants(failed.unwrap_or(pattern.node)).into_iter();
    let bound = inside.filter(|node| matches!(node.kind(), NAME | FIELD) && !is_path(*node));
    bound.map(|node| text(Source { node, ..pattern })).collect()
}

/// A segment of a path, or the variant a pattern takes apart.
fn is_path(node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        parent.kind() == "scoped_identifier" || parent.child_by_field_name("type") == Some(node)
    })
}

#[derive(Clone, Copy)]
struct Mention<'held> {
    part: Source<'held>,
    name: &'held str,
}

/// The name itself, used, or a string of a macro that captures it.
fn mentions(asked: Mention<'_>) -> bool {
    let Mention { part, name } = asked;
    let (node, said) = (part.node, text(part));
    match node.kind() {
        NAME | FIELD => said == name && !is_path(node) && !is_dropped(part),
        "string_literal" | "raw_string_literal" => captures(Mention { part, name }),
        _ => false,
    }
}

fn captures(asked: Mention<'_>) -> bool {
    let Mention { part, name } = asked;
    let held = part.node.parent();
    let held = held.is_some_and(|parent| parent.kind() == "token_tree");
    let said = text(part).replace("{{", "");
    let written = [format!("{{{name}}}"), format!("{{{name}:")];
    held && written.iter().any(|capture| said.contains(capture))
}

/// Handed to `drop`, or bound to nothing.
fn is_dropped(name: Source<'_>) -> bool {
    let Some(parent) = name.node.parent() else {
        return false;
    };
    if parent.kind() == "let_declaration" {
        let pattern = parent.child_by_field_name("pattern");
        let nothing = pattern.is_none_or(|node| text(Source { node, ..name }) == "_");
        return nothing && parent.child_by_field_name("value") == Some(name.node);
    }
    let call = parent.parent().filter(|_| parent.kind() == "arguments");
    let function = call.and_then(|call| call.child_by_field_name("function"));
    function.is_some_and(|node| text(Source { node, ..name }) == DROP)
}
