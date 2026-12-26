//! Which unit a path names, from the unit that writes it.

use super::layout::{Pulled, resolved};
use super::{Products, Unit};
use std::collections::BTreeMap;

const TESTS: [&str; 2] = ["src", "test"];
const PRODUCTION: [&str; 2] = ["src", "main"];
/// The folders of `src/test` that are a crate of their own.
const LEVELS: [&str; 2] = ["unit", "it"];
/// Where the level stands in `src/test/<level>`, and how long that is.
const LEVEL_AT: usize = 2;
const LEVEL_PARTS: usize = 3;
/// The files a module can be, after its path.
const ROOTS: [&str; 4] = [".rs", "/mod.rs", "/lib.rs", "/main.rs"];
/// Files that stand for the folder they are in.
const FOLDERS: [&str; 3] = ["mod", "main", "lib"];

/// The units by their path, and the libraries the products offer.
pub(super) struct Graph<'held> {
    units: BTreeMap<&'held str, &'held Unit>,
    libraries: Vec<Library<'held>>,
}

/// The name a product is imported by, and its folder.
struct Library<'held> {
    name: &'held str,
    root: &'held str,
}

pub(super) fn graph(products: &Products) -> Graph<'_> {
    let units = products.units.iter();
    let libraries = products.packages.iter().map(|package| {
        let end = package.path.rfind('/').map_or(0, |at| at + 1);
        Library {
            name: &package.library,
            root: &package.path[..end],
        }
    });
    Graph {
        units: units.map(|unit| (unit.path.as_str(), unit)).collect(),
        libraries: libraries.collect(),
    }
}

pub(super) struct Named<'held> {
    pub(super) unit: &'held Unit,
    pub(super) path: &'held str,
}

/// A path from the folder of a product, a folder or file a part.
struct Located<'held> {
    root: &'held str,
    parts: Vec<&'held str>,
}

impl<'held> Graph<'held> {
    /// The unit of the longest part of the path that is one.
    pub(super) fn target(&self, named: Named<'held>) -> Option<&'held Unit> {
        let Located { root, parts } = self.located(named);
        let lengths = (1..=parts.len()).rev();
        let mut files = lengths.flat_map(|length| {
            let stems = stems(&parts[..length]).into_iter();
            stems.flat_map(|stem| ROOTS.map(|end| format!("{root}{stem}{end}")))
        });
        files.find_map(|file| self.units.get(file.as_str()).copied())
    }

    /// The units whose code this one takes by path.
    pub(super) fn pulled(&self, unit: &'held Unit) -> impl Iterator<Item = &'held Unit> {
        let targets = unit.facts.form.shape.pulls.iter();
        let paths = targets.filter_map(|target| {
            let from = &unit.path;
            resolved(Pulled { from, target })
        });
        paths.filter_map(|path| self.units.get(path.as_str()).copied())
    }

    fn located(&self, named: Named<'held>) -> Located<'held> {
        let Named { unit, path } = named;
        let mut written = path.split("::").peekable();
        let first = written.peek().copied().unwrap_or_default();
        let absolute = self.anchored(Named { unit, path: first });
        written.next_if(|_| absolute.is_some());
        let mut found = absolute.unwrap_or_else(|| Located {
            root: &unit.root,
            parts: module(unit),
        });
        written.next_if_eq(&"self");
        while written.next_if_eq(&"super").is_some() {
            found.parts.pop();
        }
        found.parts.extend(written);
        found
    }

    /// Where a path starts when its first part names a crate.
    fn anchored(&self, named: Named<'held>) -> Option<Located<'held>> {
        let Named { unit, path } = named;
        let own = unit.root.as_str();
        if path == "crate" {
            let parts = crate_of(unit);
            return Some(Located { root: own, parts });
        }
        let library = self.library(Asked { name: path, own });
        library.map(|root| Located {
            root,
            parts: PRODUCTION.to_vec(),
        })
    }

    /// The folder of the product of this name, the own one first.
    fn library(&self, asked: Asked<'held>) -> Option<&'held str> {
        let Asked { name, own } = asked;
        let named = self.libraries.iter().filter(|found| found.name == name);
        let roots = named.map(|found| found.root);
        roots.min_by_key(|root| *root != own)
    }
}

struct Asked<'held> {
    name: &'held str,
    own: &'held str,
}

/// The path, and the same outside the level of test it is written in.
fn stems(parts: &[&str]) -> Vec<String> {
    let level =
        parts.len() > LEVEL_PARTS && parts.starts_with(&TESTS) && LEVELS.contains(&parts[LEVEL_AT]);
    let shared = level.then(|| {
        [&parts[..LEVEL_AT], &parts[LEVEL_PARTS..]]
            .concat()
            .join("/")
    });
    std::iter::once(parts.join("/")).chain(shared).collect()
}

/// The folders of the crate a unit belongs to.
fn crate_of(unit: &Unit) -> Vec<&str> {
    let parts: Vec<&str> = unit.name().split('/').collect();
    let test = parts.starts_with(&TESTS);
    let level = test && parts.len() > LEVEL_PARTS;
    match level {
        true => parts[..LEVEL_PARTS].to_vec(),
        false if test => TESTS.to_vec(),
        false => PRODUCTION.to_vec(),
    }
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
