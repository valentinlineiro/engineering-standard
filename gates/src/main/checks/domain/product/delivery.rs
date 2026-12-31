//! DLV-1: what `infrastructure/in/` may do besides mapping.

use super::contracts::layer;
use super::use_cases::is_case;
use super::{Function, Token, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const OUTER: &str = "infrastructure";
/// Where `in` stands in the path of a unit of a module.
const SIDE: usize = 4;
const INBOUND: &str = "in";
const OUTBOUND: &str = "out::";
const MAPPER: &str = "mapper.rs";
const COMPLEXITY: usize = 3;
/// A receiver, what joins it, a name and what follows.
const WINDOW: usize = 4;

/// Outside mappers a function stays simple and calls one use case; a mapper
/// calls none and nothing in `out/`.
pub fn delivery(units: &[Unit]) -> Report {
    let inbound = units.iter().filter(|unit| is_inbound(unit));
    let violations = inbound.flat_map(|unit| {
        let entries = entries(Among { unit, units });
        let judged = Judged {
            unit,
            entries: &entries,
        };
        if unit.name().ends_with(MAPPER) {
            return mapper(judged);
        }
        handler(judged)
    });
    Report {
        violations: violations.collect(),
    }
}

fn is_inbound(unit: &Unit) -> bool {
    let side = unit.name().split('/').nth(SIDE);
    unit.name().starts_with("src/main/") && layer(unit) == OUTER && side == Some(INBOUND)
}

struct Among<'held> {
    unit: &'held Unit,
    units: &'held [Unit],
}

/// The public entries of the use cases of the product of the unit.
fn entries<'held>(asked: Among<'held>) -> BTreeSet<&'held str> {
    let product = asked
        .units
        .iter()
        .filter(|other| other.root == asked.unit.root && is_case(other));
    product
        .flat_map(|other| &other.facts.wiring().offered.entries)
        .map(String::as_str)
        .collect()
}

struct Judged<'held> {
    unit: &'held Unit,
    entries: &'held BTreeSet<&'held str>,
}

impl Judged<'_> {
    /// What the function calls by the name of an entry, one per receiver.
    fn called<'held>(&'held self, function: &Function) -> BTreeSet<(&'held str, &'held str)> {
        let lines = function.line..function.line + function.size.lines;
        let tokens = &self.unit.facts.measured().tokens;
        let within: Vec<&Token> = tokens
            .iter()
            .filter(|token| lines.contains(&token.line))
            .collect();
        within
            .windows(WINDOW)
            .filter_map(|seen| self.call(seen))
            .collect()
    }

    /// The receiver and the entry, when the tokens call one.
    fn call<'held>(&self, seen: &[&'held Token]) -> Option<(&'held str, &'held str)> {
        let [receiver, way, entry, open] = seen else {
            return None;
        };
        let called = self.entries.contains(entry.text.as_str()) && open.text == "(";
        let through = (way.text == ".").then_some(receiver.text.as_str());
        (called && way.text != "fn").then(|| (through.unwrap_or_default(), entry.text.as_str()))
    }
}

fn handler(asked: Judged<'_>) -> Vec<Violation> {
    let functions = asked.unit.facts.measured().functions.iter();
    let found = functions.flat_map(|function| {
        let complexity = function.size.complexity;
        let branchy = (complexity > COMPLEXITY).then(|| {
            format!("complexity {complexity} in `in/`, limit {COMPLEXITY} outside a mapper")
        });
        let count = asked.called(function).len();
        let greedy = (count > 1).then(|| format!("calls {count} use cases"));
        let line = function.line;
        let said = branchy.into_iter().chain(greedy);
        said.map(move |said| format!("line {line}: {said}"))
    });
    let unit = asked.unit;
    found
        .map(|message| broken(Broken { unit, message }))
        .collect()
}

fn mapper(asked: Judged<'_>) -> Vec<Violation> {
    let unit = asked.unit;
    let functions = unit.facts.measured().functions.iter();
    let calls = functions
        .into_iter()
        .any(|function| !asked.called(function).is_empty());
    let paths = &unit.facts.wiring().reach.paths;
    let outward = paths.iter().any(|path| path.contains(OUTBOUND));
    let calling = calls.then(|| "a mapper calls a use case".to_string());
    let leaving = outward.then(|| "a mapper depends on `out/`".to_string());
    let said = calling.into_iter().chain(leaving);
    said.map(|message| broken(Broken { unit, message }))
        .collect()
}

struct Broken<'held> {
    unit: &'held Unit,
    message: String,
}

fn broken(found: Broken<'_>) -> Violation {
    let Broken { unit, message } = found;
    let path = &unit.path;
    Finding { path, message }.under("DLV-1")
}
