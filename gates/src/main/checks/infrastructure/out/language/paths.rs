//! The paths a source names, and whether one of them does I/O.

use super::queries::Captured;
use super::syntax::{Source, children, text};
use crate::checks::domain::product::Reach;
use tree_sitter::Node;

const IO: &str = include_str!("../../../../../../../adapters/rust/io-paths");
/// What holds the parts of a path that is read whole elsewhere.
const PARTS: [&str; 7] = [
    "scoped_identifier",
    "scoped_type_identifier",
    "scoped_use_list",
    "use_list",
    "use_as_clause",
    "use_wildcard",
    "use_declaration",
];

/// Adds the paths of a `use`, or of a path written in full.
pub(super) fn reach(found: &mut Reach, capture: &Captured<'_>) {
    let named = match capture.name.as_str() {
        "use" => leaves(capture.source()),
        _ => whole(capture.source()).into_iter().collect(),
    };
    let listed = named.iter().any(|path| does_io(path));
    let line = listed.then(|| capture.line());
    found.io = found.io.into_iter().chain(line).min();
    found.paths.extend(named);
}

fn whole(path: Source<'_>) -> Option<String> {
    let above = path.node.parent();
    let part = above.is_some_and(|above| PARTS.contains(&above.kind()));
    (!part).then(|| written(path))
}

fn written(path: Source<'_>) -> String {
    text(path).split_whitespace().collect()
}

struct Branch<'held> {
    node: Node<'held>,
    prefix: String,
}

/// One path for each leaf of what a `use` names.
fn leaves(declared: Source<'_>) -> Vec<String> {
    let Source { node, code } = declared;
    let mut pending = vec![Branch {
        node,
        prefix: String::new(),
    }];
    let mut found = Vec::new();
    while let Some(Branch { node, prefix }) = pending.pop() {
        let under = |part: Node<'_>| joined((&prefix, &written(Source { node: part, code })));
        match node.kind() {
            "use_list" => pending.extend(listed(node).rev().map(|node| Branch {
                node,
                prefix: prefix.clone(),
            })),
            "scoped_use_list" => pending.extend(node.child_by_field_name("list").map(|list| {
                let path = node.child_by_field_name("path");
                let prefix = path.map_or_else(|| prefix.clone(), under);
                Branch { node: list, prefix }
            })),
            "use_as_clause" => found.extend(node.child_by_field_name("path").map(under)),
            "use_wildcard" => found.extend(node.named_child(0).map(under)),
            "self" if !prefix.is_empty() => found.push(prefix),
            _ => found.push(under(node)),
        }
    }
    found
}

fn listed(list: Node<'_>) -> impl DoubleEndedIterator<Item = Node<'_>> {
    let parts = children(list).into_iter();
    parts.filter(|part| part.is_named() && !part.kind().ends_with("comment"))
}

fn joined(parts: (&str, &str)) -> String {
    let (prefix, rest) = parts;
    match prefix {
        "" => rest.to_string(),
        _ => format!("{prefix}::{rest}"),
    }
}

fn does_io(path: &str) -> bool {
    let listed = IO.lines().filter(|line| !line.starts_with('#'));
    let mut under = listed.filter_map(|line| path.strip_prefix(line));
    under.any(|rest| rest.is_empty() || rest.starts_with("::"))
}
