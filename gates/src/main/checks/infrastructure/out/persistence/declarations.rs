//! The change records a change adds to its base, and those of the base it
//! amends.

use super::declaration::{Unread, declaration, proof, unread};
use super::git::Git;
use super::markdown::Source;
use super::sizes::Since;
use crate::checks::domain::change::{Amended, Declaration, Records};
use crate::checks::domain::shared::{ReadError, is_declaration};

/// How git starts the mode of a file that is not a link or a submodule.
const REGULAR: &str = "100";

/// The change records a change adds or amends.
pub(super) fn touched(since: Since<'_>) -> Result<Records, ReadError> {
    Ok(Records {
        declarations: added(&since)?,
        amended: amended(&since)?,
        ..Records::default()
    })
}

fn added(since: &Since<'_>) -> Result<Vec<Declaration>, ReadError> {
    let Since { git, commit } = since;
    let base = git.files(commit)?;
    let head = git.files("HEAD")?;
    let records = head.into_iter().filter(|path| is_declaration(path));
    let added = records.filter(|path| !base.contains(path));
    added.map(|path| declared(Held { git, path })).collect()
}

/// Every file the base holds under `changes/` and the head no longer as it was.
fn amended(since: &Since<'_>) -> Result<Vec<Amended>, ReadError> {
    let changed = since.unrenamed("--diff-filter=a")?;
    let records = changed.into_iter().filter(|path| is_declaration(path));
    records
        .map(|path| rewritten(Rewritten { since, path }))
        .collect()
}

struct Rewritten<'held> {
    since: &'held Since<'held>,
    path: String,
}

fn rewritten(asked: Rewritten<'_>) -> Result<Amended, ReadError> {
    let Rewritten { since, path } = asked;
    let git = &since.git;
    let after = declared(Held {
        git,
        path: path.clone(),
    })?;
    let before = git.text(format!("{}:{path}", since.commit)).ok();
    let kept = after.faults.is_empty() && {
        let head = proof(&git.text(format!("HEAD:{path}"))?);
        before.is_some_and(|text| proof(&text) == head)
    };
    Ok(Amended { path, kept })
}

struct Held<'held> {
    git: &'held Git<'held>,
    path: String,
}

/// One record. A file that cannot be one is its own fault, so that the other
/// checks of the change still run.
fn declared(held: Held<'_>) -> Result<Declaration, ReadError> {
    let entry = held.git.output(&["ls-tree", "HEAD", "--", &held.path])?;
    if !entry.starts_with(REGULAR) {
        let fault = "not a regular file";
        let path = held.path;
        return Ok(unread(Unread { path, fault }));
    }
    Ok(written(held))
}

fn written(held: Held<'_>) -> Declaration {
    match held.git.text(format!("HEAD:{}", held.path)) {
        Ok(text) => declaration(Source {
            path: held.path,
            text,
        }),
        Err(_) => unread(Unread {
            path: held.path,
            fault: "cannot be read",
        }),
    }
}
