//! The logic a unit test must not hold, by the query of the Rust adapter.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::recognition::is_test_function;
use super::syntax::{Source, text};
use crate::checks::domain::product::Mark;
use crate::checks::domain::shared::ReadError;
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/logic.scm");
/// Types whose content changes behind a shared reference.
const CHANGING: &[&str] = &["Mutex", "RwLock", "Cell", "Lock", "Atomic"];

pub(super) fn logic(fragments: &[Fragment]) -> Result<Vec<Mark>, ReadError> {
    let found = captured(Searched {
        written: QUERY,
        fragments,
    })?;
    let judged = found.iter().filter(|capture| is_logic(capture));
    let marks = judged.map(|capture| Mark {
        line: capture.line(),
        text: text(capture.source()).to_string(),
    });
    Ok(marks.collect())
}

fn is_logic(capture: &Captured<'_>) -> bool {
    let source = capture.source();
    match capture.name.as_str() {
        "flow" => is_in_test(source),
        "static" => is_of_a_module(source.node) && is_mutable(source),
        "local" => true,
        _ => false,
    }
}

fn is_in_test(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let mut above = std::iter::successors(node.parent(), Node::parent);
    above.any(|parent| {
        parent.kind() == "function_item" && is_test_function(Source { node: parent, code })
    })
}

fn is_of_a_module(node: Node<'_>) -> bool {
    let mut above = std::iter::successors(node.parent(), Node::parent);
    !above.any(|parent| parent.kind() == "block")
}

/// `static mut`, or a type that changes from inside.
fn is_mutable(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let mut cursor = node.walk();
    let mut parts = node.children(&mut cursor);
    let written = node.child_by_field_name("type");
    let written = written.map_or("", |node| text(Source { node, code }));
    parts.any(|part| part.kind() == "mutable_specifier")
        || CHANGING.iter().any(|name| written.contains(name))
}
