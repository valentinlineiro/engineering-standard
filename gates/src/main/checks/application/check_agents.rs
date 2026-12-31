use super::changes::Changes;
use super::rulebook::Asked;
use crate::checks::domain::coverage::assess::Ran;
use crate::checks::domain::shared::{ReadError, unreadable};

const LISTED: &[&str] = &["AGT-8"];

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

/// The base the change is compared with.
pub(super) fn based(asked: &Asked) -> Result<&str, ReadError> {
    let base = asked.base.as_deref();
    base.ok_or_else(|| unreadable("no base given"))
}
