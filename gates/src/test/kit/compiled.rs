//! Repositories made to be compiled, and what Clippy finds in them.

use crate::scratch::{committed, empty};
use crate::told::told;
use gate::checks::application::linter::Linter;
use gate::checks::domain::product::{Facts, Source, Unit};
use gate::checks::infrastructure::out::linter::Clippy;
use std::fs;
use std::path::PathBuf;

pub const MANIFEST: &str =
    "[package]\nname = \"sample\"\nversion = \"0.0.0\"\nedition = \"2024\"\n";

pub const DISCARDING: &str = "#![allow(clippy::all)]\nfn load() -> Result<u8, u8> {\n    Err(1)\n}\npub fn read() -> u8 {\n    let _ = load();\n    load().unwrap_or(0)\n}\n";

pub struct File {
    pub path: &'static str,
    pub text: &'static str,
}

pub struct Layout {
    pub name: &'static str,
    pub files: &'static [File],
    pub product: &'static str,
}

struct Placed {
    path: &'static str,
    product: &'static str,
}

fn at(placed: Placed) -> Unit {
    let Placed { path, product } = placed;
    Unit {
        path: path.to_string(),
        root: product.to_string(),
        source: Source {
            text: String::new(),
            edition: Some("2024".to_string()),
        },
        facts: Facts::default(),
    }
}

struct Made {
    root: PathBuf,
    units: Vec<Unit>,
}

/// A repository of these files, committed.
pub fn repository(layout: &Layout) -> PathBuf {
    let root = empty(layout.name);
    for file in layout.files {
        let path = root.join(file.path);
        fs::create_dir_all(path.parent().expect("folder")).expect("folder");
        fs::write(path, file.text).expect("file");
    }
    committed(&root);
    root
}

/// The repository of the layout and the units of its product.
fn made(layout: Layout) -> Made {
    let root = repository(&layout);
    let product = layout.product;
    let sources = layout.files.iter();
    let sources = sources.filter(|file| file.path.ends_with(".rs"));
    let units = sources.map(|file| {
        at(Placed {
            path: file.path,
            product,
        })
    });
    Made {
        root,
        units: units.collect(),
    }
}

/// The findings of one product of a repository made of these files.
pub fn found(layout: Layout) -> Result<Vec<String>, String> {
    let Made { root, units } = made(layout);
    let found = told(Clippy::new(root).discarded(&units));
    found.map(|found| {
        let found = found.into_iter();
        let said = found.map(|found| format!("{}:{}", found.path, found.mark.line));
        said.collect()
    })
}

/// What the product's target folder holds after a run.
pub fn targeted(layout: Layout) -> Vec<String> {
    let product = layout.product;
    let Made { root, units } = made(layout);
    Clippy::new(root.clone()).discarded(&units).expect("judged");
    let held = fs::read_dir(root.join(product).join("target")).expect("target");
    let names = held.map(|entry| entry.expect("entry").file_name());
    names.map(|name| name.display().to_string()).collect()
}

/// Whether each of two runs at once on one repository is assessed.
pub fn overlapped(layout: Layout) -> [bool; 2] {
    let Made { root, units } = made(layout);
    let assessed = || Clippy::new(root.clone()).discarded(&units).is_ok();
    std::thread::scope(|scope| {
        let runs = [(); 2].map(|()| scope.spawn(assessed));
        runs.map(|run| run.join().expect("run"))
    })
}
