//! ERR-3: no error is swallowed.

use super::Unit;
use crate::checks::domain::shared::{Finding, Report, Violation};

const RULE: &str = "ERR-3";

/// What drops an error.
pub fn swallowing(units: &[Unit]) -> Report {
    Report {
        violations: units.iter().flat_map(faults).collect(),
    }
}

fn faults(unit: &Unit) -> impl Iterator<Item = Violation> + '_ {
    let dropped = unit.facts.branching().handling.swallowed.iter();
    dropped.map(|mark| {
        let (line, text) = (mark.line, &mark.text);
        let finding = Finding {
            path: &unit.path,
            message: format!("line {line}: `{text}` swallows the error"),
        };
        finding.under(RULE)
    })
}
