//! What git holds staged, never the working copy: the two can differ.

use super::git::{Git, normalized, unreadable};
use crate::checks::domain::contents::Tracked;
use crate::checks::domain::shared::ReadError;
use std::path::Path;

const EXCEPTIONS: &str = "exceptions";
/// A submodule holds no content of its own; the text of a symbolic link is judged.
const SUBMODULE: &str = "160000";
const REGULAR: [&str; 2] = ["100644", "100755"];

struct Entry<'a> {
    mode: &'a str,
    blob: &'a str,
    path: &'a str,
}

pub(super) fn tracked(root: &Path) -> Result<Vec<Tracked>, ReadError> {
    let listed = staged(root)?;
    let entries = listed.split_terminator('\0').filter_map(entry);
    let files: Vec<Entry> = entries.filter(|found| found.mode != SUBMODULE).collect();
    let blobs: Vec<&str> = files.iter().map(|file| file.blob).collect();
    let contents = Git(root).blobs(&blobs)?;
    let found = files
        .into_iter()
        .zip(contents)
        .map(|(file, bytes)| Tracked {
            path: file.path.to_string(),
            blob: file.blob.to_string(),
            bytes,
        });
    Ok(found.collect())
}

/// No file is no exception; anything else than one plain file cannot be read.
pub(super) fn exceptions(root: &Path) -> Result<Vec<String>, ReadError> {
    let listed = staged(root)?;
    let entries = listed.split_terminator('\0').filter_map(entry);
    let found: Vec<Entry> = entries.filter(|found| is_exceptions(found.path)).collect();
    match found.as_slice() {
        [] => Ok(Vec::new()),
        [file] if file.path == EXCEPTIONS && REGULAR.contains(&file.mode) => lines((root, file)),
        _ => Err(unreadable("exceptions: not a plain file")),
    }
}

fn staged(root: &Path) -> Result<String, ReadError> {
    Git(root).output(&["ls-files", "-s", "-z"])
}

fn entry(line: &str) -> Option<Entry<'_>> {
    let (staged, path) = line.split_once('\t')?;
    let mut fields = staged.split(' ');
    let mode = fields.next()?;
    let blob = fields.next()?;
    Some(Entry { mode, blob, path })
}

fn is_exceptions(path: &str) -> bool {
    path.split('/').next() == Some(EXCEPTIONS)
}

fn lines(asked: (&Path, &Entry)) -> Result<Vec<String>, ReadError> {
    let (root, file) = asked;
    let text = Git(root).output(&["cat-file", "blob", file.blob])?;
    Ok(normalized(&text).lines().map(str::to_string).collect())
}
