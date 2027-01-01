//! The test targets of a product that hold tests a change may cite: the package
//! of the product's own manifest, at the levels that run on every change.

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
    /// The level each test target holds, by the name of the target.
    pub levels: BTreeMap<String, String>,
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
    let levels = targets.filter_map(|target| levelled(Placed { target, tests }));
    Targets {
        package: said["name"].as_str().unwrap_or_default().to_string(),
        levels: levels.collect(),
    }
}

struct Placed<'held> {
    target: &'held Value,
    tests: &'held Path,
}

/// The name and level of a test target whose root is under one of the levels.
fn levelled(placed: Placed<'_>) -> Option<(String, String)> {
    let Placed { target, tests } = placed;
    let mut kinds = target["kind"].as_array()?.iter();
    kinds.find(|kind| kind.as_str() == Some("test"))?;
    let source = Path::new(target["src_path"].as_str()?);
    let within = source.strip_prefix(tests).into_iter();
    let mut parts = within.flat_map(Path::iter);
    let level = parts.next()?.to_str()?;
    let held = LEVELS.contains(&level) && parts.next().is_some();
    let name = target["name"].as_str()?;
    held.then(|| (name.to_string(), level.to_string()))
}
