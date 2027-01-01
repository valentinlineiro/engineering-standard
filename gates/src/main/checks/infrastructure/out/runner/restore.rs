//! The tree of the change with its production code as the base has it.

use super::nextest::{self, Run};
use crate::checks::application::runner::Unfixed;
use crate::checks::domain::change::Rerun;
use crate::checks::domain::shared::ReadError;
use crate::checks::infrastructure::out::persistence::git::Git;

pub(super) struct Restoring<'held> {
    pub run: Run<'held>,
    pub unfixed: Unfixed<'held>,
}

pub(super) fn without(restoring: Restoring<'_>) -> Result<Rerun, ReadError> {
    let Restoring { run, unfixed } = restoring;
    let tree = nextest::cloned(&run)?;
    let base = Git(run.root).merge_base(unfixed.base)?;
    let git = Git(&tree);
    for folder in unfixed.fix.restored {
        let source = format!("--source={base}");
        git.output(&["restore", &source, "--staged", "--worktree", "--", folder])?;
    }
    nextest::ran(run)
}
