//! The arms that take the failure of a `Result`, written or implied.

use super::branching::Found;
use super::sites::arms;
use super::syntax::text;
use crate::checks::domain::product::Mark;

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

/// The first line of what the node says.
fn mark(here: Found<'_>) -> Mark {
    let first = text(here.source()).lines().next();
    here.mark(first.unwrap_or_default())
}
