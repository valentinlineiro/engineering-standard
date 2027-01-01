//! Clippy, run on a copy of what is judged, with the configuration written here.

mod cargo;
mod copy;
mod metadata;
mod place;
pub mod report;

use crate::checks::application::linter::Linter;
use crate::checks::domain::product::{Discarded, Unit};
use crate::checks::domain::shared::ReadError;
use cargo::Compiled;
use copy::Copy;
use place::{Place, Placing, placed};
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub struct Clippy {
    root: PathBuf,
}

struct Linted<'held> {
    copy: &'held Copy,
    units: &'held [Unit],
}

impl Clippy {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn linted(&self, asked: Linted<'_>) -> Result<Vec<Discarded>, ReadError> {
        let Linted { copy, units } = asked;
        let products: BTreeSet<&str> = units.iter().map(|unit| unit.root.as_str()).collect();
        let mut kept = Vec::new();
        for product in products {
            let tree = &copy.tree().canonicalize()?;
            let compiled = Compiled {
                copy,
                root: &self.root,
                product,
            };
            kept.extend(read(Read {
                compiled,
                units,
                tree,
            })?);
        }
        Ok(once(kept))
    }
}

/// A product to compile, and where its findings are looked for.
struct Read<'held> {
    compiled: Compiled<'held>,
    units: &'held [Unit],
    tree: &'held Path,
}

/// What Clippy reports of the product, at its units.
fn read(asked: Read<'_>) -> Result<Vec<Discarded>, ReadError> {
    let Read {
        compiled,
        units,
        tree,
    } = asked;
    let reported = cargo::reported(compiled)?;
    let found = report::found(&reported.text)?;
    let base = &reported.base;
    let place = Place { units, base, tree };
    placed(Placing { found, place })
}

/// Each finding once: a library is built again for its tests and its users.
fn once(found: Vec<Discarded>) -> Vec<Discarded> {
    let keyed = found.into_iter().map(|found| {
        let (path, line) = (&found.path, found.mark.line);
        (format!("{path}:{line:09}:{}", found.mark.text), found)
    });
    keyed.collect::<BTreeMap<_, _>>().into_values().collect()
}

impl Linter for Clippy {
    fn discarded(&self, units: &[Unit]) -> Result<Vec<Discarded>, ReadError> {
        let copy = Copy::of(&self.root)?;
        let found = self.linted(Linted { copy: &copy, units });
        copy.removed()?;
        found
    }
}
