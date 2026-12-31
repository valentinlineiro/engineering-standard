//! What is loose in a source: a value object may hold none of it.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::syntax::{Source, text};
use crate::checks::domain::product::{Builds, Mark};
use crate::checks::domain::shared::ReadError;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/builds.scm");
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
            _ => builds.loose.extend(state(capture)),
        }
    }
    Ok(builds)
}

fn state(capture: &Captured<'_>) -> Option<Mark> {
    let Source { node, code } = capture.source();
    let name = node.child_by_field_name("name")?;
    let text = text(Source { node: name, code }).to_string();
    let line = capture.line();
    Some(Mark { line, text })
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
