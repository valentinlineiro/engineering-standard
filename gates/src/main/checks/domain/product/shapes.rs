use super::{Interface, Kind, Part, Unit, Weight};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeMap;

const FIELDS: usize = 4;
const METHODS: usize = 5;
const LINES: usize = 100;

/// A type by where it is declared and its name.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Key<'held> {
    home: Home<'held>,
    name: &'held str,
}

/// The unit that holds a type, and its scope there.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Home<'held> {
    path: &'held str,
    scope: &'held str,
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
        let wide = unit.facts.declared.types.interfaces.iter();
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
        for part in counted(unit) {
            let key = Key {
                home: home(Homed { part, unit, units }),
                name: &part.name,
            };
            let class = found.entry(key).or_insert(Class {
                line: part.place.line,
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

/// The declarations and blocks of a unit: another name adds nothing.
fn counted(unit: &Unit) -> impl Iterator<Item = &Part> {
    let parts = unit.facts.declared.types.parts.iter();
    parts.filter(|part| !matches!(part.kind, Kind::Renaming(_)))
}

struct Homed<'held> {
    part: &'held Part,
    unit: &'held Unit,
    units: &'held [Unit],
}

/// Where the type a part adds to stands. A block adds to the only declaration
/// of its name in its unit, else in its product, else to what shares its scope.
fn home<'held>(asked: Homed<'held>) -> Home<'held> {
    let Homed { part, unit, units } = asked;
    let own = Home {
        path: &unit.path,
        scope: &part.place.scope,
    };
    if part.kind != Kind::Block {
        return own;
    }
    let name = &part.name;
    let mut near = declarations(Sought { name, unit });
    match (near.next(), near.next()) {
        (Some(only), None) => only,
        (Some(_), Some(_)) => own,
        _ => only_one(Homed { part, unit, units }).unwrap_or(own),
    }
}

/// The only declaration of the name in the product of the unit.
fn only_one<'held>(asked: Homed<'held>) -> Option<Home<'held>> {
    let Homed { part, unit, units } = asked;
    let name = &part.name;
    let product = units.iter().filter(|other| other.root == unit.root);
    let mut far = product.flat_map(|unit| declarations(Sought { name, unit }));
    let only = far.next();
    only.filter(|_| far.next().is_none())
}

struct Sought<'held> {
    name: &'held str,
    unit: &'held Unit,
}

fn declarations<'held>(asked: Sought<'held>) -> impl Iterator<Item = Home<'held>> {
    let Sought { name, unit } = asked;
    let parts = unit.facts.declared.types.parts.iter();
    let named = parts.filter(move |part| part.kind.declares() && part.name == name);
    named.map(|part| Home {
        path: &unit.path,
        scope: &part.place.scope,
    })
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
    let line = if declared {
        part.place.line
    } else {
        class.line
    };
    Class { line, weight }
}

struct Named<'held> {
    key: Key<'held>,
    class: Class,
}

fn judged(found: Named<'_>) -> Vec<Violation> {
    let Key { home, name } = found.key;
    let path = home.path;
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
