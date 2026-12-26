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

/// LAY-1: a source unit under `src/` that no layout path holds, and whatever
/// would take code out of its sight.
pub fn layout(found: (&[Unit], &[Stray])) -> Report {
    let (units, strays) = found;
    let judged = units.iter().filter(|unit| unit.name().starts_with("src/"));
    let outside = judged.filter(|unit| !unit.facts.shape.declares_only && !is_placed(unit.name()));
    let outside = outside.map(|unit| violation((&unit.path, "outside the layout")));
    let strays = strays
        .iter()
        .map(|stray| violation((&stray.path, stray.fault)));
    Report {
        violations: outside.chain(strays).chain(pulled(units)).collect(),
    }
}

fn violation(found: (&str, &str)) -> Violation {
    let (path, message) = found;
    let message = message.to_string();
    Finding { path, message }.under("LAY-1")
}

/// Code taken by path from a file that no check reads as a unit.
fn pulled(units: &[Unit]) -> Vec<Violation> {
    let known: HashSet<&str> = units.iter().map(|unit| unit.path.as_str()).collect();
    let mut found = Vec::new();
    for unit in units {
        let strange = unit.facts.shape.pulls.iter().filter(|target| {
            let target = resolved((&unit.path, target));
            !target.is_some_and(|path| known.contains(path.as_str()))
        });
        let message = "takes code from a file that is no unit";
        found.extend(strange.map(|_| violation((&unit.path, message))));
    }
    found
}

/// The path a unit names, from the folder it sits in.
fn resolved(asked: (&str, &str)) -> Option<String> {
    let (from, target) = asked;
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
        .any(|pattern| matches((&pattern, &segments)))
}

fn matches(asked: (&[&str], &[&str])) -> bool {
    let (pattern, segments) = asked;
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
    fits && matches((pattern, segments))
}
