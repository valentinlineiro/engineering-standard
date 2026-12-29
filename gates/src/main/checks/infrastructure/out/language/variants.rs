//! The variants declared, and those a part of the code names.

use super::branching::Found;
use super::owners::bare;
use super::syntax::{Source, children, descendants, text};
use tree_sitter::Node;

pub(super) fn variants(found: Found<'_>) -> Vec<String> {
    let node = found.node;
    let body = node.child_by_field_name("body");
    let name = node.child_by_field_name("name");
    let declared = body.zip(name).filter(|_| node.kind() == "enum_item");
    let Some((body, name)) = declared else {
        return Vec::new();
    };
    let code = found.source().code;
    let name = text(Source { node: name, code });
    let variants = children(body).into_iter();
    let variants = variants.filter_map(|variant| variant.child_by_field_name("name"));
    let said = variants.map(|node| format!("{name}::{}", text(Source { node, code })));
    said.collect()
}

/// The variants each part names, `Kind::One`.
pub(super) fn named(part: Source<'_>) -> Vec<String> {
    let nodes = descendants(part.node).into_iter();
    let paths = nodes.filter_map(|node| path(Source { node, ..part }));
    paths.collect()
}

fn path(said: Source<'_>) -> Option<String> {
    let node = said.node;
    let (before, after) = match node.kind() {
        "scoped_identifier" | "scoped_type_identifier" => (
            node.child_by_field_name("path")?,
            node.child_by_field_name("name")?,
        ),
        "::" => (holder(node)?, node.next_sibling()?),
        _ => return None,
    };
    let owner = bare(text(Source {
        node: before,
        ..said
    }));
    let variant = text(Source {
        node: after,
        ..said
    });
    Some(format!("{owner}::{variant}"))
}

/// What a `::` among the tokens of a macro follows, past any turbofish.
fn holder(colons: Node<'_>) -> Option<Node<'_>> {
    let before = colons.prev_sibling()?;
    if before.kind() != ">" {
        return Some(before);
    }
    let mut back = std::iter::successors(Some(before), Node::prev_sibling);
    let opening = back.find(|node| node.kind() == "<")?;
    opening.prev_sibling()?.prev_sibling()
}
