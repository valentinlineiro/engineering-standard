//! Whether a test can fail on what it observes, by the list of the Rust adapter.

use super::recognition::attributes_above;
use super::syntax::{Source, descendants, last_segment, text};

const ASSERTIONS: &str = include_str!("../../../../../../../adapters/rust/assertions");
/// The attribute that makes the panic of a test its expectation.
const EXPECTS_PANIC: &str = "should_panic";
/// The attribute of one case of a test, and how it states the result.
const CASE: &str = "test_case";
const STATES: &str = "=>";

/// TST-1: an assertion written in the body, inside another macro too, or what an
/// attribute of the test expects of it.
pub(super) fn asserts(function: Source<'_>) -> bool {
    let Source { node, code } = function;
    let expected = attributes_above(function).any(|node| expects(Source { node, code }));
    let mut inside = descendants(node).into_iter();
    expected || inside.any(|node| calls(Source { node, code }))
}

/// Whether the node is the name of a listed macro: a `!` follows it.
fn calls(source: Source<'_>) -> bool {
    let next = source.node.next_sibling();
    let called = next.is_some_and(|next| next.kind() == "!");
    let name = last_segment(text(source));
    called && ASSERTIONS.lines().any(|known| known == name)
}

/// A panic that is expected, or a case that states its result.
fn expects(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let Some(attribute) = node.named_child(0) else {
        return false;
    };
    let path = attribute.named_child(0);
    let name = path.map_or("", |node| last_segment(text(Source { node, code })));
    let written = text(Source {
        node: attribute,
        code,
    });
    name == EXPECTS_PANIC || (name == CASE && written.contains(STATES))
}
