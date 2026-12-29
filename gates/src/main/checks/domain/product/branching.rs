use super::bans::is_core;
use super::{Mark, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const PRODUCTION: &str = "src/main/";

/// DEM-1, OCP-1 and FUN-1.
pub fn branching(units: &[Unit]) -> Report {
    let own = enumerated(units);
    let found = units.iter().flat_map(|unit| {
        let judged = Judged { unit, own: &own };
        let core = is_core(unit).then(|| coupled(unit).chain(dispatched(judged)));
        core.into_iter().flatten().chain(handled(unit))
    });
    Report {
        violations: found.collect(),
    }
}

/// Every variant of an enumeration that production code declares.
fn enumerated(units: &[Unit]) -> BTreeSet<&str> {
    let production = units.iter();
    let production = production.filter(|unit| unit.name().starts_with(PRODUCTION));
    let declared = production.flat_map(|unit| &unit.facts.branching().variants);
    declared.map(String::as_str).collect()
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
    let functions: &[Mark] = &unit.facts.branching().handling;
    functions.iter().map(|function| {
        violation(Fault {
            unit,
            rule: "FUN-1",
            line: function.line,
            said: format!("`{}` handles an error and does more", function.text),
        })
    })
}
