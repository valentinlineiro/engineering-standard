use super::git::{Git, unreadable};
use crate::checks::domain::contents::Tracked;
use crate::checks::domain::shared::ReadError;
use std::path::Path;

/// Symbolic links and submodules hold no content of their own.
const NOT_FILES: [&str; 2] = ["120000", "160000"];

pub(super) fn tracked(root: &Path) -> Result<Vec<Tracked>, ReadError> {
    let listed = Git(root).output(&["ls-files", "-s", "-z"])?;
    let entries = listed.split_terminator('\0').filter_map(entry);
    let present = entries.filter(|found| root.join(found.0).exists());
    present.map(|found| read((root, found))).collect()
}

fn entry(line: &str) -> Option<(&str, &str)> {
    let (staged, path) = line.split_once('\t')?;
    let mut fields = staged.split(' ');
    let mode = fields.next()?;
    let blob = fields.next()?;
    (!NOT_FILES.contains(&mode)).then_some((path, blob))
}

fn read(asked: (&Path, (&str, &str))) -> Result<Tracked, ReadError> {
    let (root, (path, blob)) = asked;
    let bytes = std::fs::read(root.join(path));
    Ok(Tracked {
        path: path.to_string(),
        blob: blob.to_string(),
        bytes: bytes.map_err(|error| unreadable(format!("{path}: {error}")))?,
    })
}
