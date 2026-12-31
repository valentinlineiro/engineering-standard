//! MOD-1: what one module may see of another, and what `shared/` may hold.

use super::crates::{Crates, Inside};
use super::cycles::{Edge, Module, cycles};
use super::modules::{folder, is_wiring, module, owner, part};
use super::{Mark, Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};
use std::collections::BTreeSet;

const PRODUCTION: &str = "src/main/";
const RULE: &str = "MOD-1";
const SHARED: &str = "shared";
const ROOTS: [&str; 2] = ["main", "lib"];
const GLOB: &str = "*";
const INFRASTRUCTURE: &str = "infrastructure";
const HELD: &str = "shared/ holds values and errors";

/// Who depends on which module, through what, and what is shared.
pub fn boundaries(found: &Products) -> Report {
    let production: Vec<&Unit> = found
        .units
        .iter()
        .filter(|unit| unit.name().starts_with(PRODUCTION))
        .collect();
    let judged = production.iter().map(|&unit| Judged { unit, found });
    let mut violations: Vec<Violation> = judged.clone().flat_map(Judged::violations).collect();
    let edges: Vec<Edge<'_>> = judged.flat_map(Judged::edges).collect();
    violations.extend(cycles(&edges));
    Report { violations }
}

/// The module a dependency leads into.
fn reached<'held>(found: &Inside<'held>) -> Option<Module<'held>> {
    let root = found.root;
    let name = found.target.first().copied()?;
    Some(Module { root, name })
}

#[derive(Clone, Copy)]
struct Judged<'held> {
    unit: &'held Unit,
    found: &'held Products,
}

impl<'held> Judged<'held> {
    /// The paths of the unit into a module it is no part of.
    fn crossings(self) -> Vec<Inside<'held>> {
        if ROOTS.iter().any(|root| module(self.unit) == [*root]) {
            return Vec::new();
        }
        let crates = Crates {
            unit: self.unit,
            found: self.found,
        };
        let reach = &self.unit.facts.wiring().reach;
        let paths = reach.paths.iter();
        let inside = paths.filter_map(|path| crates.inside(path));
        let own = self.own();
        let crossing = inside.filter(|found| {
            let to = reached(found);
            to.is_some_and(|to| Some(to) != own && self.is_module(to))
        });
        crossing.collect()
    }

    /// The module the unit may see all of.
    fn own(self) -> Option<Module<'held>> {
        let root = self.unit.root.as_str();
        owner(self.unit).map(|name| Module { root, name })
    }

    fn of(self, module: Module<'held>) -> impl Iterator<Item = &'held Unit> {
        let units = self.found.units.iter();
        units.filter(move |other| other.root == module.root && folder(other) == Some(module.name))
    }

    fn is_module(self, module: Module<'held>) -> bool {
        self.of(module).next().is_some()
    }

    fn edges(self) -> Vec<Edge<'held>> {
        let Some(name) = folder(self.unit) else {
            return Vec::new();
        };
        let root = self.unit.root.as_str();
        let from = Module { root, name };
        let targets = self.crossings().into_iter();
        let targets: BTreeSet<Module<'held>> =
            targets.filter_map(|found| reached(&found)).collect();
        let unit = self.unit;
        let edges = targets.into_iter().map(|to| Edge { unit, from, to });
        edges.collect()
    }

    /// What the module of the target does not name itself.
    fn unentered(self, found: &Inside<'held>) -> bool {
        let Some((to, inner)) = reached(found).zip(found.target.get(1)) else {
            return false;
        };
        let mut parts = self.of(to);
        *inner == GLOB || parts.any(|other| module(other).get(1) == Some(inner))
    }

    fn crossed(self, found: Inside<'held>) -> Option<String> {
        let outer = is_wiring(self.unit) || part(self.unit) == Some(INFRASTRUCTURE);
        if !outer {
            let allowed = "only infrastructure/ and composition/ may depend on another module";
            return Some(format!("{allowed}: `{}`", found.said));
        }
        let to = reached(&found).map_or("", |to| to.name);
        let deep = self.unentered(&found);
        deep.then(|| format!("`{}` is not in the public entry of module {to}", found.said))
    }

    /// What a unit of `shared/` holds that is no value and no error.
    fn unshared(self) -> Vec<String> {
        if module(self.unit).first() != Some(&SHARED) {
            return Vec::new();
        }
        let types = self.unit.facts.types();
        let traits = types.interfaces.iter();
        let traits = traits.map(|found| format!("`{}` is a trait: {HELD}", found.name));
        let loose = types.builds.loose.iter();
        let loose =
            loose.map(|Mark { text, .. }| format!("`{text}` is free or mutates its value: {HELD}"));
        traits.chain(loose).collect()
    }

    fn violations(self) -> Vec<Violation> {
        let crossings = self.crossings().into_iter();
        let mut said: Vec<String> = crossings.filter_map(|found| self.crossed(found)).collect();
        said.extend(self.unshared());
        said.sort();
        said.dedup();
        let path = &self.unit.path;
        let broken = said
            .into_iter()
            .map(|message| Finding { path, message }.under(RULE));
        broken.collect()
    }
}
