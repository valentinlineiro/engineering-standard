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

#[derive(Clone)]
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
    let under = beneath(Cut {
        branch: branch.clone(),
        code,
    });
    let leaf = leaf(Cut { branch, code });
    Split { under, leaf }
}

/// The path the branch ends in, when it ends one.
fn leaf(cut: Cut<'_>) -> Option<String> {
    let Cut { branch, code } = cut;
    let Branch { node, prefix } = branch;
    let under = |node| {
        under(
            Branch {
                node,
                prefix: prefix.clone(),
            }
            .read(code),
        )
    };
    match node.kind() {
        "use_list" | "scoped_use_list" => None,
        "use_as_clause" => node.child_by_field_name("path").map(under),
        "use_wildcard" => node.named_child(0).map(under),
        "self" if !prefix.is_empty() => Some(prefix.clone()),
        _ => Some(under(node)),
    }
}

/// The branches under this one.
fn beneath(cut: Cut<'_>) -> Vec<Branch<'_>> {
    let Cut { branch, code } = cut;
    let Branch { node, prefix } = branch;
    match node.kind() {
        "use_list" => branches(Branch { node, prefix }),
        "scoped_use_list" => {
            let path = node.child_by_field_name("path");
            let longer = path.map(|node| under(branched(&prefix)(node).read(code)));
            let prefix = longer.unwrap_or(prefix);
            let list = node.child_by_field_name("list");
            list.map_or_else(Vec::new, |node| branches(Branch { node, prefix }))
        }
        _ => Vec::new(),
    }
}

/// The node, still under the prefix.
fn branched<'held>(prefix: &str) -> impl Fn(Node<'held>) -> Branch<'held> {
    let prefix = prefix.to_string();
    move |node| Branch {
        node,
        prefix: prefix.clone(),
    }
}

impl<'held> Branch<'held> {
    fn read(self, code: &'held str) -> Cut<'held> {
        Cut { branch: self, code }
    }
}

/// The text of the node after the prefix.
fn under(cut: Cut<'_>) -> String {
    let Cut { branch, code } = cut;
    let Branch { node, prefix } = branch;
    let part = written(Source { node, code });
    let parts = [prefix, part].into_iter();
    let kept: Vec<String> = parts.filter(|part| !part.is_empty()).collect();
    kept.join("::")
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
