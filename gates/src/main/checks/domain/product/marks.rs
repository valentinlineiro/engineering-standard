use super::{Mark, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const PRODUCTION: &str = "src/main/";
const TESTS: &str = "src/test/";
const UNIT_TESTS: &str = "src/test/unit/";

/// SUP-1, TST-8, MAG-1 and UT-4.
pub fn marks(units: &[Unit]) -> Report {
    Report {
        violations: units.iter().flat_map(judged).collect(),
    }
}

fn judged(unit: &Unit) -> Vec<Violation> {
    let found = applying(unit).into_iter();
    let judged = found.flat_map(|applied| {
        let marks = applied.marks.iter();
        marks.map(move |mark| {
            violation(Broken {
                rule: applied.rule,
                path: &unit.path,
                mark,
                fault: applied.fault,
            })
        })
    });
    judged.collect()
}

/// A rule, what it says and the marks of the unit that it judges.
struct Applied<'held> {
    rule: &'static str,
    fault: &'static str,
    marks: &'held [Mark],
}

fn applying(unit: &Unit) -> Vec<Applied<'_>> {
    let facts = &unit.facts;
    let tests = &facts.tests;
    let tested = unit.name().starts_with(TESTS) || !tests.titles.is_empty() || tests.documented;
    let skips = if tested { &facts.marks.skips[..] } else { &[] };
    let production = unit.name().starts_with(PRODUCTION);
    let literals = if production {
        &facts.marks.literals[..]
    } else {
        &[]
    };
    let unit_test = unit.name().starts_with(UNIT_TESTS);
    let logic = if unit_test {
        &facts.marks.logic[..]
    } else {
        &[]
    };
    let applied = |rule, fault, marks| Applied { rule, fault, marks };
    vec![
        applied("SUP-1", "suppresses a check", &facts.marks.suppressions[..]),
        applied("TST-8", "skips a test", skips),
        applied("MAG-1", "has no name", literals),
        applied("UT-4", "is logic in a unit test", logic),
    ]
}

struct Broken<'held> {
    rule: &'static str,
    path: &'held str,
    mark: &'held Mark,
    fault: &'static str,
}

fn violation(found: Broken<'_>) -> Violation {
    let Broken {
        rule,
        path,
        mark,
        fault,
    } = found;
    let first = mark.text.lines().next().unwrap_or_default();
    let message = format!("line {}: `{first}` {fault}", mark.line);
    Finding { path, message }.under(rule)
}
