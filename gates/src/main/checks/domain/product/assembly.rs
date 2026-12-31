//! CMP-1: who builds the adapters, what wiring holds and who reads the environment.

use super::adapters::Adapters;
use super::modules::{is_wiring, module};
use super::{Function, Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const PRODUCTION: &str = "src/main/";
const RULE: &str = "CMP-1";
const CONFIG: [&str; 3] = ["infrastructure", "out", "config"];

/// Who may build, branch and read the environment.
pub fn assembly(found: &Products) -> Report {
    let production = found
        .units
        .iter()
        .filter(|unit| unit.name().starts_with(PRODUCTION));
    let judged = production.map(|unit| Judged { unit, found });
    Report {
        violations: judged.flat_map(Judged::violations).collect(),
    }
}

#[derive(Clone, Copy)]
struct Judged<'held> {
    unit: &'held Unit,
    found: &'held Products,
}

impl<'held> Judged<'held> {
    fn violations(self) -> Vec<Violation> {
        let wiring = is_wiring(self.unit);
        let mut said = if wiring { self.flow() } else { self.built() };
        said.extend(self.environment());
        let path = &self.unit.path;
        let broken = said
            .into_iter()
            .map(|message| Finding { path, message }.under(RULE));
        broken.collect()
    }

    fn built(self) -> BTreeSet<String> {
        let adapters = Adapters { found: self.found };
        let built = adapters.built_by(self.unit).into_iter();
        built
            .map(|name| format!("`{name}` is built outside composition/"))
            .collect()
    }

    fn flow(self) -> BTreeSet<String> {
        flow_lines(self.unit)
            .into_iter()
            .map(|line| format!("line {line}: composition/ holds no control flow"))
            .collect()
    }

    fn environment(self) -> BTreeSet<String> {
        let inner = module(self.unit);
        let config = inner
            .get(1..)
            .is_some_and(|inner| inner.starts_with(&CONFIG));
        let reach = &self.unit.facts.wiring().reach;
        let banned = reach.banned.iter();
        let read = banned.filter(|banned| banned.rule == RULE && !config);
        read.map(|banned| {
            let path = &banned.mark.text;
            format!("only infrastructure/out/config/ reads the environment: `{path}`")
        })
        .collect()
    }
}

/// A closure, or a function that branches.
fn is_flow(found: &Function) -> bool {
    let size = &found.size;
    found.name.is_none() || size.complexity > 1 || size.nesting > 0
}

/// The lines of its branches, callbacks and handled errors.
pub(super) fn flow_lines(unit: &Unit) -> BTreeSet<usize> {
    let measured = unit.facts.measured();
    let branching = measured.functions.iter().filter(|found| is_flow(found));
    let lines = branching.map(|found| found.line);
    let hidden = unit.facts.types().builds.flow.iter();
    lines.chain(hidden.map(|mark| mark.line)).collect()
}
