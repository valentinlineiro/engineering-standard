use super::{Interface, Kind, Part, Unit, Weight};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeMap;

const FIELDS: usize = 4;
const METHODS: usize = 5;
const LINES: usize = 100;

/// A type by the unit that holds it and its name.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Key<'held> {
    path: &'held str,
    name: &'held str,
}

/// What all the parts of a type add up to, from the line that declares it.
#[derive(Clone, Copy)]
struct Class {
    line: usize,
    weight: Weight,
}

/// CLS-1 and INT-1.
pub fn shapes(units: &[Unit]) -> Report {
    let classes = classes(units).into_iter();
    let types = classes.flat_map(|(key, class)| judged(Named { key, class }));
    let interfaces = units.iter().flat_map(|unit| {
        let wide = unit.facts.declared.interfaces.iter();
        let wide = wide.filter(|found| found.methods > METHODS);
        wide.map(|found| {
            broad(Broad {
                path: &unit.path,
                interface: found,
            })
        })
    });
    Report {
        violations: types.chain(interfaces).collect(),
    }
}

fn classes(units: &[Unit]) -> BTreeMap<Key<'_>, Class> {
    let mut found: BTreeMap<Key<'_>, Class> = BTreeMap::new();
    for unit in units {
        for part in &unit.facts.declared.parts {
            let key = Key {
                path: home(Homed { part, unit, units }),
                name: &part.name,
            };
            let class = found.entry(key).or_insert(Class {
                line: part.line,
                weight: Weight::default(),
            });
            *class = added(Addition {
                class: *class,
                part,
            });
        }
    }
    found
}

struct Homed<'held> {
    part: &'held Part,
    unit: &'held Unit,
    units: &'held [Unit],
}

/// The unit of the type a part adds to: its own, else the only one of its
/// product that declares the name, else its own.
fn home<'held>(asked: Homed<'held>) -> &'held str {
    let Homed { part, unit, units } = asked;
    let declares = |unit: &Unit| {
        let mut parts = unit.facts.declared.parts.iter();
        parts.any(|other| other.kind != Kind::Block && other.name == part.name)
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

struct Addition<'held> {
    class: Class,
    part: &'held Part,
}

fn added(asked: Addition<'_>) -> Class {
    let Addition { class, part } = asked;
    let sum = class.weight;
    let weight = Weight {
        fields: sum.fields.max(part.weight.fields),
        methods: sum.methods + part.weight.methods,
        lines: sum.lines + part.weight.lines,
    };
    let declared = part.kind != Kind::Block;
    let line = if declared { part.line } else { class.line };
    Class { line, weight }
}

struct Named<'held> {
    key: Key<'held>,
    class: Class,
}

fn judged(found: Named<'_>) -> Vec<Violation> {
    let Key { path, name } = found.key;
    let Class { line, weight } = found.class;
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

struct Broad<'held> {
    path: &'held str,
    interface: &'held Interface,
}

fn broad(found: Broad<'_>) -> Violation {
    let Broad { path, interface } = found;
    let Interface {
        name,
        line,
        methods,
    } = interface;
    let message = format!("line {line}: `{name}` has {methods} methods, more than {METHODS}");
    Finding { path, message }.under("INT-1")
}
