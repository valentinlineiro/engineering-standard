//! The arms that take the failure of a `Result`, written or implied.

use super::branching::Found;
use super::gives::formats;
use super::outcomes::Arm;
use super::sites::arms;
use super::syntax::{Source, last_segment, text};
use crate::checks::domain::product::Mark;
use tree_sitter::Node;

const TRANSLATION: &str = "map_err";

/// The arms of a node that drop the error.
pub(super) fn swallowed(found: Found<'_>) -> Vec<Mark> {
    let arms = arms(found.source()).into_iter();
    let dropped = arms.filter(|arm| !arm.keeps());
    dropped
        .map(|arm| {
            mark(Found {
                node: arm.at,
                ..found
            })
        })
        .collect()
}

/// The first arm or `map_err` of a node that formats the error.
pub(super) fn formatted(found: Found<'_>) -> Option<Mark> {
    let arm = arms(found.source()).into_iter().find(Arm::formats);
    let at = arm.map(|arm| arm.at).or_else(|| translation(found));
    at.map(|node| mark(Found { node, ..found }))
}

/// The first line of what the node says.
fn mark(here: Found<'_>) -> Mark {
    let first = text(here.source()).lines().next();
    here.mark(first.unwrap_or_default())
}

/// The function called, when the node gives `map_err` what formats.
fn translation(found: Found<'_>) -> Option<Node<'_>> {
    let call = found.node.kind() == "call_expression";
    let function = found
        .node
        .child_by_field_name("function")
        .filter(|_| call)?;
    let typed = function.child_by_field_name("function");
    let name = typed.unwrap_or(function);
    let said = |node| Source {
        node,
        ..found.source()
    };
    let named = last_segment(text(said(name)).rsplit('.').next()?) == TRANSLATION;
    let arguments = found.node.child_by_field_name("arguments")?;
    (named && formats(said(arguments))).then_some(function)
}
