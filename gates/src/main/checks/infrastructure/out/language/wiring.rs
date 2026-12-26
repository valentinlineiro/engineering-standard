//! What a source declares and passes around, by the query of the adapter.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::recognition::is_test_function;
use super::syntax::{Source, children, descendants, text};
use super::written::{implemented, named};
use crate::checks::domain::product::{Implementation, Mark, Uses, Wiring};
use crate::checks::domain::shared::ReadError;
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/wiring.scm");
const NAMES: [&str; 2] = ["identifier", "type_identifier"];
/// A receiver passed through this is still passed.
const KEPT: &str = "clone";

/// What the captures say before the passed names are followed to their values.
#[derive(Default)]
struct Read {
    wiring: Wiring,
    arguments: BTreeSet<(usize, String)>,
    bindings: BTreeMap<String, Vec<String>>,
}

pub(super) fn wiring(fragments: &[Fragment]) -> Result<Wiring, ReadError> {
    let mut read = Read::default();
    for capture in captured(Searched {
        written: QUERY,
        fragments,
    })? {
        read.add(&capture);
    }
    Ok(read.followed())
}

impl Read {
    fn add(&mut self, capture: &Captured<'_>) {
        let source = capture.source();
        match capture.name.as_str() {
            "arguments" => self.pass(capture),
            "binding" => self.bindings.extend(binding(source)),
            "function" => self.function(capture),
            "implementation" => {
                let found = implementation(capture);
                self.wiring.implementations.extend(found);
            }
            _ => self.declare(capture),
        }
    }

    fn pass(&mut self, capture: &Captured<'_>) {
        let line = capture.line();
        let names = names(capture.source()).into_iter();
        self.arguments.extend(names.map(|name| (line, name)));
    }

    fn declare(&mut self, capture: &Captured<'_>) {
        let offered = &mut self.wiring.offered;
        offered.contracts.extend(contract(capture));
        offered.exports.extend(export(capture.source()));
    }

    fn function(&mut self, capture: &Captured<'_>) {
        let Source { node, code } = capture.source();
        self.wiring.offered.bodies.push(capture.line());
        self.wiring.offered.exports.extend(export(capture.source()));
        if is_test_function(capture.source()) {
            let body = node.child_by_field_name("body");
            let named = body.map(|node| every_name(Source { node, code }));
            self.wiring.tests.push(Uses {
                title: own_name(capture.source()).unwrap_or_default(),
                named: named.unwrap_or_default(),
            });
        }
    }

    /// The wiring, with what each passed name was bound to.
    fn followed(self) -> Wiring {
        let Read {
            mut wiring,
            arguments,
            bindings,
        } = self;
        let mut passed = arguments.clone();
        for (line, name) in &arguments {
            let behind = bindings.get(name).into_iter().flatten();
            passed.extend(behind.map(|name| (*line, name.clone())));
        }
        let marks = passed.into_iter();
        wiring.passed = marks.map(|(line, text)| Mark { line, text }).collect();
        wiring
    }
}

fn every_name(source: Source<'_>) -> Vec<String> {
    let Source { node, code } = source;
    let nodes = descendants(node).into_iter();
    let found = nodes.filter(|node| NAMES.contains(&node.kind()));
    found
        .map(|node| text(Source { node, code }).to_string())
        .collect()
}

/// The names under a node, but for one that only receives a call.
fn names(source: Source<'_>) -> Vec<String> {
    let Source { node, code } = source;
    let nodes = descendants(node).into_iter();
    let written = nodes.filter(|node| {
        let node = *node;
        NAMES.contains(&node.kind()) && !receives(Source { node, code })
    });
    let found = written.map(|node| text(Source { node, code }).to_string());
    found.collect()
}

fn receives(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let Some(member) = node.parent() else {
        return false;
    };
    let receiver = member.child_by_field_name("value") == Some(node);
    let method = member.child_by_field_name("field");
    let kept = method.is_some_and(|node| text(Source { node, code }) == KEPT);
    let called = member.parent();
    let called = called.and_then(|call| call.child_by_field_name("function"));
    member.kind() == "field_expression" && receiver && !kept && called == Some(member)
}

/// The name a `let` binds and the names in its value.
fn binding(source: Source<'_>) -> Option<(String, Vec<String>)> {
    let Source { node, code } = source;
    let bound = node.child_by_field_name("pattern")?;
    let value = node.child_by_field_name("value")?;
    let bound = text(Source { node: bound, code }).to_string();
    Some((bound, names(Source { node: value, code })))
}

fn own_name(source: Source<'_>) -> Option<String> {
    let Source { node, code } = source;
    let name = node.child_by_field_name("name")?;
    Some(text(Source { node: name, code }).to_string())
}

fn export(source: Source<'_>) -> Option<String> {
    let above = source.node.parent();
    let top = above.is_some_and(|above| above.kind() == "source_file");
    own_name(source).filter(|_| top)
}

/// A public trait, or a public type that holds a function.
fn contract(capture: &Captured<'_>) -> Option<Mark> {
    let node = capture.node;
    let public = children(node)
        .iter()
        .any(|part| part.kind() == "visibility_modifier");
    let callable = node.kind() == "trait_item" || holds_function(node);
    let text = own_name(capture.source()).filter(|_| public && callable)?;
    let line = capture.line();
    Some(Mark { line, text })
}

fn holds_function(node: Node<'_>) -> bool {
    let parts = descendants(node);
    parts.iter().any(|part| part.kind() == "function_type")
}

fn implementation(capture: &Captured<'_>) -> Option<Implementation> {
    let Source { node, code } = capture.source();
    let written = node.child_by_field_name("trait")?;
    let target = implemented(node)?;
    Some(Implementation {
        contract: named(Source {
            node: written,
            code,
        })?,
        adapter: named(Source { node: target, code })?,
        line: capture.line(),
    })
}
