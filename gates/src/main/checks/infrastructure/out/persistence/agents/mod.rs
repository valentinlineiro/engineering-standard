//! The agent environments of a repository: what `agents` states and what the
//! tree of the change shows.

pub mod frontmatter;
pub mod listing;
pub mod models;
pub mod recognition;
pub mod source;
pub mod workflows;
mod yaml;

use super::git::Git;
use super::sizes::Since;
use crate::checks::domain::agents::Environments;
use crate::checks::domain::shared::{ReadError, is_fixture};
use listing::{LIST, defined};
use recognition::{is_workflow, marks, uses};

pub(super) fn environments(since: Since<'_>) -> Result<Environments, ReadError> {
    let changed = since.unrenamed("--diff-filter=ACMT")?;
    let Since { git, commit } = since;
    let git = &git;
    Ok(Environments {
        found: found(git)?,
        changed,
        head: listed(Held {
            git,
            commit: "HEAD",
        })?,
        base: stated(Held { git, commit })?,
    })
}

struct Held<'held> {
    git: &'held Git<'held>,
    commit: &'held str,
}

/// The base states nothing when it holds no `agents` that can be read: else no
/// change could be assessed, the one that repairs it included.
fn stated(held: Held<'_>) -> Result<Vec<String>, ReadError> {
    let files = held.git.files(held.commit)?;
    if !files.iter().any(|path| path == LIST) {
        return Ok(Vec::new());
    }
    Ok(listed(held).unwrap_or_default())
}

/// git says which commit holds no `agents`.
fn listed(held: Held<'_>) -> Result<Vec<String>, ReadError> {
    let Held { git, commit } = held;
    defined(&git.text(format!("{commit}:{LIST}"))?)
}

/// The files of the change that a harness loads or that start one.
fn found(git: &Git<'_>) -> Result<Vec<String>, ReadError> {
    let files = git.files("HEAD")?.into_iter();
    let mut found = Vec::new();
    for path in files.filter(|path| !is_fixture(path)) {
        let started = is_workflow(&path) && uses(&git.text(format!("HEAD:{path}"))?);
        if started || marks(&path) {
            found.push(path);
        }
    }
    Ok(found)
}
