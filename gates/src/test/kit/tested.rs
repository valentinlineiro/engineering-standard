//! What the tests of a repository made for it did.

use crate::compiled::{Layout, repository};
use crate::told::told;
use gate::checks::application::runner::Runner;
use gate::checks::infrastructure::out::runner::Nextest;
use std::fs;
use std::path::PathBuf;

struct Made<'held> {
    root: PathBuf,
    product: &'held str,
}

fn reported(made: Made<'_>) -> Result<Vec<String>, String> {
    let Made { root, product } = made;
    let found = told(Nextest::new(root).ran(product));
    found.map(|found| {
        let told = found.into_iter().map(|outcome| {
            let test = outcome.test;
            let passed = outcome.passed;
            format!("{} {} {passed}", test.level, test.name)
        });
        told.collect()
    })
}

/// The outcomes of the tests of a repository made of these files.
pub fn ran(layout: Layout) -> Result<Vec<String>, String> {
    let product = layout.product;
    let root = repository(&layout);
    reported(Made { root, product })
}

/// The same, after the working file at `path` was overwritten and not committed.
pub fn edited(layout: Layout) -> Result<Vec<String>, String> {
    let product = layout.product;
    let root = repository(&layout);
    for file in layout.files {
        let path = root.join(file.path);
        if file.path.ends_with("adding.rs") {
            fs::write(path, "#[test]\nfn shouldAdd() {\n    panic!();\n}\n").expect("edit");
        }
    }
    reported(Made { root, product })
}
