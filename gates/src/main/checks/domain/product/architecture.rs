//! ARC-1: who may depend on whom, by the path of each unit.

use super::crates::Crates;
use super::location::Layer;
use super::modules::{Written, module, resolved};
use super::{Products, Unit};
use crate::checks::domain::shared::{Finding, Report, Violation};

const PRODUCTION: &str = "src/main/";
const RULE: &str = "ARC-1";
const ROOT: &str = "crate";
const INTERNAL: [&str; 3] = [ROOT, "self", "super"];
const ROOTS: [&str; 2] = ["main", "lib"];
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
        let unit = self.unit;
        let crates = Crates {
            unit,
            found: self.found,
        };
        if crates.is_hidden_by_a_module(first) {
            return None;
        }
        if INTERNAL.contains(&first) {
            return self.hidden(path);
        }
        let other = crates.is_of_the_workspace(first);
        let crossed = other.then(|| self.hidden(&format!("{ROOT}::{rest}")));
        let unlisted = crates.unlisted(first);
        unlisted.or_else(|| crossed.flatten())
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
