//! ERR-1: domain and application raise typed errors with a stable code.

use super::bans::is_core;
use super::coded::Errors;
use super::{Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const RULE: &str = "ERR-1";

/// What stops without a typed error, and the errors with no literal code.
pub fn raising(found: &Products) -> Report {
    let core = found.units.iter().filter(|unit| is_core(unit));
    let violations = core.flat_map(|unit| {
        let errors = Errors { unit, found };
        let mut said = stopped(unit);
        said.extend(errors.faults());
        let path = &unit.path;
        said.into_iter()
            .map(move |message| Finding { path, message }.under(RULE))
    });
    Report {
        violations: violations.collect::<Vec<Violation>>(),
    }
}

/// Panics, catch-all errors and untyped errors.
fn stopped(unit: &Unit) -> BTreeSet<String> {
    let raising = &unit.facts.types().raising;
    let raised = raising.raised.iter().map(|mark| {
        let (line, text) = (mark.line, &mark.text);
        format!("line {line}: `{text}` raises no typed error")
    });
    let untyped = raising.untyped.iter().map(|mark| {
        let (line, text) = (mark.line, &mark.text);
        format!("line {line}: the error type `{text}` is untyped")
    });
    let said = raised.chain(untyped);
    said.chain(caught(unit)).collect()
}

fn caught(unit: &Unit) -> impl Iterator<Item = String> {
    let banned = unit.facts.wiring().reach.banned.iter();
    let caught = banned.filter(|banned| banned.rule == RULE);
    caught.map(|banned| {
        let (line, text) = (banned.mark.line, &banned.mark.text);
        format!("line {line}: `{text}` is a catch-all error")
    })
}
