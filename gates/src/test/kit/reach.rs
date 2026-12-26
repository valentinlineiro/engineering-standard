//! What the tests of UT-3 share: a product whose package has a name.

use gate::checks::application::parser::Parser;
use gate::checks::domain::contents::Tracked;
use gate::checks::domain::product::{Unit, reach, units};
use gate::checks::infrastructure::out::language::Rust;

const MANIFEST: &str = "[package]\nname = \"sample-app\"\nedition = \"2024\"\n";

pub struct Written<'held> {
    pub path: &'held str,
    pub text: &'held str,
}

fn tracked(written: &Written<'_>) -> Tracked {
    Tracked {
        path: written.path.to_string(),
        blob: "0123".to_string(),
        link: false,
        bytes: written.text.as_bytes().to_vec(),
    }
}

/// What UT-3 says of a product with these files.
pub fn found(files: &[Written<'_>]) -> Vec<String> {
    let manifest = tracked(&Written {
        path: "Cargo.toml",
        text: MANIFEST,
    });
    let files = std::iter::once(manifest).chain(files.iter().map(tracked));
    let mut products = units(&files.collect::<Vec<_>>()).expect("units");
    let read = products.units.into_iter().map(|unit| {
        let facts = Rust.facts(&unit.source.text).expect("facts");
        Unit { facts, ..unit }
    });
    products.units = read.collect();
    let violations = reach(&products).violations.into_iter();
    violations.map(|violation| violation.message).collect()
}

pub fn through(unit: &str) -> Vec<String> {
    vec![format!("reaches I/O through {unit}")]
}
