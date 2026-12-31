//! UC-1: what a unit of `application/` may hold.

use super::Unit;
use super::contracts::layer;
use super::modules::{Between, reaches, stem};
use super::naming::words;
use super::tested::is_use_case;
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const APPLICATION: &str = "application";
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

/// Each use case has one entry, depends on no other and says its purpose.
pub fn use_cases(units: &[Unit]) -> Report {
    let cases: Vec<&Unit> = units.iter().filter(|unit| is_case(unit)).collect();
    let violations = cases.iter().flat_map(|unit| {
        let mut found = counted(Judged { unit, units });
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

pub(super) struct Judged<'held> {
    pub unit: &'held Unit,
    pub units: &'held [Unit],
}

/// The names a use case is entered by: a method of a trait counts when the
/// trait is a contract of its application.
pub(super) fn entries<'held>(asked: Judged<'held>) -> Vec<&'held str> {
    let contracts = contracts(Judged {
        unit: asked.unit,
        units: asked.units,
    });
    let wiring = asked.unit.facts.wiring();
    let offered = wiring.offered.entries.iter();
    let entered = offered.filter(|entry| {
        let contract = entry.contract.as_deref();
        contract.is_none_or(|contract| contracts.contains(contract))
    });
    entered.map(|entry| entry.name.as_str()).collect()
}

/// The names of the application contracts of the product of a unit.
fn contracts<'held>(asked: Judged<'held>) -> BTreeSet<&'held str> {
    let product = asked
        .units
        .iter()
        .filter(|other| other.root == asked.unit.root && layer(other) == APPLICATION);
    product
        .flat_map(|other| &other.facts.wiring().offered.contracts)
        .map(|found| found.text.as_str())
        .collect()
}

fn counted(asked: Judged<'_>) -> Vec<Violation> {
    let unit = asked.unit;
    let count = entries(asked).len();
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
    let reached = cases
        .iter()
        .filter(|to| reaches(Between { from: unit, to }));
    reached
        .map(|other| {
            let message = format!("depends on the use case `{}`", stem(other));
            broken(Broken { unit, message })
        })
        .collect()
}

/// The names of its types and of its file.
fn named(unit: &Unit) -> Vec<Violation> {
    let names = unit.facts.declared.names.iter();
    let types = names.filter(|name| name.role.is_grouping());
    let types = types.map(|name| name.text.as_str());
    let banned: BTreeSet<&str> = types
        .chain([stem(unit)])
        .filter(|name| is_banned(name))
        .collect();
    banned
        .into_iter()
        .map(|name| {
            let message = format!("`{name}` names no purpose");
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
