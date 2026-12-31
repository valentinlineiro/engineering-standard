//! Which module of a crate a unit is, and which ones it names.

use super::Unit;

const SOURCES: &str = "src/main/";
const ENTRY: &str = "mod";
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

pub(super) struct Written<'held> {
    pub from: &'held [&'held str],
    pub path: &'held str,
}

/// A written path from the root of the crate; a bare one starts at a child.
pub(super) fn resolved<'held>(written: Written<'held>) -> Vec<&'held str> {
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
