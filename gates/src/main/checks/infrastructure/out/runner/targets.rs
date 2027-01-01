//! The test targets of a product that hold tests a change may cite: the package
//! of the product's own manifest, at the levels that run on every change.

use super::junit::Root;
use crate::checks::domain::change::module;
use crate::checks::domain::shared::ReadError;
use crate::checks::infrastructure::out::metadata::Metadata;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const LEVELS: [&str; 3] = ["unit", "it", "fuzz"];

#[derive(Default)]
pub(super) struct Targets {
    pub package: String,
    /// Where each test target has its root, by the name of the target.
    pub roots: BTreeMap<String, Root>,
}

pub(super) fn of(product: &Path) -> Result<Targets, ReadError> {
    let folder = &fs::canonicalize(product)?;
    let metadata = Metadata::of(folder)?;
    let package = metadata.package(&folder.join("Cargo.toml"));
    Ok(package.map_or_else(Targets::default, |said| tested(Package { said, folder })))
}

struct Package<'held> {
    said: &'held Value,
    folder: &'held Path,
}

fn tested(package: Package<'_>) -> Targets {
    let Package { said, folder } = package;
    let tests = &folder.join("src/test");
    let targets = said["targets"].as_array().into_iter().flatten();
    let roots = targets.filter_map(|target| rooted(Placed { target, tests }));
    Targets {
        package: said["name"].as_str().unwrap_or_default().to_string(),
        roots: roots.collect(),
    }
}

struct Placed<'held> {
    target: &'held Value,
    tests: &'held Path,
}

/// The name and root of a test target whose root is under one of the levels.
fn rooted(placed: Placed<'_>) -> Option<(String, Root)> {
    let Placed { target, tests } = placed;
    let mut kinds = target["kind"].as_array()?.iter();
    kinds.find(|kind| kind.as_str() == Some("test"))?;
    let source = Path::new(target["src_path"].as_str()?);
    let mut within = source.strip_prefix(tests).into_iter();
    let within = within.find_map(Path::to_str)?;
    let found = module(&format!("src/test/{within}"))?;
    let name = target["name"].as_str()?;
    let held = LEVELS.contains(&found.level.as_str());
    let root = Root {
        level: found.level,
        module: found.name,
    };
    held.then(|| (name.to_string(), root))
}
