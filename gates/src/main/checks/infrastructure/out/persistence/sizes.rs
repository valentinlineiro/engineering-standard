//! The lines each file of a change adds and removes, as git counts them.

use super::git::Git;
use crate::checks::domain::change::Size;
use crate::checks::domain::shared::{ReadError, unreadable};

/// The locks of the adapter: written by a tool, never part of a size.
const LOCKS: [&str; 1] = ["Cargo.lock"];

/// Added, removed and path.
const FIELDS: usize = 3;

const DIFF: [&str; 7] = [
    "diff",
    "-z",
    "--find-renames",
    "-l0",
    "--no-ext-diff",
    "--no-textconv",
    "--ignore-submodules=none",
];

/// A repository and the commit its change is measured from.
pub(super) struct Since<'held> {
    pub(super) git: Git<'held>,
    pub(super) commit: &'held str,
}

/// One kind of entry of the diff between the commit and the head.
struct Listed<'held> {
    format: &'held str,
    filter: &'held str,
}

impl Since<'_> {
    fn listed(&self, asked: Listed<'_>) -> Result<String, ReadError> {
        let Listed { format, filter } = asked;
        let mut arguments = DIFF.to_vec();
        arguments.extend([format, filter, self.commit, "HEAD"]);
        self.git.output(&arguments)
    }

    /// A file deleted counts as one line.
    fn deleted(&self) -> Result<Vec<Size>, ReadError> {
        let paths = self.listed(Listed {
            format: "--name-only",
            filter: "--diff-filter=D",
        })?;
        let paths = paths.split_terminator('\0').map(|path| Size {
            path: path.to_string(),
            lines: 1,
        });
        Ok(paths.collect())
    }

    fn kept(&self) -> Result<Vec<Size>, ReadError> {
        let numstat = self.listed(Listed {
            format: "--numstat",
            filter: "--diff-filter=d",
        })?;
        let mut records = numstat.split_terminator('\0');
        let mut sizes = Vec::new();
        while let Some(record) = records.next() {
            let mut size = size(record)?;
            if size.path.is_empty() {
                records.next().ok_or_else(cut)?;
                size.path = records.next().ok_or_else(cut)?.to_string();
                size.lines = size.lines.max(1);
            }
            sizes.push(size);
        }
        Ok(sizes)
    }
}

fn cut() -> ReadError {
    unreadable("the size of the change cannot be read")
}

/// One record of `--numstat -z`: a binary file has no lines, and a moved one
/// names its two paths after it.
fn size(record: &str) -> Result<Size, ReadError> {
    let mut fields = record.splitn(FIELDS, '\t');
    let added = fields.next().ok_or_else(cut)?;
    let removed = fields.next().ok_or_else(cut)?;
    let path = fields.next().ok_or_else(cut)?;
    let lines = [added, removed].map(|count| count.parse().unwrap_or(0));
    Ok(Size {
        path: path.to_string(),
        lines: lines.iter().sum(),
    })
}

fn is_lock(path: &str) -> bool {
    LOCKS.contains(&path.rsplit('/').next().unwrap_or(path))
}

pub(super) fn sizes(since: Since<'_>) -> Result<Vec<Size>, ReadError> {
    let mut found = since.kept()?;
    found.extend(since.deleted()?);
    found.retain(|size| !is_lock(&size.path));
    Ok(found)
}
