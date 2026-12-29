use std::collections::HashSet;

use crate::checks::domain::shared::{ReadError, unreadable};

const SUBMODULE: &str = "160000";

/// A version of a file: its content, where it is and the commit that wrote
/// it, when one did.
#[derive(Debug, PartialEq)]
pub struct Entry {
    pub object: String,
    pub path: String,
    pub commit: Option<String>,
}

struct Raw<'held> {
    header: &'held str,
    path: Option<&'held str>,
    commit: Option<&'held str>,
}

/// The entries of a `--raw -z` listing: each is a header and its path, after
/// the commit that wrote them when the listing names commits.
pub fn entries(listed: &str) -> Result<Vec<Entry>, ReadError> {
    let fields = listed.split_terminator('\0');
    let mut fields = fields.map(|field| field.trim_start_matches('\n'));
    let mut commit = None;
    let mut entries = Vec::new();
    while let Some(header) = fields.next() {
        if !header.starts_with(':') {
            commit = Some(header).filter(|named| !named.is_empty()).or(commit);
            continue;
        }
        let path = fields.next();
        entries.extend(entry(Raw {
            header,
            path,
            commit,
        })?);
    }
    Ok(entries)
}

/// The header is `:<mode> <mode> <object> <object> <status>`.
fn entry(raw: Raw<'_>) -> Result<Option<Entry>, ReadError> {
    let Raw {
        header,
        path,
        commit,
    } = raw;
    let mut parts = header.split(' ').skip(1);
    let mode = parts.next();
    let object = parts.nth(1);
    let (Some(mode), Some(object), Some(path)) = (mode, object, path) else {
        return Err(unreadable("the files of the repository cannot be listed"));
    };
    Ok((mode != SUBMODULE).then(|| Entry {
        object: object.to_string(),
        path: path.to_string(),
        commit: commit.map(str::to_string),
    }))
}

/// The first of the entries with each content and path.
pub fn distinct(entries: Vec<Entry>) -> Vec<Entry> {
    let mut seen = HashSet::new();
    let entries = entries.into_iter();
    let first = entries.filter(|entry| seen.insert((entry.object.clone(), entry.path.clone())));
    first.collect()
}
