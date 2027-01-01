//! TST-11: a test of a product that fails.

use crate::checks::domain::change::Outcome;
use crate::checks::domain::shared::{Finding, Report, Violation};

pub fn failing(outcomes: &[Outcome]) -> Report {
    let failed = outcomes.iter().filter(|outcome| !outcome.passed);
    Report {
        violations: failed.map(fault).collect(),
    }
}

fn fault(outcome: &Outcome) -> Violation {
    let test = &outcome.test;
    let path = &format!("{}src/test/{}", test.product, test.level);
    let message = format!("{} failed", test.name);
    Finding { path, message }.under("TST-11")
}
