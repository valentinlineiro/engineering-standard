use super::{Fault, Kind, Parameter, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

/// How many other names a name is followed through.
const STEPS: usize = 8;

/// PAR-1.
pub fn parameters(units: &[Unit]) -> Report {
    let found = units.iter().flat_map(|unit| {
        let taken = unit.facts.declared.parameters.iter();
        let judged = taken.filter(move |parameter| {
            !is_exempt(Taken {
                parameter,
                unit,
                units,
            })
        });
        let path = &unit.path;
        judged.map(move |parameter| violation(Stopped { path, parameter }))
    });
    Report {
        violations: found.collect(),
    }
}

struct Taken<'held> {
    parameter: &'held Parameter,
    unit: &'held Unit,
    units: &'held [Unit],
}

/// Imposed from outside the product, or a name that is no tuple.
fn is_exempt(asked: Taken<'_>) -> bool {
    let Taken {
        parameter,
        unit,
        units,
    } = asked;
    let product = || units.iter().filter(|other| other.root == unit.root);
    let declared = |name: &String| {
        let mut interfaces = product().flat_map(|other| &other.facts.declared.types.interfaces);
        interfaces.any(|interface| &interface.name == name)
    };
    let foreign = parameter.imposed.as_ref();
    let foreign = foreign.is_some_and(|name| !declared(name));
    foreign
        || matches!(&parameter.fault, Fault::Named(name) if !is_tuple(Lookup { name, unit, units }))
}

struct Stopped<'held> {
    path: &'held str,
    parameter: &'held Parameter,
}

struct Lookup<'held> {
    name: &'held str,
    unit: &'held Unit,
    units: &'held [Unit],
}

/// Whether the name, followed through its other names, stands for a tuple.
fn is_tuple(asked: Lookup<'_>) -> bool {
    let Lookup { name, unit, units } = asked;
    let kind = |name| kind_of(Lookup { name, unit, units });
    let names = std::iter::successors(Some(name), |name| match kind(*name) {
        Some(Kind::Renaming(other)) => Some(other.as_str()),
        _ => None,
    });
    let last = names.take(STEPS).last();
    last.and_then(kind) == Some(&Kind::Tuple)
}

/// What its own unit declares under the name, else what the product does, a
/// tuple first.
fn kind_of<'held>(asked: Lookup<'held>) -> Option<&'held Kind> {
    let Lookup { name, unit, units } = asked;
    let declared = |unit: &'held Unit| {
        let parts = unit.facts.declared.types.parts.iter();
        let named = parts.filter(move |part| part.name == name);
        let named = named.filter(|part| !matches!(part.kind, Kind::Block | Kind::Apart));
        named.map(|part| &part.kind)
    };
    let product = units.iter().filter(|other| other.root == unit.root);
    let elsewhere = || {
        let mut kinds = product.flat_map(declared).peekable();
        let first = kinds.peek().copied();
        kinds.find(|kind| **kind == Kind::Tuple).or(first)
    };
    declared(unit).next().or_else(elsewhere)
}

fn violation(found: Stopped<'_>) -> Violation {
    let Stopped { path, parameter } = found;
    let fault = match parameter.fault {
        Fault::Boolean => "is a boolean parameter",
        Fault::Optional => "is an optional parameter",
        Fault::Variadic => "is a variadic parameter",
        Fault::Inline => "is a tuple written in the signature",
        Fault::Mutated => "is mutated by the function",
        Fault::Named(_) => "is a tuple behind a name",
    };
    let first = parameter.text.lines().next().unwrap_or_default();
    let message = format!("line {}: `{first}` {fault}", parameter.line);
    Finding { path, message }.under("PAR-1")
}
