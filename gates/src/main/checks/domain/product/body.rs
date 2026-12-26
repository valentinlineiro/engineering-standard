use super::Unit;
use crate::checks::domain::shared::{Finding, Report, Violation};

const UNIT_TESTS: &str = "src/test/unit/";

/// UT-2: a unit test is `expected`, `result` and one equality of both.
pub fn bodies(units: &[Unit]) -> Report {
    let tests = units
        .iter()
        .filter(|unit| unit.name().starts_with(UNIT_TESTS));
    Report {
        violations: tests.flat_map(judged).collect(),
    }
}

fn judged(unit: &Unit) -> impl Iterator<Item = Violation> {
    let tests = unit.facts.declared.wiring.tests.iter();
    tests.filter(|test| !test.shaped).map(|test| {
        let message = format!("`{}` is not expected, result and one equality", test.title);
        Finding {
            path: &unit.path,
            message,
        }
        .under("UT-2")
    })
}
