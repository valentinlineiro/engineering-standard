//! The crates a unit of a product depends on.

use super::location::Layer;
use super::modules::{Written, module, resolved};
use super::{Package, Products, Unit};

const MANIFEST: &str = "Cargo.toml";
const ROOT: &str = "crate";
const INTERNAL: [&str; 3] = [ROOT, "self", "super"];
const ROOTS: [&str; 2] = ["main", "lib"];
const STANDARD: [&str; 3] = ["std", "core", "alloc"];

/// A dependency that stays in the workspace.
pub(super) struct Inside<'held> {
    /// The path as it is written, another crate's read from its root.
    pub said: String,
    /// The segments it reaches, from the root of its crate.
    pub target: Vec<&'held str>,
    /// The folder of the product it reaches.
    pub root: &'held str,
}

#[derive(Clone, Copy)]
pub(super) struct Crates<'held> {
    pub unit: &'held Unit,
    pub found: &'held Products,
}

impl<'held> Crates<'held> {
    /// Where a path of the unit leads, when it leaves neither the workspace nor
    /// the unit through a module of its own.
    pub(super) fn inside(&self, path: &'held str) -> Option<Inside<'held>> {
        let (first, rest) = path.split_once("::").unwrap_or((path, ""));
        if self.is_hidden_by_a_module(first) {
            return None;
        }
        if INTERNAL.contains(&first) {
            return Some(self.own(path));
        }
        let target = resolved(Written {
            from: &[],
            path: rest,
        });
        let said = format!("{ROOT}::{rest}");
        let package = self.library(first)?;
        let root = package.path.strip_suffix(MANIFEST)?;
        Some(Inside { said, target, root })
    }

    fn package(&self) -> Option<&Package> {
        let root = self.unit.root.as_str();
        let mut packages = self.found.packages.iter();
        packages.find(|package| package.path.strip_suffix(MANIFEST) == Some(root))
    }

    /// A path that starts in the crate of the unit.
    fn own(&self, path: &'held str) -> Inside<'held> {
        let own = module(self.unit);
        let root = ROOTS.iter().any(|root| own == [*root]);
        let from = if root { &[][..] } else { &own[..] };
        Inside {
            said: path.to_string(),
            target: resolved(Written { from, path }),
            root: &self.unit.root,
        }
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
    fn library(&self, name: &str) -> Option<&'held Package> {
        let own = self.package();
        let mut libraries = self.found.packages.iter();
        libraries.find(|package| {
            let same = own.is_some_and(|own| own.path == package.path);
            package.library == name && (same || self.depends(name))
        })
    }

    /// The standard library, or a crate from outside the workspace.
    pub(super) fn is_external(&self, name: &str) -> bool {
        let outside = self.depends(name) && self.library(name).is_none();
        STANDARD.contains(&name) || outside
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
