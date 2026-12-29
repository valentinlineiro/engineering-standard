//! The paths a source names, and whether one of them does I/O.

use super::imports::{leaves, written};
use super::io::{banning, does_io};
use super::queries::Captured;
use super::syntax::{Source, last_segment};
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
        let marks = found.into_iter().map(|path| Mark {
            line,
            text: placed(Placed { path, depth }),
        });
        let kept = if used {
            &mut self.used
        } else {
            &mut self.written
        };
        kept.extend(marks);
    }

    /// Every path under what imports it, and the line of the first doing I/O.
    pub(super) fn reached(self) -> Reach {
        let imported = imported(&self.used);
        let named = self.used.iter().chain(&self.written);
        let full: Vec<Mark> = named.map(|mark| expanded(&imported)(mark)).collect();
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

/// The name each import brings, and the path behind it.
fn imported(used: &[Mark]) -> BTreeMap<&str, &str> {
    let paths = used.iter().map(|mark| mark.text.as_str());
    let named = paths.map(|path| (last_segment(path), path));
    named.filter(|(name, path)| name != path).collect()
}

fn expanded<'held>(imported: &'held BTreeMap<&str, &str>) -> impl Fn(&Mark) -> Mark + 'held {
    |mark| {
        let split = mark.text.split_once("::");
        let first = split.map_or(mark.text.as_str(), |parts| parts.0);
        let full = imported.get(first).filter(|full| **full != mark.text);
        let text = full.map_or_else(
            || mark.text.clone(),
            |full| format!("{full}{}", &mark.text[first.len()..]),
        );
        Mark {
            line: mark.line,
            text,
        }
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
