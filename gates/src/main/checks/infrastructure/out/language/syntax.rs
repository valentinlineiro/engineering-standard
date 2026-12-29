//! What a syntax tree of Rust says to the checks.

use super::branching::branching;
use super::comments::comments;
use super::fragments::{Fragment, fragments};
use super::logic::logic;
use super::marks::{Marked, marks};
use super::measures::functions;
use super::names::names;
use super::parameters::parameters;
use super::recognition::tests;
use super::shapes::declarations;
use super::tokens::tokens;
use super::wiring::wiring;
use crate::checks::domain::product::{Declared, Facts, Form, Measured, Shape, Tests};
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const FORMATTER: [&str; 2] = ["rustfmt", "rustfmt_skip"];

#[derive(Clone, Copy)]
pub(super) struct Source<'held> {
    pub node: Node<'held>,
    pub code: &'held str,
}

pub(super) fn facts(text: &str) -> Result<Facts, ReadError> {
    let fragments = fragments(text)?;
    let marked = marked(&fragments)?;
    let node = fragments[0].tree.root_node();
    let root = Source { node, code: text };
    let plain = &plain(text)?;
    Ok(Facts {
        form: form(Parsed { root, plain })?,
        declared: declared(Read {
            names: &fragments,
            plain,
        })?,
        marks: marked.marks,
        tests: Tests {
            cases: marked.cases,
            ..tests(&sourced(root))
        },
    })
}

/// A declaration named by a metavariable parses only without its `$`.
fn plain(text: &str) -> Result<Vec<Fragment>, ReadError> {
    fragments(&text.replace('$', "_"))
}

struct Parsed<'held> {
    root: Source<'held>,
    plain: &'held [Fragment],
}

fn form(parsed: Parsed<'_>) -> Result<Form, ReadError> {
    let Parsed { root, plain } = parsed;
    Ok(Form {
        comments: comments(root)?,
        branching: branching(plain),
        shape: shape(root),
        measured: Measured {
            functions: functions(plain)?,
            tokens: tokens(root),
        },
    })
}

/// Every node under the root with the code it comes from.
fn sourced(root: Source<'_>) -> Vec<Source<'_>> {
    let Source { node, code } = root;
    let nodes = descendants(node).into_iter();
    nodes.map(|node| Source { node, code }).collect()
}

/// What the marks of the source and its logic say.
fn marked(fragments: &[Fragment]) -> Result<Marked, ReadError> {
    let mut marked = marks(fragments)?;
    marked.marks.logic = logic(fragments)?;
    Ok(marked)
}

struct Read<'held> {
    names: &'held [Fragment],
    plain: &'held [Fragment],
}

/// What the source declares.
fn declared(read: Read<'_>) -> Result<Declared, ReadError> {
    let Read {
        names: written,
        plain,
    } = read;
    Ok(Declared {
        names: names(written)?,
        parameters: parameters(written)?,
        types: declarations(plain)?,
        wiring: wiring(plain)?,
    })
}

fn shape(root: Source<'_>) -> Shape {
    let sources = sourced(root);
    let root = root.node;
    Shape {
        declares_only: children(root).into_iter().all(declares),
        silences_formatter: sources.iter().copied().any(silences),
        broken: root.has_error(),
        pulls: sources.iter().copied().filter_map(pulls).collect(),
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
    let Source { node, code: text } = source;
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
    if source.node.kind() != "identifier" {
        return false;
    }
    let next = source.node.next_sibling();
    let skipped = next.and_then(|colons| colons.next_sibling());
    let skipped = skipped.is_some_and(|name| {
        text(Source {
            node: name,
            code: source.code,
        }) == "skip"
    });
    text(source) == FORMATTER[1] || (text(source) == FORMATTER[0] && skipped)
}

/// The path of `#[path]` or `include!`, empty when it is not a plain string.
fn pulls(source: Source<'_>) -> Option<String> {
    match source.node.kind() {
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
    let Source { node, code } = source;
    let name = node.child_by_field_name("macro")?;
    if last_segment(text(Source { node: name, code })) != "include" {
        return None;
    }
    let body = text(source).split_once('!')?.1.trim();
    let inner = body.get(1..body.len().saturating_sub(1))?.trim();
    let plain = inner.strip_prefix('"');
    let plain = plain.and_then(|rest| rest.strip_suffix('"'));
    let plain = plain.filter(|path| !path.contains('"'));
    Some(plain.unwrap_or_default().to_string())
}
