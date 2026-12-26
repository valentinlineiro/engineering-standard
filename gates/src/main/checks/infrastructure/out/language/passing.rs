//! The names a source hands on, followed back through its `let`s.

use super::queries::Captured;
use super::syntax::{Source, children, text};
use crate::checks::domain::product::Mark;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

const NAMES: [&str; 2] = ["identifier", "type_identifier"];
/// Constructors of the language: what they wrap is passed only by what takes them.
const WRAPPERS: [&str; 3] = ["Some", "Ok", "Err"];
/// A receiver passed through this is still passed.
const KEPT: &str = "clone";

#[derive(Default)]
pub(super) struct Passing {
    arguments: Vec<Passed>,
    bindings: BTreeMap<String, Vec<Bound>>,
    /// The fragment of the last arguments walked, and where they end.
    covered: (usize, usize),
}

#[derive(Clone)]
struct Passed {
    at: usize,
    line: usize,
    name: String,
}

/// What a `let` binds a name to, from where it stands to the end of its block.
#[derive(Clone)]
struct Bound {
    from: usize,
    to: usize,
    names: Vec<String>,
}

impl Passing {
    pub fn arguments(&mut self, capture: &Captured<'_>) {
        let Source { node, code } = capture.source();
        let base = capture.fragment.at.byte;
        let nested = self.covered.0 == base && node.start_byte() < self.covered.1;
        if nested || wraps(Source { node, code }) {
            return;
        }
        self.covered = (base, node.end_byte());
        let at = base + node.start_byte();
        let line = capture.line();
        let found = carried_names(Source { node, code }).into_iter();
        let passed = found.map(|name| Passed { at, line, name });
        self.arguments.extend(passed);
    }

    pub fn binding(&mut self, capture: &Captured<'_>) {
        let Some(Let { pattern, bound }) = read(capture) else {
            return;
        };
        for name in pattern {
            self.bindings.entry(name).or_default().push(bound.clone());
        }
    }

    /// Each name passed, and each name behind it.
    pub fn followed(&self) -> Vec<Mark> {
        let mut found = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut pending = self.arguments.clone();
        while let Some(passed) = pending.pop() {
            if seen.insert((passed.at, passed.name.clone())) {
                pending.extend(self.behind(&passed));
                found.insert((passed.line, passed.name));
            }
        }
        let marks = found.into_iter();
        marks.map(|(line, text)| Mark { line, text }).collect()
    }

    /// The names of the latest `let` that reaches the place.
    fn behind(&self, passed: &Passed) -> Vec<Passed> {
        let bound = self.bindings.get(&passed.name).into_iter().flatten();
        let reaching = bound.filter(|bound| bound.from < passed.at && passed.at < bound.to);
        let latest = reaching.max_by_key(|bound| bound.from);
        let names = latest.into_iter().flat_map(|bound| {
            let names = bound.names.iter();
            names.map(move |name| Passed {
                at: bound.from,
                line: passed.line,
                name: name.clone(),
            })
        });
        names.collect()
    }
}

struct Let {
    pattern: Vec<String>,
    bound: Bound,
}

fn read(capture: &Captured<'_>) -> Option<Let> {
    let Source { node, code } = capture.source();
    let pattern = node.child_by_field_name("pattern")?;
    let value = node.child_by_field_name("value")?;
    let base = capture.fragment.at.byte;
    let bound = Bound {
        from: base + node.start_byte(),
        to: base + node.parent()?.end_byte(),
        names: carried_names(Source { node: value, code }),
    };
    let pattern = carried_names(Source {
        node: pattern,
        code,
    });
    Some(Let { pattern, bound })
}

/// Whether these are the arguments of a constructor of the language.
fn wraps(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let called = node
        .parent()
        .and_then(|call| call.child_by_field_name("function"));
    called.is_some_and(|node| WRAPPERS.contains(&text(Source { node, code })))
}

/// The names under a node whose value it can carry on.
fn carried_names(source: Source<'_>) -> Vec<String> {
    let Source { node, code } = source;
    let mut pending = vec![node];
    let mut found = Vec::new();
    while let Some(node) = pending.pop() {
        if NAMES.contains(&node.kind()) {
            found.push(text(Source { node, code }).to_string());
        }
        pending.extend(carried(Source { node, code }));
    }
    found
}

/// The children that count: of a method call, not what receives it.
fn carried(source: Source<'_>) -> Vec<Node<'_>> {
    let Source { node, code } = source;
    if !is_method_call(Source { node, code }) {
        return children(node);
    }
    node.child_by_field_name("arguments").into_iter().collect()
}

fn is_method_call(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let Some(mut called) = node.child_by_field_name("function") else {
        return false;
    };
    if called.kind() == "generic_function" {
        called = called.child_by_field_name("function").unwrap_or(called);
    }
    let method = called.child_by_field_name("field");
    let kept = method.is_some_and(|node| text(Source { node, code }) == KEPT);
    called.kind() == "field_expression" && !kept
}
