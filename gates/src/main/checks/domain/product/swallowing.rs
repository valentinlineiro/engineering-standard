//! ERR-3: no error is swallowed, and in/ formats errors only in its mapper.

use super::modules::module;
use super::{Mark, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const RULE: &str = "ERR-3";
const INBOUND: [&str; 2] = ["infrastructure", "in"];
const MAPPER: &str = "error_mapper";

/// A line where the compiled product discards an error.
pub struct Discarded {
    pub path: String,
    pub mark: Mark,
}

/// The units, and what the compiler found discarded in them.
pub struct Judging<'held> {
    pub units: &'held [Unit],
    pub discarded: &'held [Discarded],
}

/// What drops an error, and what formats one in in/ outside the mapper.
pub fn swallowing(asked: Judging<'_>) -> Report {
    let Judging { units, discarded } = asked;
    let read = units.iter().flat_map(faults);
    let compiled = discarded.iter().map(dropped);
    Report {
        violations: read.chain(compiled).collect(),
    }
}

fn dropped(found: &Discarded) -> Violation {
    let path = &found.path;
    let message = swallows(&found.mark);
    Finding { path, message }.under(RULE)
}

fn swallows(mark: &Mark) -> String {
    let (line, text) = (mark.line, &mark.text);
    format!("line {line}: `{text}` swallows the error")
}

fn faults(unit: &Unit) -> Vec<Violation> {
    let handling = &unit.facts.branching().handling;
    let formatted: &[Mark] = if is_outside(unit) {
        &handling.formatted
    } else {
        &[]
    };
    let dropped = handling.swallowed.iter().map(swallows);
    let written = formatted.iter().map(|mark| {
        let (line, text) = (mark.line, &mark.text);
        format!("line {line}: `{text}` formats an error outside the error mapper")
    });
    let path = &unit.path;
    let said = dropped.chain(written);
    said.map(|message| Finding { path, message }.under(RULE))
        .collect()
}

/// In in/, and not the error mapper of a role.
fn is_outside(unit: &Unit) -> bool {
    let segments = module(unit);
    let inside = segments.get(1..).unwrap_or_default();
    let mapper = matches!(inside, [_, _, _, MAPPER]);
    inside.starts_with(&INBOUND) && !mapper
}
