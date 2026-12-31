use super::changes::{SettledChanges, UnreadableChanges};
use super::clock::{FixedClock, StatedClock};
use super::formatter::SilentFormatter;
use super::parser::SilentParser;
use super::repository::{EmptyRepository, LinedRepository};
use super::rulebook::HookRulebook;
use super::scanner::{SilentScanner, UnreadableScanner};
use gate::checks::application::repository::Repository;
use gate::checks::application::rulebook::Rulebook;
use gate::checks::application::run_phase::{Code, Sources};

const MERGED: &str = "LOOP-5\tchanges/1.json\t-\ta secret";

pub fn sources(rulebook: Box<dyn Rulebook>) -> Sources {
    Sources {
        code: Code {
            repository: Box::new(EmptyRepository),
            parser: Box::new(SilentParser),
            formatter: Box::new(SilentFormatter),
            scanner: Box::new(SilentScanner),
        },
        changes: Box::new(UnreadableChanges),
        rulebook,
        clock: Box::new(FixedClock),
    }
}

/// The code of a repository, its language silent.
pub fn reading(repository: Box<dyn Repository>) -> Code {
    let found = sources(Box::new(HookRulebook("SEC-1".to_string())));
    Code {
        repository,
        ..found.code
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
        clock: Box::new(StatedClock::of(moments)),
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
        changes: Box::new(SettledChanges(vec![MERGED.to_string()])),
        ..sources
    }
}
