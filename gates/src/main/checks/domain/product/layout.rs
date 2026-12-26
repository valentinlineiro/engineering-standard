use super::{Stray, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::HashSet;

const PATTERNS: &str = include_str!("../../../../../../adapters/rust/layout");
const RESERVED: [&str; 7] = [
    "application",
    "catalogs",
    "composition",
    "domain",
    "infrastructure",
    "main",
    "shared",
];

pub struct Scanned<'held> {
    pub units: &'held [Unit],
    pub strays: &'held [Stray],
}

/// LAY-1: a source unit under `src/` that no layout path holds, and whatever
/// would take code out of its sight.
pub fn layout(found: Scanned<'_>) -> Report {
    let Scanned { units, strays } = found;
    let judged = units.iter().filter(|unit| unit.name().starts_with("src/"));
    let outside = judged.filter(|unit| is_outside(unit));
    let outside = outside.map(|unit| {
        violation(Misplaced {
            path: &unit.path,
            message: "outside the layout",
        })
    });
    let strays = strays.iter().map(|stray| {
        violation(Misplaced {
            path: &stray.path,
            message: stray.fault,
        })
    });
    Report {
        violations: outside.chain(strays).chain(pulled(units)).collect(),
    }
}

/// Code that runs where the layout has no place for it.
fn is_outside(unit: &Unit) -> bool {
    !unit.facts.form.shape.declares_only && !is_placed(unit.name())
}

struct Misplaced<'held> {
    path: &'held str,
    message: &'held str,
}

fn violation(found: Misplaced<'_>) -> Violation {
    let Misplaced { path, message } = found;
    let message = message.to_string();
    Finding { path, message }.under("LAY-1")
}

/// Code taken by path from a file that no check reads as a unit.
fn pulled(units: &[Unit]) -> Vec<Violation> {
    let known: HashSet<&str> = units.iter().map(|unit| unit.path.as_str()).collect();
    let mut found = Vec::new();
    for unit in units {
        let from = &unit.path;
        let strange = unit.facts.form.shape.pulls.iter().filter(|target| {
            let target = resolved(Pulled { from, target });
            !target.is_some_and(|path| known.contains(path.as_str()))
        });
        found.extend(strange.map(|_| unknown(from)));
    }
    found
}

fn unknown(path: &str) -> Violation {
    let message = "takes code from a file that is no unit";
    violation(Misplaced { path, message })
}

pub(super) struct Pulled<'held> {
    pub(super) from: &'held str,
    pub(super) target: &'held str,
}

/// The path a unit names, from the folder it sits in.
pub(super) fn resolved(asked: Pulled<'_>) -> Option<String> {
    let Pulled { from, target } = asked;
    if target.is_empty() {
        return None;
    }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in target.split('/') {
        match part {
            ".." => {
                parts.pop()?;
            }
            "." => {}
            named => parts.push(named),
        }
    }
    Some(parts.join("/"))
}

fn is_placed(name: &str) -> bool {
    let segments: Vec<&str> = name.split('/').collect();
    let patterns = PATTERNS.lines().filter(|line| !line.starts_with('#'));
    patterns
        .map(|pattern| pattern.split('/').collect::<Vec<_>>())
        .any(|pattern| {
            matches(Segments {
                pattern: &pattern,
                segments: &segments,
            })
        })
}

struct Segments<'held> {
    pattern: &'held [&'held str],
    segments: &'held [&'held str],
}

fn matches(asked: Segments<'_>) -> bool {
    let Segments { pattern, segments } = asked;
    let Some((wanted, pattern)) = pattern.split_first() else {
        return segments.is_empty();
    };
    if *wanted == "**" {
        return !segments.is_empty();
    }
    let Some((segment, segments)) = segments.split_first() else {
        return false;
    };
    let fits = match *wanted {
        "*" => true,
        "<name>" => !RESERVED.contains(segment),
        literal => literal == *segment,
    };
    fits && matches(Segments { pattern, segments })
}
