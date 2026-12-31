use super::{Finding, Parts, Violation, is_fixture};
use std::collections::{BTreeMap, BTreeSet};

const PRODUCTION: &str = "src/main/";
/// The extension of a text that is not code.
const DOCUMENT: &str = "md";
const LAYERS: [&str; 2] = ["domain", "application"];
/// The levels whose change proves something: a double or the kit proves nothing.
const LEVELS: [&str; 4] = [
    "src/test/unit/",
    "src/test/it/",
    "src/test/e2e/",
    "src/test/fuzz/",
];

/// A marker that starts a folder of a path, and the folder of the product before it.
fn rooted<'held>(path: &'held str) -> impl Fn(&str) -> Option<(&'held str, &'held str)> {
    move |marker| {
        let found = path.match_indices(marker);
        let mut split = found.map(|(at, _)| (&path[..at], &path[at + marker.len()..]));
        split.find(|(root, _)| root.is_empty() || root.ends_with('/'))
    }
}

/// The kind of a file, by the end of its name.
fn extension(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |parts| parts.1)
}

/// The product and kind of a file, when it is production of a layer: the folder
/// after its module.
fn produced(path: &str) -> Option<(&str, &str)> {
    let (root, within) = rooted(path)(PRODUCTION)?;
    let folders = within.rsplit_once('/')?.0;
    let layer = folders.split('/').nth(1)?;
    let code = extension(path) != DOCUMENT;
    (code && LAYERS.contains(&layer)).then_some((root, extension(path)))
}

/// The product and kind of a test.
fn tested(path: &str) -> Option<(&str, &str)> {
    let (root, _) = LEVELS.into_iter().find_map(rooted(path))?;
    Some((root, extension(path)))
}

/// What the tests of a change prove, and the files it removes.
struct Proof<'held> {
    gone: BTreeSet<&'held str>,
    paths: Vec<&'held str>,
}

impl<'held> Proof<'held> {
    fn of(parts: &'held Parts) -> Self {
        let removed = parts.sizes.iter().filter(|size| size.deleted);
        let paths = parts.paths.iter().map(String::as_str);
        Self {
            gone: removed.map(|size| size.path.as_str()).collect(),
            paths: paths.filter(|path| !is_fixture(path)).collect(),
        }
    }

    /// The tests the change adds or edits, or those it removes.
    fn tests(&self) -> impl Fn(bool) -> BTreeSet<(&'held str, &'held str)> {
        move |removed| {
            let paths = self.paths.iter();
            let chosen = paths.filter(|path| self.gone.contains(*path) == removed);
            chosen.filter_map(|path| tested(path)).collect()
        }
    }

    /// The production of each product and kind.
    fn production(&self) -> BTreeMap<(&'held str, &'held str), Vec<&'held str>> {
        let mut found: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for path in &self.paths {
            if let Some(key) = produced(path) {
                found.entry(key).or_default().push(*path);
            }
        }
        found
    }
}

/// WF-1: each product whose domain or application changes, and none of its tests.
/// A removed test proves only the removal of production.
pub fn check(parts: &Parts) -> Vec<Violation> {
    let proof = Proof::of(parts);
    let tests = proof.tests();
    let (kept, removed) = (tests(false), tests(true));
    let unproven = proof.production().into_iter().filter(|(key, paths)| {
        let removal = paths.iter().all(|path| proof.gone.contains(path));
        !kept.contains(key) && !(removal && removed.contains(key))
    });
    unproven
        .filter_map(|(_, paths)| paths.first().map(|path| finding(path)))
        .collect()
}

fn finding(path: &str) -> Violation {
    let found = Finding {
        path,
        message: "changes with no test of its product".to_string(),
    };
    found.under("WF-1")
}
