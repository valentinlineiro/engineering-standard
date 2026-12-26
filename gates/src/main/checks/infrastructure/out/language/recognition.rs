//! Which nodes are tests, by the lists of the Rust adapter.

use super::doctests::documented;
use super::syntax::{Source, children, last_segment, text};
use crate::checks::domain::product::Tests;

const ATTRIBUTES: &str = include_str!("../../../../../../../adapters/rust/test-attributes");
const MACROS: &str = include_str!("../../../../../../../adapters/rust/test-macros");

fn is_listed(asked: (&str, &str)) -> bool {
    let (list, name) = asked;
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
    let pairs = words.iter().zip(words.iter().skip(1)).enumerate();
    let marked = pairs.filter(|(_, pair)| {
        let inner = pair
            .1
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'));
        let path = inner.and_then(|inner| inner.split('(').next());
        *pair.0 == "#" && path.is_some_and(|path| is_listed((ATTRIBUTES, last_segment(path))))
    });
    let titles = marked.map(|(at, _)| {
        let mut rest = words[at..].iter().skip_while(|word| **word != "fn");
        rest.nth(1).map_or(String::new(), |name| name.to_string())
    });
    titles.collect()
}
