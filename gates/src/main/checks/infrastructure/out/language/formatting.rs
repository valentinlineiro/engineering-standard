//! Whether what is said turns something into text.

use super::gives::named;
use super::syntax::{Source, descendants, last_segment, text};
use tree_sitter::Node;

/// The macros that write their arguments as text.
const MACROS: [&str; 22] = [
    "format",
    "format_args",
    "write",
    "writeln",
    "print",
    "println",
    "eprint",
    "eprintln",
    "panic",
    "unreachable",
    "todo",
    "unimplemented",
    "anyhow",
    "bail",
    "error",
    "warn",
    "info",
    "debug",
    "trace",
    "log",
    "event",
    "dbg",
];
const METHODS: [&str; 3] = [TEXTED, "fmt", "write_fmt"];
const TEXTED: &str = "to_string";

pub(super) fn formats(said: Source<'_>) -> bool {
    let mut nodes = descendants(said.node).into_iter();
    nodes.any(|node| formatting(Source { node, ..said }))
}

fn formatting(said: Source<'_>) -> bool {
    let node = said.node;
    match node.kind() {
        "macro_invocation" => MACROS.contains(&named(said)("macro")),
        "field_identifier" => METHODS.contains(&text(said)) && is_called(node),
        "scoped_identifier" => last_segment(text(said)) == TEXTED,
        "identifier" => unparsed(said),
        _ => false,
    }
}

/// A method, not a field of the same name.
fn is_called(name: Node<'_>) -> bool {
    let access = name.parent();
    let call = access.and_then(|access| access.parent());
    call.and_then(|call| call.child_by_field_name("function")) == access
}

/// The same inside a macro, where nothing is parsed.
fn unparsed(said: Source<'_>) -> bool {
    let node = said.node;
    let held = node.parent();
    let held = held.is_some_and(|parent| parent.kind() == "token_tree");
    let called = node.next_sibling().is_some_and(|next| next.kind() == "!");
    let name = text(said);
    held && (name == TEXTED || (called && MACROS.contains(&name)))
}
