//! The paths a source names, and whether one of them does I/O.

use super::attributes::added;
use super::imports::{AS, leaves, written};
use super::io::{banning, does_io};
use super::queries::Captured;
use super::syntax::{Source, last_segment, text};
use crate::checks::domain::product::{Banned, Mark, Reach};
use std::collections::BTreeMap;
use tree_sitter::Node;

/// What holds the parts of a path that is read whole elsewhere.
const PARTS: [&str; 8] = [
    "visibility_modifier",
    "scoped_identifier",
    "scoped_type_identifier",
    "scoped_use_list",
    "use_list",
    "use_as_clause",
    "use_wildcard",
    "use_declaration",
];

/// What a unit imports, and the paths it writes in full.
#[derive(Default)]
pub(super) struct Naming {
    used: Vec<Mark>,
    written: Vec<Mark>,
    /// The name each renaming import gives, and its path.
    renamed: Vec<(String, String)>,
}

impl Naming {
    pub(super) fn add(&mut self, capture: &Captured<'_>) {
        let line = capture.line();
        let depth = depth(capture.source().node);
        let used = capture.name == "use";
        let found = if used {
            leaves(capture.source())
        } else {
            whole(capture.source()).into_iter().collect()
        };
        let placing = found.into_iter().map(|path| Placed { path, depth });
        let texts = placing.map(|found| self.recorded(found));
        let marks: Vec<Mark> = texts.map(|text| Mark { line, text }).collect();
        let kept = if used {
            &mut self.used
        } else {
            &mut self.written
        };
        kept.extend(marks);
    }

    /// The path as seen from the file, its other name kept if it has one.
    fn recorded(&mut self, found: Placed) -> String {
        let Placed { path, depth } = found;
        let split = path.split_once(AS);
        let (path, name) = split.map_or((path.as_str(), None), |(path, name)| (path, Some(name)));
        let text = placed(Placed {
            path: path.to_string(),
            depth,
        });
        let renamed = name.map(|name| (name.to_string(), text.clone()));
        self.renamed.extend(renamed);
        text
    }

    /// The paths an attribute adds or stands for.
    pub(super) fn attribute(&mut self, capture: &Captured<'_>) {
        let line = capture.line();
        let found = added(text(capture.source())).into_iter();
        self.written.extend(found.map(|text| Mark { line, text }));
    }

    /// Every path under what imports it, and the line of the first doing I/O.
    pub(super) fn reached(self) -> Reach {
        let imported = imported(&self);
        let named = self.used.iter().chain(&self.written);
        let full: Vec<Mark> = named.flat_map(|mark| expanded(&imported)(mark)).collect();
        let listed = full.iter().filter(|mark| does_io(&mark.text));
        Reach {
            io: listed.map(|mark| mark.line).min(),
            banned: full.iter().flat_map(banned).collect(),
            paths: full.into_iter().map(|mark| mark.text).collect(),
            ..Reach::default()
        }
    }
}

fn banned(mark: &Mark) -> impl Iterator<Item = Banned> {
    banning(&mark.text).map(|rule| Banned {
        rule,
        mark: Mark {
            line: mark.line,
            text: mark.text.clone(),
        },
    })
}

/// The paths each name stands for: every import of it, whatever its module.
type Imports<'held> = BTreeMap<&'held str, Vec<&'held str>>;

fn imported(naming: &Naming) -> Imports<'_> {
    let renamed = naming.renamed.iter();
    let renamed = renamed.map(|(name, path)| (name.as_str(), path.as_str()));
    let plain = naming.used.iter().map(|mark| mark.text.as_str());
    let plain = plain.filter(|path| !naming.renamed.iter().any(|(_, full)| full == path));
    let plain = plain.map(|path| (last_segment(path), path));
    let mut found = Imports::new();
    for (name, path) in plain.chain(renamed).filter(|(name, path)| name != path) {
        found.entry(name).or_default().push(path);
    }
    found
}

fn expanded<'held>(imported: &'held Imports<'held>) -> impl Fn(&Mark) -> Vec<Mark> + 'held {
    |mark| {
        let split = mark.text.split_once("::");
        let first = split.map_or(mark.text.as_str(), |parts| parts.0);
        let known = imported.get(first).into_iter().flatten();
        let known = known.filter(|full| **full != mark.text);
        let mut texts: Vec<String> = known
            .map(|full| format!("{full}{}", &mark.text[first.len()..]))
            .collect();
        if texts.is_empty() {
            texts.push(mark.text.clone());
        }
        let line = mark.line;
        texts.into_iter().map(|text| Mark { line, text }).collect()
    }
}

/// How many modules written inline hold the node.
fn depth(node: Node<'_>) -> usize {
    let above = std::iter::successors(node.parent(), |node| node.parent());
    let modules = above.filter(|node| node.kind() == "mod_item");
    modules.count()
}

struct Placed {
    path: String,
    depth: usize,
}

/// The path as seen from the file: a `super` may stay inside it.
fn placed(found: Placed) -> String {
    let Placed { path, depth } = found;
    let mut parts = path.split("::").peekable();
    let inside = std::iter::from_fn(|| parts.next_if_eq(&"super"))
        .take(depth)
        .count();
    let rest: Vec<&str> = parts.collect();
    let stays = inside > 0 && rest.first() != Some(&"super");
    let start = stays.then_some("self");
    let kept: Vec<&str> = start.into_iter().chain(rest).collect();
    kept.join("::")
}

fn whole(path: Source<'_>) -> Option<String> {
    let above = path.node.parent();
    let part = above.is_some_and(|above| PARTS.contains(&above.kind()));
    (!part).then(|| written(path))
}
