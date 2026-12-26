//! Which nodes are tests, by the lists of the Rust adapter.

use super::doctests::documented;
use super::syntax::{Source, children, last_segment, text};
use crate::checks::domain::product::Tests;
use tree_sitter::Node;

const ATTRIBUTES: &str = include_str!("../../../../../../../adapters/rust/test-attributes");
const MACROS: &str = include_str!("../../../../../../../adapters/rust/test-macros");

struct Listed<'held> {
    list: &'held str,
    name: &'held str,
}

fn is_listed(asked: Listed<'_>) -> bool {
    let Listed { list, name } = asked;
    list.lines().any(|known| known == name)
}

pub(super) fn tests(sources: &[Source<'_>]) -> Tests {
    let found = || sources.iter().copied();
    Tests {
        titles: found().flat_map(titles).collect(),
        aliased: found().any(aliases),
        documented: documented(sources),
        cases: Vec::new(),
    }
}

fn aliases(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    if node.kind() != "use_as_clause" {
        return false;
    }
    let path = node.child_by_field_name("path");
    path.is_some_and(|path| {
        is_listed(Listed {
            list: ATTRIBUTES,
            name: last_segment(text(Source { node: path, code })),
        })
    })
}

/// The tests a node makes: by attribute, by macro or inside a token tree.
fn titles(source: Source<'_>) -> Vec<String> {
    let node = source.node;
    match node.kind() {
        "attribute_item" if is_test(source) => vec![function_after(source)],
        "macro_invocation" if is_test_macro(source) => vec![String::new()],
        "token_tree" => written_inside(source),
        _ => Vec::new(),
    }
}

fn is_test_macro(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let name = node.child_by_field_name("macro");
    name.is_some_and(|name| {
        is_listed(Listed {
            list: MACROS,
            name: last_segment(text(Source { node: name, code })),
        })
    })
}

/// Whether one of the attributes above the function makes it a test.
pub(super) fn is_test_function(function: Source<'_>) -> bool {
    let Source { node, code } = function;
    let above = std::iter::successors(node.prev_named_sibling(), Node::prev_named_sibling);
    let mut attributes = above.take_while(|at| {
        matches!(
            at.kind(),
            "attribute_item" | "line_comment" | "block_comment"
        )
    });
    attributes.any(|at| at.kind() == "attribute_item" && is_test(Source { node: at, code }))
}

/// `#[test]`, or `cfg_attr` that adds it: the condition alone adds nothing.
fn is_test(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let Some(attribute) = node.named_child(0) else {
        return false;
    };
    let path = attribute.named_child(0);
    let name = path.map_or("", |path| last_segment(text(Source { node: path, code })));
    if name != "cfg_attr" {
        return is_listed(Listed {
            list: ATTRIBUTES,
            name,
        });
    }
    let arguments = text(Source {
        node: attribute,
        code,
    })
    .split_once(',');
    let added = arguments.map_or("", |parts| parts.1);
    let mut words = added.split(|letter: char| !letter.is_alphanumeric() && letter != '_');
    words.any(|word| {
        is_listed(Listed {
            list: ATTRIBUTES,
            name: word,
        })
    })
}

fn function_after(source: Source<'_>) -> String {
    let Source { node, code } = source;
    let mut next = node.next_named_sibling();
    while let Some(found) = next {
        if found.kind() == "function_item" {
            let name = found.child_by_field_name("name");
            return name
                .map_or("", |name| text(Source { node: name, code }))
                .to_string();
        }
        next = found.next_named_sibling();
    }
    String::new()
}

/// A macro body is not parsed: `#` before `[test]` still writes a test.
fn written_inside(source: Source<'_>) -> Vec<String> {
    let Source { node, code } = source;
    let parts = children(node);
    let words: Vec<&str> = parts
        .iter()
        .map(|part| text(Source { node: *part, code }))
        .collect();
    let pairs = words.iter().zip(words.iter().skip(1)).enumerate();
    let marked = pairs.filter(|(_, pair)| {
        let inner = pair
            .1
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'));
        let path = inner.and_then(|inner| inner.split('(').next());
        *pair.0 == "#"
            && path.is_some_and(|path| {
                is_listed(Listed {
                    list: ATTRIBUTES,
                    name: last_segment(path),
                })
            })
    });
    let titles = marked.map(|(at, _)| {
        let mut rest = words[at..].iter().skip_while(|word| **word != "fn");
        rest.nth(1).map_or(String::new(), |name| name.to_string())
    });
    titles.collect()
}
