//! The source units of each product, as the Rust adapter recognises them.

mod bans;
mod body;
mod branches;
mod branching;
mod comments;
mod complexity;
mod contracts;
mod delivery;
mod duplication;
mod encoding;
mod facts;
mod format;
mod isolation;
mod judged;
mod language;
mod layout;
mod manifest;
mod markers;
mod marks;
mod measured;
mod modules;
mod naming;
mod parameters;
mod placement;
mod reach;
mod resolution;
mod shapes;
mod signature;
mod tested;
mod titles;
mod types;
mod use_cases;
mod wiring;

pub use bans::bans;
pub use body::bodies;
pub use branches::{Branch, Branching, On};
pub use branching::branching;
pub use comments::{Around, Comment, comments};
pub use complexity::complexity;
pub use contracts::contracts;
pub use delivery::delivery;
pub use duplication::duplication;
pub use encoding::encoding;
pub use facts::{Declared, Facts, Form, Mark, Marks, Name, Role, Shape, Tests};
pub use format::{Formatting, format};
pub use isolation::isolation;
pub use judged::judged;
pub use layout::{Scanned, layout};
pub use marks::marks;
pub use measured::{Function, Imposer, Measured, Size, Token};
pub use naming::naming;
pub use parameters::parameters;
pub use placement::placement;
pub use reach::reach;
pub use shapes::shapes;
pub use signature::{Fault, Parameter};
pub use tested::tested;
pub use titles::titles;
pub use types::{Interface, Kind, Part, Place, Types, Weight};
pub use use_cases::use_cases;
pub use wiring::{Banned, Entry, Implementation, Offered, Reach, Uses, Wiring};

use crate::checks::domain::contents::Tracked;
use crate::checks::domain::shared::{ReadError, is_fixture};
use manifest::{Editing, Rooting};

pub struct Unit {
    /// The path in the repository.
    pub path: String,
    /// The folder of its product, empty or ending in a slash.
    pub root: String,
    pub source: Source,
    /// What the language adapter reads in the source.
    pub facts: Facts,
}

impl Unit {
    /// The path inside its product.
    pub fn name(&self) -> &str {
        &self.path[self.root.len()..]
    }
}

pub struct Source {
    pub text: String,
    /// The edition of the language, when the manifests tell it.
    pub edition: Option<String>,
}

/// A file under `src/` that would take code out of sight of the layout.
pub struct Stray {
    pub path: String,
    pub fault: &'static str,
}

pub struct Products {
    pub units: Vec<Unit>,
    pub strays: Vec<Stray>,
    /// The package each manifest names.
    pub packages: Vec<Package>,
}

impl Products {
    /// Each unit with what its source says.
    pub fn described(
        self,
        facts: impl Fn(&str) -> Result<Facts, ReadError>,
    ) -> Result<Products, ReadError> {
        let units = self.units.into_iter().map(|unit| {
            let facts = facts(&unit.source.text)?;
            Ok(Unit { facts, ..unit })
        });
        Ok(Products {
            units: units.collect::<Result<_, ReadError>>()?,
            ..self
        })
    }
}

pub struct Package {
    /// The path of its manifest.
    pub path: String,
    pub name: String,
    /// The name its library is imported by.
    pub library: String,
}

pub fn units(files: &[Tracked]) -> Result<Products, ReadError> {
    let judged = || files.iter().filter(|file| !is_fixture(&file.path));
    if let Some(file) = judged().find(|file| language::is_unadapted(file)) {
        return unreadable(format!("{}: no adapter for its language", file.path));
    }
    let manifests: Vec<&Tracked> = judged().filter(|file| manifest::is_root(file)).collect();
    let sources = judged().filter(|file| !file.link && file.path.ends_with(".rs"));
    let manifests = &manifests;
    let units = sources.map(|file| unit(Sourced { file, manifests }));
    let packages = manifests.iter();
    Ok(Products {
        units: units.collect::<Result<_, _>>()?,
        strays: judged().filter_map(stray).collect(),
        packages: packages
            .filter_map(|file| manifest::package(file))
            .collect(),
    })
}

fn stray(file: &Tracked) -> Option<Stray> {
    if !language::is_under_source(&file.path) {
        return None;
    }
    let link = file.link.then_some("a symbolic link under src/");
    let manifest = manifest::is_manifest(&file.path).then_some("a manifest under src/");
    link.or(manifest).map(|fault| Stray {
        path: file.path.clone(),
        fault,
    })
}

struct Sourced<'held> {
    file: &'held Tracked,
    manifests: &'held [&'held Tracked],
}

fn unit(asked: Sourced<'_>) -> Result<Unit, ReadError> {
    let Sourced { file, manifests } = asked;
    let Some(root) = manifest::root(Rooting {
        path: &file.path,
        manifests,
    }) else {
        return unreadable(format!("{}: no Cargo.toml above it", file.path));
    };
    let source = Source {
        text: text(file)?.replace("\r\n", "\n"),
        edition: manifest::edition(Editing { root, manifests }),
    };
    Ok(Unit {
        path: file.path.clone(),
        root: root.to_string(),
        source,
        facts: Facts::default(),
    })
}

fn text(file: &Tracked) -> Result<String, ReadError> {
    String::from_utf8(file.bytes.clone())
        .or_else(|_| unreadable(format!("{}: not UTF-8", file.path)))
}

fn unreadable<Value>(message: String) -> Result<Value, ReadError> {
    Err(ReadError { message })
}
