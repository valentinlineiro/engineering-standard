//! ARC-1: who may depend on whom, by the path of each unit.

use super::location::Layer;
use super::modules::{Written, module, resolved};
use super::{Package, Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const PRODUCTION: &str = "src/main/";
const RULE: &str = "ARC-1";
const ROOT: &str = "crate";
const INTERNAL: [&str; 3] = [ROOT, "self", "super"];
const FAKES: &str = "fakes";
const MANIFEST: &str = "Cargo.toml";
const TESTS: &str = "test/";

/// The graph between the layers, and what the inner ones may reach outside.
pub fn architecture(found: &Products) -> Report {
    let production = found
        .units
        .iter()
        .filter(|unit| unit.name().starts_with(PRODUCTION));
    let violations = production.flat_map(|unit| {
        let package = found
            .packages
            .iter()
            .find(|package| package.path.strip_suffix(MANIFEST) == Some(unit.root.as_str()));
        let allowed = &found.allowed;
        let judged = Judged {
            unit,
            package,
            allowed,
        };
        judged.violations()
    });
    Report {
        violations: violations.collect(),
    }
}

struct Judged<'held> {
    unit: &'held Unit,
    package: Option<&'held Package>,
    allowed: &'held [String],
}

impl Judged<'_> {
    fn layer(&self) -> Layer {
        Layer::of(&module(self.unit))
    }

    fn violations(&self) -> Vec<Violation> {
        let paths = self.unit.facts.wiring().reach.paths.iter();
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
        let library = self.package.map(|package| package.library.as_str());
        if library == Some(first) {
            return self.hidden(&format!("{ROOT}::{rest}"));
        }
        if INTERNAL.contains(&first) {
            return self.hidden(path);
        }
        self.unlisted(first)
    }

    fn hidden(&self, path: &str) -> Option<String> {
        let from = module(self.unit);
        let from = &from;
        let target = resolved(Written { from, path });
        let layer = self.layer();
        let fake = layer == Layer::Composition && target.contains(&FAKES);
        let hidden = !layer.sees(Layer::of(&target)) || fake;
        hidden.then(|| format!("{} may not depend on `{path}`", layer.said()))
    }

    /// A crate of the manifest the layer does not list.
    fn unlisted(&self, name: &str) -> Option<String> {
        let layer = self.layer();
        let depended = self
            .package
            .is_some_and(|package| package.dependencies.iter().any(|found| found == name));
        let line = format!("{} {name}", layer.said());
        let listed = self.allowed.contains(&line);
        let unlisted = layer.is_core() && depended && !listed;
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
        let io = reach.io.filter(|_| layer == Layer::Domain);
        found.extend(io.map(|_| "domain may not do input or output".to_string()));
        found
    }

    /// Code taken by path from the tests.
    fn tested(&self) -> Option<String> {
        let pulls = &self.unit.facts.shape().pulls;
        let taken = pulls.iter().any(|path| path.contains(TESTS));
        taken.then(|| "production may not depend on src/test/".to_string())
    }

    fn broken(&self, message: String) -> Violation {
        let path = &self.unit.path;
        Finding { path, message }.under(RULE)
    }
}
