use super::{Products, Unit};
use crate::checks::domain::shared::{Finding, Report};
use std::collections::{BTreeMap, BTreeSet};

const UNIT_TESTS: &str = "src/test/unit/";
const TESTS: &str = "src/test";
const PRODUCTION: &str = "src/main";
/// The files a module can be, after its path.
const ROOTS: [&str; 3] = [".rs", "/mod.rs", "/lib.rs"];
/// Files that stand for the folder they are in.
const FOLDERS: [&str; 3] = ["mod", "main", "lib"];

/// UT-3: no unit a unit test depends on, however far, does I/O.
pub fn reach(products: &Products) -> Report {
    let graph = graph(products);
    let tests = products.units.iter().filter(|unit| {
        let tested = !unit.facts.declared.wiring.tests.is_empty();
        tested && unit.name().starts_with(UNIT_TESTS)
    });
    let found = tests.filter_map(|test| {
        let unit = graph.doing_io(test)?;
        let finding = Finding {
            path: &test.path,
            message: format!("reaches I/O through {}", unit.name()),
        };
        Some(finding.under("UT-3"))
    });
    Report {
        violations: found.collect(),
    }
}

/// The units by their product and path there, and the packages of each product.
struct Graph<'held> {
    units: BTreeMap<(&'held str, &'held str), &'held Unit>,
    packages: BTreeMap<&'held str, String>,
}

fn graph(products: &Products) -> Graph<'_> {
    let units = products.units.iter();
    let units = units.map(|unit| ((unit.root.as_str(), unit.name()), unit));
    let packages = products.packages.iter().map(|package| {
        let root = package
            .path
            .rfind('/')
            .map_or("", |at| &package.path[..=at]);
        (root, package.name.replace('-', "_"))
    });
    Graph {
        units: units.collect(),
        packages: packages.collect(),
    }
}

struct Named<'held> {
    unit: &'held Unit,
    path: &'held str,
}

impl<'held> Graph<'held> {
    /// The first unit found doing I/O, breadth first from the test.
    fn doing_io(&self, test: &'held Unit) -> Option<&'held Unit> {
        let mut pending = vec![test];
        let mut seen = BTreeSet::from([test.name()]);
        let mut at = 0;
        while let Some(&unit) = pending.get(at) {
            if unit.facts.declared.wiring.reach.io.is_some() {
                return Some(unit);
            }
            let named = unit.facts.declared.wiring.reach.paths.iter();
            let found = named.filter_map(|path| self.target(Named { unit, path }));
            pending.extend(found.filter(|found| seen.insert(found.name())));
            at += 1;
        }
        None
    }

    /// The unit of the longest part of the path that is one.
    fn target(&self, named: Named<'held>) -> Option<&'held Unit> {
        let root = named.unit.root.as_str();
        let parts = self.parts(named);
        let lengths = (1..=parts.len()).rev();
        let mut files = lengths.flat_map(|length| {
            let stem = parts[..length].join("/");
            ROOTS.map(|end| format!("{stem}{end}"))
        });
        files.find_map(|file| self.units.get(&(root, file.as_str())).copied())
    }

    /// The path from the root of the product, a folder or file a part.
    fn parts(&self, named: Named<'held>) -> Vec<&'held str> {
        let Named { unit, path } = named;
        let mut written = path.split("::").peekable();
        let package = self.packages.get(unit.root.as_str());
        let named = |first: &str| package.is_some_and(|name| name == first);
        let mut parts = match written.next_if(|first| *first == "crate" || named(first)) {
            Some("crate") => crate_of(unit).split('/').collect(),
            Some(_) => PRODUCTION.split('/').collect(),
            None => module(unit),
        };
        written.next_if_eq(&"self");
        while written.next_if_eq(&"super").is_some() {
            parts.pop();
        }
        parts.extend(written);
        parts
    }
}

fn crate_of(unit: &Unit) -> &'static str {
    let test = unit.name().starts_with(TESTS);
    if test { TESTS } else { PRODUCTION }
}

/// The folders of the module a unit is.
fn module(unit: &Unit) -> Vec<&str> {
    let stem = unit.name().strip_suffix(".rs").unwrap_or(unit.name());
    let mut parts: Vec<&str> = stem.split('/').collect();
    if parts.last().is_some_and(|last| FOLDERS.contains(last)) {
        parts.pop();
    }
    parts
}
