//! How long a run took, and each group of rules it read together.

use super::stopwatch::{Stopped, Stopwatch};
use super::timed::{Span, Triggered, hook_timed, run_timed};
use crate::checks::domain::coverage::assess::{Line, Ran};
use std::time::Duration;

pub struct Lap {
    pub rules: Vec<&'static str>,
    pub taken: Duration,
}

/// A time the clock could not give is absent, never zero.
pub struct Times {
    pub laps: Vec<Lap>,
    /// What COST-7 judges.
    pub hook: Option<Duration>,
    /// What COST-8 judges.
    pub run: Option<Duration>,
}

/// The laps of a run and the readings its totals come from.
pub struct Taken {
    pub laps: Vec<Lap>,
    pub span: Span,
    pub triggered: Triggered,
}

impl Times {
    pub fn of(taken: Taken) -> Self {
        let Taken {
            laps,
            span,
            triggered,
        } = taken;
        let hook = span.ended.checked_sub(span.started);
        let at = triggered.at.map(Duration::from_secs);
        let run = at.and_then(|at| triggered.verdict.checked_sub(at));
        Self { laps, hook, run }
    }
}

/// What a run says of each rule and how long it took to say it.
pub struct Assessed {
    pub lines: Vec<Line>,
    pub times: Times,
}

/// The watch once the `hook` rules ran, and when it was started.
pub struct Opened {
    pub watch: Stopwatch,
    pub started: Duration,
}

/// The watch COST-7 was noted on and what its `hook` rules spanned.
pub struct Hooked {
    pub watch: Stopwatch,
    pub span: Span,
}

pub fn closed(opened: Opened) -> Hooked {
    let Opened { watch, started } = opened;
    let ended = watch.last();
    let span = Span { started, ended };
    let watch = watch.noted(hook_timed(span));
    Hooked { watch, span }
}

/// A run whose every group was read.
pub struct Finishing {
    pub watch: Stopwatch,
    pub span: Span,
    pub triggered: Triggered,
}

/// What ran and how long each group and the whole run took.
pub struct Watched {
    pub ran: Vec<Ran>,
    pub times: Times,
}

pub fn finished(run: Finishing) -> Watched {
    let Finishing {
        watch,
        span,
        triggered,
    } = run;
    let Stopped { ran, laps } = watch.noted(run_timed(triggered)).stop();
    let times = Times::of(Taken {
        laps,
        span,
        triggered,
    });
    Watched { ran, times }
}
