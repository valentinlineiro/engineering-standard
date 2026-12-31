use super::changes::Changes;
use super::rulebook::Asked;
use crate::checks::domain::agents::unfixed;
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::shared::{ReadError, unreadable};

const LISTED: &[&str] = &["AGT-8"];
const FIXED: &[&str] = &["AGT-4"];

/// What to compare and who reads it.
pub(super) struct Compared<'held> {
    pub(super) changes: &'held dyn Changes,
    pub(super) asked: &'held Asked,
}

/// The rules judged on the agent environments.
pub(super) fn check_agents(compared: Compared<'_>) -> Ran {
    let Compared { changes, asked } = compared;
    let found = based(asked).and_then(|base| changes.environments(base));
    Ran {
        rules: LISTED,
        outcome: found.map(|found| found.unlisted()),
    }
}

/// The rules judged on what the environments are built from.
pub(super) fn check_components(changes: &dyn Changes) -> Ran {
    let named = changes.components();
    Ran {
        rules: FIXED,
        outcome: named.map(|named| unfixed(&named)),
    }
}

/// The base the change is compared with.
pub(super) fn based(asked: &Asked) -> Result<&str, ReadError> {
    let base = asked.base.as_deref();
    base.ok_or_else(|| unreadable("no base given"))
}
