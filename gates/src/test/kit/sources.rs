use crate::doubles::changes::{StatedChanges, UnreadableChanges};
use crate::doubles::clock::{FixedClock, StatedClock};
use crate::doubles::formatter::SilentFormatter;
use crate::doubles::linter::SilentLinter;
use crate::doubles::parser::SilentParser;
use crate::doubles::repository::{EmptyRepository, LinedRepository};
use crate::doubles::rulebook::HookRulebook;
use crate::doubles::runner::SilentRunner;
use crate::doubles::scanner::{SilentScanner, UnreadableScanner};
use gate::checks::application::rulebook::Rulebook;
use gate::checks::application::run_phase::{Code, Sources, Toolchain};
use std::cell::RefCell;

const MERGED: &str = "LOOP-5\tchanges/1.json\t-\ta secret";

pub fn sources(rulebook: Box<dyn Rulebook>) -> Sources {
    Sources {
        code: Code {
            repository: Box::new(EmptyRepository),
            parser: Box::new(SilentParser),
            toolchain: Toolchain {
                formatter: Box::new(SilentFormatter),
                linter: Box::new(SilentLinter),
                runner: Box::new(SilentRunner),
            },
            scanner: Box::new(SilentScanner),
        },
        changes: Box::new(UnreadableChanges),
        rulebook,
        clock: Box::new(FixedClock),
    }
}

pub fn without_a_scanner() -> Sources {
    let sources = sources(Box::new(HookRulebook("SEC-1".to_string())));
    let code = Code {
        scanner: Box::new(UnreadableScanner),
        ..sources.code
    };
    Sources { code, ..sources }
}

/// The one rule a run judges and what the clock reads.
pub struct Measured {
    pub rule: &'static str,
    pub moments: &'static [u64],
}

pub fn measured(run: Measured) -> Sources {
    let Measured { rule, moments } = run;
    Sources {
        clock: Box::new(StatedClock(RefCell::new(moments.to_vec()))),
        ..sources(Box::new(HookRulebook(rule.to_string())))
    }
}

/// A repository and its base both hold a line that excepts an edited record.
pub fn merged() -> Sources {
    let sources = sources(Box::new(HookRulebook("EXC-3".to_string())));
    let code = Code {
        repository: Box::new(LinedRepository(vec![MERGED.to_string()])),
        ..sources.code
    };
    Sources {
        code,
        changes: Box::new(StatedChanges {
            sizes: Vec::new(),
            standing: vec![MERGED.to_string()],
        }),
        ..sources
    }
}
