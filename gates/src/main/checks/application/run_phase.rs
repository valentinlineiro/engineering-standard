use super::changes::Changes;
use super::check_files::check_files;
use super::clock::Clock;
use super::formatter::Formatter;
use super::parser::Parser;
use super::repository::Repository;
use super::rulebook::{Asked, Rulebook};
use super::scanner::Scanner;
use super::timed::{Span, Triggered, hook_timed, run_timed};
use crate::checks::domain::change::Change;
use crate::checks::domain::contents::binaries;
use crate::checks::domain::coverage::assess::{Evidence, Line, Ran, assess};
use crate::checks::domain::exception::{Applying, applied};
use crate::checks::domain::secrets::secrets;
use crate::checks::domain::shared::{ReadError, borrowed};

const DOCUMENTATION: &[&str] = &["DOC-1", "DOC-2", "DOC-3", "DOC-7", "DOC-9"];
const CHANGE: &[&str] = &["DOC-5", "DOC-8"];
const CONTROL: &[&str] = &["CTL-1"];
const SIZE: &[&str] = &["FLOW-1"];
const RECORD: &[&str] = &["LOOP-1", "LOOP-3", "LOOP-5"];
const SCOPE: &[&str] = &["WF-2"];
const CONTENTS: &[&str] = &["SEC-14"];
const SECRETS: &[&str] = &["SEC-1"];

/// The rules judged on what the change record states.
fn stated(change: Result<&Change, ReadError>) -> Vec<Ran> {
    let form = Ran {
        rules: RECORD,
        outcome: change.clone().map(|found| found.recorded().form()),
    };
    let scope = Ran {
        rules: SCOPE,
        outcome: change.and_then(|found| found.recorded().scope()),
    };
    vec![form, scope]
}

pub struct Sources {
    pub code: Code,
    pub changes: Box<dyn Changes>,
    pub rulebook: Box<dyn Rulebook>,
    pub clock: Box<dyn Clock>,
}

impl Sources {
    /// Without a base to read, every line counts as added by the change.
    fn standing(&self, asked: &Asked) -> Vec<String> {
        let base = asked.base.as_deref();
        let lines = base.and_then(|base| self.changes.standing(base).ok());
        lines.unwrap_or_default()
    }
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
                standing: self.sources.standing(asked),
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
        ran.extend(self.changed(asked));
        ran.push(run_timed(Triggered {
            at: asked.triggered,
            verdict: self.sources.clock.now(),
        }));
        ran
    }

    /// The rules judged on what the repository holds.
    fn held(&self) -> Vec<Ran> {
        let snapshot = self.sources.code.repository.snapshot();
        let documentation = Ran {
            rules: DOCUMENTATION,
            outcome: snapshot.map(|found| found.check()),
        };
        let mut ran = vec![documentation, self.contents(), self.secrets()];
        ran.extend(check_files(&self.sources.code));
        ran
    }

    /// The rules judged on what the change does to its base.
    fn changed(&self, asked: &Asked) -> Vec<Ran> {
        let change = self.change(asked);
        let change = borrowed(&change);
        let immutable = Ran {
            rules: CHANGE,
            outcome: change.clone().map(Change::check),
        };
        let control = Ran {
            rules: CONTROL,
            outcome: change.clone().map(Change::escalations),
        };
        let size = Ran {
            rules: SIZE,
            outcome: change.clone().map(Change::oversize),
        };
        let mut ran = vec![immutable, control, size];
        ran.extend(stated(change));
        ran
    }

    fn contents(&self) -> Ran {
        let files = self.sources.code.repository.tracked();
        Ran {
            rules: CONTENTS,
            outcome: files.map(|files| binaries(&files)),
        }
    }

    fn secrets(&self) -> Ran {
        let leaks = self.sources.code.scanner.leaks();
        Ran {
            rules: SECRETS,
            outcome: leaks.map(|leaks| secrets(&leaks)),
        }
    }

    fn change(&self, asked: &Asked) -> Result<Change, ReadError> {
        match &asked.base {
            Some(base) => self.sources.changes.since(base),
            None => Err(ReadError {
                message: "no base given".to_string(),
            }),
        }
    }
}
