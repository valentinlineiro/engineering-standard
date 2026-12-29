use super::{Function, Imposer, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::HashSet;

const LINES: usize = 20;
const COMPLEXITY: usize = 10;
const NESTING: usize = 2;
const PARAMETERS: usize = 1;

/// The traits and the names the repo declares.
#[derive(Default)]
struct Names<'held> {
    traits: HashSet<&'held str>,
    all: HashSet<&'held str>,
}

struct Judged<'held> {
    unit: &'held Unit,
    function: &'held Function,
}

/// CC-1, what is measured on one function.
pub fn complexity(units: &[Unit]) -> Report {
    let names = names(units);
    let judged = units.iter().flat_map(|unit| {
        let functions = unit.facts.measured().functions.iter();
        functions.map(move |function| Judged { unit, function })
    });
    Report {
        violations: judged.flat_map(|judged| names.violations(judged)).collect(),
    }
}

fn names(units: &[Unit]) -> Names<'_> {
    let mut names = Names::default();
    for unit in units {
        let declared = &unit.facts.declared;
        let traits = declared.types.interfaces.iter();
        names
            .traits
            .extend(traits.map(|interface| interface.name.as_str()));
        let all = declared.names.iter().map(|name| name.text.as_str());
        names.all.extend(all);
    }
    names
}

impl Names<'_> {
    fn violations(&self, judged: Judged<'_>) -> Vec<Violation> {
        let Judged { unit, function } = judged;
        let size = &function.size;
        let many = size.parameters > PARAMETERS && !self.is_imposed(function);
        let faults = [
            (size.lines > LINES).then(|| format!("is {} lines", size.lines)),
            (size.complexity > COMPLEXITY).then(|| format!("has complexity {}", size.complexity)),
            (size.nesting > NESTING).then(|| format!("nests {} deep", size.nesting)),
            many.then(|| format!("takes {} parameters", size.parameters)),
        ];
        let faults = faults.into_iter().flatten();
        let found = faults.map(|fault| Finding {
            path: &unit.path,
            message: format!("line {}: {fault}", function.line),
        });
        found.map(|finding| finding.under("CC-1")).collect()
    }

    /// By a trait or a call to a name the repo does not declare.
    fn is_imposed(&self, function: &Function) -> bool {
        let imposer = function.imposer.as_ref();
        imposer.is_some_and(|imposer| imposer.is_outside(self))
    }
}

impl Imposer {
    fn is_outside(&self, names: &Names<'_>) -> bool {
        match self {
            Imposer::Trait(name) => !names.traits.contains(name.as_str()),
            Imposer::Callee(name) => !names.all.contains(name.as_str()),
        }
    }
}
