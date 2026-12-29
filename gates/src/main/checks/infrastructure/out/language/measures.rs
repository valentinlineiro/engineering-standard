//! The functions of a source and their sizes, by the query of the adapter.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::signatures::{imposer, parameters};
use super::sweep::{Event, Kind, Sweep, Tally};
use super::syntax::{Source, text};
use crate::checks::domain::product::{Function, Size};
use crate::checks::domain::shared::ReadError;
use std::ops::Range;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/measures.scm");

pub(super) fn functions(fragments: &[Fragment]) -> Result<Vec<Function>, ReadError> {
    let found = captured(Searched {
        written: QUERY,
        fragments,
    })?;
    let mut functions: Vec<&Captured> = found.iter().filter(|one| is_function(one)).collect();
    functions.sort_by_key(|capture| span(capture).start);
    let mut sweep = Sweep::over(functions.len());
    let constructs = found.iter().flat_map(events);
    let mut ordered: Vec<Event> = opened(&functions).chain(constructs).collect();
    ordered.sort_by_key(|event| (event.span.start, event.kind));
    ordered.into_iter().for_each(|event| sweep.reach(event));
    let measured = functions.into_iter().zip(sweep.tallies);
    let measured = measured.map(|(capture, tally)| function(Measure { capture, tally }));
    let loose = sweep.loose.into_iter();
    let loose = loose.map(|(line, nesting)| unheld(Loose { line, nesting }));
    Ok(measured.chain(loose).collect())
}

fn is_function(capture: &Captured<'_>) -> bool {
    matches!(capture.name.as_str(), "function" | "closure")
}

fn span(capture: &Captured<'_>) -> Range<usize> {
    let at = capture.fragment.at.byte;
    at + capture.node.start_byte()..at + capture.node.end_byte()
}

fn opened<'held>(functions: &'held [&Captured<'_>]) -> impl Iterator<Item = Event> + 'held {
    let numbered = functions.iter().enumerate();
    numbered.map(|(function, capture)| {
        let named = capture.name == "function";
        Event {
            span: span(capture),
            kind: if named { Kind::Function } else { Kind::Closure },
            function,
            line: readable(capture),
        }
    })
}

/// The line of what is captured, when its code parses.
fn readable(capture: &Captured<'_>) -> Option<usize> {
    let broken = capture.fragment.tree.root_node().has_error();
    (!broken).then(|| capture.line())
}

/// What a construct adds: a level, a decision, or both.
fn events(capture: &Captured<'_>) -> impl Iterator<Item = Event> {
    let name = capture.name.as_str();
    let nests = matches!(name, "branch" | "nest") && !is_else_if(capture);
    let arm = name == "arm" && is_later_arm(capture);
    let decides = matches!(name, "branch" | "decision") || arm;
    let kinds = [
        nests.then_some(Kind::Nest),
        decides.then_some(Kind::Decision),
    ];
    let span = span(capture);
    let line = readable(capture);
    kinds.into_iter().flatten().map(move |kind| Event {
        span: span.clone(),
        kind,
        function: 0,
        line,
    })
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

struct Measure<'held> {
    capture: &'held Captured<'held>,
    tally: Tally,
}

fn function(measured: Measure<'_>) -> Function {
    let Measure { capture, tally } = measured;
    let source = capture.source();
    let Source { node, code } = source;
    let name = node.child_by_field_name("name");
    Function {
        line: capture.line(),
        name: name.map(|name| text(Source { node: name, code }).to_string()),
        size: Size {
            lines: node.end_position().row - node.start_position().row + 1,
            complexity: 1 + tally.decisions,
            nesting: tally.nesting,
            parameters: parameters(node),
        },
        imposer: imposer(source),
    }
}

struct Loose {
    line: usize,
    nesting: usize,
}

/// Constructs that no function holds: only their depth is judged.
fn unheld(Loose { line, nesting }: Loose) -> Function {
    Function {
        line,
        name: None,
        size: Size {
            lines: 0,
            complexity: 1,
            nesting,
            parameters: 0,
        },
        imposer: None,
    }
}
