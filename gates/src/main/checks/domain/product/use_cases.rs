//! UC-1: what a unit of `application/` may hold.

use super::Unit;
use super::naming::words;
use super::tested::is_use_case;
use crate::checks::domain::shared::{Finding, Report, Violation};

const BANNED: [&str; 7] = [
    "manager",
    "helper",
    "utility",
    "coordinator",
    "facade",
    "workflow",
    "saga",
];
const SERVICE: &str = "service";
/// A segment and the one it enters.
const PAIR: usize = 2;
const WAYS: [&str; 2] = ["super", "application"];

/// Each use case has one entry, depends on no other and says its purpose.
pub fn use_cases(units: &[Unit]) -> Report {
    let cases: Vec<&Unit> = units.iter().filter(|unit| is_case(unit)).collect();
    let violations = cases.iter().flat_map(|unit| {
        let mut found = entries(unit);
        found.extend(depended(Among {
            unit,
            cases: &cases,
        }));
        found.extend(named(unit));
        found
    });
    Report {
        violations: violations.collect(),
    }
}

/// A use case of production.
pub(super) fn is_case(unit: &Unit) -> bool {
    unit.name().starts_with("src/main/") && is_use_case(unit)
}

fn entries(unit: &Unit) -> Vec<Violation> {
    let count = unit.facts.wiring().offered.entries.len();
    let found = (count != 1).then(|| {
        let message = format!("a use case with {count} public entry points");
        broken(Broken { unit, message })
    });
    found.into_iter().collect()
}

struct Among<'held> {
    unit: &'held Unit,
    cases: &'held [&'held Unit],
}

fn depended(asked: Among<'_>) -> Vec<Violation> {
    let Among { unit, cases } = asked;
    let others = cases
        .iter()
        .filter(|other| other.root == unit.root && other.path != unit.path);
    let paths = &unit.facts.wiring().reach.paths;
    let reached = others
        .map(|other| stem(other))
        .filter(|stem| paths.iter().any(|path| leads(path).any(|to| to == *stem)));
    reached
        .map(|stem| {
            let message = format!("depends on the use case `{stem}`");
            broken(Broken { unit, message })
        })
        .collect()
}

/// The segments a path enters `application` or a sibling by.
fn leads(path: &str) -> impl Iterator<Item = &str> {
    let segments: Vec<&str> = path.split("::").collect();
    let entered = segments.windows(PAIR).filter_map(|pair| {
        let [way, to] = pair else {
            return None;
        };
        WAYS.contains(way).then_some(*to)
    });
    entered.collect::<Vec<_>>().into_iter()
}

/// The name a unit is reached by: its file, or the folder of its `mod.rs`.
fn stem(unit: &Unit) -> &str {
    let name = unit.name().trim_end_matches(".rs");
    let name = name.trim_end_matches("/mod");
    name.rsplit('/').next().unwrap_or(name)
}

fn named(unit: &Unit) -> Vec<Violation> {
    let names = unit.facts.declared.names.iter();
    names
        .filter(|name| is_banned(&name.text))
        .map(|name| {
            let message = format!("`{}` names no purpose", name.text);
            broken(Broken { unit, message })
        })
        .collect()
}

fn is_banned(name: &str) -> bool {
    let words = words(name);
    let service = words.last().is_some_and(|word| word == SERVICE);
    service || words.iter().any(|word| BANNED.contains(&word.as_str()))
}

struct Broken<'held> {
    unit: &'held Unit,
    message: String,
}

fn broken(found: Broken<'_>) -> Violation {
    let Broken { unit, message } = found;
    let path = &unit.path;
    Finding { path, message }.under("UC-1")
}
