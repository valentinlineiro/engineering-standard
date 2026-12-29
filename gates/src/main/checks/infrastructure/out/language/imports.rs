//! What each `use` names, and how a path is written.

use super::syntax::{Source, children, text};
use tree_sitter::Node;

/// What joins a path to the name it is imported under.
pub(super) const AS: &str = " as ";

pub(super) fn written(path: Source<'_>) -> String {
    let joined: String = text(path).split_whitespace().collect();
    joined
        .replace("r#", "")
        .trim_start_matches("::")
        .to_string()
}

#[derive(Clone)]
struct Branch<'held> {
    node: Node<'held>,
    prefix: String,
}

/// One path for each leaf of what a `use` names.
pub(super) fn leaves(declared: Source<'_>) -> Vec<String> {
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
    let under = |node| under(branched(&prefix)(node).read(code));
    match node.kind() {
        "use_list" | "scoped_use_list" => None,
        "use_as_clause" | "extern_crate_declaration" => aliased(Cut {
            branch: Branch { node, prefix },
            code,
        }),
        "use_wildcard" => {
            let from = node.named_child(0).map(under);
            Some(glob(from.unwrap_or_else(|| prefix.clone())))
        }
        "self" if !prefix.is_empty() => Some(prefix.clone()),
        _ => Some(under(node)),
    }
}

/// `path as name`, the form an import under another name is read in.
fn aliased(cut: Cut<'_>) -> Option<String> {
    let Cut { branch, code } = cut;
    let Branch { node, prefix } = branch;
    let field = |name| node.child_by_field_name(name);
    let path = field("path").or_else(|| field("name"))?;
    let path = under(branched(&prefix)(path).read(code));
    let path = path.strip_suffix("::self").unwrap_or(&path);
    let renamed = field("alias").map(|node| text(Source { node, code }));
    Some(renamed.map_or_else(|| path.to_string(), |name| format!("{path}{AS}{name}")))
}

fn glob(from: String) -> String {
    format!("{from}::*")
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
