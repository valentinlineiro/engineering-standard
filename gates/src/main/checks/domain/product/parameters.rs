use super::{Fault, Kind, Parameter, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

/// PAR-1.
pub fn parameters(units: &[Unit]) -> Report {
    let found = units.iter().flat_map(|unit| {
        let taken = unit.facts.declared.parameters.iter();
        let judged = taken.filter(|parameter| {
            !is_exempt(Taken {
                parameter,
                unit,
                units,
            })
        });
        judged.map(|parameter| {
            violation(Stopped {
                path: &unit.path,
                parameter,
            })
        })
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
        let mut interfaces = product().flat_map(|other| &other.facts.declared.interfaces);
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

/// What its own unit declares under the name, else any unit of the product.
fn is_tuple(asked: Lookup<'_>) -> bool {
    let Lookup { name, unit, units } = asked;
    let declared = |unit: &Unit| {
        let parts = unit.facts.declared.parts.iter();
        let mut named = parts.filter(|part| part.kind != Kind::Block && part.name == name);
        named.next().map(|part| part.kind == Kind::Tuple)
    };
    let product = units.iter().filter(|other| other.root == unit.root);
    let elsewhere = || product.filter_map(declared).any(|tuple| tuple);
    declared(unit).unwrap_or_else(elsewhere)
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
