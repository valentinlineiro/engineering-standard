//! Which module of a crate a unit is, and which ones it names.

use super::Unit;

const SOURCES: &str = "src/main/";
const ENTRY: &str = "mod";
/// The folders of `src/main/` that are no module.
const COMMON: [&str; 3] = [COMPOSITION, "shared", "catalogs"];
const COMPOSITION: &str = "composition";
const ROOT: &str = "crate";
const SAME: &str = "self";
const ABOVE: &str = "super";

/// The segments a unit is reached by: its path, without its `mod`.
pub(super) fn module(unit: &Unit) -> Vec<&str> {
    let name = unit.name();
    let name = name.strip_prefix(SOURCES).unwrap_or(name);
    let name = name.strip_suffix(".rs").unwrap_or(name);
    name.split('/')
        .filter(|segment| *segment != ENTRY)
        .collect()
}

/// Whether the unit wires the parts.
pub(super) fn is_wiring(unit: &Unit) -> bool {
    module(unit).first() == Some(&COMPOSITION)
}

/// The folder of a module the unit stands in: its layer.
pub(super) fn part(unit: &Unit) -> Option<&str> {
    module(unit).get(1).copied()
}

/// The module whose folder holds the unit.
pub(super) fn folder(unit: &Unit) -> Option<&str> {
    let name = unit.name().strip_prefix(SOURCES)?;
    let (first, _) = name.split_once('/')?;
    Some(first).filter(|first| !COMMON.contains(first))
}

/// The module a unit is part of: its folder, or the one the wiring is named for.
pub(super) fn owner(unit: &Unit) -> Option<&str> {
    let wired = match module(unit)[..] {
        [COMPOSITION, name, ..] => Some(name),
        _ => None,
    };
    folder(unit).or(wired)
}

pub(super) struct Written<'from, 'held> {
    pub from: &'from [&'held str],
    pub path: &'held str,
}

/// A written path from the root of the crate; a bare one starts at a child.
pub(super) fn resolved<'held>(written: Written<'_, 'held>) -> Vec<&'held str> {
    let Written { from, path } = written;
    let mut segments = path.split("::").peekable();
    let mut found = from.to_vec();
    if segments
        .next_if(|first| first.trim_start_matches('$') == ROOT)
        .is_some()
    {
        found.clear();
    }
    segments.next_if_eq(&SAME);
    while segments.next_if_eq(&ABOVE).is_some() {
        found.pop();
    }
    found.extend(segments);
    found
}

pub(super) struct Between<'held> {
    pub from: &'held Unit,
    pub to: &'held Unit,
}

/// Whether a unit names something in another of its product.
pub(super) fn reaches(asked: Between<'_>) -> bool {
    let Between { from, to } = asked;
    let here = module(from);
    let there = module(to);
    let paths = &from.facts.wiring().reach.paths;
    let same = from.root == to.root && from.path != to.path;
    same && paths.iter().any(|path| {
        let from = &here;
        resolved(Written { from, path }).starts_with(&there)
    })
}

/// The name a unit is reached by: its file, or the folder of its `mod.rs`.
pub(super) fn stem(unit: &Unit) -> &str {
    module(unit).last().copied().unwrap_or_default()
}
