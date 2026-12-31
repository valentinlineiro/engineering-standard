//! ARC-1: who may depend on whom, by the path of each unit.

use super::location::Layer;
use super::modules::{Written, module, resolved};
use super::{Package, Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const PRODUCTION: &str = "src/main/";
const RULE: &str = "ARC-1";
const ROOT: &str = "crate";
const INTERNAL: [&str; 3] = [ROOT, "self", "super"];
const ROOTS: [&str; 2] = ["main", "lib"];
const MANIFEST: &str = "Cargo.toml";
const TESTS: &str = "test";

/// The graph between the layers, and what the inner ones may reach outside.
pub fn architecture(found: &Products) -> Report {
    let production = found
        .units
        .iter()
        .filter(|unit| unit.name().starts_with(PRODUCTION));
    let violations = production.flat_map(|unit| {
        let judged = Judged { unit, found };
        judged.violations()
    });
    Report {
        violations: violations.collect(),
    }
}

struct Judged<'held> {
    unit: &'held Unit,
    found: &'held Products,
}

impl Judged<'_> {
    fn package(&self) -> Option<&Package> {
        let root = self.unit.root.as_str();
        let mut packages = self.found.packages.iter();
        packages.find(|package| package.path.strip_suffix(MANIFEST) == Some(root))
    }

    fn layer(&self) -> Layer {
        Layer::of(&module(self.unit))
    }

    fn violations(&self) -> Vec<Violation> {
        let wiring = self.unit.facts.wiring();
        let paths = wiring.reach.paths.iter();
        let mut found: Vec<String> = paths.filter_map(|path| self.unseen(path)).collect();
        found.extend(self.impure());
        found.extend(self.tested());
        found.sort();
        found.dedup();
        found.into_iter().map(|said| self.broken(said)).collect()
    }

    /// What is wrong with a dependency the unit names.
    fn unseen(&self, path: &str) -> Option<String> {
        let (first, rest) = path.split_once("::").unwrap_or((path, ""));
        if self.declares(first) {
            return None;
        }
        let inside = INTERNAL.contains(&first);
        if inside {
            return self.hidden(path);
        }
        let other = self.is_of_the_workspace(first);
        let crossed = other.then(|| self.hidden(&format!("{ROOT}::{rest}")));
        self.unlisted(first).or_else(|| crossed.flatten())
    }

    /// A module of the unit hides a crate of its name.
    fn declares(&self, name: &str) -> bool {
        let names = &self.unit.facts.declared.names;
        let mut modules = names.iter().filter(|found| found.role.is_grouping());
        modules.any(|found| found.text == name)
    }

    /// The library of its own package, or of one it depends on.
    fn is_of_the_workspace(&self, name: &str) -> bool {
        let own = self.package();
        let mut libraries = self.found.packages.iter();
        libraries.any(|package| {
            let same = own.is_some_and(|own| own.path == package.path);
            package.library == name && (same || self.depends(name))
        })
    }

    fn depends(&self, name: &str) -> bool {
        let package = self.package();
        package.is_some_and(|package| package.dependencies.iter().any(|found| found == name))
    }

    fn hidden(&self, path: &str) -> Option<String> {
        let own = module(self.unit);
        let root = ROOTS.iter().any(|root| own == [*root]);
        let from = if root { &[][..] } else { &own[..] };
        let target = resolved(Written { from, path });
        let layer = self.layer();
        let hidden = !layer.sees(&target);
        hidden.then(|| format!("{} may not depend on `{path}`", layer.said()))
    }

    /// A crate of the manifest the layer does not list.
    fn unlisted(&self, name: &str) -> Option<String> {
        let layer = self.layer();
        let mut lines = self.found.allowed.iter();
        let listed = lines.any(|line| {
            let mut words = line.split_whitespace();
            let of = words.next() == Some(layer.said());
            of && words
                .next()
                .is_some_and(|word| word.replace('-', "_") == name)
        });
        let unlisted = layer.is_core() && self.depends(name) && !listed;
        unlisted.then(|| format!("{} does not list the crate `{name}`", layer.said()))
    }

    /// Nondeterminism, input and output, and crates the layer does not list.
    fn impure(&self) -> Vec<String> {
        let layer = self.layer();
        if !layer.is_core() {
            return Vec::new();
        }
        let reach = &self.unit.facts.wiring().reach;
        let banned = reach.banned.iter().filter(|banned| banned.rule == RULE);
        let mut found: Vec<String> = banned
            .map(|banned| format!("{} may not depend on `{}`", layer.said(), banned.mark.text))
            .collect();
        let io = reach.io.filter(|_| layer.is_pure());
        found.extend(io.map(|_| "domain may not do input or output".to_string()));
        found
    }

    /// Code taken by path from the tests.
    fn tested(&self) -> Option<String> {
        let pulls = &self.unit.facts.shape().pulls;
        let taken = pulls
            .iter()
            .any(|path| path.split('/').any(|segment| segment == TESTS));
        taken.then(|| "production may not depend on src/test/".to_string())
    }

    fn broken(&self, message: String) -> Violation {
        let path = &self.unit.path;
        Finding { path, message }.under(RULE)
    }
}
