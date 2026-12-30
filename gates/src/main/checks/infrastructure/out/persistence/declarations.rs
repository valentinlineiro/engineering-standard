//! The change records a repository's head holds and its base does not.

use super::declaration::{Unread, declaration, unread};
use super::git::Git;
use super::markdown::Source;
use super::sizes::Since;
use crate::checks::domain::change::Declaration;
use crate::checks::domain::shared::{ReadError, is_declaration};

/// How git starts the mode of a file that is not a link or a submodule.
const REGULAR: &str = "100";

pub(super) fn added(since: Since<'_>) -> Result<Vec<Declaration>, ReadError> {
    let Since { git, commit } = since;
    let base = git.files(commit)?;
    let head = git.files("HEAD")?;
    let records = head.into_iter().filter(|path| is_declaration(path));
    let added = records.filter(|path| !base.contains(path));
    let git = &git;
    added.map(|path| declared(Held { git, path })).collect()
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
