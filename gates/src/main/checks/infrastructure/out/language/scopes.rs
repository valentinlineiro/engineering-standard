//! What stands around a declaration.

use super::syntax::{Source, text};
use tree_sitter::Node;

/// The modules, functions and `cfg` conditions around a declaration.
pub(super) fn scope(source: Source<'_>) -> String {
    let Source { node, code } = source;
    let around = std::iter::successors(Some(node), Node::parent);
    let said = around.flat_map(|node| {
        let named = matches!(node.kind(), "mod_item" | "function_item")
            .then(|| node.child_by_field_name("name"))
            .flatten();
        let above = std::iter::successors(node.prev_named_sibling(), Node::prev_named_sibling);
        let conditions = above
            .take_while(|at| at.kind() == "attribute_item")
            .filter(move |at| text(Source { node: *at, code }).starts_with("#[cfg("));
        named.into_iter().chain(conditions)
    });
    let said = said.filter(|found| *found != node);
    let said: Vec<&str> = said.map(|node| text(Source { node, code })).collect();
    said.join("/")
}
