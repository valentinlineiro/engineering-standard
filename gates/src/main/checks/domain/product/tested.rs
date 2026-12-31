use super::Unit;
use super::contracts::layer;
use super::placement::{Mirror, mirrored_by};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const APPLICATION: &str = "application";
const UNIT_TESTS: &str = "src/test/unit/";

/// A unit of `application/` that holds no contract, other than a module entry
/// with no function.
pub(super) fn is_use_case(unit: &Unit) -> bool {
    let contracts = &unit.facts.wiring().offered.contracts;
    let empty = unit.facts.wiring().offered.bodies.is_empty();
    let entry = unit.name().ends_with("/mod.rs") && empty;
    layer(unit) == APPLICATION && contracts.is_empty() && !entry
}

/// TST-1: a use case with no unit test, or a test that asserts nothing.
pub fn tested(units: &[Unit]) -> Report {
    let mut violations = unproven(units);
    violations.extend(units.iter().flat_map(idle));
    Report { violations }
}

fn unproven(units: &[Unit]) -> Vec<Violation> {
    let named: BTreeSet<(&str, &str)> = units.iter().filter_map(covered(units)).collect();
    let production = units
        .iter()
        .filter(|unit| unit.name().starts_with("src/main/"));
    let cases = production.filter(|unit| is_use_case(unit));
    let untested = cases.filter(|unit| !named.contains(&(unit.root.as_str(), unit.name())));
    let found = untested.map(|unit| {
        let message = "a use case with no unit test".to_string();
        let path = &unit.path;
        Finding { path, message }.under("TST-1")
    });
    found.collect()
}

/// The unit a unit test mirrors, when one of its tests names what it exports.
fn covered<'held>(
    units: &'held [Unit],
) -> impl Fn(&'held Unit) -> Option<(&'held str, &'held str)> {
    move |unit| {
        let module = unit.name().strip_prefix(UNIT_TESTS)?;
        let mirrored = mirrored_by(Mirror {
            unit,
            module,
            units,
        })?;
        let exports = &mirrored.facts.wiring().offered.exports;
        let tests = &unit.facts.wiring().tests;
        let mut spoken = tests.iter().flat_map(|test| &test.named);
        let names = spoken.any(|name| exports.contains(name));
        names.then_some((mirrored.root.as_str(), mirrored.name()))
    }
}

fn idle(unit: &Unit) -> impl Iterator<Item = Violation> {
    let tests = unit.facts.wiring().tests.iter();
    tests.filter(|test| !test.asserts).map(|test| {
        let message = format!("`{}` asserts nothing", test.title);
        let path = &unit.path;
        Finding { path, message }.under("TST-1")
    })
}
