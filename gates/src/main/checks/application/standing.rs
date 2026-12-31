//! The lines of `exceptions` a change did not add.

use super::rulebook::Asked;
use super::run_phase::Sources;

impl Sources {
    /// Without a base to read, every line counts as added by the change.
    pub(super) fn standing(&self, asked: &Asked) -> Vec<String> {
        let base = asked.base.as_deref();
        let lines = base.and_then(|base| self.changes.standing(base).ok());
        lines.unwrap_or_default()
    }
}
