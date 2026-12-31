//! The functions a unit offers to be called from outside it.

use super::syntax::{Source, children, text};
use super::written::{implemented, named};
use crate::checks::domain::product::Entry;
use tree_sitter::Node;

/// What declares a type a block may add methods to.
const TYPES: [&str; 2] = ["struct_item", "enum_item"];
/// A visibility that stays in the unit.
const OWN: &str = "pub(self)";
const SELF_TYPE: &str = "Self";
const SELF: &str = "self";

/// Whether the node is seen outside its unit.
pub(super) fn is_public(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    children(node).into_iter().any(|node| {
        let seen = text(Source { node, code }) != OWN;
        node.kind() == "visibility_modifier" && seen
    })
}

/// A public function at the top, a method of an implemented contract, or a
/// public method or associated function of a type that is no constructor.
pub(super) fn entry(function: Source<'_>) -> Option<Entry> {
    let Source { node, code } = function;
    let name = node.child_by_field_name("name")?;
    let name = text(Source { node: name, code }).to_string();
    let above = node.parent()?;
    if above.kind() == "source_file" {
        return is_public(function).then_some(Entry {
            name,
            contract: None,
        });
    }
    let block = above.parent().filter(|block| block.kind() == "impl_item")?;
    let found = Method {
        function,
        block,
        name,
    };
    method(found)
}

struct Method<'held> {
    function: Source<'held>,
    block: Node<'held>,
    name: String,
}

fn method(found: Method<'_>) -> Option<Entry> {
    let Method {
        function,
        block,
        name,
    } = found;
    let code = function.code;
    if let Some(node) = block.child_by_field_name("trait") {
        let contract = Some(named(Source { node, code })?);
        return Some(Entry { name, contract });
    }
    let block = Source { node: block, code };
    let offered = is_public(function) && !is_of_private(block) && !is_constructor(function);
    offered.then_some(Entry {
        name,
        contract: None,
    })
}

/// The written type a block adds to.
fn target<'held>(block: Source<'held>) -> &'held str {
    let Source { node, code } = block;
    let found = implemented(node).map(|node| text(Source { node, code }));
    found.unwrap_or_default()
}

/// Whether the unit declares the type of the block and keeps it to itself.
fn is_of_private(block: Source<'_>) -> bool {
    let Source { node, code } = block;
    let beside = node.parent().map(children).unwrap_or_default();
    let target = target(block);
    beside.into_iter().any(|node| {
        let name = node.child_by_field_name("name");
        let same = name.is_some_and(|node| text(Source { node, code }) == target);
        TYPES.contains(&node.kind()) && same && !is_public(Source { node, code })
    })
}

/// An associated function that returns the type it stands in.
fn is_constructor(function: Source<'_>) -> bool {
    let Source { node, code } = function;
    let returned = node.child_by_field_name("return_type");
    let returned = returned.map(|node| text(Source { node, code }));
    let block = node.parent().and_then(|list| list.parent());
    let target = block.map(|node| target(Source { node, code }));
    let builds = returned.is_some_and(|returned| {
        let mut words = returned.split(|letter: char| !letter.is_alphanumeric());
        words.any(|word| word == SELF_TYPE || Some(word) == target)
    });
    builds && !takes_self(function)
}

fn takes_self(function: Source<'_>) -> bool {
    let Source { node, code } = function;
    let listed = node.child_by_field_name("parameters");
    let listed = listed.map(children).unwrap_or_default();
    listed.into_iter().any(|node| {
        let pattern = node.child_by_field_name("pattern");
        let named = pattern.is_some_and(|node| text(Source { node, code }) == SELF);
        node.kind() == "self_parameter" || named
    })
}
