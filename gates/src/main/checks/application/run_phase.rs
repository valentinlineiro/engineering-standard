use super::changes::Changes;
use super::clock::Clock;
use super::formatter::Formatter;
use super::linter::Linter;
use super::parser::Parser;
use super::repository::Repository;
use super::rulebook::{Asked, Rulebook};
use super::scanner::Scanner;
use crate::checks::domain::agents::judged::{fixed, listed};
use crate::checks::domain::change::Change;
use crate::checks::domain::cost::stopwatch::{Group, Stopped, Stopwatch};
use crate::checks::domain::cost::timed::{Span, Triggered, hook_timed, run_timed};
use crate::checks::domain::cost::times::{Taken, Times};
use crate::checks::domain::coverage::assess::{Evidence, Line, Ran, assess};
use crate::checks::domain::coverage::groups::{Held, changed, held, leaked};
use crate::checks::domain::exception::{Applying, applied};
use crate::checks::domain::product::{
    Formatting, Judging, Products, format, judged, swallowing, units,
};
use crate::checks::domain::shared::{ReadError, borrowed, unreadable};

const FORMAT: &[&str] = &["FMT-1"];
const SWALLOWED: &[&str] = &["ERR-3"];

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
}

pub struct RunPhase {
    sources: Sources,
}

/// What a run says of each rule and how long it took to say it.
pub struct Assessed {
    pub lines: Vec<Line>,
    pub times: Times,
}

struct Hooked {
    watch: Stopwatch,
    span: Span,
}

struct Watched {
    ran: Vec<Ran>,
    times: Times,
}

impl RunPhase {
    pub fn new(sources: Sources) -> Self {
        Self { sources }
    }

    pub fn run(&self, asked: &Asked) -> Result<Assessed, ReadError> {
        let book = self.sources.rulebook.book(asked)?;
        let window = self.sources.clock.window();
        let exceptions = self.sources.code.repository.exceptions();
        let Watched { ran, times } = self.watched(asked);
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
    fn watched(&self, asked: &Asked) -> Watched {
        let Hooked { watch, span } = self.hooked();
        let watch = watch
            .lap(self.read(changed(self.change(asked))))
            .lap(self.read(self.agents(asked)));
        let (at, verdict) = (asked.triggered, self.sources.clock.now());
        let triggered = Triggered { at, verdict };
        let Stopped { ran, laps } = watch.noted(run_timed(triggered)).stop();
        let times = Times::of(Taken {
            laps,
            span,
            triggered,
        });
        Watched { ran, times }
    }

    /// The groups of `hook` and the readings COST-7 is judged on.
    fn hooked(&self) -> Hooked {
        let started = self.sources.clock.now();
        let watch = self.held(Stopwatch::start(started));
        let ended = watch.last();
        let span = Span { started, ended };
        let watch = watch.noted(hook_timed(span));
        Hooked { watch, span }
    }

    fn held(&self, watch: Stopwatch) -> Stopwatch {
        let code = &self.sources.code;
        let watch = watch
            .lap(self.read(code.held()))
            .lap(self.read(vec![leaked(code.scanner.leaks())]));
        let read = code.products();
        watch
            .lap(self.read(judged(&read)))
            .lap(self.read(vec![code.formatted(&read)]))
            .lap(self.read(vec![code.swallowed(&read)]))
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

impl Code {
    /// The rules judged on the files of the repository as they are.
    fn held(&self) -> Vec<Ran> {
        held(Held {
            snapshot: self.repository.snapshot(),
            files: self.repository.tracked(),
        })
    }

    fn products(&self) -> Result<Products, ReadError> {
        let found = units(&self.repository.tracked()?)?;
        found.described(|text| self.parser.facts(text))
    }

    fn formatted(&self, read: &Result<Products, ReadError>) -> Ran {
        let tools = &self.toolchain;
        let outcome = borrowed(read).and_then(|found| {
            let units = &found.units;
            let unformatted = &tools.formatter.unformatted(units)?;
            Ok(format(Formatting { units, unformatted }))
        });
        Ran {
            rules: FORMAT,
            outcome,
        }
    }

    fn swallowed(&self, read: &Result<Products, ReadError>) -> Ran {
        let tools = &self.toolchain;
        let outcome = borrowed(read).and_then(|found| {
            let units = &found.units;
            let discarded = &tools.linter.discarded(units)?;
            Ok(swallowing(Judging { units, discarded }))
        });
        Ran {
            rules: SWALLOWED,
            outcome,
        }
    }
}

/// The base the change is compared with.
fn based(asked: &Asked) -> Result<&str, ReadError> {
    let base = asked.base.as_deref();
    base.ok_or_else(|| unreadable("no base given"))
}
