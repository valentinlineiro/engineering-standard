use super::rulebook::Asked;
use super::runner::Unfixed;
use super::{Code, Sources};
use crate::checks::domain::agents::judged::{fixed, listed};
use crate::checks::domain::change::{Change, Fix, Rerun};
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
use crate::checks::domain::product::{Products, Unit, folders, judged, units};
use crate::checks::domain::shared::{ReadError, borrowed, unreadable};
use std::cell::OnceCell;

pub struct RunPhase {
    sources: Sources,
    /// The sources of the products, read once, by the first that asks.
    read: OnceCell<Result<Products, ReadError>>,
}

impl RunPhase {
    pub fn new(sources: Sources) -> Self {
        let read = OnceCell::new();
        Self { sources, read }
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
        let ran = &watch.ran;
        let proof = proved(Proved { by: self, due, ran });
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
        let products = read_once(self);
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

fn read_once(phase: &RunPhase) -> &Result<Products, ReadError> {
    phase.read.get_or_init(|| described(&phase.sources.code))
}

struct Due<'held> {
    asked: &'held Asked,
    book: &'held Book,
}

struct Proved<'held> {
    by: &'held RunPhase,
    due: Due<'held>,
    ran: &'held [Ran],
}

struct Bare<'held> {
    code: &'held Code,
    asked: &'held Asked,
}

/// The tests of a product again, on the code the base had.
fn again<'held>(bare: Bare<'held>) -> impl Fn(Fix<'_>) -> Result<Rerun, ReadError> + 'held {
    let Bare { code, asked } = bare;
    let runner = &code.toolchain.runner;
    move |fix| based(asked).and_then(|base| runner.without(Unfixed { base, fix }))
}

/// TST-11, LOOP-2 and LOOP-4, with the tests this repository's language runs.
fn proved(asked: Proved<'_>) -> Vec<Ran> {
    let Proved { by, due, ran } = asked;
    let Due { asked, book } = due;
    let code = &by.sources.code;
    let phase = &asked.phase;
    let held = |id| book.asks(Phased { phase, id });
    let read = borrowed(read_once(by));
    proven(Proving {
        due: ["TST-11", "LOOP-2", "LOOP-4"].into_iter().any(held),
        change: by.change(asked),
        ran,
        suite: Suite {
            products: code.repository.tracked().map(|files| folders(&files)),
            tests: |product: &str| code.toolchain.runner.ran(product),
            rerun: again(Bare { code, asked }),
            written: read.map(|read| read.units.as_slice()),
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
