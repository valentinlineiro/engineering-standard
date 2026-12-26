use super::{Function, Imposer, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::HashSet;

const LINES: usize = 20;
const COMPLEXITY: usize = 10;
const NESTING: usize = 2;
const PARAMETERS: usize = 1;

/// The traits and functions a product declares.
#[derive(Default)]
struct Names<'held> {
    traits: HashSet<(&'held str, &'held str)>,
    functions: HashSet<(&'held str, &'held str)>,
}

struct Judged<'held> {
    unit: &'held Unit,
    function: &'held Function,
}

/// CC-1, what is measured on one function.
pub fn complexity(units: &[Unit]) -> Report {
    let names = names(units);
    let judged = units.iter().flat_map(|unit| {
        let functions = unit.facts.form.measured.functions.iter();
        functions.map(move |function| Judged { unit, function })
    });
    Report {
        violations: judged.flat_map(|judged| names.violations(judged)).collect(),
    }
}

fn names(units: &[Unit]) -> Names<'_> {
    let mut names = Names::default();
    for unit in units {
        let root = unit.root.as_str();
        let interfaces = unit.facts.declared.interfaces.iter();
        let traits = interfaces.map(|interface| (root, interface.name.as_str()));
        names.traits.extend(traits);
        let functions = unit.facts.form.measured.functions.iter();
        let named = functions.filter_map(|function| function.name.as_deref());
        names.functions.extend(named.map(|name| (root, name)));
    }
    names
}

impl Names<'_> {
    fn violations(&self, judged: Judged<'_>) -> Vec<Violation> {
        let Judged { unit, function } = judged;
        let size = &function.size;
        let many = size.parameters > PARAMETERS && !self.is_imposed(Judged { unit, function });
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

    /// By a trait or a function the product does not declare.
    fn is_imposed(&self, judged: Judged<'_>) -> bool {
        let root = judged.unit.root.as_str();
        match &judged.function.imposer {
            Some(Imposer::Trait(name)) => !self.traits.contains(&(root, name.as_str())),
            Some(Imposer::Callee(name)) => !self.functions.contains(&(root, name.as_str())),
            None => false,
        }
    }
}
