//! DBL-1: a double only keeps what it is given and says what it was told.

use super::assembly::flow_lines;
use super::{Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const DOUBLES: &str = "src/test/doubles/";

/// No control flow and no call outside the allowlist of the adapter.
pub fn doubles(found: &Products) -> Report {
    let units = found.units.iter();
    let doubles = units.filter(|unit| unit.name().starts_with(DOUBLES));
    Report {
        violations: doubles.flat_map(violations).collect(),
    }
}

fn violations(unit: &Unit) -> impl Iterator<Item = Violation> {
    let flow = flow_lines(unit).into_iter();
    let mut said: BTreeSet<String> = flow
        .map(|line| format!("line {line}: a double holds no control flow"))
        .collect();
    let calls = unit.facts.types().builds.calls.iter();
    said.extend(calls.map(|call| {
        let (line, text) = (call.line, &call.text);
        format!("line {line}: a double may not call `{text}`")
    }));
    let path = &unit.path;
    said.into_iter()
        .map(move |message| Finding { path, message }.under("DBL-1"))
}
