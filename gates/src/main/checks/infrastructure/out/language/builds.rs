//! The values a source may build, what is loose in it and its hidden flow.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::signatures::called_name;
use super::syntax::{Source, last_segment, text};
use super::written::implemented;
use crate::checks::domain::product::{Builds, Mark};
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const ALLOWED: &str = include_str!("../../../../../../../adapters/rust/double-calls");
const QUERY: &str = include_str!("../../../../../../../adapters/rust/builds.scm");
/// Where a name is written without a value being built.
const NAMING: [&str; 2] = ["use_declaration", "attribute_item"];
const PATH: &str = "scoped_identifier";
/// The words of a borrow that may say `mut`: a lifetime and it.
const BORROWING: usize = 2;

pub(super) fn builds(fragments: &[Fragment]) -> Result<Builds, ReadError> {
    let found = captured(Searched {
        written: QUERY,
        fragments,
    })?;
    let mut builds = Builds::default();
    for capture in &found {
        match capture.name.as_str() {
            "function" => builds.loose.extend(stray(capture)),
            "state" => builds.loose.extend(state(capture)),
            "flow" => builds.flow.push(named(capture)),
            "call" => builds.calls.extend(disallowed(capture)),
            _ => builds.built.extend(built(capture)),
        }
    }
    Ok(builds)
}

fn named(capture: &Captured<'_>) -> Mark {
    Mark {
        line: capture.line(),
        text: text(capture.source()).to_string(),
    }
}

struct Called<'held> {
    name: &'held str,
    written: &'held str,
    method: bool,
}

fn may_call(found: Called<'_>) -> bool {
    let Called {
        name,
        written,
        method,
    } = found;
    ALLOWED.lines().any(|line| {
        if let Some(line) = line.strip_prefix('.') {
            return method && line == name;
        }
        if line.contains("::") {
            let rest = written.strip_suffix(line);
            return rest.is_some_and(|rest| rest.is_empty() || rest.ends_with("::"));
        }
        line == name
    })
}

/// What is called, unless a double may call it.
fn disallowed(capture: &Captured<'_>) -> Option<Mark> {
    let Source { node, code } = capture.source();
    let name = called_name(node).unwrap_or(node);
    let name = text(Source { node: name, code });
    let listed = may_call(Called {
        name,
        written: text(capture.source()),
        method: node.kind() == "field_expression",
    });
    let made = name.starts_with(char::is_uppercase);
    let line = capture.line();
    let text = name.to_string();
    (!listed && !made).then_some(Mark { line, text })
}

fn state(capture: &Captured<'_>) -> Option<Mark> {
    let Source { node, code } = capture.source();
    let name = node.child_by_field_name("name")?;
    let text = text(Source { node: name, code }).to_string();
    let line = capture.line();
    Some(Mark { line, text })
}

/// The type a value or a literal may build, unless the type builds itself.
fn built(capture: &Captured<'_>) -> Option<Mark> {
    let Source { node, code } = capture.source();
    let written = match capture.name.as_str() {
        "literal" => node.child_by_field_name("name")?,
        "typed" => node,
        _ => is_value(capture.source()).then_some(node)?,
    };
    let written = text(Source {
        node: written,
        code,
    });
    let bare = written.split('<').next().unwrap_or_default();
    let text = last_segment(bare.trim_end_matches("::")).to_string();
    let blocks = above(node).filter(|node| node.kind() == "impl_item");
    let own = blocks.filter_map(implemented);
    let mut own = own.map(|node| self::text(Source { node, code }));
    let itself = own.any(|own| own == text);
    let line = capture.line();
    (!itself).then_some(Mark { line, text })
}

fn above(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    std::iter::successors(node.parent(), Node::parent)
}

/// Not an import, a declaration, a pattern, a variant or a constant.
fn is_value(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let Some(parent) = node.parent() else {
        return true;
    };
    let named = parent.child_by_field_name("name") == Some(node);
    let path = parent.child_by_field_name("path");
    let path = path.map(|node| last_segment(text(Source { node, code })));
    let member = path.is_some_and(|path| path.starts_with(char::is_uppercase));
    let declared = named && (parent.kind() != PATH || member);
    let unbuilt = above(node).any(|node| NAMING.contains(&node.kind()));
    !declared && !unbuilt && !is_matched(node) && !is_of_a_constant(source)
}

/// Whether the name, or the path it is in, stands where a pattern does.
fn is_matched(node: Node<'_>) -> bool {
    let whole = above(node).take_while(|node| node.kind() == PATH).last();
    let whole = whole.unwrap_or(node);
    whole.parent().is_some_and(|holder| {
        let kind = holder.kind();
        let bound = holder.child_by_field_name("pattern") == Some(whole);
        bound || kind == "match_pattern" || kind.ends_with("_pattern")
    })
}

/// The type of an associated constant is only named.
fn is_of_a_constant(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let parent = node.parent().filter(|parent| parent.kind() == PATH);
    let member = parent.and_then(|parent| parent.child_by_field_name("name"));
    let member = member.filter(|member| *member != node);
    member.is_some_and(|node| {
        let written = text(Source { node, code });
        !written.contains(char::is_lowercase) && written.len() > 1
    })
}

/// A function of no type, or one that changes the value it is called on.
fn stray(capture: &Captured<'_>) -> Option<Mark> {
    let Source { node, code } = capture.source();
    let parent = node.parent()?;
    let module = parent
        .parent()
        .is_some_and(|node| node.kind() == "mod_item");
    let top = parent.kind() == "source_file" && capture.fragment.at.byte == 0;
    let free = top || module;
    let parameters = node.child_by_field_name("parameters");
    let first = parameters.and_then(|list| list.named_child(0));
    let first = first.map(|node| text(Source { node, code }));
    let mutating = first.is_some_and(is_mutable_receiver);
    let name = node.child_by_field_name("name")?;
    let text = text(Source { node: name, code }).to_string();
    let line = capture.line();
    (free || mutating).then_some(Mark { line, text })
}

/// `&mut self`, with a lifetime or written as a type of `Self`.
fn is_mutable_receiver(written: &str) -> bool {
    let mut words = written.split(|letter: char| !letter.is_alphanumeric());
    let mut borrows = written.split('&').skip(1);
    let mutable = borrows.any(|after| {
        after
            .split_whitespace()
            .take(BORROWING)
            .any(|word| word == "mut")
    });
    mutable && words.any(|word| word == "self" || word == "Self")
}
