//! The `Cargo.toml` that makes a folder a product.

use super::Package;
use super::language::is_under_source;
use crate::checks::domain::contents::Tracked;

const MANIFEST: &str = "Cargo.toml";
const WORKSPACE: &str = "[workspace.package]";
/// Cargo takes it when a manifest names none.
const UNNAMED: &str = "2015";
const TABLE: &str = "dependencies";
const UNDER: &str = "dependencies.";
const OF_TARGET: &str = ".dependencies";
const UNDER_TARGET: &str = ".dependencies.";

pub(super) fn is_manifest(path: &str) -> bool {
    path.rsplit('/').next() == Some(MANIFEST)
}

/// One under `src/` is not a root: it would hide its folder from the layout.
pub(super) fn is_root(file: &Tracked) -> bool {
    !file.link && is_manifest(&file.path) && !is_under_source(&file.path)
}

pub(super) struct Rooting<'held> {
    pub(super) path: &'held str,
    pub(super) manifests: &'held [&'held Tracked],
}

/// The deepest product folder that holds the path.
pub(super) fn root<'held>(asked: Rooting<'held>) -> Option<&'held str> {
    let Rooting { path, manifests } = asked;
    let folders = manifests.iter().map(|file| folder(file));
    let holding = folders.filter(|folder| path.starts_with(folder));
    holding.max_by_key(|folder| folder.len())
}

pub(super) struct Editing<'held> {
    pub(super) root: &'held str,
    pub(super) manifests: &'held [&'held Tracked],
}

pub(super) fn edition(asked: Editing<'_>) -> Option<String> {
    let Editing { root, manifests } = asked;
    let own = manifests.iter().find(|file| folder(file) == root)?;
    let text = String::from_utf8_lossy(&own.bytes);
    let Some(line) = written(&text) else {
        return Some(UNNAMED.to_string());
    };
    quoted(line).or_else(|| inherited(Editing { root, manifests }))
}

pub(super) fn package(manifest: &Tracked) -> Option<Package> {
    let text = String::from_utf8_lossy(&manifest.bytes);
    let own = |section| {
        named(Sectioned {
            text: &text,
            section,
        })
    };
    let name = own("[package]")?;
    let library = own("[lib]").unwrap_or_else(|| name.replace('-', "_"));
    Some(Package {
        path: manifest.path.clone(),
        name,
        library,
        dependencies: dependencies(&text),
    })
}

/// The keys of `[dependencies]`, of those of a target, and the tables under them.
fn dependencies(text: &str) -> Vec<String> {
    let mut listing = false;
    let mut found = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(header) = header(line) {
            listing = header == TABLE || header.ends_with(OF_TARGET);
            let under = header.strip_prefix(UNDER);
            let under = under.or_else(|| header.split_once(UNDER_TARGET).map(|split| split.1));
            found.extend(under);
        } else if let Some((key, _)) = line.split_once('=').filter(|_| listing) {
            let key = key.split('.').next().unwrap_or(key);
            found.push(key.trim());
        }
    }
    let names = found.iter().map(|name| name.trim_matches(['"', '\'']));
    names.map(|name| name.replace('-', "_")).collect()
}

/// The name of the table a line opens.
fn header(line: &str) -> Option<&str> {
    let opened = line.strip_prefix('[')?;
    Some(opened.rsplit_once(']')?.0.trim())
}

struct Sectioned<'held> {
    text: &'held str,
    section: &'held str,
}

/// The `name` written in a section of a manifest.
fn named(found: Sectioned<'_>) -> Option<String> {
    let Sectioned { text, section } = found;
    let after = text.split_once(section)?.1;
    let own = after.split("\n[").next().unwrap_or_default();
    let mut lines = own.lines().map(str::trim);
    quoted(lines.find(|line| line.starts_with("name"))?)
}

pub(super) fn folder(manifest: &Tracked) -> &str {
    &manifest.path[..manifest.path.len() - MANIFEST.len()]
}

fn written(text: &str) -> Option<&str> {
    let mut lines = text.lines().map(str::trim);
    lines.find(|line| line.starts_with("edition"))
}

fn quoted(line: &str) -> Option<String> {
    line.split(['"', '\'']).nth(1).map(str::to_string)
}

fn inherited(asked: Editing<'_>) -> Option<String> {
    let Editing { root, manifests } = asked;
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
