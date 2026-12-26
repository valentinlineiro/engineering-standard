use super::{Interface, Part, Unit, Weight};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeMap;

const FIELDS: usize = 4;
const METHODS: usize = 5;
const LINES: usize = 100;

/// A type by the unit that holds it and its name.
type Key<'held> = (&'held str, &'held str);
/// What all the parts of a type add up to, from the line that declares it.
type Class = (usize, Weight);

/// CLS-1 and INT-1.
pub fn shapes(units: &[Unit]) -> Report {
    let classes = classes(units).into_iter();
    let types = classes.flat_map(judged);
    let interfaces = units.iter().flat_map(|unit| {
        let wide = unit.facts.declared.interfaces.iter();
        let wide = wide.filter(|found| found.methods > METHODS);
        wide.map(|found| broad((&unit.path, found)))
    });
    Report {
        violations: types.chain(interfaces).collect(),
    }
}

fn classes(units: &[Unit]) -> BTreeMap<Key<'_>, Class> {
    let mut found: BTreeMap<Key<'_>, Class> = BTreeMap::new();
    for unit in units {
        for part in &unit.facts.declared.parts {
            let key = (home((part, unit, units)), part.name.as_str());
            let class = found.entry(key).or_insert((part.line, Weight::default()));
            *class = added((*class, part));
        }
    }
    found
}

/// The unit of the type a part adds to: its own, else the only one of its
/// product that declares the name, else its own.
fn home<'held>(asked: (&Part, &'held Unit, &'held [Unit])) -> &'held str {
    let (part, unit, units) = asked;
    let declares = |unit: &Unit| {
        let mut parts = unit.facts.declared.parts.iter();
        parts.any(|other| other.declares && other.name == part.name)
    };
    if declares(unit) {
        return &unit.path;
    }
    let product = units.iter().filter(|other| other.root == unit.root);
    let mut declaring = product.filter(|other| declares(other));
    match (declaring.next(), declaring.next()) {
        (Some(only), None) => &only.path,
        _ => &unit.path,
    }
}

fn added(asked: (Class, &Part)) -> Class {
    let ((line, sum), part) = asked;
    let weight = Weight {
        fields: sum.fields.max(part.weight.fields),
        methods: sum.methods + part.weight.methods,
        lines: sum.lines + part.weight.lines,
    };
    (if part.declares { part.line } else { line }, weight)
}

fn judged(class: (Key<'_>, Class)) -> Vec<Violation> {
    let ((path, name), (line, weight)) = class;
    let measures = [
        (weight.fields, FIELDS, "fields"),
        (weight.methods, METHODS, "public methods"),
        (weight.lines, LINES, "lines"),
    ];
    let over = measures
        .into_iter()
        .filter(|(found, limit, _)| found > limit);
    over.map(|(found, limit, what)| {
        let message = format!("line {line}: `{name}` has {found} {what}, more than {limit}");
        Finding { path, message }.under("CLS-1")
    })
    .collect()
}

fn broad(found: (&str, &Interface)) -> Violation {
    let (path, interface) = found;
    let Interface {
        name,
        line,
        methods,
    } = interface;
    let message = format!("line {line}: `{name}` has {methods} methods, more than {METHODS}");
    Finding { path, message }.under("INT-1")
}
