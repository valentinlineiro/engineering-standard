//! The lines each file of a change adds and removes, as git counts them.

use super::git::Git;
use crate::checks::domain::change::Size;
use crate::checks::domain::shared::{ReadError, unreadable};

/// The locks of the adapter: written by a tool, never part of a size.
const LOCKS: [&str; 1] = ["Cargo.lock"];

const DIFF: [&str; 7] = [
    "diff",
    "-z",
    "--find-renames",
    "-l0",
    "--no-ext-diff",
    "--no-textconv",
    "--ignore-submodules=none",
];

/// One kind of entry of the diff between a commit and the head.
struct Listed<'held> {
    commit: &'held str,
    format: &'held str,
    filter: &'held str,
}

fn listed(git: &Git<'_>, asked: Listed<'_>) -> Result<String, ReadError> {
    let Listed {
        commit,
        format,
        filter,
    } = asked;
    let mut arguments = DIFF.to_vec();
    arguments.extend([format, filter, commit, "HEAD"]);
    git.output(&arguments)
}

/// A file deleted counts as one line.
fn deleted(git: &Git<'_>, commit: &str) -> Result<Vec<Size>, ReadError> {
    let asked = Listed {
        commit,
        format: "--name-only",
        filter: "--diff-filter=D",
    };
    let paths = listed(git, asked)?;
    let paths = paths.split_terminator('\0').map(|path| Size {
        path: path.to_string(),
        lines: 1,
    });
    Ok(paths.collect())
}

/// The lines added and removed; a binary file has none.
fn counted(added: &str, removed: &str) -> usize {
    let lines = [added, removed].map(|count| count.parse().unwrap_or(0));
    lines.iter().sum()
}

/// The records of `--numstat -z`; a moved file names its two paths after it.
fn kept(numstat: &str) -> Result<Vec<Size>, ReadError> {
    let cut = || unreadable("the size of the change cannot be read");
    let mut records = numstat.split_terminator('\0');
    let mut sizes = Vec::new();
    while let Some(record) = records.next() {
        let mut fields = record.splitn(3, '\t');
        let added = fields.next().ok_or_else(cut)?;
        let removed = fields.next().ok_or_else(cut)?;
        let mut path = fields.next().ok_or_else(cut)?;
        let mut lines = counted(added, removed);
        if path.is_empty() {
            records.next().ok_or_else(cut)?;
            path = records.next().ok_or_else(cut)?;
            lines = lines.max(1);
        }
        sizes.push(Size {
            path: path.to_string(),
            lines,
        });
    }
    Ok(sizes)
}

fn is_lock(path: &str) -> bool {
    LOCKS.contains(&path.rsplit('/').next().unwrap_or(path))
}

pub(super) fn sizes(git: &Git<'_>, commit: &str) -> Result<Vec<Size>, ReadError> {
    let asked = Listed {
        commit,
        format: "--numstat",
        filter: "--diff-filter=d",
    };
    let mut found = kept(&listed(git, asked)?)?;
    found.extend(deleted(git, commit)?);
    found.retain(|size| !is_lock(&size.path));
    Ok(found)
}
