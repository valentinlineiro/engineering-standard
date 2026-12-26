use super::{Mark, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const PRODUCTION: &str = "src/main/";
const TESTS: &str = "src/test/";

/// SUP-1, TST-8 and MAG-1.
pub fn marks(units: &[Unit]) -> Report {
    Report {
        violations: units.iter().flat_map(judged).collect(),
    }
}

fn judged(unit: &Unit) -> Vec<Violation> {
    let found = applying(unit).into_iter();
    let judged = found.flat_map(|(rule, fault, marks)| {
        let marks = marks.iter();
        marks.map(move |mark| violation(((rule, &unit.path), (mark, fault))))
    });
    judged.collect()
}

/// Each rule with what it says and the marks of the unit that it judges.
fn applying(unit: &Unit) -> Vec<(&'static str, &'static str, &[Mark])> {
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
    vec![
        ("SUP-1", "suppresses a check", &facts.marks.suppressions),
        ("TST-8", "skips a test", skips),
        ("MAG-1", "has no name", literals),
    ]
}

fn violation(found: ((&'static str, &str), (&Mark, &str))) -> Violation {
    let ((rule, path), (mark, fault)) = found;
    let first = mark.text.lines().next().unwrap_or_default();
    let message = format!("line {}: `{first}` {fault}", mark.line);
    Finding { path, message }.under(rule)
}
