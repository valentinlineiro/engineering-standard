//! The functions of a source and their sizes, by the query of the adapter.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::signatures::{imposer, parameters};
use super::syntax::{Source, text};
use crate::checks::domain::product::{Function, Size};
use crate::checks::domain::shared::ReadError;
use std::ops::Range;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/measures.scm");

/// A function and the bytes of the source it covers.
struct Placed<'held> {
    span: Range<usize>,
    capture: &'held Captured<'held>,
}

/// Where the constructs that nest and the decisions stand, in source bytes.
struct Constructs {
    nests: Vec<Range<usize>>,
    decisions: Vec<usize>,
}

struct Body<'held> {
    placed: &'held [Placed<'held>],
    constructs: Constructs,
}

pub(super) fn functions(fragments: &[Fragment]) -> Result<Vec<Function>, ReadError> {
    let found = captured(Searched {
        written: QUERY,
        fragments,
    })?;
    let body = Body {
        placed: &placed(&found),
        constructs: constructs(&found),
    };
    let measured = body.placed.iter().map(|function| body.measured(function));
    Ok(measured.collect())
}

fn span(capture: &Captured<'_>) -> Range<usize> {
    let at = capture.fragment.at.byte;
    at + capture.node.start_byte()..at + capture.node.end_byte()
}

fn placed<'held>(found: &'held [Captured<'held>]) -> Vec<Placed<'held>> {
    let functions = found
        .iter()
        .filter(|capture| matches!(capture.name.as_str(), "function" | "closure"));
    let placed = functions.map(|capture| Placed {
        span: span(capture),
        capture,
    });
    let mut placed: Vec<Placed> = placed.collect();
    placed.sort_by_key(|function| function.span.start);
    placed
}

fn constructs(found: &[Captured<'_>]) -> Constructs {
    let named = |names: &'static [&'static str]| {
        let wanted = found.iter();
        wanted.filter(move |capture| names.contains(&capture.name.as_str()))
    };
    let nests = named(&["branch", "nest"])
        .filter(|capture| !is_else_if(capture))
        .map(span);
    let arms = named(&["arm"]).filter(|capture| is_later_arm(capture));
    let decisions = named(&["branch", "decision"]).chain(arms);
    Constructs {
        nests: nests.collect(),
        decisions: decisions.map(|capture| span(capture).start).collect(),
    }
}

fn is_else_if(capture: &Captured<'_>) -> bool {
    let parent = capture.node.parent();
    parent.is_some_and(|parent| parent.kind() == "else_clause")
}

fn is_later_arm(capture: &Captured<'_>) -> bool {
    let mut above = std::iter::successors(capture.node.prev_named_sibling(), |node| {
        node.prev_named_sibling()
    });
    above.any(|node| node.kind() == "match_arm")
}

impl Body<'_> {
    fn measured(&self, function: &Placed<'_>) -> Function {
        let capture = function.capture;
        let source = capture.source();
        let Source { node, code } = source;
        let name = node.child_by_field_name("name");
        Function {
            line: capture.line(),
            name: name.map(|name| text(Source { node: name, code }).to_string()),
            size: Size {
                lines: node.end_position().row - node.start_position().row + 1,
                complexity: self.complexity(function),
                nesting: name.map_or(0, |_| self.nesting(function)),
                parameters: parameters(node),
            },
            imposer: imposer(source),
        }
    }

    /// One, plus the decisions no inner function holds.
    fn complexity(&self, function: &Placed<'_>) -> usize {
        let decisions = self.constructs.decisions.iter();
        let own = decisions.filter(|at| {
            let around = self.placed.iter().rev();
            let mut around = around.filter(|other| other.span.contains(*at));
            around
                .next()
                .is_some_and(|inner| inner.span == function.span)
        });
        1 + own.count()
    }

    /// The most constructs around one another, under no inner named function.
    fn nesting(&self, function: &Placed<'_>) -> usize {
        let nests = self.constructs.nests.iter();
        let own = nests.filter(|nest| self.named_around(nest.start) == Some(&function.span));
        let depths = own.map(|nest| {
            let around =
                self.constructs.nests.iter().filter(|outer| {
                    outer.contains(&nest.start) && outer.start >= function.span.start
                });
            around.count()
        });
        depths.max().unwrap_or_default()
    }

    fn named_around(&self, at: usize) -> Option<&Range<usize>> {
        let named = self.placed.iter().rev();
        let mut around =
            named.filter(|other| other.capture.name == "function" && other.span.contains(&at));
        around.next().map(|found| &found.span)
    }
}
