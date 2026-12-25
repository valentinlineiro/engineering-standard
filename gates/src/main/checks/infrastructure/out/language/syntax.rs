//! What a syntax tree of Rust says to the checks.

use super::marks::marks;
use super::names::names;
use super::recognition::tests;
use crate::checks::domain::product::{Facts, Shape};
use crate::checks::domain::shared::ReadError;
use tree_sitter::{Node, Parser};

const FORMATTER: [&str; 2] = ["rustfmt", "rustfmt_skip"];

pub(super) type Source<'held> = (Node<'held>, &'held str);

pub(super) fn facts(text: &str) -> Result<Facts, ReadError> {
    let failed = |message: &str| ReadError {
        message: message.to_string(),
    };
    let mut parser = Parser::new();
    let grammar = tree_sitter_rust::LANGUAGE.into();
    let loaded = parser.set_language(&grammar);
    loaded.map_err(|error| failed(&error.to_string()))?;
    let tree = parser.parse(text, None);
    let tree = tree.ok_or_else(|| failed("the source was not parsed"))?;
    let nodes = descendants(tree.root_node());
    let sources: Vec<Source> = nodes.iter().map(|node| (*node, text)).collect();
    let marked = marks((tree.root_node(), text))?;
    Ok(Facts {
        names: names((tree.root_node(), text))?,
        suppressions: marked.suppressions,
        skips: marked.skips,
        literals: marked.literals,
        shape: shape((tree.root_node(), &sources)),
        tests: tests(&sources),
        pulls: sources.iter().copied().filter_map(pulls).collect(),
    })
}

fn shape(asked: (Node<'_>, &[Source<'_>])) -> Shape {
    let (root, sources) = asked;
    Shape {
        declares_only: children(root).into_iter().all(declares),
        silences_formatter: sources.iter().copied().any(silences),
        broken: root.has_error(),
    }
}

/// The node and all under it, in source order.
pub(super) fn descendants(root: Node<'_>) -> Vec<Node<'_>> {
    let mut pending = vec![root];
    let mut found = Vec::new();
    while let Some(node) = pending.pop() {
        found.push(node);
        pending.extend(children(node).into_iter().rev());
    }
    found
}

pub(super) fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.children(&mut cursor).collect()
}

pub(super) fn text(source: Source<'_>) -> &str {
    let (node, text) = source;
    node.utf8_text(text.as_bytes()).unwrap_or_default()
}

pub(super) fn last_segment(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or_default().trim()
}

/// A module, an import or a type: nothing that runs.
fn declares(node: Node<'_>) -> bool {
    match node.kind() {
        "line_comment" | "block_comment" | "attribute_item" | "inner_attribute_item" => true,
        "use_declaration" | "extern_crate_declaration" | "empty_statement" => true,
        "struct_item" | "enum_item" | "union_item" | "type_item" => true,
        "mod_item" => node.child_by_field_name("body").is_none(),
        "trait_item" => !descendants(node)
            .iter()
            .any(|child| child.kind() == "function_item"),
        _ => false,
    }
}

/// `rustfmt::skip` in an attribute or a macro body, or its old spelling.
fn silences(source: Source<'_>) -> bool {
    if source.0.kind() != "identifier" {
        return false;
    }
    let next = source.0.next_sibling();
    let skipped = next.and_then(|colons| colons.next_sibling());
    let skipped = skipped.is_some_and(|name| text((name, source.1)) == "skip");
    text(source) == FORMATTER[1] || (text(source) == FORMATTER[0] && skipped)
}

/// The path of `#[path]` or `include!`, empty when it is not a plain string.
fn pulls(source: Source<'_>) -> Option<String> {
    match source.0.kind() {
        "attribute_item" => named_path(text(source)),
        "macro_invocation" => included(source),
        _ => None,
    }
}

fn named_path(attribute: &str) -> Option<String> {
    let at = attribute.find("path =");
    let at = at.or_else(|| attribute.find("path="))?;
    let quoted = attribute[at..].split('"').nth(1);
    Some(quoted.unwrap_or_default().to_string())
}

fn included(source: Source<'_>) -> Option<String> {
    let (node, code) = source;
    let name = node.child_by_field_name("macro")?;
    if last_segment(text((name, code))) != "include" {
        return None;
    }
    let body = text(source).split_once('!')?.1.trim();
    let inner = body.get(1..body.len().saturating_sub(1))?.trim();
    let plain = inner.strip_prefix('"');
    let plain = plain.and_then(|rest| rest.strip_suffix('"'));
    let plain = plain.filter(|path| !path.contains('"'));
    Some(plain.unwrap_or_default().to_string())
}
