//! DLV-1: what `infrastructure/in/` may do besides mapping.

use super::contracts::layer;
use super::modules::{Between, reaches, stem};
use super::use_cases::{Judged, entries, is_case};
use super::{Function, Token, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const OUTER: &str = "infrastructure";
/// Where `in` stands in the path of a unit of a module.
const SIDE: usize = 4;
const INBOUND: &str = "in";
const OUTBOUND: &str = "out";
const MAPPER: &str = "mapper";
/// What ends the receiver that a call returns.
const RETURNED: &str = ")";
const COMPLEXITY: usize = 3;
/// A receiver, what joins it, a name and what follows.
const WINDOW: usize = 4;

/// Outside mappers a function stays simple and calls one use case; a mapper
/// calls none and nothing in `out/`.
pub fn delivery(units: &[Unit]) -> Report {
    let inbound = units.iter().filter(|unit| is_inbound(unit));
    let violations = inbound.flat_map(|unit| {
        let entries = called_by(Judging { unit, units });
        let judged = Judging {
            unit,
            units: &entries,
        };
        if stem(unit).ends_with(MAPPER) {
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

/// A unit and what it is judged against.
struct Judging<'held, Against: ?Sized> {
    unit: &'held Unit,
    units: &'held Against,
}

/// The entries of the use cases the unit names.
fn called_by<'held>(asked: Judging<'held, [Unit]>) -> BTreeSet<&'held str> {
    let Judging { unit, units } = asked;
    let cases = units.iter().filter(|other| is_case(other));
    let reached = cases.filter(|to| reaches(Between { from: unit, to }));
    let entered = reached.flat_map(|unit| entries(Judged { unit, units }));
    entered.collect()
}

/// A receiver, the entry called on it, and the line that tells returns apart.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Call<'held> {
    receiver: &'held str,
    entry: &'held str,
    line: usize,
}

impl Judging<'_, BTreeSet<&str>> {
    /// What the function calls by the name of an entry, one per receiver.
    fn called<'held>(&'held self, function: &Function) -> BTreeSet<Call<'held>> {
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

    fn call<'held>(&self, seen: &[&'held Token]) -> Option<Call<'held>> {
        let [receiver, way, entry, open] = seen else {
            return None;
        };
        let called = self.units.contains(entry.text.as_str()) && open.text == "(";
        let through = [".", "::"].contains(&way.text.as_str());
        let receiver = through
            .then_some(receiver.text.as_str())
            .unwrap_or_default();
        let line = (receiver == RETURNED)
            .then_some(entry.line)
            .unwrap_or_default();
        let entry = entry.text.as_str();
        (called && way.text != "fn").then_some(Call {
            receiver,
            entry,
            line,
        })
    }
}

fn handler(asked: Judging<'_, BTreeSet<&str>>) -> Vec<Violation> {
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

fn mapper(asked: Judging<'_, BTreeSet<&str>>) -> Vec<Violation> {
    let unit = asked.unit;
    let functions = unit.facts.measured().functions.iter();
    let calls = functions
        .into_iter()
        .any(|function| !asked.called(function).is_empty());
    let paths = &unit.facts.wiring().reach.paths;
    let outward = paths
        .iter()
        .any(|path| path.split("::").any(|segment| segment == OUTBOUND));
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
