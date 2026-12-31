//! Whether a test can fail on what it observes, by the list of the Rust adapter.

use super::recognition::attributes_above;
use super::syntax::{Source, descendants, last_segment, text};

const ASSERTIONS: &str = include_str!("../../../../../../../adapters/rust/assertions");
/// The attribute that makes the panic of a test its expectation.
const EXPECTS_PANIC: &str = "should_panic";

/// TST-1: an assertion written in the body, or an expected panic.
pub(super) fn asserts(function: Source<'_>) -> bool {
    let Source { node, code } = function;
    let expected = attributes_above(function).any(|node| {
        let written = text(Source { node, code });
        written.contains(EXPECTS_PANIC)
    });
    let mut inside = descendants(node).into_iter();
    expected
        || inside.any(|node| {
            let name = node.child_by_field_name("macro");
            let called = name.map(|node| last_segment(text(Source { node, code })));
            called.is_some_and(|called| ASSERTIONS.lines().any(|known| known == called))
        })
}
