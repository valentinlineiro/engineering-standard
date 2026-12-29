//! Walks the functions and constructs of a source in order, and tallies what
//! each function takes.

use std::collections::BTreeMap;
use std::ops::Range;

/// What a capture is to the sweep; at one place, functions open first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Kind {
    Function,
    Closure,
    Nest,
    Decision,
}

pub(super) struct Event {
    pub span: Range<usize>,
    pub kind: Kind,
    /// The function it is, by its order.
    pub function: usize,
    pub line: usize,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Tally {
    pub decisions: usize,
    pub nesting: usize,
}

/// The functions and constructs open around the place reached.
#[derive(Default)]
pub(super) struct Sweep {
    open: Vec<Event>,
    pub tallies: Vec<Tally>,
    /// The depth of constructs with no function or closure around, by the line
    /// of the outermost one.
    pub loose: BTreeMap<usize, usize>,
}

impl Sweep {
    pub fn over(functions: usize) -> Self {
        Self {
            tallies: vec![Tally::default(); functions],
            ..Self::default()
        }
    }

    pub fn reach(&mut self, event: Event) {
        while self
            .open
            .last()
            .is_some_and(|last| last.span.end <= event.span.start)
        {
            self.open.pop();
        }
        match event.kind {
            Kind::Decision => self.decide(),
            Kind::Nest => self.nest(event.line),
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

    /// The level counts for the named function around, closures or not; with
    /// none, for the outermost closure, and with no closure either, on its own.
    fn nest(&mut self, line: usize) {
        let inside = self.open.iter().rev();
        let inside = inside.take_while(|open| open.kind != Kind::Function);
        let depth = 1 + inside.filter(|open| open.kind == Kind::Nest).count();
        let deepest = match self.holder() {
            Some(function) => &mut self.tallies[function].nesting,
            None => {
                let outermost = self.open.first().map_or(line, |open| open.line);
                self.loose.entry(outermost).or_default()
            }
        };
        *deepest = (*deepest).max(depth);
    }

    fn holder(&self) -> Option<usize> {
        let named = self
            .open
            .iter()
            .rev()
            .find(|open| open.kind == Kind::Function);
        let closure = || self.open.iter().find(|open| open.kind == Kind::Closure);
        named.or_else(closure).map(|open| open.function)
    }
}
