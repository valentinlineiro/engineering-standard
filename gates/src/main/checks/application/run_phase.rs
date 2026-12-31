use super::changes::Changes;
use super::clock::Clock;
use super::formatter::Formatter;
use super::parser::Parser;
use super::repository::Repository;
use super::rulebook::{Asked, Rulebook};
use super::scanner::Scanner;
use crate::checks::domain::agents::judged::{fixed, listed};
use crate::checks::domain::change::Change;
use crate::checks::domain::cost::timed::{Span, Triggered, hook_timed, run_timed};
use crate::checks::domain::coverage::assess::{Evidence, Line, Ran, assess};
use crate::checks::domain::coverage::groups::{Held, changed, held};
use crate::checks::domain::exception::{Applying, applied};
use crate::checks::domain::product::{Formatting, Products, format, judged, units};
use crate::checks::domain::shared::{ReadError, borrowed, unreadable};

const FORMAT: &[&str] = &["FMT-1"];

pub struct Sources {
    pub code: Code,
    pub changes: Box<dyn Changes>,
    pub rulebook: Box<dyn Rulebook>,
    pub clock: Box<dyn Clock>,
}

/// The source of a repository and who reads its language.
pub struct Code {
    pub repository: Box<dyn Repository>,
    pub parser: Box<dyn Parser>,
    pub formatter: Box<dyn Formatter>,
    pub scanner: Box<dyn Scanner>,
}

pub struct RunPhase {
    sources: Sources,
}

impl RunPhase {
    pub fn new(sources: Sources) -> Self {
        Self { sources }
    }

    pub fn run(&self, asked: &Asked) -> Result<Vec<Line>, ReadError> {
        let book = self.sources.rulebook.book(asked)?;
        let window = self.sources.clock.window();
        let exceptions = self.sources.code.repository.exceptions();
        Ok(assess(Evidence {
            phase: asked.phase.clone(),
            book,
            ran: applied(Applying {
                lines: exceptions,
                standing: self.standing(asked)?,
                ran: self.ran(asked),
                window: &window,
            }),
            window,
        }))
    }

    /// Every group, then how long they and the whole run took.
    fn ran(&self, asked: &Asked) -> Vec<Ran> {
        let started = self.sources.clock.now();
        let mut ran = self.held();
        let ended = self.sources.clock.now();
        ran.push(hook_timed(Span { started, ended }));
        ran.extend(changed(self.change(asked)));
        let changes = self.sources.changes.as_ref();
        let environments = based(asked).and_then(|base| changes.environments(base));
        ran.push(listed(environments));
        ran.push(fixed(changes.components()));
        ran.push(run_timed(Triggered {
            at: asked.triggered,
            verdict: self.sources.clock.now(),
        }));
        ran
    }

    fn held(&self) -> Vec<Ran> {
        let code = &self.sources.code;
        let mut ran = held(Held {
            snapshot: code.repository.snapshot(),
            files: code.repository.tracked(),
            leaks: code.scanner.leaks(),
        });
        let read = self.products();
        ran.extend(judged(&read));
        ran.push(self.formatted(&read));
        ran
    }

    fn products(&self) -> Result<Products, ReadError> {
        let code = &self.sources.code;
        let found = units(&code.repository.tracked()?)?;
        found.described(|text| code.parser.facts(text))
    }

    fn formatted(&self, read: &Result<Products, ReadError>) -> Ran {
        let formatter = &self.sources.code.formatter;
        let outcome = borrowed(read).and_then(|found| {
            let units = &found.units;
            let unformatted = &formatter.unformatted(units)?;
            Ok(format(Formatting { units, unformatted }))
        });
        Ran {
            rules: FORMAT,
            outcome,
        }
    }

    /// Without a base to read, every line counts as added by the change.
    fn standing(&self, asked: &Asked) -> Result<Vec<String>, ReadError> {
        let base = asked.base.as_deref();
        let lines = base.map(|base| self.sources.changes.standing(base));
        lines.unwrap_or_else(|| Ok(Vec::new()))
    }

    fn change(&self, asked: &Asked) -> Result<Change, ReadError> {
        self.sources.changes.since(based(asked)?)
    }
}

/// The base the change is compared with.
fn based(asked: &Asked) -> Result<&str, ReadError> {
    let base = asked.base.as_deref();
    base.ok_or_else(|| unreadable("no base given"))
}
