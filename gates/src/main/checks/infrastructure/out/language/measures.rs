//! The functions of a source and their sizes, by the query of the adapter.

use super::fragments::Fragment;
use super::queries::{Captured, Searched, captured};
use super::signatures::{imposer, parameters};
use super::syntax::{Source, text};
use crate::checks::domain::product::{Function, Size};
use crate::checks::domain::shared::ReadError;
use std::ops::Range;

const QUERY: &str = include_str!("../../../../../../../adapters/rust/measures.scm");

/// What a capture is to the sweep; at one place, functions open first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Function,
    Closure,
    Nest,
    Decision,
}

struct Event {
    span: Range<usize>,
    kind: Kind,
    /// The function it is, by its order.
    function: usize,
}

#[derive(Clone, Copy, Default)]
struct Tally {
    decisions: usize,
    nesting: usize,
}

/// The functions and constructs open around the place reached.
#[derive(Default)]
struct Sweep {
    open: Vec<Event>,
    tallies: Vec<Tally>,
}

pub(super) fn functions(fragments: &[Fragment]) -> Result<Vec<Function>, ReadError> {
    let found = captured(Searched {
        written: QUERY,
        fragments,
    })?;
    let mut functions: Vec<&Captured> = found.iter().filter(|one| is_function(one)).collect();
    functions.sort_by_key(|capture| span(capture).start);
    let mut sweep = Sweep {
        open: Vec::new(),
        tallies: vec![Tally::default(); functions.len()],
    };
    let constructs = found.iter().flat_map(events);
    let mut ordered: Vec<Event> = opened(&functions).chain(constructs).collect();
    ordered.sort_by_key(|event| (event.span.start, event.kind));
    ordered.into_iter().for_each(|event| sweep.reach(event));
    let measured = functions.into_iter().zip(sweep.tallies);
    let measured = measured.map(|(capture, tally)| function(Measure { capture, tally }));
    Ok(measured.collect())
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
        }
    })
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
    kinds.into_iter().flatten().map(move |kind| Event {
        span: span.clone(),
        kind,
        function: 0,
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

impl Sweep {
    fn reach(&mut self, event: Event) {
        while self
            .open
            .last()
            .is_some_and(|last| last.span.end <= event.span.start)
        {
            self.open.pop();
        }
        match event.kind {
            Kind::Decision => self.decide(),
            Kind::Nest => self.nest(),
            Kind::Function | Kind::Closure => {}
        }
        if event.kind != Kind::Decision {
            self.open.push(event);
        }
    }

    /// The innermost function takes the decision.
    fn decide(&mut self) {
        let mut around = self.open.iter().rev();
        let inner = around.find(|open| open.kind != Kind::Nest);
        if let Some(function) = inner.map(|open| open.function) {
            self.tallies[function].decisions += 1;
        }
    }

    /// The level counts for the named function around, closures or not.
    fn nest(&mut self) {
        let around = self.open.iter().rev();
        let mut depth = 1;
        for open in around {
            match open.kind {
                Kind::Nest => depth += 1,
                Kind::Function => {
                    let tally = &mut self.tallies[open.function];
                    tally.nesting = tally.nesting.max(depth);
                    return;
                }
                Kind::Closure | Kind::Decision => {}
            }
        }
    }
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
