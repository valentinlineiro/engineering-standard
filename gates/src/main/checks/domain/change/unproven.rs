use super::{Finding, Parts, Violation, is_fixture};
use std::collections::{BTreeMap, BTreeSet};

const PRODUCTION: &str = "src/main/";
const LAYERS: [&str; 2] = ["domain", "application"];
/// The levels whose change proves something: a double or the kit proves nothing.
const LEVELS: [&str; 4] = [
    "src/test/unit/",
    "src/test/it/",
    "src/test/e2e/",
    "src/test/fuzz/",
];

/// What a path holds before `marker`, when that is the folder of a product.
fn rooted<'held>(path: &'held str) -> impl Fn(&str) -> Option<(&'held str, &'held str)> {
    move |marker| {
        let (root, within) = path.split_once(marker)?;
        let folder = root.is_empty() || root.ends_with('/');
        folder.then_some((root, within))
    }
}

/// The product a path is production of, when it is in a layer.
fn produced(path: &str) -> Option<&str> {
    let (root, module) = rooted(path)(PRODUCTION)?;
    let folders = module.rsplit_once('/')?.0;
    let layered = folders.split('/').any(|folder| LAYERS.contains(&folder));
    layered.then_some(root)
}

/// The product whose test a path is.
fn tested(path: &str) -> Option<&str> {
    let found = LEVELS.into_iter().find_map(rooted(path));
    found.map(|(root, _)| root)
}

/// WF-1: each product whose domain or application changes, and none of its tests.
pub fn check(parts: &Parts) -> Vec<Violation> {
    let paths = || parts.paths.iter().map(String::as_str);
    let changed = || paths().filter(|path| !is_fixture(path));
    let proven: BTreeSet<&str> = changed().filter_map(tested).collect();
    let production = changed().filter_map(|path| Some((produced(path)?, path)));
    let products: BTreeMap<&str, &str> = production.collect();
    let unproven = products
        .into_iter()
        .filter(|(root, _)| !proven.contains(root));
    unproven.map(|(_, path)| finding(path)).collect()
}

fn finding(path: &str) -> Violation {
    let found = Finding {
        path,
        message: "changes with no test of its product".to_string(),
    };
    found.under("WF-1")
}
