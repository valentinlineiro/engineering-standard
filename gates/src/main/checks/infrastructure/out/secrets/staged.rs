use std::fs;
use std::path::{Path, PathBuf};

use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::persistence::git::Git;

const LISTING: [&str; 7] = [
    "diff",
    "--cached",
    "--raw",
    "-z",
    "--no-abbrev",
    "--no-renames",
    "--diff-filter=ACMT",
];
const SUBMODULE: &str = "160000";

pub(super) struct Copy<'held> {
    pub(super) root: &'held Path,
    pub(super) folder: &'held Path,
}

struct Entry<'held> {
    object: &'held str,
    path: &'held str,
}

/// The staged content of the files the change adds or writes, as a tree of
/// its own, so the scanner sees each path.
pub(super) fn copied(asked: Copy<'_>) -> Result<PathBuf, ReadError> {
    let Copy { root, folder } = asked;
    let tree = folder.join("staged");
    fs::create_dir(&tree).map_err(unreadable)?;
    let listed = Git(root).output(&LISTING)?;
    let entries = entries(&listed)?;
    let objects: Vec<&str> = entries.iter().map(|entry| entry.object).collect();
    let contents = Git(root).blobs(&objects)?;
    for (entry, content) in entries.iter().zip(contents) {
        let path = tree.join(entry.path);
        fs::create_dir_all(path.parent().unwrap_or(&tree)).map_err(unreadable)?;
        fs::write(path, content).map_err(unreadable)?;
    }
    Ok(tree)
}

/// Each entry is `:<mode> <mode> <object> <object> <status>`, then its path.
fn entries(listed: &str) -> Result<Vec<Entry<'_>>, ReadError> {
    let mut fields = listed.split_terminator('\0');
    let mut entries = Vec::new();
    while let Some(header) = fields.next() {
        let mut parts = header.split(' ').skip(1);
        let mode = parts.next();
        let object = parts.nth(1);
        let path = fields.next();
        let (Some(mode), Some(object), Some(path)) = (mode, object, path) else {
            return Err(unreadable("the staged files cannot be listed"));
        };
        if mode != SUBMODULE {
            entries.push(Entry { object, path });
        }
    }
    Ok(entries)
}
