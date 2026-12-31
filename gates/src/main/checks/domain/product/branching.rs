use super::bans::is_core;
use super::{Mark, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::{BTreeMap, BTreeSet};

const PRODUCTION: &str = "src/main/";

/// DEM-1, OCP-1 and FUN-1.
pub fn branching(units: &[Unit]) -> Report {
    let products = enumerated(units);
    let none = BTreeSet::new();
    let found = units.iter().flat_map(|unit| {
        let own = products.get(unit.root.as_str()).unwrap_or(&none);
        let judged = Judged { unit, own };
        let core = is_core(unit).then(|| coupled(unit).chain(dispatched(judged)));
        core.into_iter().flatten().chain(handled(unit))
    });
    Report {
        violations: found.collect(),
    }
}

type Declared<'held> = BTreeMap<&'held str, BTreeSet<&'held str>>;

/// Every variant of an enumeration the production code of each product declares.
fn enumerated(units: &[Unit]) -> Declared<'_> {
    let mut found = Declared::new();
    let production = units.iter();
    for unit in production.filter(|unit| unit.name().starts_with(PRODUCTION)) {
        let declared = unit.facts.branching().variants.iter();
        let own = found.entry(unit.root.as_str()).or_default();
        own.extend(declared.map(String::as_str));
    }
    found
}

struct Fault<'held> {
    unit: &'held Unit,
    rule: &'static str,
    line: usize,
    said: String,
}

fn violation(fault: Fault<'_>) -> Violation {
    let message = format!("line {}: {}", fault.line, fault.said);
    let finding = Finding {
        path: &fault.unit.path,
        message,
    };
    finding.under(fault.rule)
}

fn coupled(unit: &Unit) -> impl Iterator<Item = Violation> {
    let chains = unit.facts.branching().chains.iter();
    chains.map(|chain| {
        violation(Fault {
            unit,
            rule: "DEM-1",
            line: chain.line,
            said: format!("`{}` reads through too many fields", chain.text),
        })
    })
}

#[derive(Clone, Copy)]
struct Judged<'held> {
    unit: &'held Unit,
    own: &'held BTreeSet<&'held str>,
}

fn dispatched<'held>(judged: Judged<'held>) -> impl Iterator<Item = Violation> + 'held {
    let branches = judged.unit.facts.branching().branches.iter();
    branches.filter_map(move |branch| {
        let said = branch.on.fault(judged.own)?;
        Some(violation(Fault {
            unit: judged.unit,
            rule: "OCP-1",
            line: branch.line,
            said,
        }))
    })
}

fn handled(unit: &Unit) -> impl Iterator<Item = Violation> {
    let functions: &[Mark] = &unit.facts.branching().handling.crowded;
    functions.iter().map(|function| {
        violation(Fault {
            unit,
            rule: "FUN-1",
            line: function.line,
            said: format!("`{}` handles an error and does more", function.text),
        })
    })
}
