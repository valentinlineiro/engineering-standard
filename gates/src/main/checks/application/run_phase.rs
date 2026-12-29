use super::changes::Changes;
use super::check_files::check_files;
use super::clock::Clock;
use super::formatter::Formatter;
use super::parser::Parser;
use super::repository::Repository;
use super::rulebook::{Asked, Rulebook};
use super::scanner::Scanner;
use crate::checks::domain::change::Change;
use crate::checks::domain::contents::binaries;
use crate::checks::domain::coverage::assess::{Evidence, Line, Ran, assess};
use crate::checks::domain::exception::{Applying, applied};
use crate::checks::domain::secrets::secrets;
use crate::checks::domain::shared::ReadError;

const DOCUMENTATION: &[&str] = &["DOC-1", "DOC-2", "DOC-3", "DOC-7", "DOC-9"];
const CHANGE: &[&str] = &["DOC-5", "DOC-8"];
const CONTROL: &[&str] = &["CTL-1"];
const CONTENTS: &[&str] = &["SEC-14"];
const SECRETS: &[&str] = &["SEC-1"];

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
                ran: self.ran(asked),
                window: &window,
            }),
            window,
        }))
    }

    fn ran(&self, asked: &Asked) -> Vec<Ran> {
        let snapshot = self.sources.code.repository.snapshot();
        let documentation = Ran {
            rules: DOCUMENTATION,
            outcome: snapshot.map(|found| found.check()),
        };
        let mut ran = vec![documentation, self.contents(), self.secrets()];
        ran.extend(self.changed(asked));
        ran.extend(check_files(&self.sources.code));
        ran
    }

    /// The rules judged on what the change does to its base.
    fn changed(&self, asked: &Asked) -> Vec<Ran> {
        let change = self.change(asked);
        let change = change.as_ref().map_err(Clone::clone);
        let immutable = Ran {
            rules: CHANGE,
            outcome: change.clone().map(Change::check),
        };
        let control = Ran {
            rules: CONTROL,
            outcome: change.map(Change::escalations),
        };
        vec![immutable, control]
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
