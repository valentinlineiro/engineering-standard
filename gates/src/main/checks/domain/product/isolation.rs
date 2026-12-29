use super::Unit;
use super::Wiring;
use super::contracts::layer;
use super::placement::{Mirror, mirrored_by};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const UNIT_TESTS: &str = "src/test/unit/";
const APPLICATION: &str = "application";
const FAKES: &str = "/fakes/";
const OUTER: &str = "infrastructure";
/// Where `out` stands in the path of a unit of a module.
const OUT: usize = 4;

/// UT-1: a unit test works on doubles, and calls its use case itself.
pub fn isolation(units: &[Unit]) -> Report {
    let tests = units
        .iter()
        .filter(|unit| unit.name().starts_with(UNIT_TESTS));
    let violations = tests.flat_map(|unit| {
        let product = Judged { unit, units };
        let bypassing = indirect(Judged { unit, units });
        let mut found = adapted(product);
        found.extend(bypassing);
        found
    });
    Report {
        violations: violations.collect(),
    }
}

struct Judged<'held> {
    unit: &'held Unit,
    units: &'held [Unit],
}

impl Judged<'_> {
    fn wiring(&self) -> &Wiring {
        self.unit.facts.wiring()
    }
}

/// The names of the application contracts of the product of a unit.
fn contracts<'held>(asked: &Judged<'held>) -> BTreeSet<&'held str> {
    let product = asked
        .units
        .iter()
        .filter(|other| other.root == asked.unit.root && layer(other) == APPLICATION);
    product
        .flat_map(|other| &other.facts.wiring().offered.contracts)
        .map(|found| found.text.as_str())
        .collect()
}

/// What implements one of them in production and is no fake.
fn adapters<'held>(asked: &Judged<'held>) -> BTreeSet<&'held str> {
    let contracts = contracts(asked);
    let declared = declared(asked);
    let real = production(asked).filter(|other| !is_fake(other));
    real.flat_map(|other| &other.facts.wiring().implementations)
        .filter(|found| contracts.contains(found.contract.as_str()))
        .map(|found| found.adapter.as_str())
        .filter(|adapter| declared.contains(adapter))
        .collect()
}

/// The types the product declares: a wrapper of the language is none.
fn declared<'held>(asked: &Judged<'held>) -> BTreeSet<&'held str> {
    let parts = production(asked).flat_map(|other| &other.facts.types().parts);
    parts
        .filter(|part| part.kind.declares())
        .map(|part| part.name.as_str())
        .collect()
}

fn production<'held>(asked: &Judged<'held>) -> impl Iterator<Item = &'held Unit> {
    let root = &asked.unit.root;
    asked
        .units
        .iter()
        .filter(move |other| other.root == *root && other.name().starts_with("src/main/"))
}

/// A class in a `fakes/` folder of an outbound role.
fn is_fake(unit: &Unit) -> bool {
    layer(unit) == OUTER
        && unit.name().split('/').nth(OUT) == Some("out")
        && unit.path.contains(FAKES)
}

/// Adapters passed on, and doubles written outside `doubles/`.
fn adapted(asked: Judged<'_>) -> Vec<Violation> {
    let unit = asked.unit;
    let found = passed(&asked).into_iter().chain(written(&asked));
    found
        .map(|(line, message)| {
            let message = format!("line {line}: {message}");
            broken(Broken { unit, message })
        })
        .collect()
}

fn passed(asked: &Judged<'_>) -> Vec<(usize, String)> {
    let adapters = adapters(asked);
    let passed = asked.wiring().reach.passed.iter();
    passed
        .filter(|found| adapters.contains(found.text.as_str()))
        .map(|found| (found.line, format!("`{}` is no double", found.text)))
        .collect()
}

fn written(asked: &Judged<'_>) -> Vec<(usize, String)> {
    let contracts = contracts(asked);
    let written = asked.wiring().implementations.iter();
    written
        .filter(|found| contracts.contains(found.contract.as_str()))
        .map(|found| (found.line, format!("`{}` is a double", found.adapter)))
        .collect()
}

/// The tests of a use case that name nothing it declares.
fn indirect(asked: Judged<'_>) -> Vec<Violation> {
    let Judged { unit, units } = asked;
    let Some(declared) = use_case(Judged { unit, units }) else {
        return Vec::new();
    };
    let tests = unit.facts.wiring().tests.iter();
    let apart = tests.filter(|test| !test.named.iter().any(|name| declared.contains(name)));
    apart
        .map(|test| {
            let message = format!("`{}` does not call its use case", test.title);
            broken(Broken { unit, message })
        })
        .collect()
}

/// What the mirrored unit declares, when it holds a use case and no contract.
fn use_case<'held>(asked: Judged<'held>) -> Option<&'held Vec<String>> {
    let Judged { unit, units } = asked;
    let module = unit.name().strip_prefix(UNIT_TESTS)?;
    let mirrored = mirrored_by(Mirror {
        unit,
        module,
        units,
    })?;
    let offered = &mirrored.facts.wiring().offered;
    let whole = mirrored.name().ends_with("/mod.rs");
    let holds = layer(mirrored) == APPLICATION && offered.contracts.is_empty() && !whole;
    holds.then_some(&offered.exports)
}

struct Broken<'held> {
    unit: &'held Unit,
    message: String,
}

fn broken(found: Broken<'_>) -> Violation {
    let Broken { unit, message } = found;
    Finding {
        path: &unit.path,
        message,
    }
    .under("UT-1")
}
