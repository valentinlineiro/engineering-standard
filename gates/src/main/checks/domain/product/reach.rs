use super::resolution::{Graph, Named, graph};
use super::{Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const UNIT_TESTS: &str = "src/test/unit/";

/// UT-3: no unit a unit test depends on, however far, does I/O.
pub fn reach(products: &Products) -> Report {
    let graph = graph(products);
    let tests = products.units.iter().filter(|unit| {
        let tested = !unit.facts.declared.wiring.tests.is_empty();
        tested && unit.name().starts_with(UNIT_TESTS)
    });
    let found = tests.filter_map(|test| {
        let search = Search {
            graph: &graph,
            test,
        };
        doing_io(&search).map(|unit| reached(&search)(unit))
    });
    Report {
        violations: found.collect(),
    }
}

fn reached<'held>(search: &'held Search<'held>) -> impl Fn(&Unit) -> Violation + 'held {
    |unit| {
        let finding = Finding {
            path: &search.test.path,
            message: format!("reaches I/O through {}", unit.name()),
        };
        finding.under("UT-3")
    }
}

/// The first unit found doing I/O, breadth first from the test.
struct Search<'held> {
    graph: &'held Graph<'held>,
    test: &'held Unit,
}

fn doing_io<'held>(search: &Search<'held>) -> Option<&'held Unit> {
    let &Search { graph, test } = search;
    let mut pending = vec![test];
    let mut seen = BTreeSet::from([test.path.as_str()]);
    let mut at = 0;
    while let Some(&unit) = pending.get(at) {
        if unit.facts.declared.wiring.reach.io.is_some() {
            return Some(unit);
        }
        let named = unit.facts.declared.wiring.reach.paths.iter();
        let found = named.filter_map(|path| graph.target(Named { unit, path }));
        let found = found.chain(graph.pulled(unit));
        pending.extend(found.filter(|found| seen.insert(found.path.as_str())));
        at += 1;
    }
    None
}
