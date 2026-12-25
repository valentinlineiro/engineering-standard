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
    let tests = &unit.facts.tests;
    let tested = unit.name().starts_with(TESTS) || !tests.titles.is_empty() || tests.documented;
    let production = unit.name().starts_with(PRODUCTION);
    let found = [
        (
            "SUP-1",
            "suppresses a check",
            Some(&unit.facts.suppressions),
        ),
        ("TST-8", "skips a test", tested.then_some(&unit.facts.skips)),
        (
            "MAG-1",
            "has no name",
            production.then_some(&unit.facts.literals),
        ),
    ];
    let judged = found.into_iter().flat_map(|(rule, fault, marks)| {
        let marks = marks.into_iter().flatten();
        marks.map(move |mark| violation(((rule, &unit.path), (mark, fault))))
    });
    judged.collect()
}

fn violation(found: ((&'static str, &str), (&Mark, &str))) -> Violation {
    let ((rule, path), (mark, fault)) = found;
    let first = mark.text.lines().next().unwrap_or_default();
    let message = format!("line {}: `{first}` {fault}", mark.line);
    Finding { path, message }.under(rule)
}
