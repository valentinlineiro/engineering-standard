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

/// Whether a test function of the same fragment holds the node.
pub(super) fn is_in_test(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let mut above = std::iter::successors(node.parent(), Node::parent);
    above.any(|parent| {
        parent.kind() == "function_item" && is_test_function(Source { node: parent, code })
    })
}

/// The attributes written above a function, nearest first.
pub(super) fn attributes_above<'held>(
    function: Source<'held>,
) -> impl Iterator<Item = Node<'held>> {
    let node = function.node;
    let above = std::iter::successors(node.prev_named_sibling(), Node::prev_named_sibling);
    let among = above.take_while(|at| {
        matches!(
            at.kind(),
            "attribute_item" | "line_comment" | "block_comment"
        )
    });
    among.filter(|at| at.kind() == "attribute_item")
}

/// Whether one of the attributes above the function makes it a test.
pub(super) fn is_test_function(function: Source<'_>) -> bool {
    let code = function.code;
    attributes_above(function).any(|node| is_test(Source { node, code }))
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
        return is_test_name(name);
    }
    let node = attribute;
    let arguments = text(Source { node, code }).split_once(',');
    let added = arguments.map_or("", |parts| parts.1);
    let mut words = added.split(|letter: char| !letter.is_alphanumeric() && letter != '_');
    words.any(is_test_name)
}

fn is_test_name(name: &str) -> bool {
    let list = ATTRIBUTES;
    is_listed(Listed { list, name })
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
    let parts = children(node).into_iter();
    let words: Vec<&str> = parts.map(|node| text(Source { node, code })).collect();
    let pairs = words.iter().zip(words.iter().skip(1)).enumerate();
    let marked = pairs.filter(|(_, (hash, group))| **hash == "#" && writes_test(group));
    let titles = marked.map(|(at, _)| {
        let mut rest = words[at..].iter().skip_while(|word| **word != "fn");
        rest.nth(1).map_or(String::new(), |name| name.to_string())
    });
    titles.collect()
}

/// Whether the group after a `#` is a test attribute.
fn writes_test(group: &str) -> bool {
    let inner = group.strip_prefix('[');
    let inner = inner.and_then(|rest| rest.strip_suffix(']'));
    let path = inner.and_then(|inner| inner.split('(').next());
    path.is_some_and(|path| is_test_name(last_segment(path)))
}
