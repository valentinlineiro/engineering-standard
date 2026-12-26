//! The paths a source names, and whether one of them does I/O.

use super::queries::Captured;
use super::syntax::{Source, children, text};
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

/// The paths of a `use`, or of a path written in full.
pub(super) fn paths(capture: &Captured<'_>) -> Vec<String> {
    match capture.name.as_str() {
        "use" => leaves(capture.source()),
        _ => whole(capture.source()).into_iter().collect(),
    }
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
    let prefix = String::new();
    let mut pending = vec![Branch { node, prefix }];
    let mut found = Vec::new();
    while let Some(branch) = pending.pop() {
        let Split { under, leaf } = split(Cut { branch, code });
        pending.extend(under.into_iter().rev());
        found.extend(leaf);
    }
    found
}

struct Cut<'held> {
    branch: Branch<'held>,
    code: &'held str,
}

struct Split<'held> {
    under: Vec<Branch<'held>>,
    leaf: Option<String>,
}

fn split(cut: Cut<'_>) -> Split<'_> {
    let Cut { branch, code } = cut;
    let Branch { node, prefix } = branch;
    let under = |part: Node<'_>| {
        let part = written(Source { node: part, code });
        let parts = [prefix.clone(), part].into_iter();
        let kept: Vec<String> = parts.filter(|part| !part.is_empty()).collect();
        kept.join("::")
    };
    let leaf = match node.kind() {
        "use_list" | "scoped_use_list" => None,
        "use_as_clause" => node.child_by_field_name("path").map(under),
        "use_wildcard" => node.named_child(0).map(under),
        "self" if !prefix.is_empty() => Some(prefix.clone()),
        _ => Some(under(node)),
    };
    let under = match node.kind() {
        "use_list" => branches(Branch {
            node,
            prefix: prefix.clone(),
        }),
        "scoped_use_list" => {
            let list = node.child_by_field_name("list");
            let path = node.child_by_field_name("path");
            let prefix = path.map_or_else(|| prefix.clone(), under);
            list.map_or_else(Vec::new, |node| branches(Branch { node, prefix }))
        }
        _ => Vec::new(),
    };
    Split { under, leaf }
}

/// Each part of a list, under the prefix of the list.
fn branches(list: Branch<'_>) -> Vec<Branch<'_>> {
    let Branch { node, prefix } = list;
    let parts = children(node).into_iter();
    let parts = parts.filter(|part| part.is_named() && !part.kind().ends_with("comment"));
    let under = parts.map(|node| Branch {
        node,
        prefix: prefix.clone(),
    });
    under.collect()
}

pub(super) fn does_io(path: &str) -> bool {
    let listed = IO.lines().filter(|line| !line.starts_with('#'));
    let mut under = listed.filter_map(|line| path.strip_prefix(line));
    under.any(|rest| rest.is_empty() || rest.starts_with("::"))
}
