//! The `Cargo.toml` that makes a folder a product.

use super::Package;
use super::language::is_under_source;
use crate::checks::domain::contents::Tracked;

const MANIFEST: &str = "Cargo.toml";
const WORKSPACE: &str = "[workspace.package]";
/// Cargo takes it when a manifest names none.
const UNNAMED: &str = "2015";

pub(super) fn is_manifest(path: &str) -> bool {
    path.rsplit('/').next() == Some(MANIFEST)
}

/// One under `src/` is not a root: it would hide its folder from the layout.
pub(super) fn is_root(file: &Tracked) -> bool {
    !file.link && is_manifest(&file.path) && !is_under_source(&file.path)
}

/// The deepest product folder that holds the path.
pub(super) fn root<'held>(asked: (&str, &[&'held Tracked])) -> Option<&'held str> {
    let (path, manifests) = asked;
    let folders = manifests.iter().map(|file| folder(file));
    let holding = folders.filter(|folder| path.starts_with(folder));
    holding.max_by_key(|folder| folder.len())
}

pub(super) fn edition(asked: (&str, &[&Tracked])) -> Option<String> {
    let (root, manifests) = asked;
    let own = manifests.iter().find(|file| folder(file) == root)?;
    let text = String::from_utf8_lossy(&own.bytes);
    let Some(line) = written(&text) else {
        return Some(UNNAMED.to_string());
    };
    quoted(line).or_else(|| inherited((root, manifests)))
}

pub(super) fn package(manifest: &Tracked) -> Option<Package> {
    let text = String::from_utf8_lossy(&manifest.bytes);
    let section = text.split_once("[package]")?.1;
    let own = section.split("\n[").next().unwrap_or_default();
    let mut lines = own.lines().map(str::trim);
    let line = lines.find(|line| line.starts_with("name"))?;
    Some(Package {
        path: manifest.path.clone(),
        name: quoted(line)?,
    })
}

fn folder(manifest: &Tracked) -> &str {
    &manifest.path[..manifest.path.len() - MANIFEST.len()]
}

fn written(text: &str) -> Option<&str> {
    let mut lines = text.lines().map(str::trim);
    lines.find(|line| line.starts_with("edition"))
}

fn quoted(line: &str) -> Option<String> {
    line.split(['"', '\'']).nth(1).map(str::to_string)
}

fn inherited(asked: (&str, &[&Tracked])) -> Option<String> {
    let (root, manifests) = asked;
    let above = manifests
        .iter()
        .filter(|file| root.starts_with(folder(file)));
    let mut shared = above.filter_map(|file| {
        let text = String::from_utf8_lossy(&file.bytes);
        let section = text.split_once(WORKSPACE)?.1;
        written(section).and_then(quoted)
    });
    shared.next()
}
