//! The crates a unit of a product depends on.

use super::location::Layer;
use super::modules::module;
use super::{Package, Products, Unit};

const MANIFEST: &str = "Cargo.toml";

pub(super) struct Crates<'held> {
    pub unit: &'held Unit,
    pub found: &'held Products,
}

impl Crates<'_> {
    fn package(&self) -> Option<&Package> {
        let root = self.unit.root.as_str();
        let mut packages = self.found.packages.iter();
        packages.find(|package| package.path.strip_suffix(MANIFEST) == Some(root))
    }

    /// A module of the unit hides a crate of its name.
    pub(super) fn is_hidden_by_a_module(&self, name: &str) -> bool {
        let declared = &self.unit.facts.declared;
        let mut modules = declared
            .names
            .iter()
            .filter(|found| found.role.is_grouping());
        modules.any(|found| found.text == name)
    }

    /// The library of its own package, or of one it depends on.
    pub(super) fn is_of_the_workspace(&self, name: &str) -> bool {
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

    /// A crate of the manifest the layer does not list.
    pub(super) fn unlisted(&self, name: &str) -> Option<String> {
        let layer = Layer::of(&module(self.unit));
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
}
