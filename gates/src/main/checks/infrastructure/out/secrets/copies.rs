use std::fs;
use std::path::{Path, PathBuf};

use super::listing::Entry;
use super::places::{CONTENT, NAMES, STAGED};
use super::text::decoded;
use crate::checks::domain::shared::{ReadError, unreadable};
use crate::checks::infrastructure::out::persistence::git::Git;

pub(super) struct Copies<'held> {
    pub(super) root: &'held Path,
    pub(super) folder: &'held Path,
    pub(super) entries: &'held [Entry],
}

struct Version<'held> {
    tree: &'held Path,
    number: usize,
    entry: &'held Entry,
    content: Vec<u8>,
}

struct Written<'held> {
    path: PathBuf,
    content: &'held [u8],
}

/// Every version of every file in full and every path as a file, so the
/// scanner sees what no patch shows.
// ponytail: all blobs are held in memory; batch them if a history outgrows it.
pub(super) fn copied(asked: Copies<'_>) -> Result<PathBuf, ReadError> {
    let Copies {
        root,
        folder,
        entries,
    } = asked;
    let tree = folder.join("copies");
    fs::create_dir_all(tree.join(NAMES)).map_err(unreadable)?;
    let objects: Vec<&str> = entries.iter().map(|entry| entry.object.as_str()).collect();
    let contents = Git(root).blobs(&objects)?;
    for (number, (entry, content)) in entries.iter().zip(contents).enumerate() {
        copy(Version {
            tree: &tree,
            number,
            entry,
            content,
        })?;
    }
    Ok(tree)
}

/// The content at `content/<commit>/<path>` and the path at `names/<number>`.
fn copy(version: Version<'_>) -> Result<(), ReadError> {
    let Version {
        tree,
        number,
        entry,
        content,
    } = version;
    let commit = entry.commit.as_deref().unwrap_or(STAGED);
    write(Written {
        path: tree.join(CONTENT).join(commit).join(&entry.path),
        content: &decoded(content),
    })?;
    write(Written {
        path: tree.join(NAMES).join(number.to_string()),
        content: entry.path.as_bytes(),
    })
}

fn write(file: Written<'_>) -> Result<(), ReadError> {
    let Written { path, content } = file;
    let folder = path
        .parent()
        .ok_or_else(|| unreadable("a path has no folder"))?;
    fs::create_dir_all(folder).map_err(unreadable)?;
    fs::write(path, content).map_err(unreadable)
}
