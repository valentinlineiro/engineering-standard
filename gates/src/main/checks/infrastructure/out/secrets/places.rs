use std::collections::HashSet;

use super::listing::Entry;
use crate::checks::domain::secrets::Leak;
use crate::checks::domain::shared::{ReadError, is_fixture, unreadable};

/// The folder of the copied contents, one folder for each commit inside.
pub const CONTENT: &str = "content";
/// The folder of the copied paths, one file for each entry.
pub const NAMES: &str = "names";
/// The folder of the contents no commit holds.
pub const STAGED: &str = "staged";

const HIDDEN: &str = "(a path holding a secret)";

pub struct Found<'held> {
    /// What the scan of the copies found, at the place of each copy.
    pub copied: Vec<Leak>,
    /// What the scan of the history found.
    pub patched: Vec<Leak>,
    pub entries: &'held [Entry],
}

struct Placed {
    leak: Leak,
    named: bool,
}

/// Each secret once, at its place in the repository. A path that holds a
/// secret is never written.
pub fn placed(found: Found<'_>) -> Result<Vec<Leak>, ReadError> {
    let Found {
        copied,
        patched,
        entries,
    } = found;
    let mut placed = Vec::new();
    for leak in copied {
        placed.extend(at(Copied { leak, entries })?);
    }
    let named = placed.iter().filter(|found| found.named);
    let hidden: HashSet<String> = named.filter_map(|found| found.leak.path.clone()).collect();
    let leaks = placed.into_iter().map(|found| found.leak).chain(patched);
    Ok(once(leaks.map(|leak| {
        veiled(Veil {
            leak,
            hidden: &hidden,
        })
    })))
}

struct Copied<'held> {
    leak: Leak,
    entries: &'held [Entry],
}

fn numbered(entry: &str) -> Result<usize, ReadError> {
    entry.parse().map_err(|_| lost())
}

/// The copy is `names/<entry>` or `content/<commit>/<path>`.
fn at(copy: Copied<'_>) -> Result<Option<Placed>, ReadError> {
    let Copied { leak, entries } = copy;
    let place = leak.path.clone().ok_or_else(lost)?;
    let (folder, rest) = place.split_once('/').ok_or_else(lost)?;
    if folder == NAMES {
        let entry = entries.get(numbered(rest)?);
        return Ok(in_name(Named {
            leak,
            entry: entry.ok_or_else(lost)?,
        }));
    }
    let (commit, path) = rest.split_once('/').ok_or_else(lost)?;
    let leak = Leak {
        commit: (commit != STAGED).then(|| commit.to_string()),
        path: Some(path.to_string()),
        ..leak
    };
    Ok(Some(Placed { leak, named: false }))
}

struct Named<'held> {
    leak: Leak,
    entry: &'held Entry,
}

/// A secret in a path, unless the path is a fixture's.
fn in_name(found: Named<'_>) -> Option<Placed> {
    let Named { leak, entry } = found;
    let leak = Leak {
        path: Some(entry.path.clone()),
        commit: entry.commit.clone(),
        ..leak
    };
    let named = !is_fixture(&entry.path);
    named.then_some(Placed { leak, named })
}

fn lost() -> ReadError {
    unreadable("a secret was found at no known place")
}

struct Veil<'held> {
    leak: Leak,
    hidden: &'held HashSet<String>,
}

fn veiled(veil: Veil<'_>) -> Leak {
    let Veil { leak, hidden } = veil;
    let holds = leak.path.as_ref().is_some_and(|path| hidden.contains(path));
    let path = if holds {
        Some(HIDDEN.to_string())
    } else {
        leak.path
    };
    Leak { path, ..leak }
}

fn once(leaks: impl Iterator<Item = Leak>) -> Vec<Leak> {
    let mut kept: Vec<Leak> = Vec::new();
    for leak in leaks {
        if !kept.contains(&leak) {
            kept.push(leak);
        }
    }
    kept
}
