//! The unit a path of Clippy names.

use crate::checks::domain::product::{Discarded, Unit};
use crate::checks::domain::shared::{ReadError, unreadable};
use std::path::{Component, Path, PathBuf};

/// Where a path of Clippy is looked for.
#[derive(Clone, Copy)]
pub(super) struct Place<'held> {
    pub units: &'held [Unit],
    pub base: &'held Path,
    pub tree: &'held Path,
}

pub(super) struct Placing<'held> {
    pub found: Vec<Discarded>,
    pub place: Place<'held>,
}

/// Each finding at its unit; none for a file the copy does not hold, as what a
/// build script writes.
pub(super) fn placed(asked: Placing<'_>) -> Result<Vec<Discarded>, ReadError> {
    let Placing { found, place } = asked;
    let held = found.into_iter().filter(|found| {
        let said = Path::new(&found.path);
        !said.is_absolute() || said.starts_with(place.tree)
    });
    let placed = held.map(|found| at_unit(At { found, place }));
    placed.collect()
}

struct At<'held> {
    found: Discarded,
    place: Place<'held>,
}

fn at_unit(asked: At<'_>) -> Result<Discarded, ReadError> {
    let At { found, place } = asked;
    let named = from_root(Said {
        path: Path::new(&found.path),
        place,
    })?;
    let mut units = place.units.iter().map(|unit| &unit.path);
    let path = units.find(|unit| Path::new(unit) == named).cloned();
    let lost = || unreadable(format!("{}: reported by Clippy, in no unit", found.path));
    let path = path.ok_or_else(lost)?;
    Ok(Discarded { path, ..found })
}

struct Said<'held> {
    path: &'held Path,
    place: Place<'held>,
}

/// Cargo writes a path from the workspace root, or in full when outside it.
fn from_root(said: Said<'_>) -> Result<PathBuf, ReadError> {
    let Said { path, place } = said;
    if path.is_absolute() {
        let tree = place.tree;
        return inside(Held { path, tree }).map(|inside| normalized(&inside));
    }
    Ok(normalized(&place.base.join(path)))
}

pub(super) struct Held<'held> {
    pub path: &'held Path,
    pub tree: &'held Path,
}

/// The path from the root of the copy.
pub(super) fn inside(held: Held<'_>) -> Result<PathBuf, ReadError> {
    held.path
        .strip_prefix(held.tree)
        .map(Path::to_path_buf)
        .map_err(|error| unreadable(error.to_string()))
}

/// Without the `..` a module included by path leaves.
fn normalized(path: &Path) -> PathBuf {
    let mut kept = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => drop(kept.pop()),
            Component::CurDir => {}
            other => kept.push(other),
        }
    }
    kept
}
