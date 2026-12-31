//! The lines each file of a change adds and removes, as git counts them.

use super::git::Git;
use crate::checks::domain::change::Size;
use crate::checks::domain::shared::{ReadError, unreadable};

/// The locks of the adapter: written by a tool, never part of a size.
const LOCKS: [&str; 1] = ["gates/Cargo.lock"];

/// Attributes are read from the empty tree: no `.gitattributes` a change brings
/// can make git take its text for binary and count no lines.
const NO_ATTRIBUTES: &str = "--attr-source=4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Added, removed and path.
const FIELDS: usize = 3;

const DIFF: [&str; 8] = [
    NO_ATTRIBUTES,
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

    fn paths(&self, filter: &str) -> Result<Vec<String>, ReadError> {
        let listed = self.listed(Listed {
            format: "--name-only",
            filter,
        })?;
        Ok(listed.split_terminator('\0').map(str::to_string).collect())
    }

    /// The files of the diff with a moved one read as removed and added: a
    /// change record is new even when git reads it as another file moved.
    pub(super) fn unrenamed(&self, filter: &str) -> Result<Vec<String>, ReadError> {
        let mut arguments = DIFF.to_vec();
        arguments.extend(["--no-renames", "--name-only", filter]);
        arguments.extend([self.commit, "HEAD"]);
        let listed = self.git.output(&arguments)?;
        Ok(listed.split_terminator('\0').map(str::to_string).collect())
    }

    /// A file deleted counts as one line.
    fn deleted(&self) -> Result<Vec<Size>, ReadError> {
        let paths = self.paths("--diff-filter=D")?;
        let sizes = paths.into_iter().map(|path| Size {
            path,
            lines: 1,
            added: false,
            deleted: true,
        });
        Ok(sizes.collect())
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

/// git writes a dash for the lines of a binary file.
fn counted(count: &str) -> Result<usize, ReadError> {
    let count = if count == "-" { "0" } else { count };
    parsed(count)
}

fn parsed(count: &str) -> Result<usize, ReadError> {
    count.parse().map_err(|_| cut())
}

/// One record of `--numstat -z`: a binary file has no lines, and a moved one
/// names its two paths after it.
fn size(record: &str) -> Result<Size, ReadError> {
    let mut fields = record.splitn(FIELDS, '\t');
    let added = fields.next().ok_or_else(cut)?;
    let removed = fields.next().ok_or_else(cut)?;
    let path = fields.next().ok_or_else(cut)?;
    let lines = [counted(added)?, counted(removed)?];
    Ok(Size {
        path: path.to_string(),
        lines: lines.iter().sum(),
        added: false,
        deleted: false,
    })
}

pub(super) fn sizes(since: Since<'_>) -> Result<Vec<Size>, ReadError> {
    let added = since.unrenamed("--diff-filter=A")?;
    let mut found = since.kept()?;
    for size in &mut found {
        size.added = added.contains(&size.path);
    }
    found.extend(since.deleted()?);
    found.retain(|size| !LOCKS.contains(&size.path.as_str()));
    Ok(found)
}
