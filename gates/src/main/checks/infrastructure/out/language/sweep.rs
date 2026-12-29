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
    /// Where to judge it outside a named function; none when its code does not
    /// parse, as the constructs read there may not be written so.
    pub line: Option<usize>,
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
    /// The depth of constructs that neither a named function nor an outermost
    /// closure holds, by the line of the outermost one.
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
            Kind::Nest => self.nest(&event),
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

    /// The level counts for the named function around, closures or not. With
    /// none, it counts once, for the outermost closure or construct, over the
    /// constructs that parse.
    fn nest(&mut self, event: &Event) {
        let named = self
            .open
            .iter()
            .rposition(|open| open.kind == Kind::Function);
        let depth = match named {
            Some(at) => return self.deepen(at),
            None if event.line.is_none() => return,
            None => 1 + self.open.iter().filter(|open| open.is_read_nest()).count(),
        };
        let nesting = self.outermost(event);
        *nesting = (*nesting).max(depth);
    }

    /// Every level inside the named function at this place of the open ones.
    fn deepen(&mut self, at: usize) {
        let inside = self.open[at..].iter();
        let depth = 1 + inside.filter(|open| open.kind == Kind::Nest).count();
        let nesting = &mut self.tallies[self.open[at].function].nesting;
        *nesting = (*nesting).max(depth);
    }

    fn outermost(&mut self, event: &Event) -> &mut usize {
        match self.open.iter().find(|open| open.line.is_some()) {
            Some(open) if open.kind == Kind::Closure => &mut self.tallies[open.function].nesting,
            first => {
                let line = first.and_then(|open| open.line).or(event.line);
                self.loose.entry(line.unwrap_or_default()).or_default()
            }
        }
    }
}

impl Event {
    fn is_read_nest(&self) -> bool {
        self.kind == Kind::Nest && self.line.is_some()
    }
}
