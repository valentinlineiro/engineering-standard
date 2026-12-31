//! What a source declares and passes around, by the query of the adapter.

use super::assertions::asserts;
use super::bodies::is_shaped;
use super::fragments::Fragment;
use super::passing::Passing;
use super::paths::Naming;
use super::queries::{Captured, Searched, captured};
use super::recognition::is_test_function;
use super::syntax::{Source, children, descendants, last_segment, text};
use super::written::{implemented, named};
use crate::checks::domain::product::{Implementation, Mark, Uses, Wiring};
use crate::checks::domain::shared::ReadError;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/wiring.scm");
const NAMES: [&str; 2] = ["identifier", "type_identifier"];
/// What holds a type without holding a value of it.
const PHANTOM: &str = "PhantomData";
/// A visibility that stays in the unit.
const OWN: &str = "pub(self)";

/// What the captures say before the passed names are followed to their values.
#[derive(Default)]
struct Read {
    wiring: Wiring,
    passing: Passing,
    naming: Naming,
}

pub(super) fn wiring(fragments: &[Fragment]) -> Result<Wiring, ReadError> {
    let mut read = Read::default();
    for capture in captured(Searched {
        written: QUERY,
        fragments,
    })? {
        read.add(&capture);
    }
    let Read {
        mut wiring,
        passing,
        naming,
    } = read;
    wiring.reach = naming.reached();
    wiring.reach.passed = passing.followed();
    Ok(wiring)
}

impl Read {
    fn add(&mut self, capture: &Captured<'_>) {
        match capture.name.as_str() {
            "arguments" => self.passing.arguments(capture),
            "binding" => self.passing.binding(capture),
            "function" => self.function(capture),
            "use" | "path" => self.naming.add(capture),
            "attribute" => self.naming.attribute(capture),
            "implementation" => {
                let found = implementation(capture);
                self.wiring.implementations.extend(found);
            }
            _ => self.declare(capture),
        }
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
        self.wiring.offered.entries.extend(entry(capture.source()));
        if is_test_function(capture.source()) {
            let body = node.child_by_field_name("body");
            let spoken = body.map(|node| every_name(Source { node, code }));
            self.wiring.tests.push(Uses {
                title: own_name(capture.source()).unwrap_or_default(),
                named: spoken.unwrap_or_default(),
                shaped: is_shaped(capture.source()),
                asserts: asserts(capture.source()),
            });
        }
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

fn own_name(source: Source<'_>) -> Option<String> {
    let Source { node, code } = source;
    let name = node.child_by_field_name("name")?;
    Some(text(Source { node: name, code }).to_string())
}

fn export(source: Source<'_>) -> Option<String> {
    let above = source.node.parent();
    let top = above.is_some_and(|above| above.kind() == "source_file");
    own_name(source).filter(|_| top && is_public(source))
}

/// A public function at the top, or a public method that takes `self`.
fn entry(source: Source<'_>) -> Option<String> {
    let above = source.node.parent();
    let top = above.is_some_and(|above| above.kind() == "source_file");
    let listed = source.node.child_by_field_name("parameters");
    let listed = listed.map(children).unwrap_or_default();
    let method = listed.iter().any(|node| node.kind() == "self_parameter");
    own_name(source).filter(|_| (top || method) && is_public(source))
}

/// Whether the node is seen outside its unit.
fn is_public(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    children(node).into_iter().any(|node| {
        let seen = text(Source { node, code }) != OWN;
        node.kind() == "visibility_modifier" && seen
    })
}

/// A trait or a type that holds a function, seen outside its unit.
fn contract(capture: &Captured<'_>) -> Option<Mark> {
    let Source { node, code: _ } = capture.source();
    let public = is_public(capture.source());
    let callable = node.kind() == "trait_item" || holds_function(capture.source());
    let text = own_name(capture.source()).filter(|_| public && callable)?;
    let line = capture.line();
    Some(Mark { line, text })
}

fn holds_function(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let mut pending = vec![node];
    while let Some(node) = pending.pop() {
        if node.kind() == "function_type" {
            return true;
        }
        if !is_phantom(Source { node, code }) {
            pending.extend(children(node));
        }
    }
    false
}

fn is_phantom(source: Source<'_>) -> bool {
    let Source { node, code } = source;
    let base = node.child_by_field_name("type");
    let generic = base.filter(|_| node.kind() == "generic_type");
    generic.is_some_and(|node| last_segment(text(Source { node, code })) == PHANTOM)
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
