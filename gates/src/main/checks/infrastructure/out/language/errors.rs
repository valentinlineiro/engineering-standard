//! What a source raises and the errors it declares, by the query of the adapter.

use super::codes::coded;
use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::syntax::{Source, children, descendants, last_segment, text};
use crate::checks::domain::product::{Mark, Raising};
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/errors.scm");
const COMMENTS: [&str; 2] = ["line_comment", "block_comment"];
const RESULT: &str = "Result";
const TEXTS: [&str; 2] = ["String", "str"];
/// The names an associated error type has.
const ASSOCIATED: [&str; 2] = ["Err", "Error"];
const OWN: [&str; 3] = ["crate::", "super::", "self::"];

pub(super) fn raising(fragments: &[Fragment]) -> Result<Raising, ReadError> {
    let found = captured(Searched {
        written: QUERY,
        fragments,
    })?;
    let mut raising = Raising::default();
    for capture in &found {
        read(Failed {
            capture,
            raising: &mut raising,
        });
    }
    Ok(raising)
}

fn read(found: Failed<'_, '_>) {
    let Failed { capture, raising } = found;
    match capture.name.as_str() {
        "raised" => raising.raised.extend(raised(capture)),
        "code" => raising.coded.extend(coded(capture)),
        "returned" => fails(Failed { capture, raising }),
        "alias" => aliased(Failed { capture, raising }),
        _ => {}
    }
}

/// A panic or an unwrap: a method the type itself declares is not one.
fn raised(capture: &Captured<'_>) -> Option<Mark> {
    let Source { node, code } = capture.source();
    let holder = node.parent()?.child_by_field_name("value");
    let holder = holder.map(|node| text(Source { node, code }));
    let line = capture.line();
    let text = text(capture.source()).to_string();
    (holder != Some("self")).then_some(Mark { line, text })
}

/// An alias of a `Result`, or the error type an implementation names.
fn aliased(found: Failed<'_, '_>) {
    let Failed { capture, raising } = found;
    let Source { node, code } = capture.source();
    let Some(value) = node.child_by_field_name("type") else {
        return;
    };
    let result = error(Source { node: value, code });
    let name = node.child_by_field_name("name");
    let name = name.map(|node| text(Source { node, code }));
    let associated = name.is_some_and(|name| ASSOCIATED.contains(&name));
    let written = result.or_else(|| (associated && is_public(node)).then_some(value));
    if let Some(node) = written {
        let mark = Mark {
            line: capture.line(),
            text: text(Source { node, code }).to_string(),
        };
        sort(Sorted { mark, raising });
    }
}

struct Failed<'held, 'tree> {
    capture: &'held Captured<'tree>,
    raising: &'held mut Raising,
}

/// The error types of the results a public function returns.
fn fails(found: Failed<'_, '_>) {
    let Failed { capture, raising } = found;
    let Source { node, code } = capture.source();
    let public = node.parent().is_some_and(is_public);
    let written = descendants(node).into_iter().filter(|_| public);
    let errors = written.filter_map(|node| error(Source { node, code }));
    for node in errors {
        let error = text(Source { node, code });
        let line = capture.line();
        sort(Sorted {
            mark: Mark {
                line,
                text: error.to_string(),
            },
            raising,
        });
    }
}

struct Sorted<'held> {
    mark: Mark,
    raising: &'held mut Raising,
}

/// Untyped, or a type to look up among the errors of the product.
fn sort(found: Sorted<'_>) {
    let Sorted { mark, raising } = found;
    if is_untyped(&mark.text) {
        raising.untyped.push(mark);
        return;
    }
    let name = mark.text.split('<').next().unwrap_or_default();
    let outside = name.contains("::") && !OWN.iter().any(|own| name.starts_with(own));
    if !outside {
        let text = last_segment(name).to_string();
        raising.failing.push(Mark { text, ..mark });
    }
}

/// The second type of a `Result`.
fn error(written: Source<'_>) -> Option<Node<'_>> {
    let Source { node, code } = written;
    let base = node.child_by_field_name("type")?;
    let name = last_segment(text(Source { node: base, code }));
    let arguments = node.child_by_field_name("type_arguments");
    let arguments = arguments.filter(|_| name == RESULT)?;
    let types = children(arguments).into_iter();
    let mut types = types.filter(|node| node.is_named() && !COMMENTS.contains(&node.kind()));
    types.nth(1)
}

fn is_public(function: Node<'_>) -> bool {
    let marked = children(function)
        .iter()
        .any(|child| child.kind() == "visibility_modifier");
    let block = function.parent().and_then(|list| list.parent());
    let offered = block.is_some_and(|block| {
        let contract = block.child_by_field_name("trait").is_some();
        block.kind() == "trait_item" || contract
    });
    marked || offered
}

/// Text, or any trait object.
fn is_untyped(written: &str) -> bool {
    let borrowed = written.trim_start_matches('&');
    let bare = borrowed.split_whitespace().last().unwrap_or_default();
    let own = OWN.iter().any(|own| bare.starts_with(own));
    written.contains("dyn ") || !own && TEXTS.contains(&last_segment(bare))
}
