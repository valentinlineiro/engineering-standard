use super::changes::Changes;
use super::check_files::check_files;
use super::clock::Clock;
use super::formatter::Formatter;
use super::repository::Repository;
use super::rulebook::{Asked, Rulebook};
use crate::checks::domain::change::Change;
use crate::checks::domain::contents::binaries;
use crate::checks::domain::coverage::assess::{Evidence, Line, Ran, assess};
use crate::checks::domain::exception::applied;
use crate::checks::domain::shared::ReadError;

const DOCUMENTATION: &[&str] = &["DOC-1", "DOC-2", "DOC-3", "DOC-7", "DOC-9"];
const CHANGE: &[&str] = &["DOC-5", "DOC-8"];
const CONTROL: &[&str] = &["CTL-1"];
const CONTENTS: &[&str] = &["SEC-14"];

pub struct Sources {
    pub repository: Box<dyn Repository>,
    pub changes: Box<dyn Changes>,
    pub rulebook: Box<dyn Rulebook>,
    pub clock: Box<dyn Clock>,
    pub formatter: Box<dyn Formatter>,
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
        let exceptions = self.sources.repository.exceptions();
        Ok(assess(Evidence {
            phase: asked.phase.clone(),
            book,
            ran: applied((exceptions, self.ran(asked), &window)),
            window,
        }))
    }

    fn ran(&self, asked: &Asked) -> Vec<Ran> {
        let snapshot = self.sources.repository.snapshot();
        let change = self.change(asked);
        let change = change.as_ref().map_err(Clone::clone);
        let mut ran = vec![
            Ran {
                rules: DOCUMENTATION,
                outcome: snapshot.map(|found| found.check()),
            },
            Ran {
                rules: CHANGE,
                outcome: change.clone().map(Change::check),
            },
            Ran {
                rules: CONTROL,
                outcome: change.map(Change::escalations),
            },
            self.contents(),
        ];
        ran.extend(check_files((
            self.sources.repository.as_ref(),
            self.sources.formatter.as_ref(),
        )));
        ran
    }

    fn contents(&self) -> Ran {
        let files = self.sources.repository.tracked();
        Ran {
            rules: CONTENTS,
            outcome: files.map(|files| binaries(&files)),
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
