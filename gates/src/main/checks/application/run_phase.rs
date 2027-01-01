use super::changes::Changes;
use super::clock::Clock;
use super::formatter::Formatter;
use super::linter::Linter;
use super::parser::Parser;
use super::repository::Repository;
use super::rulebook::{Asked, Rulebook};
use super::runner::Runner;
use super::scanner::Scanner;
use crate::checks::domain::agents::judged::{fixed, listed};
use crate::checks::domain::change::Change;
use crate::checks::domain::cost::stopwatch::{Group, Stopwatch};
use crate::checks::domain::cost::timed::Triggered;
use crate::checks::domain::cost::times::{
    Assessed, Finishing, Hooked, Opened, Watched, closed, finished,
};
use crate::checks::domain::coverage::assess::{Evidence, Ran, assess};
use crate::checks::domain::coverage::groups::{
    Held, Read, changed, formatted, held, leaked, swallowed,
};
use crate::checks::domain::coverage::proving::{Proving, Suite, proven};
use crate::checks::domain::coverage::{Book, Phased};
use crate::checks::domain::exception::{Applying, applied};
use crate::checks::domain::product::{Products, Unit, judged, units};
use crate::checks::domain::shared::{ReadError, unreadable};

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
    pub toolchain: Toolchain,
    pub scanner: Box<dyn Scanner>,
}

/// The tools of the language that read the code.
pub struct Toolchain {
    pub formatter: Box<dyn Formatter>,
    pub linter: Box<dyn Linter>,
    pub runner: Box<dyn Runner>,
}

pub struct RunPhase {
    sources: Sources,
}

impl RunPhase {
    pub fn new(sources: Sources) -> Self {
        Self { sources }
    }

    pub fn run(&self, asked: &Asked) -> Result<Assessed, ReadError> {
        let book = self.sources.rulebook.book(asked)?;
        let window = self.sources.clock.window();
        let exceptions = self.sources.code.repository.exceptions();
        let Watched { ran, times } = self.watched(Due { asked, book: &book });
        let lines = assess(Evidence {
            phase: asked.phase.clone(),
            book,
            ran: applied(Applying {
                lines: exceptions,
                standing: self.standing(asked),
                ran,
                window: &window,
            }),
            window,
        });
        Ok(Assessed { lines, times })
    }

    /// Every group, then how long they and the whole run took.
    fn watched(&self, due: Due<'_>) -> Watched {
        let asked = due.asked;
        let Hooked { watch, span } = self.hooked();
        let watch = watch
            .lap(self.read(changed(self.change(asked))))
            .lap(self.read(self.agents(asked)));
        let sources = &self.sources;
        let ran = &watch.ran;
        let proof = proved(Proved { sources, due, ran });
        let watch = watch.lap(self.read(proof));
        let triggered = Triggered {
            at: asked.triggered,
            verdict: self.sources.clock.now(),
        };
        finished(Finishing {
            watch,
            span,
            triggered,
        })
    }

    /// The groups of `hook` and the readings COST-7 is judged on.
    fn hooked(&self) -> Hooked {
        let started = self.sources.clock.now();
        let watch = self.held(Stopwatch::start(started));
        closed(Opened { watch, started })
    }

    fn held(&self, watch: Stopwatch) -> Stopwatch {
        let code = &self.sources.code;
        let tools = &code.toolchain;
        let watch = watch
            .lap(self.read(code.documents()))
            .lap(self.read(vec![leaked(code.scanner.leaks())]));
        let products = &described(code);
        watch
            .lap(self.read(judged(products)))
            .lap(self.read(formatted(Read {
                products,
                tool: |units: &[Unit]| tools.formatter.unformatted(units),
            })))
            .lap(self.read(swallowed(Read {
                products,
                tool: |units: &[Unit]| tools.linter.discarded(units),
            })))
    }

    /// What ran, stamped with the clock once it had.
    fn read(&self, ran: Vec<Ran>) -> Group {
        let at = self.sources.clock.now();
        Group { ran, at }
    }

    fn agents(&self, asked: &Asked) -> Vec<Ran> {
        let changes = self.sources.changes.as_ref();
        let environments = based(asked).and_then(|base| changes.environments(base));
        vec![listed(environments), fixed(changes.components())]
    }

    /// Without a base given, every line counts as added by the change.
    fn standing(&self, asked: &Asked) -> Result<Vec<String>, ReadError> {
        let base = asked.base.as_deref();
        let lines = base.map(|base| self.sources.changes.standing(base));
        lines.unwrap_or_else(|| Ok(Vec::new()))
    }

    fn change(&self, asked: &Asked) -> Result<Change, ReadError> {
        self.sources.changes.since(based(asked)?)
    }
}

struct Due<'held> {
    asked: &'held Asked,
    book: &'held Book,
}

struct Proved<'held> {
    sources: &'held Sources,
    due: Due<'held>,
    ran: &'held [Ran],
}

/// TST-11 and LOOP-2, with the tests this repository's language runs.
fn proved(asked: Proved<'_>) -> Vec<Ran> {
    let Proved { sources, due, ran } = asked;
    let Due { asked, book } = due;
    let tools = &sources.code.toolchain;
    let since = based(asked).and_then(|base| sources.changes.since(base));
    let phase = &asked.phase;
    let held = |id| book.asks(Phased { phase, id });
    let files = sources.code.repository.tracked();
    let products = files.and_then(|files| Ok(units(&files)?.folders()));
    proven(Proving {
        due: held("TST-11") || held("LOOP-2"),
        change: since,
        ran,
        suite: Suite {
            products,
            tests: |product: &str| tools.runner.ran(product),
        },
    })
}

impl Code {
    /// The rules judged on the files of the repository as they are.
    fn documents(&self) -> Vec<Ran> {
        held(Held {
            snapshot: self.repository.snapshot(),
            files: self.repository.tracked(),
        })
    }
}

fn described(code: &Code) -> Result<Products, ReadError> {
    let found = units(&code.repository.tracked()?)?;
    found.described(|text| code.parser.facts(text))
}

/// The base the change is compared with.
fn based(asked: &Asked) -> Result<&str, ReadError> {
    let base = asked.base.as_deref();
    base.ok_or_else(|| unreadable("no base given"))
}
