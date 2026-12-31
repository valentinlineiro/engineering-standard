//! Whether what an arm gives is an error, and whether it formats one.

use super::handling::is_outcome;
use super::syntax::{Source, children, descendants, last_segment, text};
use tree_sitter::Node;

/// What stops the run: no value stands for the error.
const PANICS: [&str; 4] = ["panic", "unreachable", "todo", "unimplemented"];
const FORMATS: [&str; 14] = [
    "format",
    "format_args",
    "write",
    "writeln",
    "print",
    "println",
    "eprint",
    "eprintln",
    "panic",
    "error",
    "warn",
    "info",
    "debug",
    "trace",
];
/// What holds an error and is still one.
const WRAPPERS: [&str; 3] = ["Some", "Ready", "Ok"];
const TEXTED: &str = "to_string";
const TRANSLATION: &str = "map_err";

/// Whether the body ends in an error, and every early return gives one.
pub(super) fn errs(body: Source<'_>) -> bool {
    let mut nodes = descendants(body.node).into_iter();
    let returns = nodes.all(|node| {
        let early = node.kind() == "return_expression";
        !early || gives_error(Source { node, ..body })
    });
    returns && gives_error(body)
}

fn gives_error(said: Source<'_>) -> bool {
    let node = said.node;
    let next = match node.kind() {
        "block" => tail(node),
        "expression_statement" => yielded(said),
        "return_expression" | "try_expression" => node.named_child(0),
        "parenthesized_expression" | "unsafe_block" => node.named_child(0),
        "else_clause" => tail(node),
        "if_expression" | "match_expression" => return branches(said),
        "call_expression" => return calls_error(said),
        "macro_invocation" => return PANICS.contains(&named(said)("macro")),
        _ => return false,
    };
    next.is_some_and(|node| gives_error(Source { node, ..said }))
}

/// What a statement gives: nothing once a `;` drops it, a `return` apart.
fn yielded(said: Source<'_>) -> Option<Node<'_>> {
    let inner = said.node.named_child(0)?;
    let dropped = text(said).ends_with(';') && inner.kind() != "return_expression";
    (!dropped || inner.kind() == "macro_invocation").then_some(inner)
}

fn branches(said: Source<'_>) -> bool {
    let node = said.node;
    let given = |node| gives_error(Source { node, ..said });
    if node.kind() == "if_expression" {
        let first = node.child_by_field_name("consequence");
        let other = node.child_by_field_name("alternative");
        return first.is_some_and(given) && other.is_some_and(given);
    }
    let block = node.child_by_field_name("body");
    let arms = block.map(children).unwrap_or_default().into_iter();
    let arms = arms.filter(|arm| arm.kind() == "match_arm");
    let mut values = arms.filter_map(|arm| arm.child_by_field_name("value"));
    values.all(given)
}

/// `Err`, what wraps one, or one translated.
fn calls_error(said: Source<'_>) -> bool {
    let node = said.node;
    let Some(function) = node.child_by_field_name("function") else {
        return false;
    };
    let path = text(Source {
        node: function,
        ..said
    });
    if is_outcome(path) && last_segment(path) == "Err" {
        return true;
    }
    let value = function.child_by_field_name("value");
    let translated = value.filter(|_| path.ends_with(TRANSLATION));
    let arguments = node.child_by_field_name("arguments");
    let wrapping = arguments.filter(|_| WRAPPERS.contains(&last_segment(path)));
    let held = wrapping.map(children).unwrap_or_default();
    let mut held = held.into_iter().chain(translated);
    held.any(|node| gives_error(Source { node, ..said }))
}

fn tail(block: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = block.walk();
    let inside = block.named_children(&mut cursor);
    inside
        .filter(|node| !node.kind().ends_with("comment"))
        .last()
}

fn named<'held>(said: Source<'held>) -> impl Fn(&str) -> &'held str {
    move |field| {
        let node = said.node.child_by_field_name(field);
        let path = node.map(|node| text(Source { node, ..said }));
        last_segment(path.unwrap_or_default())
    }
}

pub(super) fn formats(said: Source<'_>) -> bool {
    let mut nodes = descendants(said.node).into_iter();
    nodes.any(|node| formatting(Source { node, ..said }))
}

fn formatting(said: Source<'_>) -> bool {
    let node = said.node;
    match node.kind() {
        "macro_invocation" => FORMATS.contains(&named(said)("macro")),
        "field_identifier" | "scoped_identifier" => last_segment(text(said)) == TEXTED,
        "identifier" => unparsed(said),
        _ => false,
    }
}

/// The same inside a macro, where nothing is parsed.
fn unparsed(said: Source<'_>) -> bool {
    let node = said.node;
    let held = node.parent();
    let held = held.is_some_and(|parent| parent.kind() == "token_tree");
    let called = node.next_sibling().is_some_and(|next| next.kind() == "!");
    let name = text(said);
    held && (name == TEXTED || (called && FORMATS.contains(&name)))
}
