use super::Unit;
use crate::checks::domain::shared::{Finding, Report, Violation};

const PRODUCTION: &str = "src/main/";
const DOMAIN: &str = "domain";
const APPLICATION: &str = "application";
const INFRASTRUCTURE: &str = "infrastructure";
/// Where the layer stands in the path of a unit of a module.
const LAYER: usize = 3;

/// LAY-2: where a public contract stands, who implements it and what is beside it.
pub fn contracts(units: &[Unit]) -> Report {
    let production = units
        .iter()
        .filter(|unit| unit.name().starts_with(PRODUCTION));
    let violations = production.flat_map(|unit| {
        let found = misplaced(unit).into_iter().chain(mixed(unit));
        let leaked = leaked(Judged { unit, units });
        found.chain(leaked).collect::<Vec<_>>()
    });
    Report {
        violations: violations.collect(),
    }
}

/// The layer folder of a unit of a module: `src/main/<module>/<layer>/`.
pub(super) fn layer(unit: &Unit) -> &str {
    unit.name().split('/').nth(LAYER).unwrap_or_default()
}

fn misplaced(unit: &Unit) -> Vec<Violation> {
    let core = [DOMAIN, APPLICATION].contains(&layer(unit));
    let contracts = unit.facts.declared.wiring.offered.contracts.iter();
    let outside = contracts.filter(|_| !core).map(|found| {
        let message = format!(
            "`{}` is a contract outside domain and application",
            found.text
        );
        broken(Broken {
            unit,
            line: found.line,
            message,
        })
    });
    outside.collect()
}

fn mixed(unit: &Unit) -> Vec<Violation> {
    let offered = &unit.facts.declared.wiring.offered;
    let held = layer(unit) == APPLICATION && !offered.contracts.is_empty();
    let bodies = offered.bodies.iter().filter(|_| held).map(|&line| {
        let message = "a function body beside a contract".to_string();
        broken(Broken {
            unit,
            line,
            message,
        })
    });
    bodies.collect()
}

struct Judged<'held> {
    unit: &'held Unit,
    units: &'held [Unit],
}

/// The domain's own contracts implemented by infrastructure.
fn leaked(asked: Judged<'_>) -> Vec<Violation> {
    let Judged { unit, units } = asked;
    let outer = layer(unit) == INFRASTRUCTURE;
    let declared = domain(Judged { unit, units });
    let implemented = unit.facts.declared.wiring.implementations.iter();
    let leaked = implemented.filter(|found| outer && declared.contains(&found.contract.as_str()));
    let violations = leaked.map(|found| {
        let message = format!("`{}` implements a contract of the domain", found.adapter);
        broken(Broken {
            unit,
            line: found.line,
            message,
        })
    });
    violations.collect()
}

/// The contracts the domain of the unit's product declares.
fn domain<'held>(asked: Judged<'held>) -> Vec<&'held str> {
    let Judged { unit, units } = asked;
    let own = units
        .iter()
        .filter(|other| other.root == unit.root && layer(other) == DOMAIN);
    own.flat_map(|other| &other.facts.declared.wiring.offered.contracts)
        .map(|found| found.text.as_str())
        .collect()
}

struct Broken<'held> {
    unit: &'held Unit,
    line: usize,
    message: String,
}

fn broken(found: Broken<'_>) -> Violation {
    let Broken {
        unit,
        line,
        message,
    } = found;
    let message = format!("line {line}: {message}");
    Finding {
        path: &unit.path,
        message,
    }
    .under("LAY-2")
}
