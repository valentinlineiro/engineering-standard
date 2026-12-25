//! What a syntax tree of Rust says to the checks.

use super::doctests::documented;
use crate::checks::domain::product::{Facts, Shape, Tests};
use crate::checks::domain::shared::ReadError;
use tree_sitter::{Node, Parser};

const ATTRIBUTES: &str = include_str!("../../../../../../../adapters/rust/test-attributes");
const MACROS: &str = include_str!("../../../../../../../adapters/rust/test-macros");
const FORMATTER: [&str; 2] = ["rustfmt", "rustfmt_skip"];

type Source<'a> = (Node<'a>, &'a str);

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
    Ok(Facts {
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

fn tests(sources: &[Source<'_>]) -> Tests {
    let found = || sources.iter().copied();
    Tests {
        titles: found().flat_map(titles).collect(),
        aliased: found().any(aliases),
        documented: documented(sources),
    }
}

/// The node and all under it, in source order.
fn descendants(root: Node<'_>) -> Vec<Node<'_>> {
    let mut pending = vec![root];
    let mut found = Vec::new();
    while let Some(node) = pending.pop() {
        found.push(node);
        pending.extend(children(node).into_iter().rev());
    }
    found
}

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.children(&mut cursor).collect()
}

fn text(source: Source<'_>) -> &str {
    let (node, text) = source;
    node.utf8_text(text.as_bytes()).unwrap_or_default()
}

fn last_segment(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or_default().trim()
}

fn is_listed(asked: (&str, &str)) -> bool {
    let (list, name) = asked;
    list.lines().any(|known| known == name)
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

fn aliases(source: Source<'_>) -> bool {
    let (node, code) = source;
    if node.kind() != "use_as_clause" {
        return false;
    }
    let path = node.child_by_field_name("path");
    path.is_some_and(|path| is_listed((ATTRIBUTES, last_segment(text((path, code))))))
}

/// The tests a node makes: by attribute, by macro or inside a token tree.
fn titles(source: Source<'_>) -> Vec<String> {
    let (node, code) = source;
    match node.kind() {
        "attribute_item" if is_test(source) => vec![function_after((node, code))],
        "macro_invocation" if is_test_macro(source) => vec![String::new()],
        "token_tree" => written_inside(source),
        _ => Vec::new(),
    }
}

fn is_test_macro(source: Source<'_>) -> bool {
    let (node, code) = source;
    let name = node.child_by_field_name("macro");
    name.is_some_and(|name| is_listed((MACROS, last_segment(text((name, code))))))
}

/// `#[test]`, or `cfg_attr` that adds it: the condition alone adds nothing.
fn is_test(source: Source<'_>) -> bool {
    let (node, code) = source;
    let Some(attribute) = node.named_child(0) else {
        return false;
    };
    let path = attribute.named_child(0);
    let name = path.map_or("", |path| last_segment(text((path, code))));
    if name != "cfg_attr" {
        return is_listed((ATTRIBUTES, name));
    }
    let arguments = text((attribute, code)).split_once(',');
    let added = arguments.map_or("", |parts| parts.1);
    let mut words = added.split(|letter: char| !letter.is_alphanumeric() && letter != '_');
    words.any(|word| is_listed((ATTRIBUTES, word)))
}

fn function_after(source: Source<'_>) -> String {
    let (node, code) = source;
    let mut next = node.next_named_sibling();
    while let Some(found) = next {
        if found.kind() == "function_item" {
            let name = found.child_by_field_name("name");
            return name.map_or("", |name| text((name, code))).to_string();
        }
        next = found.next_named_sibling();
    }
    String::new()
}

/// A macro body is not parsed: `#` before `[test]` still writes a test.
fn written_inside(source: Source<'_>) -> Vec<String> {
    let (node, code) = source;
    let parts = children(node);
    let words: Vec<&str> = parts.iter().map(|part| text((*part, code))).collect();
    let marked = words.windows(2).enumerate().filter(|(_, pair)| {
        let inner = pair[1]
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'));
        let path = inner.and_then(|inner| inner.split('(').next());
        pair[0] == "#" && path.is_some_and(|path| is_listed((ATTRIBUTES, last_segment(path))))
    });
    let titles = marked.map(|(at, _)| {
        let mut rest = words[at..].iter().skip_while(|word| **word != "fn");
        rest.nth(1).map_or(String::new(), |name| name.to_string())
    });
    titles.collect()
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
