//! The arms that take the failure of a `Result`, written or implied.

use super::branching::Found;
use super::formatting::formats;
use super::outcomes::Arm;
use super::sites::arms;
use super::syntax::{Source, text};
use crate::checks::domain::product::Mark;
use tree_sitter::Node;

/// The calls that hand the error to what they are given.
const TRANSLATIONS: [&str; 3] = ["map_err", "or_else", "inspect_err"];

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

/// The arms of a node and its call that format the error.
pub(super) fn formatted(found: Found<'_>) -> Vec<Mark> {
    let arms = arms(found.source()).into_iter().filter(Arm::formats);
    let at = arms.map(|arm| arm.at).chain(translation(found));
    at.map(|node| mark(Found { node, ..found })).collect()
}

/// The first line of what the node says.
fn mark(here: Found<'_>) -> Mark {
    let first = text(here.source()).lines().next();
    here.mark(first.unwrap_or_default())
}

/// The name called, when the call is given what formats the error.
fn translation(found: Found<'_>) -> Option<Node<'_>> {
    let function = found.node.child_by_field_name("function")?;
    let typed = function.child_by_field_name("function");
    let called = typed.unwrap_or(function);
    let part = |field| called.child_by_field_name(field);
    let name = part("field").or_else(|| part("name")).unwrap_or(called);
    let said = |node| {
        text(Source {
            node,
            ..found.source()
        })
    };
    let arguments = found.node.child_by_field_name("arguments")?;
    let taken = TRANSLATIONS.contains(&said(name)) && !takes_nothing(arguments);
    let formatting = formats(Source {
        node: arguments,
        ..found.source()
    });
    (taken && formatting).then_some(name)
}

/// A closure with no parameter, as `or_else` on an `Option` takes.
fn takes_nothing(arguments: Node<'_>) -> bool {
    let closure = arguments.named_child(0);
    let parameters = closure.and_then(|closure| closure.child_by_field_name("parameters"));
    parameters.is_some_and(|parameters| parameters.named_child_count() == 0)
}
